#[cfg(not(any(feature = "sqlite", feature = "memory")))]
compile_error!("accounting binary requires a backend feature: `sqlite` or `memory`.");

use accounting_cli::CliApp;

#[tokio::main]
async fn main() -> std::process::ExitCode {
    CliApp::run().await
}
