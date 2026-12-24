//! teasup-cli: key/trust management and QUIC health checks.

use std::net::SocketAddr;
use std::path::PathBuf;

use prost::Message;
use teasup_common::limits::CONTROL_MAX;
use teasup_crypto::{store, Identity, TlsIdentity};
use teasup_protocol::{action, module};
use teasup_transport::{client_endpoint, connect, framing};

fn usage() {
    eprintln!(
        "usage:\n  teasup-cli keygen <name> --dir <dir>        generate identity+self-signed cert\n  teasup-cli whoami <name> --dir <dir>        print identity fingerprint\n  teasup-cli ping <addr> --keys-dir <dir> [--service <name>] [--master <name>]\n"
    );
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        usage();
        return Ok(());
    }
    match args[1].as_str() {
        "keygen" => {
            let name = args.get(2).cloned().unwrap_or_else(|| "agent".into());
            let dir = flag(&args, "--dir").unwrap_or_else(|| PathBuf::from("dev-keys"));
            std::fs::create_dir_all(&dir)?;
            let id = store::load_or_create_identity(&dir.join(format!("{name}.seed")).to_string_lossy())?;
            let tls = TlsIdentity::from_identity(&id)?;
            store::save_der(&dir.join(format!("{name}.crt")).to_string_lossy(), &tls.cert_der)?;
            println!("{name}: fingerprint={}", id.fingerprint());
        }
        "whoami" => {
            let name = args.get(2).cloned().unwrap_or_else(|| "agent".into());
            let dir = flag(&args, "--dir").unwrap_or_else(|| PathBuf::from("dev-keys"));
            let id = store::load_or_create_identity(&dir.join(format!("{name}.seed")).to_string_lossy())?;
            println!("{}", id.fingerprint());
        }
        "ping" => {
            let addr: SocketAddr = args
                .get(2)
                .ok_or_else(|| anyhow::anyhow!("missing addr"))?
                .parse()?;
            let keys_dir = flag(&args, "--keys-dir").unwrap_or_else(|| PathBuf::from("dev-keys"));
            let master_name = flag_string(&args, "--master").unwrap_or_else(|| "master".into());
            let service_name = flag_string(&args, "--service").unwrap_or_else(|| "service".into());

            let master_id: Identity = load_or_create(&keys_dir, &master_name)?;
            let master_tls = TlsIdentity::from_identity(&master_id)?;
            let service_id: Identity = load_or_create(&keys_dir, &service_name)?;
            let service_tls = TlsIdentity::from_identity(&service_id)?;

            let ep = client_endpoint(&master_tls, &service_tls.cert_der)?;
            let conn = connect(&ep, addr).await?;
            teasup_transport::authenticate(&conn, &master_id.fingerprint()).await?;
            let (mut send, mut recv) = conn.open_bi().await?;
            let env = teasup_protocol::request(module::SYSTEM, action::PING, b"ping".to_vec());
            let mut bytes = Vec::new();
            env.encode(&mut bytes)?;
            framing::write_frame(&mut send, &bytes, CONTROL_MAX).await?;
            send.finish()?;
            let reply = framing::read_frame(&mut recv, CONTROL_MAX).await?;
            let resp = teasup_protocol::Envelope::decode(reply.as_slice())?;
            println!("pong: {:?}", resp.body);
        }
        other => {
            eprintln!("unknown command: {other}");
            usage();
        }
    }
    Ok(())
}

fn flag(args: &[String], name: &str) -> Option<PathBuf> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(PathBuf::from)
}

fn flag_string(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn load_or_create(dir: &PathBuf, name: &str) -> anyhow::Result<Identity> {
    std::fs::create_dir_all(dir)?;
    Ok(store::load_or_create_identity(
        &dir.join(format!("{name}.seed")).to_string_lossy(),
    )?)
}
