//! Progress of a run on the terminal.

#![allow(unknown_lints)]
#![allow(clippy::literal_string_with_formatting_args)]

use std::sync::Mutex;
use std::sync::PoisonError;
use std::time::Duration;

use indicatif::ProgressBar;
use indicatif::ProgressStyle;

use mago_mutant_runner::mutant_run::RunEvent;
use mago_orchestrator::progress::ProgressBarTheme;
use mago_orchestrator::progress::create_progress_bar;
use mago_orchestrator::progress::remove_progress_bar;

const TICK: Duration = Duration::from_millis(120);
const SPINNER_TEMPLATE: &str = "{spinner} {prefix:<16.bold}  Elapsed: {elapsed_precise}";

/// A phase whose length is not known. It is on the terminal until it goes out of scope.
#[derive(Debug)]
pub struct Phase(ProgressBar);

/// The progress of the tests of the mutants, and of the parallel check before them.
#[derive(Debug)]
pub struct RunProgress {
    mutants: usize,
    phase: Mutex<Option<Phase>>,
    bar: Mutex<Option<ProgressBar>>,
}

impl Phase {
    #[must_use]
    pub fn start(name: &'static str) -> Self {
        let bar = create_progress_bar(0, name, ProgressBarTheme::Magenta);
        set_template(&bar, SPINNER_TEMPLATE);
        bar.enable_steady_tick(TICK);

        Self(bar)
    }
}

impl Drop for Phase {
    fn drop(&mut self) {
        remove_progress_bar(&self.0);
    }
}

impl RunProgress {
    /// Creates the progress of a run that tests the given number of mutants.
    #[must_use]
    pub fn new(mutants: usize) -> Self {
        Self { mutants, phase: Mutex::default(), bar: Mutex::default() }
    }

    pub fn update(&self, event: RunEvent) {
        match event {
            RunEvent::ParallelCheckStarted => {
                *self.phase.lock().unwrap_or_else(PoisonError::into_inner) = Some(Phase::start("🧪 Checking tests"));
            }
            RunEvent::MutantsStarted => {
                *self.phase.lock().unwrap_or_else(PoisonError::into_inner) = None;

                let bar = create_progress_bar(self.mutants, "🧪 Testing", ProgressBarTheme::Magenta);
                *self.bar.lock().unwrap_or_else(PoisonError::into_inner) = Some(bar);
            }
            RunEvent::MutantFinished => {
                if let Some(bar) = &*self.bar.lock().unwrap_or_else(PoisonError::into_inner) {
                    bar.inc(1);
                }
            }
        }
    }
}

impl Drop for RunProgress {
    fn drop(&mut self) {
        if let Some(bar) = &*self.bar.lock().unwrap_or_else(PoisonError::into_inner) {
            remove_progress_bar(bar);
        }
    }
}

fn set_template(bar: &ProgressBar, template: &str) {
    if let Ok(style) = ProgressStyle::with_template(template) {
        let theme = ProgressBarTheme::Magenta;

        bar.set_style(style.progress_chars(theme.progress_chars()).tick_chars(theme.tick_chars()));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {

    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn progress_template_is_valid() {
        ProgressStyle::with_template(SPINNER_TEMPLATE).unwrap();
    }

    #[test]
    fn progress_moves_with_each_finished_mutant() {
        let progress = RunProgress::new(4);
        progress.update(RunEvent::ParallelCheckStarted);
        progress.update(RunEvent::MutantsStarted);
        for _ in 0..4 {
            progress.update(RunEvent::MutantFinished);
        }

        assert_eq!(progress.bar.lock().unwrap().as_ref().unwrap().position(), 4);
        assert!(progress.phase.lock().unwrap().is_none());
    }
}
