#[cfg(not(feature = "json"))]
compile_error!("accounting binary requires the `json` backend feature.");

use accounting_cli::CliApp;

#[tokio::main]
async fn main() {
    if let Err(e) = CliApp::run().await {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
