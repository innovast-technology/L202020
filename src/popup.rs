use twenty_twenty_twenty_popup::config::AppConfig;
use twenty_twenty_twenty_popup::popup;

fn main() {
    let config = AppConfig::default().validate().expect("invalid config");
    popup::show_popup(config.rest_duration.as_secs() as u8);
}
