use std::net::SocketAddr;
use std::path::PathBuf;

use teasup_service::{run, run_interactive, ServiceConfig};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let mut listen: SocketAddr = "127.0.0.1:11100".parse().unwrap();
    let mut keys_dir = PathBuf::from("dev-keys");
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;

    // Dispatch to SCM if launched by the Windows service manager.
    if args.iter().any(|a| a == "--service") {
        #[cfg(all(windows, feature = "service"))]
        {
            teasup_service::svc::windows_service_impl::dispatch()?;
            return Ok(());
        }
        #[cfg(not(all(windows, feature = "service")))]
        anyhow::bail!("--service requires the 'service' feature");
    }
    while i < args.len() {
        match args[i].as_str() {
            "--listen" if i + 1 < args.len() => {
                listen = args[i + 1].parse()?;
                i += 2;
            }
            "--keys-dir" if i + 1 < args.len() => {
                keys_dir = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            _ => i += 1,
        }
    }
    let cfg = ServiceConfig { listen, keys_dir };
    if args.iter().any(|a| a == "--monitor") {
        run_interactive(cfg).await?;
    } else {
        run(cfg).await?;
    }
    Ok(())
}
