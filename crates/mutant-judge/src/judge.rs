//! Static judge of the mutants.
//!
//! The analyzer checks each mutant with the configuration of the project. It kills a mutant when the mutated project has
//! an issue at the fail level that the original project does not have. The verdict is the one that
//! `mago analyze --substitute` gives, but the judge works in process: it loads and scans the project once.
//!
//! An issue is the same one if its code and its place are the same, also when the mutation changes the text of its message.
//!
//! A suppression pragma that loses its code through the mutation is the exception: it neither kills a mutant nor hides an
//! issue of other code.
//!
//! An issue that only names the code that the mutator wrote, such as the condition of `if (true)`, does not kill a mutant.

use std::cmp::Reverse;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

use mago_allocator::LocalArena;
use mago_codex::metadata::CodebaseMetadata;
use mago_codex::scanner::scan_program;
use mago_codex::signature_builder::build_file_signature;
use mago_database::file::File;
use mago_database::file::FileId;
use mago_mutator::mutant::Mutant;
use mago_mutator::mutated_file::MutatedFile;
use mago_names::ResolvedNames;
use mago_names::resolver::NameResolver;
use mago_orchestrator::OrchestratorError;
use mago_orchestrator::progress::ProgressBarTheme;
use mago_orchestrator::progress::create_progress_bar;
use mago_orchestrator::progress::remove_progress_bar;
use mago_php_version::PHPVersion;
use mago_syntax::cst::Program;
use mago_syntax::parser::parse_file_with_settings;
use mago_syntax::settings::ParserSettings;

use crate::analyzer;
use crate::facts::AnalyzedProject;
use crate::hierarchy::ProjectScan;
use crate::host::JudgeSettings;
use crate::host::ProjectHost;

const MUTANTS_PER_JOB: usize = 16;

/// The verdicts of the static judge.
#[derive(Debug)]
pub struct StaticJudgement {
    /// The code of the issue that kills each mutant, in the order of the files and their mutants, or `None` for a mutant that
    /// survives.
    pub kills: Vec<Vec<Option<String>>>,
}

/// A group of mutants of one file that one thread judges.
#[derive(Debug)]
pub(crate) struct Job<'files> {
    pub(crate) file_index: usize,
    pub(crate) file: &'files Arc<File>,
    pub(crate) mutants: Vec<(usize, &'files Mutant)>,
}

#[derive(Debug)]
pub(crate) struct Verdict {
    pub(crate) file_index: usize,
    pub(crate) mutant_index: usize,
    pub(crate) code: String,
}

/// Judges the mutants with the analyzer.
///
/// The analyzer uses `project`, if there is one. Otherwise it scans only the files that are not in `scan`.
///
/// # Errors
///
/// Returns an [`OrchestratorError`] when the project cannot be loaded, or an external extension fails.
pub fn judge(
    host: &dyn ProjectHost,
    settings: &JudgeSettings<'_>,
    mutated_files: &[MutatedFile],
    scan: Option<ProjectScan>,
    project: Option<AnalyzedProject>,
) -> Result<StaticJudgement, OrchestratorError> {
    let mut kills: Vec<Vec<_>> =
        mutated_files.iter().map(|mutated_file| vec![None; mutated_file.result.mutants.len()]).collect();
    for Verdict { file_index, mutant_index, code } in analyzer::judge(host, settings, mutated_files, scan, project)? {
        kills[file_index][mutant_index] = Some(code);
    }

    Ok(StaticJudgement { kills })
}

/// Groups the mutants that the analyzer checks, from the largest file to the smallest.
pub(crate) fn create_jobs(mutated_files: &[MutatedFile], is_checked: impl Fn(FileId) -> bool) -> Vec<Job<'_>> {
    let mut jobs = Vec::new();
    for (file_index, mutated_file) in mutated_files.iter().enumerate() {
        if !is_checked(mutated_file.file.id) {
            continue;
        }

        let mutants: Vec<_> = mutated_file.result.mutants.iter().enumerate().collect();

        jobs.extend(mutants.chunks(MUTANTS_PER_JOB).map(|mutants| Job {
            file_index,
            file: &mutated_file.file,
            mutants: mutants.to_vec(),
        }));
    }

    jobs.sort_by_key(|job| Reverse(job.file.size));
    jobs
}

/// Runs the jobs on every thread of the global pool. Each thread creates its worker once, for its first job.
pub(crate) fn run_jobs<W, C, J>(
    jobs: &[Job<'_>],
    prefix: &'static str,
    create_worker: C,
    judge_job: J,
) -> Result<Vec<Verdict>, OrchestratorError>
where
    C: Fn() -> W + Sync,
    J: Fn(&mut W, &Job<'_>, &mut Vec<Verdict>) -> Result<(), OrchestratorError> + Sync,
{
    let progress_bar =
        create_progress_bar(jobs.iter().map(|job| job.mutants.len()).sum(), prefix, ProgressBarTheme::Magenta);
    let next_job = AtomicUsize::new(0);

    let results = rayon::broadcast(|_| {
        let mut worker = None;
        let mut verdicts = Vec::new();
        while let Some(job) = jobs.get(next_job.fetch_add(1, Ordering::Relaxed)) {
            if let Err(error) = judge_job(worker.get_or_insert_with(&create_worker), job, &mut verdicts) {
                next_job.store(jobs.len(), Ordering::Relaxed);

                return Err(error);
            }

            progress_bar.inc(job.mutants.len() as u64);
        }

        Ok(verdicts)
    });

    remove_progress_bar(&progress_bar);

    let mut verdicts = Vec::new();
    for result in results {
        verdicts.extend(result?);
    }

    Ok(verdicts)
}

/// Parses a file, and collects its declarations.
pub(crate) fn scan_file<'arena>(
    arena: &'arena LocalArena,
    file: &File,
    parser_settings: ParserSettings,
    php_version: PHPVersion,
) -> (&'arena Program<'arena>, ResolvedNames<'arena>, CodebaseMetadata) {
    let program = parse_file_with_settings(arena, file, parser_settings);
    let resolved_names = NameResolver::new(arena).resolve(program);
    let mut scan = scan_program(arena, file, program, &resolved_names, php_version);
    scan.set_file_signature(file.id, build_file_signature(file, program, &resolved_names));
    if file.file_type.is_patch() {
        scan.convert_partial_to_patch();
    }

    (program, resolved_names, scan)
}
