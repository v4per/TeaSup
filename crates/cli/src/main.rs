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
        "usage:\n  teasup-cli keygen <name> --dir <dir>        generate identity+self-signed cert\n  teasup-cli whoami <name> --dir <dir>        print identity fingerprint\n  teasup-cli ping <addr> --keys-dir <dir> [--service <name>] [--master <name>]\n  teasup-cli monitors <addr> --keys-dir <dir>  list agent monitors (index|width|height|x|y|primary|name)\n  teasup-cli preview <addr> --keys-dir <dir> [--mode MONITOR|CONTROL] [--monitor N] [--width 480] [--fps 3] [--frames 3]\n  teasup-cli exec <addr> --keys-dir <dir> [--shell powershell|cmd] [--timeout 60] <script…>\n  teasup-cli traffic <addr> --keys-dir <dir> [--top N] [--clear] [--history]\n"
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
            let (_ep, conn) = connect_agent(&args).await?;
            let resp = request(
                &conn,
                teasup_protocol::request(module::SYSTEM, action::PING, b"ping".to_vec()),
            )
            .await?;
            println!("pong: {:?}", resp.body);
        }
        "monitors" => {
            let (_ep, conn) = connect_agent(&args).await?;
            let resp = request(
                &conn,
                teasup_protocol::request(module::CAPTURE, action::MONITORS, vec![]),
            )
            .await?;
            let text = String::from_utf8(response_payload(resp)?)?;
            if text.is_empty() {
                println!("no monitors");
            } else {
                println!("{text}");
            }
        }
        "preview" => {
            let (_ep, conn) = connect_agent(&args).await?;
            let mode = flag_string(&args, "--mode").unwrap_or_else(|| "MONITOR".into());
            let monitor = flag_num(&args, "--monitor")?.unwrap_or(0u32);
            let width = flag_num(&args, "--width")?.unwrap_or(480u32);
            let fps = flag_num(&args, "--fps")?.unwrap_or(3u32);
            let frames = flag_num(&args, "--frames")?.unwrap_or(3u32);
            let payload = format!("preview|{mode}|{width}|{fps}|{monitor}").into_bytes();
            let resp = request(
                &conn,
                teasup_protocol::request(module::CAPTURE, action::START, payload),
            )
            .await?;
            response_payload(resp)?;
            for i in 0..frames {
                let raw = teasup_transport::recv_media_once(&conn, teasup_common::limits::MEDIA_MAX).await?;
                let frame = teasup_protocol::MediaFrame::decode(raw.as_slice())?;
                println!(
                    "#{i}: {} {}x{} {} bytes",
                    frame.stream_id,
                    frame.width,
                    frame.height,
                    frame.data.len()
                );
            }
        }
        "exec" => {
            let (_ep, conn) = connect_agent(&args).await?;
            let shell = flag_string(&args, "--shell").unwrap_or_else(|| "powershell".into());
            let timeout_sec = flag_num(&args, "--timeout")?.unwrap_or(0u32);
            let script = script_args(&args).join(" ");
            if script.trim().is_empty() {
                anyhow::bail!("missing script");
            }
            let req = teasup_protocol::TerminalExec {
                shell,
                script,
                timeout_sec,
            };
            let resp = request(
                &conn,
                teasup_protocol::request(module::TERMINAL, action::EXEC, req.encode_to_vec()),
            )
            .await?;
            let result = teasup_protocol::TerminalExecResult::decode(response_payload(resp)?.as_slice())?;
            print!("{}", String::from_utf8_lossy(&result.stdout));
            eprint!("{}", String::from_utf8_lossy(&result.stderr));
            if result.truncated {
                eprintln!("[output truncated]");
            }
            if result.timed_out {
                eprintln!("[timed out]");
            }
            println!("exit code: {}", result.exit_code);
            std::process::exit(if result.exit_code == 0 && !result.timed_out {
                0
            } else {
                1
            });
        }
        "traffic" => {
            let (_ep, conn) = connect_agent(&args).await?;
            if args.iter().any(|a| a == "--history") {
                let resp = request(
                    &conn,
                    teasup_protocol::request(module::TRAFFIC, action::HISTORY, Vec::new()),
                )
                .await?;
                let history = teasup_protocol::TrafficHistory::decode(response_payload(resp)?.as_slice())?;
                for report in &history.reports {
                    print_traffic(report);
                }
            } else {
                let top = flag_num::<u32>(&args, "--top")?.unwrap_or(0);
                let (act, payload) = if args.iter().any(|a| a == "--clear") {
                    (action::CLEAR, Vec::new())
                } else if top > 0 {
                    (
                        action::SNAPSHOT,
                        teasup_protocol::TrafficWatch {
                            interval_ms: 0,
                            top_n: top,
                        }
                        .encode_to_vec(),
                    )
                } else {
                    (action::SNAPSHOT, Vec::new())
                };
                let resp = request(&conn, teasup_protocol::request(module::TRAFFIC, act, payload)).await?;
                let report = teasup_protocol::TrafficReport::decode(response_payload(resp)?.as_slice())?;
                print_traffic(&report);
            }
        }
        other => {
            eprintln!("unknown command: {other}");
            usage();
        }
    }
    Ok(())
}

fn print_traffic(report: &teasup_protocol::TrafficReport) {
    println!(
        "ts={} connections={} total: in={} out={} watching={}",
        report.ts_ms, report.connections, report.total_in, report.total_out, report.watching
    );
    println!("apps:");
    for a in &report.apps {
        println!(
            "  {} in={} out={} conns={}",
            a.app, a.bytes_in, a.bytes_out, a.connections
        );
    }
    println!("sites:");
    for s in &report.sites {
        let name = if s.domain.is_empty() {
            "-"
        } else {
            s.domain.as_str()
        };
        println!(
            "  {} ({}) in={} out={} conns={}",
            name, s.remote_ip, s.bytes_in, s.bytes_out, s.connections
        );
    }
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

/// Everything after `<addr>` that is not a known option or its value.
fn script_args(args: &[String]) -> Vec<String> {
    const VALUED: [&str; 5] = ["--keys-dir", "--master", "--service", "--shell", "--timeout"];
    let mut out = Vec::new();
    let mut i = 3;
    while i < args.len() {
        if VALUED.contains(&args[i].as_str()) {
            i += 2;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    out
}

fn load_or_create(dir: &PathBuf, name: &str) -> anyhow::Result<Identity> {
    std::fs::create_dir_all(dir)?;
    Ok(store::load_or_create_identity(
        &dir.join(format!("{name}.seed")).to_string_lossy(),
    )?)
}

/// Connect to an agent as the pinned master and complete `auth.hello`.
async fn connect_agent(args: &[String]) -> anyhow::Result<(quinn::Endpoint, quinn::Connection)> {
    let addr: SocketAddr = args
        .get(2)
        .ok_or_else(|| anyhow::anyhow!("missing addr"))?
        .parse()?;
    let keys_dir = flag(args, "--keys-dir").unwrap_or_else(|| PathBuf::from("dev-keys"));
    let master_name = flag_string(args, "--master").unwrap_or_else(|| "master".into());
    let service_name = flag_string(args, "--service").unwrap_or_else(|| "service".into());
    let master_id = load_or_create(&keys_dir, &master_name)?;
    let master_tls = TlsIdentity::from_identity(&master_id)?;
    let service_id = load_or_create(&keys_dir, &service_name)?;
    let service_tls = TlsIdentity::from_identity(&service_id)?;
    let ep = client_endpoint(&master_tls, &service_tls.cert_der)?;
    let conn = connect(&ep, addr).await?;
    teasup_transport::authenticate(&conn, &master_id.fingerprint()).await?;
    Ok((ep, conn))
}

async fn request(
    conn: &quinn::Connection,
    env: teasup_protocol::Envelope,
) -> anyhow::Result<teasup_protocol::Envelope> {
    let (mut send, mut recv) = conn.open_bi().await?;
    let mut bytes = Vec::new();
    env.encode(&mut bytes)?;
    framing::write_frame(&mut send, &bytes, CONTROL_MAX).await?;
    send.finish()?;
    let reply = framing::read_frame(&mut recv, CONTROL_MAX).await?;
    Ok(teasup_protocol::Envelope::decode(reply.as_slice())?)
}

fn response_payload(resp: teasup_protocol::Envelope) -> anyhow::Result<Vec<u8>> {
    match resp.body {
        Some(teasup_protocol::pb::envelope::Body::Response(r)) if r.code == 0 => Ok(r.payload),
        Some(teasup_protocol::pb::envelope::Body::Response(r)) => {
            anyhow::bail!("{} (code {})", r.message, r.code)
        }
        _ => anyhow::bail!("unexpected response"),
    }
}

fn flag_num<T: std::str::FromStr>(args: &[String], name: &str) -> anyhow::Result<Option<T>>
where
    T::Err: std::error::Error + Send + Sync + 'static,
{
    flag_string(args, name)
        .map(|v| v.parse::<T>().map_err(anyhow::Error::from))
        .transpose()
}
