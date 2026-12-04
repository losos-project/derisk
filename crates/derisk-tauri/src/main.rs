//! The store's binary: logging, the command line, and the window.

use tracing_subscriber::{EnvFilter, fmt};

fn main() -> miette::Result<()> {
    let _ = fmt()
        .without_time()
        .with_env_filter(EnvFilter::from_default_env())
        .try_init();
    let launch = derisk_tauri::shell::parse_args(std::env::args())?;
    derisk_tauri::shell::run(launch)
}
