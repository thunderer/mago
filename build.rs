use std::fs;
use std::io;
use std::path::Path;

use mago_php_version::PHPVersion;
use mago_prelude::Prelude;

const PRELUDE_FRAMES: usize = 4;
const PRELUDE_COMPRESSION_LEVEL: i32 = 19;
const PRELUDE_STACK_SIZE: usize = 36 * 1024 * 1024;

pub fn main() -> io::Result<()> {
    println!("cargo:rustc-env=TARGET={}", std::env::var("TARGET").unwrap());
    println!("cargo:rerun-if-changed=crates/prelude/assets");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    println!("cargo:rustc-check-cfg=cfg(mago_instrumented)");

    let rustflags = std::env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    if rustflags.split('\x1f').any(|flag| {
        let flag = flag.strip_prefix("-C").or_else(|| flag.strip_prefix("--codegen=")).unwrap_or(flag);
        let name = flag.split('=').next().unwrap_or_default();

        matches!(name, "profile-generate" | "instrument-coverage")
    }) {
        println!("cargo:rustc-cfg=mago_instrumented");
    }

    let out_dir = std::env::var("OUT_DIR").expect("OUT_DIR environment variable not set");
    let out_dir = Path::new(&out_dir);

    let versions: Vec<PHPVersion> = (0..=4)
        .map(|minor| PHPVersion::new(7, minor, 0))
        .chain((0..=6).map(|minor| PHPVersion::new(8, minor, 0)))
        .collect();
    let preludes: Vec<Prelude> = std::thread::scope(|scope| {
        let handles: Vec<_> = versions
            .iter()
            .map(|&version| {
                std::thread::Builder::new()
                    .stack_size(PRELUDE_STACK_SIZE)
                    .name("prelude_builder".into())
                    .spawn_scoped(scope, move || Prelude::build_for(version))
            })
            .collect::<io::Result<_>>()?;

        Ok::<_, io::Error>(
            handles.into_iter().map(|handle| handle.join().expect("Failed to join prelude thread")).collect(),
        )
    })?;

    let latest = versions
        .iter()
        .position(|version| *version == PHPVersion::LATEST)
        .expect("No prelude for PHP's latest version");
    fs::write(out_dir.join("builtin_symbols.rs"), builtin_symbols(&preludes[latest]))?;

    let mut distinct = vec![latest];
    let mut table = Vec::with_capacity(versions.len());
    for (index, version) in versions.iter().enumerate() {
        let stream = match distinct.iter().position(|&kept| same(&preludes[kept], &preludes[index])) {
            Some(stream) => stream,
            None => {
                distinct.push(index);
                distinct.len() - 1
            }
        };
        table.push(format!("({}, {}, {stream})", version.major(), version.minor()));
    }

    let encoded: Vec<Vec<u8>> =
        distinct.iter().map(|&index| preludes[index].encode().expect("Failed to encode the prelude")).collect();
    let base = &encoded[0];
    assert!(!base.starts_with(&0xEC30_A437_u32.to_le_bytes()), "The prelude must not read as a zstd dictionary header");

    let mut stream = Vec::new();
    let mut streams = Vec::with_capacity(encoded.len());
    for (index, plain) in encoded.iter().enumerate() {
        let dictionary: &[u8] = if index == 0 { &[] } else { base };
        let mut frames = Vec::with_capacity(PRELUDE_FRAMES);
        for (frame, size) in compress(plain, dictionary)? {
            frames.push(format!("({}, {size})", frame.len()));
            stream.extend(frame);
        }
        streams.push(format!("&[{}]", frames.join(", ")));
    }

    fs::write(out_dir.join("prelude.zst"), stream)?;
    fs::write(
        out_dir.join("prelude_frames.rs"),
        format!(
            "const STREAMS: [&[(usize, usize)]; {}] = [{}];\nconst VERSIONS: [(u32, u32, usize); {}] = [{}];\n",
            streams.len(),
            streams.join(", "),
            table.len(),
            table.join(", ")
        ),
    )?;

    Ok(())
}

/// Whether two preludes hold the same metadata and symbol references.
fn same(a: &Prelude, b: &Prelude) -> bool {
    a.metadata == b.metadata && a.symbol_references == b.symbol_references
}

/// Compress `plain` in independent frames, each against `dictionary` when it is not empty.
fn compress(plain: &[u8], dictionary: &[u8]) -> io::Result<Vec<(Vec<u8>, usize)>> {
    let chunks: Vec<&[u8]> = plain.chunks(plain.len().div_ceil(PRELUDE_FRAMES)).collect();
    let compressed: Vec<io::Result<Vec<u8>>> = std::thread::scope(|scope| {
        let handles: Vec<_> = chunks
            .iter()
            .map(|chunk| {
                scope.spawn(move || {
                    if dictionary.is_empty() {
                        zstd::bulk::compress(chunk, PRELUDE_COMPRESSION_LEVEL)
                    } else {
                        zstd::bulk::Compressor::with_dictionary(PRELUDE_COMPRESSION_LEVEL, dictionary)?.compress(chunk)
                    }
                })
            })
            .collect();
        handles.into_iter().map(|handle| handle.join().expect("Failed to join compression thread")).collect()
    });

    chunks.iter().zip(compressed).map(|(chunk, frame)| Ok((frame?, chunk.len()))).collect()
}

/// Sorted tables of the prelude's symbol names, keyed as the codebase keys them.
fn builtin_symbols(prelude: &Prelude) -> String {
    let metadata = &prelude.metadata;
    let class_like = |name| {
        metadata.class_likes.get(name).or_else(|| metadata.class_likes.get(metadata.class_like_aliases.get(name)?))
    };
    let class_like_names = || metadata.class_likes.keys().chain(metadata.class_like_aliases.keys());

    let class_likes = class_like_names()
        .filter(|name| class_like(*name).is_some_and(|class| class.flags.is_built_in()))
        .map(|name| (name.as_bytes(), ""));
    let functions = metadata
        .function_likes
        .iter()
        .filter(|((scope, _), function)| scope.is_empty() && function.flags.is_built_in())
        .map(|((_, name), _)| (name.as_bytes(), ""));
    let constants = metadata
        .constants
        .iter()
        .filter(|(_, constant)| constant.flags.is_built_in())
        .map(|(name, _)| (name.as_bytes(), ""));
    let classes = class_like_names().filter_map(|name| {
        let class = class_like(name).filter(|class| class.kind.is_class())?;
        Some((name.as_bytes(), if class.flags.is_final() { ", true" } else { ", false" }))
    });

    let mut source = String::new();
    table(&mut source, "BUILTIN_CLASS_LIKES", "&[u8]", class_likes);
    table(&mut source, "BUILTIN_FUNCTIONS", "&[u8]", functions);
    table(&mut source, "BUILTIN_CONSTANTS", "&[u8]", constants);
    table(&mut source, "CLASSES", "(&[u8], bool)", classes);
    source
}

fn table<'name>(source: &mut String, name: &str, kind: &str, rows: impl Iterator<Item = (&'name [u8], &'static str)>) {
    let mut rows: Vec<_> = rows.collect();
    rows.sort_unstable();
    rows.dedup_by(|a, b| a.0 == b.0);

    source.push_str(&format!("static {name}: [{kind}; {}] = [\n", rows.len()));
    for (key, rest) in rows {
        let literal: String = key.escape_ascii().map(char::from).collect();
        let open = if rest.is_empty() { "" } else { "(" };
        let close = if rest.is_empty() { "" } else { ")" };
        source.push_str(&format!("    {open}b\"{literal}\"{rest}{close},\n"));
    }
    source.push_str("];\n");
}
