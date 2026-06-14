use std::time::{Duration, Instant};

use crate::config::AppConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerState {
    Idle,
    WaitingForNextReminder { next_reminder_at: Instant },
    Resting { until: Instant },
}

/// Runtime state for the reminder scheduler.
pub struct ReminderTimer {
    pub
    config: AppConfig,
    pub state: TimerState,
}

impl ReminderTimer {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            state: TimerState::Idle,
        }
    }

    /// Reset the timer to wait for the next work interval.
    pub fn start(&mut self) {
        let now = Instant::now();
        self.state = TimerState::WaitingForNextReminder {
            next_reminder_at: now + self.config.work_duration,
        };
    }

    /// Mark that a reminder has started and should close after the rest interval.
    pub fn begin_rest(&mut self) {
        let now = Instant::now();
        self.state = TimerState::Resting {
            until: now + self.config.rest_duration,
        };
    }

    /// Mark that the rest period has ended and return to waiting.
    pub fn end_rest(&mut self) {
        self.start();
    }

    /// Return the duration until the next state transition, if any.
    pub fn time_to_next_event(&self) -> Option<Duration> {
        let now = Instant::now();
        match self.state {
            TimerState::Idle => Some(Duration::ZERO),
            TimerState::WaitingForNextReminder { next_reminder_at } => {
                let remaining = next_reminder_at.saturating_duration_since(now);
                Some(remaining)
            }
            TimerState::Resting { until } => {
                let remaining = until.saturating_duration_since(now);
                Some(remaining)
            }
        }
    }

    /// Check whether the current state transition is due.
    pub fn is_due(&self) -> bool {
        self.time_to_next_event()
            .map(|d| d.is_zero())
            .unwrap_or(false)
    }

    /// Run the daemon loop forever, invoking the provided callback when a reminder should fire.
    pub async fn run_daemon_with<F>(mut self, mut on_reminder: F)
    where
        F: FnMut() + Send + 'static,
    {
        self.start();
        loop {
            if let Some(wait) = self.time_to_next_event() {
                tokio::time::sleep(wait).await;
            }

            match self.state {
                TimerState::WaitingForNextReminder { .. } => {
                    on_reminder();
                    self.begin_rest();
                }
                TimerState::Resting { .. } => {
                    self.end_rest();
                }
                TimerState::Idle => {
                    self.start();
                }
            }
        }
    }

    /// Run the daemon using the built-in popup.
    pub async fn run_daemon(self) {
        let rest_seconds = self.config.rest_duration.as_secs() as u8;
        self.run_daemon_with(move || {
            crate::popup::show_popup(rest_seconds);
        })
        .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timer_starts_in_idle_state() {
        let timer = ReminderTimer::new(AppConfig::default());
        assert!(matches!(timer.state, TimerState::Idle));
    }

    #[test]
    fn start_sets_next_reminder_at_work_duration() {
        let mut timer = ReminderTimer::new(AppConfig::default());
        let before = Instant::now();
        timer.start();
        let after = Instant::now();

        match timer.state {
            TimerState::WaitingForNextReminder { next_reminder_at } => {
                let lower = before + AppConfig::default().work_duration;
                let upper = after + AppConfig::default().work_duration;
                assert!(next_reminder_at >= lower && next_reminder_at <= upper);
            }
            _ => panic!("expected WaitingForNextReminder"),
        }
    }

    #[test]
    fn begin_rest_sets_rest_duration() {
        let mut timer = ReminderTimer::new(AppConfig::default());
        timer.begin_rest();

        match timer.state {
            TimerState::Resting { until } => {
                let now = Instant::now();
                let expected = AppConfig::default().rest_duration;
                assert!(until > now && until <= now + expected + Duration::from_millis(50));
            }
            _ => panic!("expected Resting"),
        }
    }

    #[test]
    fn is_due_returns_false_immediately_after_start() {
        let mut timer = ReminderTimer::new(AppConfig::default());
        timer.start();
        assert!(!timer.is_due());
    }
}
