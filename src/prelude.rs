//! Load the prelude of PHP's built-in symbols for the configured PHP version.
//!
//! The build script embeds the prelude of every PHP minor version it builds, each distinct prelude
//! once, as independently compressed frames: the latest version's prelude on its own, every other
//! one against it as a zstd dictionary. A [`Loading`] decompresses the frames in order on the thread
//! that finishes it. Work that ends early can [`help`](Loading::help) by queueing the frames nobody
//! claimed yet on the global thread pool. The finishing thread waits only for frames another thread
//! is decompressing, never inside the pool, so it cannot pick up unrelated work meanwhile. The
//! prelude of any other PHP version is built from the embedded stub files on its own thread.

use std::cell::UnsafeCell;
use std::cmp::Ordering as Comparison;
use std::mem::MaybeUninit;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicU8;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;

use mago_guard::SymbolTable;
use mago_php_version::PHPVersion;
use mago_prelude::Prelude;
use zstd::dict::DecoderDictionary;
use zstd::zstd_safe::WriteBuf;

include!(concat!(env!("OUT_DIR"), "/prelude_frames.rs"));

static PRELUDES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/prelude.zst"));

include!(concat!(env!("OUT_DIR"), "/builtin_symbols.rs"));

/// Parsing the stubs recurses deeply, so the build runs on a thread with a large stack.
const BUILD_STACK_SIZE: usize = 36 * 1024 * 1024;

const PENDING: u8 = 0;
const CLAIMED: u8 = 1;
const DONE: u8 = 2;

/// Load the prelude for `version` on this thread, with help from the global thread pool if it has more than one.
pub fn load(version: PHPVersion) -> Prelude {
    let loading = Loading::new(version);
    if rayon::current_num_threads() > 1 {
        loading.help();
    }

    loading.finish()
}

pub enum Loading {
    Embedded { stream: usize, base: Arc<Decompression> },
    Built(Mutex<Option<JoinHandle<Prelude>>>),
}

impl Loading {
    /// Start loading the prelude for `version`.
    ///
    /// # Panics
    ///
    /// Panics if the operating system cannot start the build thread.
    #[allow(clippy::expect_used)]
    pub fn new(version: PHPVersion) -> Self {
        match VERSIONS.iter().find(|(major, minor, _)| *major == version.major() && *minor == version.minor()) {
            Some(&(_, _, stream)) => Self::Embedded { stream, base: Arc::new(Decompression::new(0, None)) },
            None => {
                let handle = std::thread::Builder::new()
                    .stack_size(BUILD_STACK_SIZE)
                    .name("prelude".into())
                    .spawn(move || Prelude::build_for(version))
                    .expect("Failed to start the prelude thread");

                Self::Built(Mutex::new(Some(handle)))
            }
        }
    }

    /// Queue the frames nobody claimed yet on the global thread pool.
    pub fn help(&self) {
        if let Self::Embedded { base, .. } = self {
            base.help();
        }
    }

    /// Wait for the prelude.
    ///
    /// # Panics
    ///
    /// Panics if the embedded prelude is corrupt, if the build failed, or if the prelude was already taken.
    #[allow(clippy::expect_used)]
    pub fn finish(&self) -> Prelude {
        match self {
            Self::Embedded { stream, base } => {
                let base = base.finish();
                if *stream == 0 {
                    return Prelude::decode(base).expect("Failed to decode embedded prelude");
                }

                let delta = Arc::new(Decompression::new(*stream, Some(DecoderDictionary::copy(base))));
                if rayon::current_num_threads() > 1 {
                    delta.help();
                }

                Prelude::decode(delta.finish()).expect("Failed to decode embedded prelude")
            }
            Self::Built(handle) => {
                let handle = handle.lock().expect("Prelude lock poisoned").take().expect("Prelude already taken");

                handle.join().expect("Failed to build the prelude")
            }
        }
    }
}

pub struct Decompression {
    frames: &'static [(usize, usize)],
    offset: usize,
    dictionary: Option<DecoderDictionary<'static>>,
    bytes: Box<[UnsafeCell<MaybeUninit<u8>>]>,
    states: Box<[AtomicU8]>,
}

// SAFETY: a frame's bytes are written only by the thread that claims it, and read only
// after every frame is done; the state of each frame orders those accesses.
unsafe impl Sync for Decompression {}

impl Decompression {
    fn new(stream: usize, dictionary: Option<DecoderDictionary<'static>>) -> Self {
        let frames = STREAMS[stream];
        let offset = STREAMS[..stream].iter().flat_map(|frames| frames.iter()).map(|(compressed, _)| compressed).sum();
        let bytes = Box::<[MaybeUninit<u8>]>::new_uninit_slice(frames.iter().map(|(_, size)| size).sum());
        // SAFETY: `UnsafeCell<T>` has the same layout as `T`.
        let bytes = unsafe { Box::from_raw(Box::into_raw(bytes) as *mut [UnsafeCell<MaybeUninit<u8>>]) };

        Self { frames, offset, dictionary, bytes, states: frames.iter().map(|_| AtomicU8::new(PENDING)).collect() }
    }

    /// Queue the frames nobody claimed yet on the global thread pool.
    fn help(self: &Arc<Self>) {
        for frame in (0..self.frames.len()).rev() {
            if self.states[frame].load(Ordering::Relaxed) == PENDING {
                let decompression = Arc::clone(self);
                rayon::spawn(move || decompression.run(frame, &mut None));
            }
        }
    }

    /// Decompress the frame unless another thread claimed it.
    #[allow(clippy::expect_used)]
    fn run<'a>(&'a self, frame: usize, decompressor: &mut Option<zstd::bulk::Decompressor<'a>>) {
        if self.states[frame].compare_exchange(PENDING, CLAIMED, Ordering::Acquire, Ordering::Relaxed).is_err() {
            return;
        }

        let compressed_start: usize =
            self.offset + self.frames[..frame].iter().map(|(compressed, _)| compressed).sum::<usize>();
        let start: usize = self.frames[..frame].iter().map(|(_, size)| size).sum();
        let (compressed, size) = self.frames[frame];
        let bytes = UnsafeCell::raw_get(self.bytes.as_ptr()).cast::<u8>();
        // SAFETY: the frame's bytes lie within the buffer, and claiming the frame made this
        // thread the only one accessing them.
        let mut output = Region { start: unsafe { bytes.add(start) }, capacity: size, filled: 0 };
        let decompressor = match decompressor {
            Some(decompressor) => decompressor,
            None => decompressor.insert(
                match &self.dictionary {
                    Some(dictionary) => zstd::bulk::Decompressor::with_prepared_dictionary(dictionary),
                    None => zstd::bulk::Decompressor::new(),
                }
                .expect("Failed to decompress embedded prelude"),
            ),
        };
        let written = decompressor
            .decompress_to_buffer(&PRELUDES[compressed_start..compressed_start + compressed], &mut output)
            .expect("Failed to decompress embedded prelude");
        assert_eq!(written, size, "Failed to decompress embedded prelude");

        self.states[frame].store(DONE, Ordering::Release);
    }

    fn finish(&self) -> &[u8] {
        let mut decompressor = None;
        for frame in 0..self.frames.len() {
            self.run(frame, &mut decompressor);
        }

        for state in &self.states {
            while state.load(Ordering::Acquire) != DONE {
                std::hint::spin_loop();
            }
        }

        // SAFETY: every frame is done, so each byte is initialized and no thread writes it anymore.
        unsafe { std::slice::from_raw_parts(UnsafeCell::raw_get(self.bytes.as_ptr()).cast::<u8>(), self.bytes.len()) }
    }
}

/// A frame's part of the buffer, written by zstd before anything reads it.
struct Region {
    start: *mut u8,
    capacity: usize,
    filled: usize,
}

// SAFETY: `as_slice` covers only the bytes zstd reported as written.
unsafe impl WriteBuf for Region {
    fn as_slice(&self) -> &[u8] {
        // SAFETY: the first `filled` bytes are initialized.
        unsafe { std::slice::from_raw_parts(self.start, self.filled) }
    }

    fn capacity(&self) -> usize {
        self.capacity
    }

    fn as_mut_ptr(&mut self) -> *mut u8 {
        self.start
    }

    unsafe fn filled_until(&mut self, n: usize) {
        self.filled = n;
    }
}

/// The prelude's symbol names, which answer the guard without decoding the prelude.
#[derive(Debug)]
pub struct BuiltinSymbols;

impl SymbolTable for BuiltinSymbols {
    fn is_built_in(&self, name: &[u8]) -> bool {
        let namespace_end = name.iter().rposition(|byte| *byte == b'\\').unwrap_or(0);

        find(&BUILTIN_CLASS_LIKES, name, name.len()).is_ok()
            || find(&BUILTIN_FUNCTIONS, name, name.len()).is_ok()
            || find(&BUILTIN_CONSTANTS, name, namespace_end).is_ok()
    }

    fn is_final_class(&self, name: &[u8]) -> Option<bool> {
        CLASSES.binary_search_by(|(class, _)| compare(class, name, name.len())).ok().map(|index| CLASSES[index].1)
    }
}

fn find(table: &[&[u8]], name: &[u8], lowercase: usize) -> Result<usize, usize> {
    table.binary_search_by(|key| compare(key, name, lowercase))
}

/// Compare a table key with `name` lowercased in its first `lowercase` bytes, as the codebase keys names.
fn compare(key: &[u8], name: &[u8], lowercase: usize) -> Comparison {
    key.iter().copied().cmp(
        name.iter().enumerate().map(|(index, byte)| if index < lowercase { byte.to_ascii_lowercase() } else { *byte }),
    )
}

#[cfg(test)]
mod tests {
    use mago_database::DatabaseReader;

    use super::*;

    #[test]
    fn every_embedded_prelude_matches_its_build_for_each_patch_version() {
        let files = |prelude: &Prelude| {
            let mut files: Vec<_> =
                prelude.database.files().map(|file| (file.id, file.name.clone(), file.contents.clone())).collect();
            files.sort_unstable_by_key(|(id, ..)| *id);
            files
        };

        for (major, minor, _) in VERSIONS {
            let loaded = load(PHPVersion::new(major, minor, 0));
            for patch in [0, 99] {
                let version = PHPVersion::new(major, minor, patch);
                let built = std::thread::Builder::new()
                    .stack_size(BUILD_STACK_SIZE)
                    .spawn(move || Prelude::build_for(version))
                    .unwrap()
                    .join()
                    .unwrap();

                assert!(built.metadata == loaded.metadata, "{version}");
                assert!(built.symbol_references == loaded.symbol_references, "{version}");
                assert!(files(&built) == files(&loaded), "{version}");
            }
        }
    }

    #[test]
    fn the_builtin_symbols_match_the_prelude() {
        let prelude = load(PHPVersion::LATEST);
        let names =
            ["Closure", "stringable", "STRLEN", "E_ALL", "e_all", "Ast\\Node", "AST\\flags\\CLASS_FINAL", "Foo\\Bar"];
        for name in names {
            let name = name.as_bytes();
            assert_eq!(BuiltinSymbols.is_built_in(name), prelude.metadata.is_built_in(name), "{}", name.escape_ascii());
            assert_eq!(
                BuiltinSymbols.is_final_class(name),
                prelude.metadata.is_final_class(name),
                "{}",
                name.escape_ascii()
            );
        }

        for (name, class_like) in &prelude.metadata.class_likes {
            assert_eq!(BuiltinSymbols.is_built_in(name.as_bytes()), class_like.flags.is_built_in());
            assert_eq!(
                BuiltinSymbols.is_final_class(name.as_bytes()),
                prelude.metadata.is_final_class(name.as_bytes())
            );
        }

        for (scope, name) in prelude.metadata.function_likes.keys() {
            if scope.is_empty() {
                assert_eq!(BuiltinSymbols.is_built_in(name.as_bytes()), prelude.metadata.is_built_in(name.as_bytes()));
            }
        }

        for name in prelude.metadata.constants.keys() {
            assert_eq!(BuiltinSymbols.is_built_in(name.as_bytes()), prelude.metadata.is_built_in(name.as_bytes()));
        }
    }
}
