use accounting_backend::BackendRegistry;
use accounting_core::ACCOUNTING_VERSION;
use accounting_server::app::router_with;
use accounting_server::layers::LayerConfig;
use accounting_server::state::AppState;
use accounting_service::{default_registry, open_context};
use anyhow::bail;
use clap::Parser;
use std::net::SocketAddr;
use std::time::Duration;

const DEFAULT_SHUTDOWN_GRACE_SECS: u64 = 10;

#[derive(Parser)]
#[command(
    name = "accounting-server",
    version = ACCOUNTING_VERSION,
    about = "HTTP API server for the accounting system"
)]
struct Args {
    /// Storage locator: a .sqlite/.db path or `memory:` (or ACCOUNTING_LOCATOR)
    #[arg(value_name = "LOCATOR", env = "ACCOUNTING_LOCATOR")]
    locator: String,

    /// IP-literal host:port to bind (or ACCOUNTING_ADDR)
    #[arg(long, env = "ACCOUNTING_ADDR", default_value = "127.0.0.1:5178")]
    addr: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
    let args = Args::parse();
    run(&args.locator, &args.addr).await
}

async fn run(locator: &str, addr: &str) -> anyhow::Result<()> {
    let registry = default_registry();
    reject_remote_locator(&registry, locator)?;
    let ctx = open_context(locator, &registry).await?;
    let state = AppState::new(ctx);
    let listener = tokio::net::TcpListener::bind(parse_bind_addr(addr)?).await?;
    tracing::info!(addr = %listener.local_addr()?, locator, "accounting-server listening");
    let router = router_with(state, LayerConfig::from_env());
    serve(listener, router).await
}

async fn serve(listener: tokio::net::TcpListener, router: axum::Router) -> anyhow::Result<()> {
    let shutdown_rx = install_shutdown_watch()?;
    let mut graceful_rx = shutdown_rx.clone();
    let mut drain_rx = shutdown_rx;
    let serve = axum::serve(listener, router).with_graceful_shutdown(async move {
        let _ = graceful_rx.changed().await;
    });
    tokio::select! {
        result = serve => result?,
        _ = async {
            let _ = drain_rx.changed().await;
            tokio::time::sleep(drain_grace()).await;
        } => {
            tracing::warn!("shutdown drain window elapsed; closing remaining connections");
        }
    }
    Ok(())
}

fn reject_remote_locator(registry: &BackendRegistry, locator: &str) -> anyhow::Result<()> {
    if registry.for_locator(locator).is_some_and(|f| f.is_remote()) {
        bail!("refusing remote locator '{locator}': a server must own its storage");
    }
    Ok(())
}

fn parse_bind_addr(addr: &str) -> std::io::Result<SocketAddr> {
    addr.parse().map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("invalid bind address '{addr}': expected an IP literal host:port, e.g. 0.0.0.0:5178 (hostnames like 'localhost' are not resolved)"),
        )
    })
}

fn parse_grace(raw: Option<String>) -> Duration {
    raw.and_then(|v| v.parse().ok())
        .map(Duration::from_secs)
        .unwrap_or_else(|| Duration::from_secs(DEFAULT_SHUTDOWN_GRACE_SECS))
}

fn drain_grace() -> Duration {
    parse_grace(std::env::var("ACCOUNTING_SHUTDOWN_GRACE_SECS").ok())
}

#[cfg(unix)]
fn install_shutdown_watch() -> std::io::Result<tokio::sync::watch::Receiver<bool>> {
    use tokio::signal::unix::{signal, SignalKind};

    let mut term = signal(SignalKind::terminate())?;
    let mut int = signal(SignalKind::interrupt())?;
    let (tx, rx) = tokio::sync::watch::channel(false);
    tokio::spawn(async move {
        tokio::select! {
            _ = term.recv() => {}
            _ = int.recv() => {}
        }
        let _ = tx.send(true);
    });
    Ok(rx)
}

#[cfg(not(unix))]
fn install_shutdown_watch() -> std::io::Result<tokio::sync::watch::Receiver<bool>> {
    let (tx, rx) = tokio::sync::watch::channel(false);
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        let _ = tx.send(true);
    });
    Ok(rx)
}

#[cfg(test)]
mod tests {
    use super::*;
    use accounting_backend::{AccountingBackend, BackendFactory};
    use accounting_core::AccountingResult;
    use std::sync::Arc;

    struct RemoteStub;

    #[async_trait::async_trait]
    impl BackendFactory for RemoteStub {
        fn name(&self) -> &str {
            "http"
        }
        fn matches_locator(&self, locator: &str) -> bool {
            locator.starts_with("http://")
        }
        fn is_remote(&self) -> bool {
            true
        }
        async fn create(&self, _locator: &str) -> AccountingResult<Arc<dyn AccountingBackend>> {
            unreachable!("a remote locator is refused before create")
        }
    }

    #[test]
    fn test_addr_defaults_to_localhost_5178() {
        let args = Args::parse_from(["accounting-server", "memory:"]);
        assert_eq!(args.addr, "127.0.0.1:5178");
    }

    #[test]
    fn test_addr_long_flag_sets_value() {
        let args = Args::parse_from(["accounting-server", "memory:", "--addr", "0.0.0.0:9000"]);
        assert_eq!(args.addr, "0.0.0.0:9000");
    }

    #[test]
    fn test_locator_is_required() {
        assert!(Args::try_parse_from(["accounting-server"]).is_err());
    }

    #[test]
    fn test_parse_bind_addr_rejects_hostname_with_ip_literal_hint() {
        let err = parse_bind_addr("localhost:5178").unwrap_err();
        assert!(err.to_string().contains("IP literal"));
        assert!(parse_bind_addr("127.0.0.1:5178").is_ok());
    }

    #[test]
    fn test_remote_locator_is_refused() {
        let mut registry = BackendRegistry::new();
        registry.register(Box::new(RemoteStub));
        let err = reject_remote_locator(&registry, "http://host:5178").unwrap_err();
        assert!(err.to_string().contains("remote locator"));
        assert!(reject_remote_locator(&registry, "memory:").is_ok());
    }

    #[test]
    fn test_grace_defaults_to_ten_seconds_when_unset() {
        assert_eq!(parse_grace(None), Duration::from_secs(10));
    }

    #[test]
    fn test_grace_falls_back_to_default_on_unparseable_value() {
        assert_eq!(parse_grace(Some("soon".into())), Duration::from_secs(10));
        assert_eq!(parse_grace(Some("3".into())), Duration::from_secs(3));
    }
}
