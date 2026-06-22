use std::path::PathBuf;
use std::process;

use clap::{Parser, Subcommand};
use twenty_twenty_twenty_popup::config::AppConfig;
use twenty_twenty_twenty_popup::daemon::Daemon;
use twenty_twenty_twenty_popup::error::AppError;
use twenty_twenty_twenty_popup::popup;

#[derive(Parser, Debug)]
#[command(name = "twenty-twenty-twenty-popup")]
#[command(about = "A lightweight 20-20-20 eye-care reminder for Linux.")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Run the background reminder daemon.
    Daemon,
    /// Show a single popup immediately and exit.
    Popup,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let config = match AppConfig::default().validate() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Configuration error: {e}");
            process::exit(1);
        }
    };

    match cli.command.unwrap_or(Commands::Daemon) {
        Commands::Daemon => {
            if let Err(e) = run_daemon(config).await {
                eprintln!("Daemon error: {e}");
                let code = match e {
                    AppError::AlreadyRunning => 2,
                    _ => 1,
                };
                process::exit(code);
            }
        }
        Commands::Popup => {
            popup::show_popup(config.rest_duration.as_secs() as u8);
        }
    }
}

async fn run_daemon(config: AppConfig) -> Result<(), AppError> {
    let runtime_dir = dirs::runtime_dir()
        .or_else(|| std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    let lock_path = runtime_dir.join("twenty-twenty-twenty-popup.lock");

    let daemon = Daemon::new(config, lock_path)?;
    daemon.run().await
}
