//! Clock formatter (`chrono`) and zero-idle-tick timer/stopwatch store.

use chrono::Local;
use serde::{Deserialize, Serialize};

/// Lifecycle state of a countdown/stopwatch entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimerState {
    Idle,
    Running,
    Paused,
    Finished,
}

/// Countdown timer entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimerEntry {
    pub id: u64,
    pub label: String,
    pub duration_secs: u64,
    pub remaining_secs: u64,
    pub state: TimerState,
}

/// Manages active timers; reports `has_running()` so the UI only schedules ticks when needed.
#[derive(Debug, Default)]
pub struct TimerStore {
    next_id: u64,
    entries: Vec<TimerEntry>,
}

impl TimerStore {
    /// Adds a new idle timer and returns its ID.
    pub fn add(&mut self, label: impl Into<String>, duration_secs: u64) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        self.entries.push(TimerEntry {
            id,
            label: label.into(),
            duration_secs,
            remaining_secs: duration_secs,
            state: TimerState::Idle,
        });
        id
    }

    /// Starts or resumes a timer by ID.
    pub fn start(&mut self, id: u64) {
        if let Some(t) = self.entries.iter_mut().find(|e| e.id == id)
            && t.remaining_secs > 0
        {
            t.state = TimerState::Running;
        }
    }

    /// Pauses a running timer by ID.
    pub fn pause(&mut self, id: u64) {
        if let Some(t) = self.entries.iter_mut().find(|e| e.id == id)
            && t.state == TimerState::Running
        {
            t.state = TimerState::Paused;
        }
    }

    /// Returns `true` iff at least one timer is currently `Running` (zero idle tick invariant).
    #[must_use]
    pub fn has_running(&self) -> bool {
        self.entries.iter().any(|e| e.state == TimerState::Running)
    }

    /// Advances all `Running` timers by `elapsed_secs`. Returns IDs that transitioned to `Finished`.
    pub fn tick(&mut self, elapsed_secs: u64) -> Vec<u64> {
        let mut finished = Vec::new();
        for t in &mut self.entries {
            if t.state == TimerState::Running {
                t.remaining_secs = t.remaining_secs.saturating_sub(elapsed_secs);
                if t.remaining_secs == 0 {
                    t.state = TimerState::Finished;
                    finished.push(t.id);
                }
            }
        }
        finished
    }

    /// Lists all timer entries.
    #[must_use]
    pub fn entries(&self) -> &[TimerEntry] {
        &self.entries
    }
}

/// Local wall-clock formatter (`Time.qml`).
pub struct TimeService;

impl TimeService {
    /// Formats current local time with `fmt` (e.g. `"%H:%M"`).
    #[must_use]
    pub fn format_now(fmt: &str) -> String {
        Local::now().format(fmt).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_store_zero_idle_tick_and_completion() {
        let mut store = TimerStore::default();
        let id = store.add("Tea", 5);
        assert!(!store.has_running());
        store.start(id);
        assert!(store.has_running());
        assert!(store.tick(3).is_empty());
        assert_eq!(store.tick(2), vec![id]);
        assert!(!store.has_running());
    }
}
