use teasup_worker::{read_token_from_stdin, serve_stream, WorkerConfig};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let mut session_id: u32 = 0;
    let mut pipe = String::new();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--session-id" if i + 1 < args.len() => {
                session_id = args[i + 1].parse()?;
                i += 2;
            }
            "--pipe" if i + 1 < args.len() => {
                pipe = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }
    let token = read_token_from_stdin().unwrap_or_default();
    let cfg = WorkerConfig {
        session_id,
        pipe: pipe.clone(),
        token,
    };

    if pipe.is_empty() {
        eprintln!("teasup-worker: --pipe is required");
        return Ok(());
    }
    let client = teasup_ipc::pipe::connect_client(&pipe, std::time::Duration::from_secs(10)).await?;
    if args.iter().any(|arg| arg == "--file-helper") {
        teasup_worker::files::serve(client, &cfg).await?;
    } else {
        serve_stream(client, &cfg).await?;
    }
    Ok(())
}
