use twenty_twenty_twenty_popup::config::AppConfig;
use twenty_twenty_twenty_popup::timer::ReminderTimer;

#[tokio::main]
async fn main() {
    let config = AppConfig::default().validate().expect("invalid config");
    let timer = ReminderTimer::new(config);
    timer.run_daemon().await;
}
