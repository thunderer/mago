use std::cmp::Reverse;
use std::collections::HashMap;
use std::collections::VecDeque;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use std::time::Duration;

/// The tasks of the worker threads. At most one serial task runs at a time, beside any number of other tasks.
///
/// The other tasks have a group. A worker takes the tasks of its last group first, and then a task of the group with the longest
/// expected time for each worker, itself included. A long group therefore gets more workers.
#[derive(Debug)]
pub(crate) struct Tasks<T> {
    state: Mutex<State<T>>,
    has_changed: Condvar,
}

/// The place of a task in the order of the tasks.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub(crate) struct Lane {
    pub(crate) group: usize,
    /// The expected time of the task.
    pub(crate) time: Duration,
    pub(crate) is_serial: bool,
}

#[derive(Debug)]
struct State<T> {
    parallel: Vec<Group<T>>,
    serial: VecDeque<(T, Lane)>,
    running: usize,
    runs_serial: bool,
}

#[derive(Debug)]
struct Group<T> {
    number: usize,
    tasks: VecDeque<(T, Duration)>,
    /// The expected time of the tasks that wait.
    time: Duration,
    /// The number of workers whose last task was in this group.
    workers: u32,
}

impl<T> Tasks<T> {
    /// Creates the tasks. The groups start in the order of their first tasks.
    pub(crate) fn new(tasks: impl IntoIterator<Item = (T, Lane)>) -> Self {
        let mut state = State { parallel: Vec::new(), serial: VecDeque::new(), running: 0, runs_serial: false };
        let mut positions = HashMap::new();
        for (task, lane) in tasks {
            if lane.is_serial {
                state.serial.push_back((task, lane));
            } else {
                let position = *positions.entry(lane.group).or_insert(state.parallel.len());
                if position == state.parallel.len() {
                    state.parallel.push(Group::new(lane.group));
                }

                let group = &mut state.parallel[position];
                group.time += lane.time;
                group.tasks.push_back((task, lane.time));
            }
        }

        Self { state: Mutex::new(state), has_changed: Condvar::new() }
    }

    /// Waits for a task that can start, and returns it with its lane. `last_group` is the group of the last parallel task of
    /// the worker, and this method changes it. The caller must call `finish` after the task.
    ///
    /// Returns `None` if no task is left, and if no running task can add one.
    pub(crate) fn take(&self, last_group: &mut Option<usize>) -> Option<(T, Lane)> {
        let mut state = self.lock();
        loop {
            let serial = if state.runs_serial { None } else { state.serial.pop_front() };
            if let Some(task) = serial.or_else(|| state.take_parallel(last_group)) {
                state.running += 1;
                state.runs_serial |= task.1.is_serial;

                return Some(task);
            }

            if state.running == 0 {
                return None;
            }

            state = self.has_changed.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Ends a task, and adds the task that continues its work.
    pub(crate) fn finish(&self, was_serial: bool, next: Option<(T, Lane)>) {
        let mut state = self.lock();
        state.running -= 1;
        state.runs_serial &= !was_serial;
        match next {
            Some((task, lane)) if lane.is_serial => state.serial.push_back((task, lane)),
            Some((task, lane)) => {
                let position =
                    state.parallel.iter().position(|group| group.number == lane.group).unwrap_or_else(|| {
                        state.parallel.push(Group::new(lane.group));

                        state.parallel.len() - 1
                    });
                let group = &mut state.parallel[position];
                group.time += lane.time;
                group.tasks.push_front((task, lane.time));
            }
            None => {}
        }

        drop(state);
        self.has_changed.notify_all();
    }

    /// Drops the tasks that have not started.
    pub(crate) fn clear(&self) {
        let mut state = self.lock();
        state.parallel.clear();
        state.serial.clear();
    }

    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T> Group<T> {
    fn new(number: usize) -> Self {
        Self { number, tasks: VecDeque::new(), time: Duration::ZERO, workers: 0 }
    }
}

impl<T> State<T> {
    /// Returns the position of the group that needs another worker most.
    fn find_group(&self) -> Option<usize> {
        let groups = self.parallel.iter().enumerate().filter(|(_, group)| !group.tasks.is_empty());

        groups
            .min_by_key(|(_, group)| (Reverse(group.time / (group.workers + 1)), group.workers))
            .map(|(position, _)| position)
    }

    fn take_parallel(&mut self, last_group: &mut Option<usize>) -> Option<(T, Lane)> {
        let last = self.parallel.iter().position(|group| Some(group.number) == *last_group);
        let position =
            last.filter(|&position| !self.parallel[position].tasks.is_empty()).or_else(|| self.find_group())?;

        if last != Some(position) {
            if let Some(last) = last {
                self.parallel[last].workers -= 1;
            }

            self.parallel[position].workers += 1;
        }

        let group = &mut self.parallel[position];
        let (task, time) = group.tasks.pop_front()?;
        group.time -= time;
        *last_group = Some(group.number);

        Some((task, Lane { group: group.number, time, is_serial: false }))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    use pretty_assertions::assert_eq;

    use crate::lane::Lane;
    use crate::lane::Tasks;

    const PARALLEL: Lane = Lane { group: 0, time: Duration::ZERO, is_serial: false };
    const SERIAL: Lane = Lane { group: 0, time: Duration::ZERO, is_serial: true };

    #[test]
    fn lane_runs_one_serial_task_at_a_time() {
        let tasks = Tasks::new([(1, PARALLEL), (2, SERIAL), (3, SERIAL), (4, PARALLEL)]);

        assert_eq!(tasks.take(&mut None), Some((2, SERIAL)));
        assert_eq!(tasks.take(&mut None), Some((1, PARALLEL)));
        assert_eq!(tasks.take(&mut None), Some((4, PARALLEL)));

        tasks.finish(false, None);
        tasks.finish(true, None);
        assert_eq!(tasks.take(&mut None), Some((3, SERIAL)));

        tasks.finish(false, Some((5, SERIAL)));
        tasks.finish(true, Some((6, PARALLEL)));
        assert_eq!(tasks.take(&mut None), Some((5, SERIAL)));
        assert_eq!(tasks.take(&mut None), Some((6, PARALLEL)));

        tasks.finish(true, None);
        tasks.finish(false, None);
        assert_eq!(tasks.take(&mut None), None);
    }

    #[test]
    fn lane_waits_for_the_steps_of_running_tasks() {
        let tasks =
            Tasks::new((0..50).map(|number| {
                ((number, 3), Lane { group: number % 7, time: Duration::ZERO, is_serial: number % 2 == 0 })
            }));
        let (serial, steps) = (AtomicUsize::new(0), AtomicUsize::new(0));

        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    let mut last_group = None;
                    while let Some(((number, rest), Lane { group, time, is_serial })) = tasks.take(&mut last_group) {
                        if is_serial {
                            assert_eq!(serial.fetch_add(1, Ordering::SeqCst), 0);
                            std::thread::yield_now();
                            serial.fetch_sub(1, Ordering::SeqCst);
                        }

                        steps.fetch_add(1, Ordering::SeqCst);
                        let next = ((number, rest - 1), Lane { group, time, is_serial: !is_serial });
                        tasks.finish(is_serial, (rest > 1).then_some(next));
                    }
                });
            }
        });

        assert_eq!(steps.into_inner(), 150);
    }

    #[test]
    fn lane_can_drop_the_tasks_that_wait() {
        let tasks = Tasks::new([(1, PARALLEL), (2, SERIAL), (3, PARALLEL)]);
        assert_eq!(tasks.take(&mut None), Some((2, SERIAL)));

        tasks.clear();
        tasks.finish(true, None);
        assert_eq!(tasks.take(&mut None), None);
    }

    #[test]
    fn lane_keeps_each_worker_in_its_group() {
        let lane = |group| Lane { group, time: Duration::ZERO, is_serial: false };
        let tasks = Tasks::new([(1, lane(5)), (2, lane(5)), (3, lane(6)), (4, lane(5)), (5, lane(6)), (6, lane(5))]);
        let (mut first, mut second) = (None, None);

        assert_eq!(tasks.take(&mut first), Some((1, lane(5))));
        assert_eq!(tasks.take(&mut second), Some((3, lane(6))));
        assert_eq!(first, Some(5));

        tasks.finish(false, Some((7, lane(5))));
        assert_eq!(tasks.take(&mut first), Some((7, lane(5))));

        tasks.finish(false, None);
        assert_eq!(tasks.take(&mut second), Some((5, lane(6))));
        tasks.finish(false, None);
        assert_eq!(tasks.take(&mut second), Some((2, lane(5))));
        assert_eq!(second, Some(5));

        tasks.finish(false, None);
        assert_eq!(tasks.take(&mut first), Some((4, lane(5))));
        tasks.finish(false, None);
        assert_eq!(tasks.take(&mut second), Some((6, lane(5))));
        tasks.finish(false, None);
        tasks.finish(false, None);
        assert_eq!(tasks.take(&mut first), None);
    }

    #[test]
    fn lane_shares_the_group_with_the_most_work() {
        let lane = |group, seconds| Lane { group, time: Duration::from_secs(seconds), is_serial: false };
        let tasks = Tasks::new([
            (1, lane(5, 6)),
            (2, lane(5, 6)),
            (3, lane(5, 6)),
            (4, lane(6, 2)),
            (5, lane(6, 2)),
            (6, lane(7, 1)),
            (7, lane(8, 1)),
        ]);

        assert_eq!(tasks.take(&mut None), Some((1, lane(5, 6))));
        assert_eq!(tasks.take(&mut None), Some((2, lane(5, 6))));
        assert_eq!(tasks.take(&mut None), Some((4, lane(6, 2))));
        assert_eq!(tasks.take(&mut None), Some((3, lane(5, 6))));
        assert_eq!(tasks.take(&mut None), Some((6, lane(7, 1))));

        tasks.finish(false, Some((8, lane(7, 9))));
        assert_eq!(tasks.take(&mut None), Some((8, lane(7, 9))));
        assert_eq!(tasks.take(&mut None), Some((7, lane(8, 1))));
        assert_eq!(tasks.take(&mut None), Some((5, lane(6, 2))));
    }
}
