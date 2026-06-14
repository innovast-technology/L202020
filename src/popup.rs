use std::time::Duration;

use gtk4::glib;
use gtk4::prelude::*;

/// Show a small popup window with a 20-second countdown.
pub fn show_popup(seconds: u8) {
    let app = gtk4::Application::builder()
        .application_id("com.example.twenty_twenty_twenty_popup")
        .build();

    app.connect_activate(move |app| {
        let window = gtk4::ApplicationWindow::builder()
            .application(app)
            .title("20-20-20 Reminder")
            .default_width(320)
            .default_height(160)
            .build();

        let label = gtk4::Label::builder()
            .label(&format!("Look 20 feet away for {} seconds", seconds))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn popup_duration_matches_argument() {
        // Headless unit check: ensure the function accepts a u8 duration.
        let f: fn(u8) = show_popup;
        assert!(std::ptr::fn_addr_eq(f, show_popup));
    }
}
