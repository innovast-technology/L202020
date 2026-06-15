use gtk4::glib;
use gtk4::prelude::*;
use std::process::Command;
use std::io::Write;

const BEEP_WAV: &[u8] = include_bytes!("../assets/beep.wav");

fn notify(title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .arg("--urgency=critical")
        .arg("--app-name=20-20-20")
        .arg(title)
        .arg(body)
        .spawn();
}

fn play_sound() {
    let Ok(mut tmp) = tempfile::NamedTempFile::new() else {
        return;
    };
    let _ = tmp.write_all(BEEP_WAV);
    let path = tmp.into_temp_path();

    let _ = Command::new("paplay")
        .arg("--volume=5000")
        .arg(path.to_str().unwrap_or_default())
        .spawn();

    let _ = Command::new("aplay")
        .arg("-q")
        .arg(path.to_str().unwrap_or_default())
        .spawn();
}

/// Show a small popup window with a 20-second countdown.
pub fn show_popup(seconds: u8) {
    let app = gtk4::Application::builder()
        .application_id("com.example.twenty_twenty_twenty_popup")
        .build();

    app.connect_activate(move |app| {
        notify(
            "20-20-20 Reminder",
            &format!("Look 20 feet away for {} seconds", seconds),
        );
        play_sound();

        let window = gtk4::ApplicationWindow::builder()
            .application(app)
            .title("20-20-20 Reminder")
            .default_width(320)
            .default_height(160)
            .build();

        let label = gtk4::Label::builder()
            .label(format!("Look 20 feet away for {} seconds", seconds))
            .build();
        label.add_css_class("title-2");

        window.set_child(Some(&label));
        window.present();

        let remaining = std::sync::Arc::new(std::sync::Mutex::new(seconds));
        let label_weak = label.downgrade();
        let window_weak = window.downgrade();

        glib::timeout_add_seconds_local(1, move || {
            let mut guard = remaining.lock().unwrap();
            if *guard == 0 {
                notify("20-20-20", "Break is over, focus on your screen again.");
                play_sound();
                if let Some(window) = window_weak.upgrade() {
                    window.close();
                }
                return glib::ControlFlow::Break;
            }
            *guard -= 1;
            if let Some(label) = label_weak.upgrade() {
                label.set_label(&format!("Look 20 feet away for {} seconds", *guard));
            }
            glib::ControlFlow::Continue
        });
    });

    app.run_with_args(&["popup"]);
}


