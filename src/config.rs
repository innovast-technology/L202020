use std::time::Duration;

/// Work interval: 20 minutes.
pub const WORK_DURATION: Duration = Duration::from_secs(20 * 60);

/// Rest interval: 20 seconds.
pub const REST_DURATION: Duration = Duration::from_secs(20);

/// Configuration for the reminder service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppConfig {
    pub work_duration: Duration,
    pub rest_duration: Duration,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            work_duration: WORK_DURATION,
            rest_duration: REST_DURATION,
        }
    }
}

impl AppConfig {
    /// Validate that both intervals are non-zero and rest does not exceed work.
    pub fn validate(self) -> crate::error::Result<Self> {
        if self.work_duration.is_zero() {
            return Err(crate::error::AppError::InvalidConfig(
                "work duration must be greater than zero".into(),
            ));
        }
        if self.rest_duration.is_zero() {
            return Err(crate::error::AppError::InvalidConfig(
                "rest duration must be greater than zero".into(),
            ));
        }
        if self.rest_duration > self.work_duration {
            return Err(crate::error::AppError::InvalidConfig(
                "rest duration must not exceed work duration".into(),
            ));
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        let config = AppConfig::default();
        assert!(config.validate().is_ok());
    }

    #[test]
    fn zero_work_duration_is_invalid() {
        let config = AppConfig {
            work_duration: Duration::ZERO,
            rest_duration: REST_DURATION,
        };
        assert!(config.validate().is_err());
    }

    #[test]
    fn rest_longer_than_work_is_invalid() {
        let config = AppConfig {
            work_duration: REST_DURATION,
            rest_duration: WORK_DURATION,
        };
        assert!(config.validate().is_err());
    }
}
