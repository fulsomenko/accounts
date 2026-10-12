#[cfg(not(any(feature = "sqlite", feature = "memory")))]
compile_error!("accounting binary requires a backend feature: `sqlite` or `memory`.");

use accounting_cli::CliApp;

#[tokio::main]
async fn main() {
    if let Err(e) = CliApp::run().await {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
