#[cfg(not(any(feature = "json", feature = "sqlite")))]
compile_error!("accounting binary requires at least one backend feature: `json` or `sqlite`.");

use accounting_cli::CliApp;

#[tokio::main]
async fn main() {
    if let Err(e) = CliApp::run().await {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
