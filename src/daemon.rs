use std::fs;
use std::path::PathBuf;
use tokio::signal;
use tokio::sync::mpsc;
use tokio::time::sleep;

use crate::config::AppConfig;
use crate::error::{AppError, Result};
use crate::popup::show_popup;
use crate::timer::{ReminderTimer, TimerState};

/// Background daemon that schedules reminders.
pub struct Daemon {
    config: AppConfig,
    lock_path: PathBuf,
}

impl Daemon {
    /// Create a new daemon. Returns an error if another instance is already running.
    pub fn new(config: AppConfig, lock_path: PathBuf) -> Result<Self> {
        if lock_path.exists() {
            let contents = fs::read_to_string(&lock_path).ok().unwrap_or_default();
            let pid = contents.trim().parse::<u32>().ok();
            if let Some(pid) = pid && is_process_alive(pid) {
                return Err(AppError::AlreadyRunning);
            }
        }
        fs::write(&lock_path, std::process::id().to_string())?;
        Ok(Self { config, lock_path })
    }

    /// Run the scheduling loop until a shutdown signal is received.
    pub async fn run(self) -> Result<()> {
        let (_tx, _rx) = mpsc::channel::<()>(1);

        let mut timer = ReminderTimer::new(self.config);
        timer.start();

        let popup_config = self.config;

        tokio::spawn(async move {
            loop {
                match timer.state {
                    TimerState::WaitingForNextReminder { next_reminder_at } => {
                        let now = std::time::Instant::now();
                        let wait = next_reminder_at.saturating_duration_since(now);
                        sleep(wait).await;
                        show_popup(popup_config.rest_duration.as_secs() as u8);
                        timer.begin_rest();
                    }
                    TimerState::Resting { until } => {
                        let now = std::time::Instant::now();
                        let wait = until.saturating_duration_since(now);
                        sleep(wait).await;
                        timer.end_rest();
                    }
                    TimerState::Idle => {
                        timer.start();
                    }
                }
            }
        });

        signal::ctrl_c().await.map_err(|e| AppError::Timer(e.to_string()))?;
        let _ = fs::remove_file(&self.lock_path);
        Ok(())
    }
}

#[cfg(unix)]
fn is_process_alive(pid: u32) -> bool {
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

#[cfg(not(unix))]
fn is_process_alive(_pid: u32) -> bool {
    true
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.lock_path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daemon_rejects_existing_lock_file() {
        let temp = tempfile::tempdir().unwrap();
        let lock = temp.path().join("test.lock");

        let mut child = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap();
        let pid = child.id();
        fs::write(&lock, pid.to_string()).unwrap();

        let daemon = Daemon::new(AppConfig::default(), lock);
        let _ = child.kill();
        assert!(matches!(daemon, Err(AppError::AlreadyRunning)));
    }

    #[test]
    fn daemon_overwrites_stale_lock_file() {
        let temp = tempfile::tempdir().unwrap();
        let lock = temp.path().join("test.lock");
        fs::write(&lock, "999999").unwrap();
        let daemon = Daemon::new(AppConfig::default(), lock.clone());
        assert!(daemon.is_ok());
        assert!(lock.exists());
    }

    #[test]
    fn daemon_creates_lock_file() {
        let temp = tempfile::tempdir().unwrap();
        let lock = temp.path().join("test.lock");
        let daemon = Daemon::new(AppConfig::default(), lock.clone());
        assert!(daemon.is_ok());
        assert!(lock.exists());
    }
}
