//! Explicitly invoked, opt-in LocalSystem-only Windows VM exercise.
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args != ["--isolated-vm-snapshot-and-console-confirmed"] {
        anyhow::bail!("Requires an isolated Windows VM, a verified snapshot and hypervisor console. Pass --isolated-vm-snapshot-and-console-confirmed only after verifying them.");
    }
    eprintln!("Running stand exercise; DNS and firewall will change. Recovery journal is mandatory.");
    teasup_service::run_network_stand().await?;
    println!("DNS and firewall profiles match the baseline after two policy applications and disable.");
    Ok(())
}
