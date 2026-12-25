//! Host-level net-control (T16): Windows Firewall outbound policy via
//! `INetFwPolicy2` (COM) plus a loopback DNS filter/proxy on `127.0.0.1:53`.
//!
//! * `block_internet {blocked, allow_master}` — default-deny outbound, keeping
//!   the master link (inbound UDP 11100 and the master IP) alive.
//! * `set_filter_mode {mode}` — `BLACKLIST` blocks listed domains/apps;
//!   `WHITELIST` is default-deny with only `apps` + loopback + LAN 11100/11300 +
//!   the service itself + the DNS proxy. Enabling WHITELIST with an empty
//!   allow-list needs `confirm=true`.
//! * `set_domain_filter`/`block_domain`/`unblock_domain` and
//!   `set_app_rules`/`block_app`/`unblock_app` update the lists and re-apply.
//! * Domain filtering runs through a DNS proxy that answers NXDOMAIN for denied
//!   names and forwards the rest to the system resolvers; the adapters are
//!   pointed at `127.0.0.1` while filtering.
//! * State persists in `<keys-dir>/network.json` and is re-applied at startup.
//! * Privileged masters only; every change is audited.
//!
//! Limitations (SPEC §8.8): DoH/DoT and hardcoded DNS servers bypass the domain
//! filter; IPv4 upstream resolvers only.

use std::collections::HashSet;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex as StdMutex, OnceLock};
use std::time::Duration;

use prost::Message;
use serde::{Deserialize, Serialize};
use teasup_common::{Error, Result};
use teasup_protocol::{
    action, Envelope, NetworkApp, NetworkAppRules, NetworkBlockInternet, NetworkDomain, NetworkDomainFilter,
    NetworkFilterMode, NetworkStatus,
};

use crate::Host;

const STATE_FILE: &str = "network.json";
const SERVICE_PORT: u16 = 11100;
const DISCOVERY_PORT: u16 = 11300;
const DNS_PORT: u16 = 53;
const MAX_LIST: usize = 512;
const MAX_DOMAIN_LEN: usize = 253;
const MAX_APP_LEN: usize = 260;

const GROUP_ALLOW: &str = "TeaSup-Allow";
const GROUP_BLOCK: &str = "TeaSup-Block";

// `NET_FW_IP_PROTOCOL` values, kept as plain ints so rule planning stays pure.
const PROTO_UDP: i32 = 17;
const PROTO_ANY: i32 = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
enum Mode {
    Blacklist,
    Whitelist,
}

impl Mode {
    fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_uppercase().as_str() {
            "BLACKLIST" => Some(Self::Blacklist),
            "WHITELIST" => Some(Self::Whitelist),
            _ => None,
        }
    }
    fn as_str(self) -> &'static str {
        match self {
            Self::Blacklist => "BLACKLIST",
            Self::Whitelist => "WHITELIST",
        }
    }
}

/// Persisted network policy (`<keys-dir>/network.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
struct Policy {
    #[serde(default)]
    blocked: bool,
    #[serde(default)]
    allow_master: bool,
    #[serde(default)]
    mode: Option<Mode>,
    #[serde(default)]
    domains: Vec<String>,
    #[serde(default)]
    apps: Vec<String>,
    #[serde(default)]
    master_ip: Option<String>,
    /// Upstream resolvers captured when filtering was first enabled.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    upstream: Vec<String>,
    /// Rule names currently installed in Windows Firewall.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    rules: Vec<String>,
}

impl Policy {
    fn mode(&self) -> Mode {
        self.mode.unwrap_or(Mode::Blacklist)
    }
    fn dns_filter(&self) -> bool {
        self.mode() == Mode::Whitelist || !self.domains.is_empty()
    }
    fn is_active(&self) -> bool {
        self.blocked || self.mode() == Mode::Whitelist || !self.domains.is_empty() || !self.apps.is_empty()
    }
}

/// Shared, hot-swappable DNS allow/deny set for the proxy threads.
#[derive(Default)]
struct DnsShared {
    allowed: StdMutex<HashSet<String>>,
    whitelist: AtomicBool,
}

impl DnsShared {
    fn set(&self, mode: Mode, domains: &[String]) {
        *self.allowed.lock().unwrap() = domains.iter().cloned().collect();
        self.whitelist.store(mode == Mode::Whitelist, Ordering::SeqCst);
    }
    fn permits(&self, name: &str) -> bool {
        let listed = {
            let list = self.allowed.lock().unwrap();
            list.iter().any(|d| name == d || name.ends_with(&format!(".{d}")))
        };
        if self.whitelist.load(Ordering::SeqCst) {
            listed
        } else {
            !listed
        }
    }
}

struct DnsProxy {
    stop: tokio::sync::watch::Sender<bool>,
    tasks: Vec<tokio::task::JoinHandle<()>>,
    #[cfg(test)]
    port: u16,
}

impl DnsProxy {
    fn stop(self) {
        let _ = self.stop.send(true);
        for t in &self.tasks {
            t.abort();
        }
    }
}

struct State {
    path: PathBuf,
    service_exe: Option<String>,
    policy: Policy,
    applied: bool,
    rules: Vec<String>,
    proxy: Option<DnsProxy>,
    dns: Arc<DnsShared>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            path: PathBuf::new(),
            service_exe: None,
            policy: Policy::default(),
            applied: false,
            rules: Vec::new(),
            proxy: None,
            dns: Arc::new(DnsShared::default()),
        }
    }
}

fn state() -> &'static tokio::sync::Mutex<State> {
    static STATE: OnceLock<tokio::sync::Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| tokio::sync::Mutex::new(State::default()))
}

fn status_of(st: &State) -> NetworkStatus {
    let p = &st.policy;
    NetworkStatus {
        blocked: p.blocked && st.applied,
        mode: p.mode().as_str().into(),
        domains: p.domains.clone(),
        apps: p.apps.clone(),
        dns_proxy: st.proxy.is_some(),
        firewall_active: st.applied,
        allow_master: p.allow_master,
        master_ip: p.master_ip.clone().unwrap_or_default(),
    }
}

fn reply(env: &Envelope, code: i32, msg: &str, body: Vec<u8>) -> Envelope {
    let mut resp = teasup_protocol::response(&env.request_id, code, msg, body);
    resp.module = env.module.clone();
    resp.action = env.action.clone();
    resp
}

/// Route one `network.*` request. Only privileged masters pass.
pub async fn dispatch(
    conn: &quinn::Connection,
    env: &Envelope,
    payload: &[u8],
    master: &str,
    host: &Host,
) -> Envelope {
    if !host.auth.is_privileged(master) {
        host.audit
            .record(master, &format!("network.{}", env.action), "denied");
        return reply(env, -1, "forbidden: privileged master required", vec![]);
    }
    // T16 must not mutate host networking until DNS and firewall settings can
    // be restored reliably after partial failures and service restarts.
    if env.action != action::STATUS {
        host.audit.record(
            master,
            &format!("network.{}", env.action),
            "unavailable: recovery not implemented",
        );
        return reply(
            env,
            -1,
            "network control unavailable: recovery not implemented",
            vec![],
        );
    }
    let mut st = state().lock().await;
    if st.path.as_os_str().is_empty() {
        init(&mut st, host).await;
    }
    let peer = conn.remote_address().ip().to_string();
    let result: Result<Vec<u8>> = match env.action.as_str() {
        action::STATUS => Ok(status_of(&st).encode_to_vec()),
        action::BLOCK_INTERNET => block_internet(&mut st, payload, &peer, master, host).await,
        action::SET_FILTER_MODE => set_filter_mode(&mut st, payload, master, host).await,
        action::SET_DOMAIN_FILTER => set_domain_filter(&mut st, payload, master, host).await,
        action::BLOCK_DOMAIN | action::UNBLOCK_DOMAIN => {
            edit_domain(&mut st, env, payload, master, host).await
        }
        action::BLOCK_APP | action::UNBLOCK_APP => edit_app(&mut st, env, payload, master, host).await,
        action::SET_APP_RULES => set_app_rules(&mut st, payload, master, host).await,
        _ => return reply(env, -1, "unsupported network action", vec![]),
    };
    match result {
        Ok(body) => reply(env, 0, "ok", body),
        Err(e) => reply(env, -1, &e.to_string(), vec![]),
    }
}

async fn init(st: &mut State, host: &Host) {
    st.path = host.keys_dir.join(STATE_FILE);
    st.service_exe = std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().into_owned());
    st.policy = load_policy(&st.path);
    st.rules = st.policy.rules.clone();
    // Do not reapply a stored policy until safe recovery is implemented.
    if st.policy.is_active() {
        tracing::warn!("network policy not restored: recovery is not implemented");
    }
}

async fn block_internet(
    st: &mut State,
    payload: &[u8],
    peer: &str,
    master: &str,
    host: &Host,
) -> Result<Vec<u8>> {
    let req = NetworkBlockInternet::decode(payload)
        .map_err(|e| Error::InvalidInput(format!("network.block_internet: {e}")))?;
    let mut next = st.policy.clone();
    next.blocked = req.blocked;
    next.allow_master = req.allow_master;
    next.master_ip = if req.allow_master {
        Some(peer.to_string())
    } else {
        None
    };
    let detail = format!("blocked={} allow_master={}", req.blocked, req.allow_master);
    commit(st, next, "block_internet", &detail, master, host).await?;
    Ok(status_of(st).encode_to_vec())
}

async fn set_filter_mode(st: &mut State, payload: &[u8], master: &str, host: &Host) -> Result<Vec<u8>> {
    let req = NetworkFilterMode::decode(payload)
        .map_err(|e| Error::InvalidInput(format!("network.set_filter_mode: {e}")))?;
    let mode = Mode::parse(&req.mode)
        .ok_or_else(|| Error::InvalidInput("mode must be BLACKLIST or WHITELIST".into()))?;
    let mut next = st.policy.clone();
    if mode == Mode::Whitelist && next.apps.is_empty() && next.domains.is_empty() && !req.confirm {
        return Err(Error::InvalidInput(
            "empty allow-list: add apps/domains or confirm=true".into(),
        ));
    }
    next.mode = Some(mode);
    commit(
        st,
        next,
        "set_filter_mode",
        &format!("mode={}", mode.as_str()),
        master,
        host,
    )
    .await?;
    Ok(status_of(st).encode_to_vec())
}

async fn set_domain_filter(st: &mut State, payload: &[u8], master: &str, host: &Host) -> Result<Vec<u8>> {
    let req = NetworkDomainFilter::decode(payload)
        .map_err(|e| Error::InvalidInput(format!("network.set_domain_filter: {e}")))?;
    let mode = Mode::parse(&req.mode)
        .ok_or_else(|| Error::InvalidInput("mode must be BLACKLIST or WHITELIST".into()))?;
    let domains = normalize_domains(&req.domains)?;
    if mode == Mode::Whitelist && domains.is_empty() && st.policy.apps.is_empty() && !req.confirm {
        return Err(Error::InvalidInput(
            "empty allow-list: add domains or confirm=true".into(),
        ));
    }
    let mut next = st.policy.clone();
    next.mode = Some(mode);
    next.domains = domains;
    let detail = format!("mode={} domains={}", mode.as_str(), req.domains.len());
    commit(st, next, "set_domain_filter", &detail, master, host).await?;
    Ok(status_of(st).encode_to_vec())
}

async fn edit_domain(
    st: &mut State,
    env: &Envelope,
    payload: &[u8],
    master: &str,
    host: &Host,
) -> Result<Vec<u8>> {
    let req =
        NetworkDomain::decode(payload).map_err(|e| Error::InvalidInput(format!("network.domain: {e}")))?;
    let domain = normalize_domain(&req.domain)?;
    let add = env.action == action::BLOCK_DOMAIN;
    let mut next = st.policy.clone();
    if add {
        if next.domains.len() >= MAX_LIST {
            return Err(Error::InvalidInput("domain list is full".into()));
        }
        if !next.domains.contains(&domain) {
            next.domains.push(domain.clone());
        }
    } else {
        next.domains.retain(|d| d != &domain);
    }
    commit(st, next, &env.action, &format!("domain={domain}"), master, host).await?;
    Ok(status_of(st).encode_to_vec())
}

async fn edit_app(
    st: &mut State,
    env: &Envelope,
    payload: &[u8],
    master: &str,
    host: &Host,
) -> Result<Vec<u8>> {
    let req = NetworkApp::decode(payload).map_err(|e| Error::InvalidInput(format!("network.app: {e}")))?;
    let app = normalize_app(&req.app)?;
    let add = env.action == action::BLOCK_APP;
    let mut next = st.policy.clone();
    if add {
        if next.apps.len() >= MAX_LIST {
            return Err(Error::InvalidInput("app list is full".into()));
        }
        if !next.apps.iter().any(|a| a.eq_ignore_ascii_case(&app)) {
            next.apps.push(app.clone());
        }
    } else {
        next.apps.retain(|a| !a.eq_ignore_ascii_case(&app));
    }
    commit(st, next, &env.action, &format!("app={app}"), master, host).await?;
    Ok(status_of(st).encode_to_vec())
}

async fn set_app_rules(st: &mut State, payload: &[u8], master: &str, host: &Host) -> Result<Vec<u8>> {
    let req = NetworkAppRules::decode(payload)
        .map_err(|e| Error::InvalidInput(format!("network.set_app_rules: {e}")))?;
    if req.apps.len() > MAX_LIST {
        return Err(Error::InvalidInput("too many apps".into()));
    }
    let mut apps: Vec<String> = Vec::new();
    for raw in &req.apps {
        let app = normalize_app(raw)?;
        if !apps.iter().any(|a| a.eq_ignore_ascii_case(&app)) {
            apps.push(app);
        }
    }
    let mut next = st.policy.clone();
    next.apps = apps;
    commit(
        st,
        next,
        "set_app_rules",
        &format!("apps={}", req.apps.len()),
        master,
        host,
    )
    .await?;
    Ok(status_of(st).encode_to_vec())
}

/// Restore the baseline before replacing the policy; failures leave it restored.
async fn commit(
    st: &mut State,
    mut next: Policy,
    action: &str,
    detail: &str,
    master: &str,
    host: &Host,
) -> Result<()> {
    if st.applied {
        restore_current(st).await?;
        // The old resolver list belongs to the previous snapshot.
        next.upstream.clear();
    }
    if !next.is_active() {
        save_policy(&st.path, &next)?;
        st.policy = next;
        host.audit.record(master, &format!("network.{action}"), detail);
        return Ok(());
    }
    if next.dns_filter() && next.upstream.is_empty() {
        next.upstream = tokio::task::spawn_blocking(adapters::upstream_v4)
            .await
            .unwrap_or_default()
            .iter()
            .map(|ip| ip.to_string())
            .collect();
    }
    if !next.dns_filter() {
        next.upstream.clear();
    }
    // Every application starts from a restored baseline and gets a new journal.
    let upstream: Vec<Ipv4Addr> = next.upstream.iter().filter_map(|s| s.parse().ok()).collect();
    let rule_names: Vec<String> = plan_rules(&next, st.service_exe.as_deref(), &upstream)
        .into_iter()
        .map(|rule| rule.name)
        .collect();
    let (secure_dir, store, recovery_path, snapshot_adapters) =
        tokio::task::spawn_blocking(move || -> Result<_> {
            use crate::network_recovery::{self, windows_backend, GenerationStore, NetworkSnapshot};
            let secure = crate::secure_recovery_dir::SecureRecoveryDir::open_existing().map_err(Error::Io)?;
            if secure.created() {
                return Err(Error::Internal(
                    "recovery store must be provisioned by SCM startup".into(),
                ));
            }
            let mut store = GenerationStore::open(secure.path()).map_err(Error::Io)?;
            let journal = secure.path().join("network-recovery.dpapi");
            windows_backend::ensure_rules_absent(&rule_names).map_err(Error::Io)?;
            let mut snapshot = NetworkSnapshot {
                version: 1,
                generation: 0,
                adapters: adapters::snapshot_active()?,
                firewall_profiles: windows_backend::snapshot_firewall().map_err(Error::Io)?,
                owned_rule_names: rule_names,
            };
            snapshot.generation = store.begin().map_err(Error::Io)?;
            network_recovery::prepare(&journal, &snapshot).map_err(Error::Io)?;
            Ok((secure, store, journal, snapshot.adapters))
        })
        .await
        .map_err(|error| Error::Internal(format!("network snapshot task: {error}")))??;
    if let Err(e) = apply(st, &next, &snapshot_adapters).await {
        recover_after_failure(recovery_path, store, secure_dir).await?;
        clear_applied_state(st);
        return Err(e);
    }
    next.rules = st.rules.clone();
    if let Err(e) = save_policy(&st.path, &next) {
        recover_after_failure(recovery_path, store, secure_dir).await?;
        clear_applied_state(st);
        return Err(e);
    }
    st.policy = next;
    st.applied = st.policy.is_active();
    host.audit.record(master, &format!("network.{action}"), detail);
    Ok(())
}

fn clear_applied_state(st: &mut State) {
    if let Some(proxy) = st.proxy.take() {
        proxy.stop();
    }
    st.rules.clear();
    st.applied = false;
    st.policy = Policy::default();
}

/// LocalSystem-only, opt-in stand exercise. Never exposed through dispatch.
#[cfg(feature = "network-stand")]
pub(crate) async fn run_stand() -> Result<()> {
    use crate::network_recovery::{GenerationStore, ReplayGuard};
    if !stand_is_local_system() {
        return Err(Error::InvalidInput("stand must run as LocalSystem".into()));
    }
    let secure = crate::secure_recovery_dir::SecureRecoveryDir::open_existing().map_err(Error::Io)?;
    if secure.created() {
        return Err(Error::Internal("provision recovery store with SCM first".into()));
    }
    let _lifecycle = secure.lock_lifecycle().map_err(Error::Io)?;
    let mut store = GenerationStore::open(secure.path()).map_err(Error::Io)?;
    if store.pending_generation().map_err(Error::Io)?.is_some()
        || secure
            .path()
            .join("network-recovery.dpapi")
            .try_exists()
            .map_err(Error::Io)?
    {
        return Err(Error::Internal("pending or unexpected recovery journal".into()));
    }
    drop(store);
    let baseline_dns = adapters::snapshot_active()?;
    if baseline_dns.is_empty() {
        return Err(Error::InvalidInput("no active adapters to test".into()));
    }
    let baseline_firewall =
        crate::network_recovery::windows_backend::snapshot_firewall().map_err(Error::Io)?;
    let identity = teasup_crypto::Identity::generate();
    let host = Host {
        auth: crate::Auth::new(secure.path(), &identity)?,
        audit: crate::audit::Audit::new(secure.path()),
        keys_dir: secure.path().to_path_buf(),
    };
    let mut st = State {
        path: secure.path().join("stand-network.json"),
        ..State::default()
    };
    let first = Policy {
        blocked: true,
        domains: vec!["teasup-stand.invalid".into()],
        ..Policy::default()
    };
    let second = Policy {
        domains: vec!["teasup-stand-second.invalid".into()],
        ..Policy::default()
    };
    let mut installed = Vec::new();
    let exercise = async {
        commit(&mut st, first, "stand", "first", "local-system-stand", &host).await?;
        installed.extend(st.rules.clone());
        commit(&mut st, second, "stand", "second", "local-system-stand", &host).await?;
        installed.extend(st.rules.clone());
        commit(
            &mut st,
            Policy::default(),
            "stand",
            "disable",
            "local-system-stand",
            &host,
        )
        .await?;
        Ok::<(), Error>(())
    }
    .await;
    if let Err(error) = exercise {
        let mut store = GenerationStore::open(secure.path()).map_err(Error::Io)?;
        crate::network_recovery::recover_guarded_if_pending(
            &secure.path().join("network-recovery.dpapi"),
            &mut crate::network_recovery::windows_backend::WindowsRestore,
            &mut store,
        )
        .map_err(Error::Io)?;
        clear_applied_state(&mut st);
        return Err(error);
    }
    let mut before = baseline_dns;
    let mut after = adapters::snapshot_active()?;
    before.sort_by(|a, b| a.interface_guid.cmp(&b.interface_guid));
    after.sort_by(|a, b| a.interface_guid.cmp(&b.interface_guid));
    if before != after
        || baseline_firewall
            != crate::network_recovery::windows_backend::snapshot_firewall().map_err(Error::Io)?
    {
        return Err(Error::Internal(
            "restored DNS or firewall differs from baseline".into(),
        ));
    }
    crate::network_recovery::windows_backend::ensure_rules_absent(&installed).map_err(Error::Io)?;
    Ok(())
}

#[cfg(feature = "network-stand")]
fn stand_is_local_system() -> bool {
    use windows::Win32::Foundation::{CloseHandle, LocalFree, HANDLE, HLOCAL};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut len = 0;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
        let mut bytes = vec![0u8; len as usize];
        let ok = len > 0
            && GetTokenInformation(token, TokenUser, Some(bytes.as_mut_ptr().cast()), len, &mut len).is_ok();
        let _ = CloseHandle(token);
        if !ok {
            return false;
        }
        let user = &*(bytes.as_ptr() as *const TOKEN_USER);
        let mut sid = windows::core::PWSTR::null();
        if ConvertSidToStringSidW(user.User.Sid, &mut sid).is_err() {
            return false;
        }
        let result = sid.to_string().is_ok_and(|s| s == "S-1-5-18");
        let _ = LocalFree(Some(HLOCAL(sid.0.cast())));
        result
    }
}

/// Restore the original snapshot before replacing or disabling a policy.
async fn restore_current(st: &mut State) -> Result<()> {
    tokio::task::spawn_blocking(|| {
        let secure = crate::secure_recovery_dir::SecureRecoveryDir::open_existing()?;
        if secure.created() {
            return Err(std::io::Error::other("recovery store unexpectedly missing"));
        }
        let mut store = crate::network_recovery::GenerationStore::open(secure.path())?;
        crate::network_recovery::restore_guarded(
            &secure.path().join("network-recovery.dpapi"),
            &mut crate::network_recovery::windows_backend::WindowsRestore,
            &mut store,
        )
    })
    .await
    .map_err(|error| Error::Internal(format!("network recovery task: {error}")))?
    .map_err(Error::Io)?;
    clear_applied_state(st);
    save_policy(&st.path, &st.policy)?;
    Ok(())
}

async fn recover_after_failure(
    path: PathBuf,
    mut store: crate::network_recovery::GenerationStore,
    secure: crate::secure_recovery_dir::SecureRecoveryDir,
) -> Result<()> {
    tokio::task::spawn_blocking(move || {
        let result = crate::network_recovery::restore_guarded(
            &path,
            &mut crate::network_recovery::windows_backend::WindowsRestore,
            &mut store,
        );
        drop(secure);
        result
    })
    .await
    .map_err(|error| Error::Internal(format!("network recovery task: {error}")))?
    .map_err(Error::Io)
}

/// Apply `policy`: firewall rules (blocking thread), DNS proxy lifecycle and
/// adapter DNS redirect.
async fn apply(
    st: &mut State,
    policy: &Policy,
    snapshot_adapters: &[crate::network_recovery::AdapterDns],
) -> Result<()> {
    let mode = policy.mode();
    let whitelist = mode == Mode::Whitelist;
    let deny = policy.blocked || whitelist;
    st.dns.set(mode, &policy.domains);
    let upstream: Vec<Ipv4Addr> = policy.upstream.iter().filter_map(|s| s.parse().ok()).collect();
    let rules = plan_rules(policy, st.service_exe.as_deref(), &upstream);
    let old = std::mem::take(&mut st.rules);
    let applied = tokio::task::spawn_blocking(move || firewall::apply(deny, &rules, &old))
        .await
        .map_err(|e| Error::Internal(format!("firewall task: {e}")))?;
    match applied {
        Ok(names) => st.rules = names,
        Err(e) => return Err(e),
    }
    if policy.dns_filter() {
        if st.proxy.is_none() {
            let bind = SocketAddr::from(([127, 0, 0, 1], DNS_PORT));
            st.proxy = Some(
                spawn_proxy(
                    bind,
                    st.dns.clone(),
                    upstream
                        .into_iter()
                        .map(|ip| SocketAddr::from((ip, DNS_PORT)))
                        .collect(),
                )
                .await?,
            );
        }
        let adapters = snapshot_adapters.to_vec();
        tokio::task::spawn_blocking(move || adapters::set_dns(&adapters))
            .await
            .map_err(|e| Error::Internal(format!("dns task: {e}")))??;
    } else {
        if let Some(proxy) = st.proxy.take() {
            proxy.stop();
        }
    }
    Ok(())
}

fn load_policy(path: &Path) -> Policy {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Policy>(&b).ok())
        .unwrap_or_default()
}

fn save_policy(path: &Path, policy: &Policy) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(Error::Io)?;
    }
    let bytes = serde_json::to_vec_pretty(policy).map_err(|e| Error::Serialization(e.to_string()))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes).map_err(Error::Io)?;
    std::fs::rename(&tmp, path).map_err(Error::Io)
}

fn normalize_domains(list: &[String]) -> Result<Vec<String>> {
    if list.len() > MAX_LIST {
        return Err(Error::InvalidInput("too many domains".into()));
    }
    let mut out = Vec::new();
    for raw in list {
        let d = normalize_domain(raw)?;
        if !out.contains(&d) {
            out.push(d);
        }
    }
    Ok(out)
}

fn normalize_domain(raw: &str) -> Result<String> {
    let d = raw
        .trim()
        .trim_start_matches("*.")
        .trim_end_matches('.')
        .to_ascii_lowercase();
    if d.is_empty() || d.len() > MAX_DOMAIN_LEN || !d.contains('.') || d.starts_with('.') {
        return Err(Error::InvalidInput(format!("invalid domain: {raw}")));
    }
    let labels_ok = d.split('.').all(|l| {
        !l.is_empty()
            && l.len() <= 63
            && !l.starts_with('-')
            && !l.ends_with('-')
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    });
    if !labels_ok {
        return Err(Error::InvalidInput(format!("invalid domain: {raw}")));
    }
    Ok(d)
}

fn normalize_app(raw: &str) -> Result<String> {
    let app = raw.trim();
    // Firewall `ApplicationName` must be a full path; require a drive/UNC path.
    let has_sep = app.contains('\\');
    if app.is_empty()
        || app.len() > MAX_APP_LEN
        || app.contains('"')
        || app.contains('\n')
        || app.contains('\r')
        || !has_sep
    {
        return Err(Error::InvalidInput(format!("invalid app path: {raw}")));
    }
    Ok(app.to_string())
}

// ---------------------------------------------------------------------------
// Rule planning (pure, unit-testable)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct RuleSpec {
    name: String,
    group: &'static str,
    allow: bool,
    inbound: bool,
    protocol: i32,
    app: Option<String>,
    remote: Option<String>,
    remote_ports: Option<String>,
    local_ports: Option<String>,
}

impl RuleSpec {
    fn new(name: impl Into<String>, group: &'static str, allow: bool) -> Self {
        Self {
            name: name.into(),
            group,
            allow,
            inbound: false,
            protocol: PROTO_ANY,
            app: None,
            remote: None,
            remote_ports: None,
            local_ports: None,
        }
    }
    fn inbound(mut self) -> Self {
        self.inbound = true;
        self
    }
    fn udp(mut self) -> Self {
        self.protocol = PROTO_UDP;
        self
    }
    fn app(mut self, a: impl Into<String>) -> Self {
        self.app = Some(a.into());
        self
    }
    fn remote(mut self, r: impl Into<String>) -> Self {
        self.remote = Some(r.into());
        self
    }
    fn rports(mut self, p: impl Into<String>) -> Self {
        self.remote_ports = Some(p.into());
        self
    }
    fn lports(mut self, p: impl Into<String>) -> Self {
        self.local_ports = Some(p.into());
        self
    }
}

fn plan_rules(policy: &Policy, service_exe: Option<&str>, upstream: &[Ipv4Addr]) -> Vec<RuleSpec> {
    let whitelist = policy.mode() == Mode::Whitelist;
    let deny = policy.blocked || whitelist;
    let mut rules = Vec::new();

    if deny {
        rules.push(
            RuleSpec::new("TeaSup-Master-In", GROUP_ALLOW, true)
                .inbound()
                .udp()
                .remote("LocalSubnet")
                .lports(format!("{SERVICE_PORT},{DISCOVERY_PORT}")),
        );
        rules.push(
            RuleSpec::new("TeaSup-Allow-Loopback", GROUP_ALLOW, true).remote("127.0.0.1-127.255.255.255"),
        );
        rules.push(
            RuleSpec::new("TeaSup-Allow-LAN", GROUP_ALLOW, true)
                .udp()
                .remote("LocalSubnet")
                .rports(format!("{SERVICE_PORT},{DISCOVERY_PORT}")),
        );
        if let Some(exe) = service_exe {
            rules.push(RuleSpec::new("TeaSup-Allow-Service", GROUP_ALLOW, true).app(exe));
        }
        if let Some(ip) = &policy.master_ip {
            rules.push(RuleSpec::new("TeaSup-Master-Out", GROUP_ALLOW, true).remote(ip.clone()));
        }
    }

    if whitelist {
        for (i, app) in policy.apps.iter().enumerate() {
            rules.push(RuleSpec::new(format!("TeaSup-App-{i}"), GROUP_ALLOW, true).app(app.clone()));
        }
    } else {
        for (i, app) in policy.apps.iter().enumerate() {
            rules.push(RuleSpec::new(format!("TeaSup-Block-App-{i}"), GROUP_BLOCK, false).app(app.clone()));
        }
    }

    if policy.dns_filter() {
        rules.push(
            RuleSpec::new("TeaSup-Block-DNS", GROUP_BLOCK, false)
                .remote(dns_block_remote(upstream))
                .rports("53,853"),
        );
    }
    rules
}

/// Remote-address ranges for the "block all DNS" rule: every IPv4 host except
/// loopback (the proxy) and the configured upstream resolvers, so the proxy can
/// still forward while user apps cannot reach a DNS server directly.
fn dns_block_remote(upstream: &[Ipv4Addr]) -> String {
    let mut excl: Vec<(u32, u32)> = vec![(0x7F00_0000, 0x7FFF_FFFF)];
    for ip in upstream {
        let v = u32::from(*ip);
        excl.push((v, v));
    }
    excl.sort();
    let mut merged: Vec<(u32, u32)> = Vec::new();
    for (a, b) in excl {
        match merged.last_mut() {
            Some(last) if a <= last.1.saturating_add(1) => last.1 = last.1.max(b),
            _ => merged.push((a, b)),
        }
    }
    let mut ranges = Vec::new();
    let mut next: u64 = 0;
    for (a, b) in merged {
        if a as u64 > next {
            ranges.push(fmt_range(next as u32, a - 1));
        }
        next = b as u64 + 1;
    }
    if next <= u32::MAX as u64 {
        ranges.push(fmt_range(next as u32, u32::MAX));
    }
    ranges.join(",")
}

fn fmt_range(a: u32, b: u32) -> String {
    if a == b {
        Ipv4Addr::from(a).to_string()
    } else {
        format!("{}-{}", Ipv4Addr::from(a), Ipv4Addr::from(b))
    }
}

// ---------------------------------------------------------------------------
// Firewall (COM, blocking)
// ---------------------------------------------------------------------------

mod firewall {
    use super::*;
    use windows::core::{BSTR, GUID};
    use windows::Win32::Foundation::VARIANT_TRUE;
    use windows::Win32::NetworkManagement::WindowsFirewall::{
        INetFwPolicy2, INetFwRule, INetFwRules, NET_FW_ACTION_ALLOW, NET_FW_ACTION_BLOCK,
        NET_FW_PROFILE2_ALL, NET_FW_PROFILE2_DOMAIN, NET_FW_PROFILE2_PRIVATE, NET_FW_PROFILE2_PUBLIC,
        NET_FW_RULE_DIR_IN, NET_FW_RULE_DIR_OUT,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    };

    const CLSID_POLICY: GUID = GUID::from_u128(0xE2B3C97F_6AE1_41AC_817A_F6F92166D7DD);
    const CLSID_RULE: GUID = GUID::from_u128(0x2C5BC43E_3369_4C33_AB0C_BE9469677AF4);

    /// Replace the TeaSup rule set: remove `old`, set default outbound action,
    /// install `specs`. Returns the installed rule names.
    pub fn apply(deny: bool, specs: &[RuleSpec], old: &[String]) -> Result<Vec<String>> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            let result = apply_inner(deny, specs, old);
            if hr.is_ok() {
                CoUninitialize();
            }
            result
        }
    }

    fn apply_inner(deny: bool, specs: &[RuleSpec], old: &[String]) -> Result<Vec<String>> {
        unsafe {
            let policy: INetFwPolicy2 = CoCreateInstance(&CLSID_POLICY, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| Error::Internal(format!("INetFwPolicy2: {e}")))?;
            let rules = policy
                .Rules()
                .map_err(|e| Error::Internal(format!("Rules: {e}")))?;
            for name in old {
                let _ = rules.Remove(&BSTR::from(name.as_str()));
            }
            if deny {
                for profile in [
                    NET_FW_PROFILE2_DOMAIN,
                    NET_FW_PROFILE2_PRIVATE,
                    NET_FW_PROFILE2_PUBLIC,
                ] {
                    policy
                        .put_DefaultOutboundAction(profile, NET_FW_ACTION_BLOCK)
                        .map_err(|e| Error::Internal(format!("DefaultOutboundAction: {e}")))?;
                    policy
                        .put_FirewallEnabled(profile, VARIANT_TRUE)
                        .map_err(|e| Error::Internal(format!("FirewallEnabled: {e}")))?;
                }
            }
            let mut installed = Vec::new();
            for spec in specs {
                add_rule(&rules, spec)?;
                installed.push(spec.name.clone());
            }
            Ok(installed)
        }
    }

    unsafe fn add_rule(rules: &INetFwRules, spec: &RuleSpec) -> Result<()> {
        let rule: INetFwRule = CoCreateInstance(&CLSID_RULE, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| Error::Internal(format!("INetFwRule: {e}")))?;
        let fill = (|| -> windows::core::Result<()> {
            rule.SetName(&BSTR::from(spec.name.as_str()))?;
            rule.SetGrouping(&BSTR::from(spec.group))?;
            rule.SetDescription(&BSTR::from("TeaSup network control"))?;
            rule.SetDirection(if spec.inbound {
                NET_FW_RULE_DIR_IN
            } else {
                NET_FW_RULE_DIR_OUT
            })?;
            rule.SetAction(if spec.allow {
                NET_FW_ACTION_ALLOW
            } else {
                NET_FW_ACTION_BLOCK
            })?;
            rule.SetProfiles(NET_FW_PROFILE2_ALL.0)?;
            rule.SetEnabled(VARIANT_TRUE)?;
            rule.SetProtocol(spec.protocol)?;
            if let Some(app) = &spec.app {
                rule.SetApplicationName(&BSTR::from(app.as_str()))?;
            }
            if let Some(remote) = &spec.remote {
                rule.SetRemoteAddresses(&BSTR::from(remote.as_str()))?;
            }
            if let Some(ports) = &spec.remote_ports {
                rule.SetRemotePorts(&BSTR::from(ports.as_str()))?;
            }
            if let Some(ports) = &spec.local_ports {
                rule.SetLocalPorts(&BSTR::from(ports.as_str()))?;
            }
            Ok(())
        })();
        fill.map_err(|e| Error::Internal(format!("rule {}: {e}", spec.name)))?;
        rules
            .Add(&rule)
            .map_err(|e| Error::Internal(format!("rule {} add: {e}", spec.name)))?;
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Adapter DNS (IpHelper, blocking)
// ---------------------------------------------------------------------------

mod adapters {
    use super::*;
    use windows::core::{GUID, PWSTR};
    use windows::Win32::NetworkManagement::IpHelper::{
        ConvertInterfaceLuidToGuid, GetAdaptersAddresses, SetInterfaceDnsSettings, DNS_INTERFACE_SETTINGS,
        DNS_INTERFACE_SETTINGS_VERSION1, DNS_SETTING_NAMESERVER, GAA_FLAG_SKIP_ANYCAST,
        GAA_FLAG_SKIP_FRIENDLY_NAME, GAA_FLAG_SKIP_MULTICAST, IF_TYPE_SOFTWARE_LOOPBACK,
        IP_ADAPTER_ADDRESSES_LH,
    };
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};

    struct Adapter {
        guid: GUID,
        dns: Vec<Ipv4Addr>,
    }

    pub fn snapshot_active() -> Result<Vec<crate::network_recovery::AdapterDns>> {
        adapters()?
            .into_iter()
            .map(|adapter| {
                let id = uuid::Uuid::from_fields(
                    adapter.guid.data1,
                    adapter.guid.data2,
                    adapter.guid.data3,
                    &adapter.guid.data4,
                );
                crate::network_recovery::windows_backend::snapshot_dns(&id.to_string()).map_err(Error::Io)
            })
            .collect()
    }

    fn adapters() -> Result<Vec<Adapter>> {
        unsafe {
            let mut size: u32 = 16 * 1024;
            let mut buf: Vec<u8> = Vec::new();
            let mut tries = 0;
            loop {
                buf.resize(size as usize, 0);
                let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_FRIENDLY_NAME;
                let ret = GetAdaptersAddresses(
                    0, // AF_UNSPEC
                    flags,
                    None,
                    Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH),
                    &mut size,
                );
                if ret == 111 {
                    tries += 1;
                    if tries > 6 {
                        return Err(Error::Internal("GetAdaptersAddresses buffer".into()));
                    }
                    continue;
                }
                if ret != 0 {
                    return Err(Error::Internal(format!("GetAdaptersAddresses: {ret}")));
                }
                break;
            }
            let mut out = Vec::new();
            let mut cur = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
            while !cur.is_null() {
                let ad = &*cur;
                cur = ad.Next;
                if ad.OperStatus.0 != IfOperStatusUp.0 || ad.IfType == IF_TYPE_SOFTWARE_LOOPBACK {
                    continue;
                }
                let mut guid = GUID::default();
                if ConvertInterfaceLuidToGuid(&ad.Luid, &mut guid).0 != 0 {
                    continue;
                }
                let mut dns = Vec::new();
                let mut srv = ad.FirstDnsServerAddress;
                let mut guard = 0;
                while !srv.is_null() && guard < 8 {
                    let sa = (*srv).Address;
                    if !sa.lpSockaddr.is_null() && (*sa.lpSockaddr).sa_family.0 == AF_INET.0 {
                        let sin = &*(sa.lpSockaddr as *const SOCKADDR_IN);
                        let ip = Ipv4Addr::from(u32::from_be(sin.sin_addr.S_un.S_addr));
                        if !ip.is_loopback() && !dns.contains(&ip) {
                            dns.push(ip);
                        }
                    }
                    srv = (*srv).Next;
                    guard += 1;
                }
                out.push(Adapter { guid, dns });
            }
            Ok(out)
        }
    }

    /// Redirect only adapters covered by the durable recovery snapshot.
    pub fn set_dns(list: &[crate::network_recovery::AdapterDns]) -> Result<()> {
        if list.is_empty() {
            return Err(Error::Internal("no adapters in DNS recovery snapshot".into()));
        }
        let target: Vec<u16> = "127.0.0.1\0".encode_utf16().collect();
        unsafe {
            for ad in list {
                let mut settings: DNS_INTERFACE_SETTINGS = core::mem::zeroed();
                settings.Version = DNS_INTERFACE_SETTINGS_VERSION1;
                settings.Flags = DNS_SETTING_NAMESERVER as u64;
                settings.NameServer = PWSTR(target.as_ptr() as *mut u16);
                let guid = uuid::Uuid::parse_str(&ad.interface_guid)
                    .map_err(|e| Error::Internal(format!("adapter GUID: {e}")))?;
                let err = SetInterfaceDnsSettings(GUID::from_u128(guid.as_u128()), &settings);
                if err.0 != 0 {
                    return Err(Error::Internal(format!("SetInterfaceDnsSettings: {}", err.0)));
                }
            }
        }
        Ok(())
    }

    /// IPv4 resolvers currently configured on active adapters.
    pub fn upstream_v4() -> Vec<Ipv4Addr> {
        let mut out = Vec::new();
        if let Ok(list) = adapters() {
            for ad in list {
                for ip in ad.dns {
                    if !out.contains(&ip) {
                        out.push(ip);
                    }
                }
            }
        }
        out
    }
}

// ---------------------------------------------------------------------------
// DNS proxy (loopback 127.0.0.1:53, UDP + TCP)
// ---------------------------------------------------------------------------

async fn spawn_proxy(
    bind: SocketAddr,
    shared: Arc<DnsShared>,
    upstream: Vec<SocketAddr>,
) -> Result<DnsProxy> {
    let udp = tokio::net::UdpSocket::bind(bind)
        .await
        .map_err(|e| Error::Internal(format!("dns udp bind: {e}")))?;
    let port = udp
        .local_addr()
        .map_err(|e| Error::Internal(format!("dns addr: {e}")))?
        .port();
    let tcp = tokio::net::TcpListener::bind(SocketAddr::new(bind.ip(), port))
        .await
        .map_err(|e| Error::Internal(format!("dns tcp bind: {e}")))?;
    let (stop, rx) = tokio::sync::watch::channel(false);
    let udp_task = tokio::spawn(dns::udp_loop(udp, shared.clone(), upstream.clone(), rx.clone()));
    let tcp_task = tokio::spawn(dns::tcp_loop(tcp, shared, upstream, rx));
    Ok(DnsProxy {
        stop,
        tasks: vec![udp_task, tcp_task],
        #[cfg(test)]
        port,
    })
}

mod dns {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::{TcpListener, UdpSocket};

    pub async fn udp_loop(
        socket: UdpSocket,
        shared: Arc<DnsShared>,
        upstream: Vec<SocketAddr>,
        mut stop: tokio::sync::watch::Receiver<bool>,
    ) {
        let mut buf = vec![0u8; 4096];
        loop {
            tokio::select! {
                _ = stop.changed() => break,
                res = socket.recv_from(&mut buf) => {
                    let Ok((len, peer)) = res else { break };
                    let query = buf[..len].to_vec();
                    if let Some(reply) = answer(&query, &shared, &upstream).await {
                        let _ = socket.send_to(&reply, peer).await;
                    }
                }
            }
        }
    }

    pub async fn tcp_loop(
        listener: TcpListener,
        shared: Arc<DnsShared>,
        upstream: Vec<SocketAddr>,
        mut stop: tokio::sync::watch::Receiver<bool>,
    ) {
        loop {
            tokio::select! {
                _ = stop.changed() => break,
                res = listener.accept() => {
                    let Ok((mut stream, _)) = res else { break };
                    let shared = shared.clone();
                    let upstream = upstream.clone();
                    tokio::spawn(async move {
                        let mut len_buf = [0u8; 2];
                        if stream.read_exact(&mut len_buf).await.is_err() {
                            return;
                        }
                        let mut query = vec![0u8; u16::from_be_bytes(len_buf) as usize];
                        if stream.read_exact(&mut query).await.is_err() {
                            return;
                        }
                        if let Some(reply) = answer(&query, &shared, &upstream).await {
                            let _ = stream.write_all(&(reply.len() as u16).to_be_bytes()).await;
                            let _ = stream.write_all(&reply).await;
                        }
                    });
                }
            }
        }
    }

    async fn answer(query: &[u8], shared: &DnsShared, upstream: &[SocketAddr]) -> Option<Vec<u8>> {
        let name = qname(query)?;
        if !shared.permits(&name) {
            return Some(nxdomain(query));
        }
        for server in upstream {
            let Ok(sock) = UdpSocket::bind("0.0.0.0:0").await else {
                continue;
            };
            if sock.connect(*server).await.is_err() || sock.send(query).await.is_err() {
                continue;
            }
            let mut buf = vec![0u8; 4096];
            if let Ok(Ok(n)) = tokio::time::timeout(Duration::from_secs(3), sock.recv(&mut buf)).await {
                buf.truncate(n);
                for ip in a_records(&buf) {
                    crate::traffic::record_domain(&ip, &name);
                }
                return Some(buf);
            }
        }
        Some(rcode(query, 2)) // SERVFAIL
    }

    /// IPv4 addresses from the answer section of a DNS response (A records only).
    fn a_records(reply: &[u8]) -> Vec<String> {
        let Some(&flags) = reply.get(3) else {
            return Vec::new();
        };
        let Some([hi, lo]) = reply.get(4..6).map(|b| [b[0], b[1]]) else {
            return Vec::new();
        };
        let Some(an) = reply.get(6..8).map(|b| u16::from_be_bytes([b[0], b[1]]) as usize) else {
            return Vec::new();
        };
        // Only successful NOERROR responses carry useful answers.
        if (reply[2] & 0x80) == 0 || (flags & 0x0F) != 0 || an == 0 {
            return Vec::new();
        }
        let mut pos = 12;
        for _ in 0..u16::from_be_bytes([hi, lo]) {
            pos = skip_name(reply, pos);
            if pos + 4 > reply.len() {
                return Vec::new();
            }
            pos += 4; // question type + class
        }
        let mut out = Vec::new();
        for _ in 0..an {
            pos = skip_name(reply, pos);
            if pos + 10 > reply.len() {
                break;
            }
            let rtype = u16::from_be_bytes([reply[pos], reply[pos + 1]]);
            let rdlen = u16::from_be_bytes([reply[pos + 8], reply[pos + 9]]) as usize;
            pos += 10;
            if pos + rdlen > reply.len() {
                break;
            }
            if rtype == 1 && rdlen == 4 {
                out.push(
                    Ipv4Addr::new(reply[pos], reply[pos + 1], reply[pos + 2], reply[pos + 3]).to_string(),
                );
            }
            pos += rdlen;
        }
        out
    }

    /// Advance past a DNS name starting at `pos` (handles compression pointers).
    fn skip_name(msg: &[u8], mut pos: usize) -> usize {
        let mut jumps = 0;
        while pos < msg.len() {
            let len = msg[pos];
            if len == 0 {
                return pos + 1;
            }
            if (len & 0xC0) == 0xC0 {
                return (pos + 2).min(msg.len());
            }
            if (len & 0xC0) != 0 {
                return pos;
            }
            pos += 1 + len as usize;
            jumps += 1;
            if jumps > 128 {
                return msg.len();
            }
        }
        msg.len()
    }

    pub(super) fn qname(query: &[u8]) -> Option<String> {
        if query.len() < 12 {
            return None;
        }
        let mut pos = 12;
        let mut labels: Vec<String> = Vec::new();
        loop {
            let len = *query.get(pos)? as usize;
            pos += 1;
            if len == 0 {
                break;
            }
            if len > 63 || (len & 0xC0) != 0 || pos + len > query.len() {
                return None;
            }
            labels.push(String::from_utf8_lossy(&query[pos..pos + len]).to_ascii_lowercase());
            pos += len;
            if labels.len() > 64 {
                return None;
            }
        }
        if labels.is_empty() {
            None
        } else {
            Some(labels.join("."))
        }
    }

    fn question_end(query: &[u8]) -> usize {
        let mut pos = 12;
        while pos < query.len() {
            let len = query[pos] as usize;
            pos += 1;
            if len == 0 {
                return (pos + 4).min(query.len());
            }
            if (len & 0xC0) != 0 {
                return 12;
            }
            pos += len;
        }
        12
    }

    fn nxdomain(query: &[u8]) -> Vec<u8> {
        rcode(query, 3)
    }

    /// Build a response with the given RCODE, echoing question + keeping RD.
    pub(super) fn rcode(query: &[u8], code: u8) -> Vec<u8> {
        let end = question_end(query).min(query.len());
        if end < 12 {
            return Vec::new();
        }
        let mut out = query[..end].to_vec();
        out[2] = 0x80 | (query[2] & 0x01); // QR=1, keep RD
        out[3] = 0x80 | (code & 0x0F); // RA=1, RCODE
        out[4] = 0;
        out[5] = 1; // QDCOUNT=1
        out[6..12].fill(0); // AN/NS/AR = 0
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query_for(name: &str) -> Vec<u8> {
        let mut q = vec![0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
        for label in name.split('.') {
            q.push(label.len() as u8);
            q.extend_from_slice(label.as_bytes());
        }
        q.extend_from_slice(&[0, 0, 1, 0, 1]);
        q
    }

    #[test]
    fn domain_and_app_validation() {
        assert_eq!(normalize_domain(" Example.COM. ").unwrap(), "example.com");
        assert_eq!(normalize_domain("*.sub.example.com").unwrap(), "sub.example.com");
        for bad in [
            "",
            "localhost",
            "exa mple.com",
            "-bad.com",
            "bad-.com",
            "a..b",
            "h_ttp.com",
        ] {
            assert!(normalize_domain(bad).is_err(), "{bad} should fail");
        }
        assert!(normalize_domain(&format!("{}.com", "a".repeat(64))).is_err());
        assert_eq!(
            normalize_app(r"C:\Program Files\App\app.exe").unwrap(),
            r"C:\Program Files\App\app.exe"
        );
        assert!(normalize_app("app.exe").is_err());
        assert!(normalize_app("").is_err());
    }

    #[test]
    fn dns_shared_rules() {
        let shared = DnsShared::default();
        shared.set(Mode::Whitelist, &["example.com".into()]);
        assert!(shared.permits("example.com"));
        assert!(shared.permits("www.example.com"));
        assert!(!shared.permits("example.org"));
        assert!(!shared.permits("notexample.com"));
        shared.set(Mode::Blacklist, &["bad.com".into()]);
        assert!(!shared.permits("bad.com"));
        assert!(!shared.permits("a.bad.com"));
        assert!(shared.permits("good.com"));
    }

    #[test]
    fn dns_rcode_roundtrip() {
        let q = query_for("blocked.example.com");
        let r = dns::rcode(&q, 3);
        assert_eq!(&r[0..2], &q[0..2], "id preserved");
        assert_eq!(r[3] & 0x0F, 3, "NXDOMAIN");
        assert_eq!(&r[12..], &q[12..], "question echoed");
        let names = dns::qname(&q).unwrap();
        assert_eq!(names, "blocked.example.com");
    }

    #[test]
    fn dns_block_excludes_loopback_and_upstream() {
        let remote = dns_block_remote(&["192.168.1.53".parse().unwrap()]);
        // Loopback (127.x) and the upstream must not be blocked.
        assert!(!in_ranges("127.0.0.1", &remote));
        assert!(!in_ranges("192.168.1.53", &remote));
        // Everything else must be blocked.
        assert!(in_ranges("8.8.8.8", &remote));
        assert!(in_ranges("0.0.0.0", &remote));
        assert!(in_ranges("255.255.255.255", &remote));
    }

    fn in_ranges(ip: &str, ranges: &str) -> bool {
        let target = u32::from(ip.parse::<Ipv4Addr>().unwrap());
        ranges.split(',').any(|part| {
            if let Some((a, b)) = part.split_once('-') {
                let lo = u32::from(a.parse::<Ipv4Addr>().unwrap());
                let hi = u32::from(b.parse::<Ipv4Addr>().unwrap());
                (lo..=hi).contains(&target)
            } else {
                u32::from(part.parse::<Ipv4Addr>().unwrap()) == target
            }
        })
    }

    #[test]
    fn plan_whitelist_and_blacklist() {
        let wl = Policy {
            mode: Some(Mode::Whitelist),
            apps: vec![r"C:\App\a.exe".into()],
            domains: vec!["example.com".into()],
            master_ip: Some("192.168.1.5".into()),
            ..Default::default()
        };
        let rules = plan_rules(&wl, Some(r"C:\svc.exe"), &["192.168.1.53".parse().unwrap()]);
        let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        assert!(names.contains(&"TeaSup-Master-In"));
        assert!(names.contains(&"TeaSup-Allow-Loopback"));
        assert!(names.contains(&"TeaSup-Allow-Service"));
        assert!(names.contains(&"TeaSup-Master-Out"));
        assert!(names.contains(&"TeaSup-App-0"));
        assert!(names.contains(&"TeaSup-Block-DNS"));
        assert!(!names.contains(&"TeaSup-Block-App-0"));

        let bl = Policy {
            mode: Some(Mode::Blacklist),
            apps: vec![r"C:\Bad\b.exe".into()],
            domains: vec!["bad.com".into()],
            ..Default::default()
        };
        let rules = plan_rules(&bl, None, &[]);
        let names: Vec<&str> = rules.iter().map(|r| r.name.as_str()).collect();
        assert!(names.contains(&"TeaSup-Block-App-0"));
        assert!(names.contains(&"TeaSup-Block-DNS"));
        assert!(!names.iter().any(|n| n.starts_with("TeaSup-App-")));
        // Blacklist (not blocked) is not default-deny: no master/loopback allow set.
        assert!(!names.contains(&"TeaSup-Master-In"));
    }

    #[test]
    fn policy_roundtrip() {
        let dir = std::env::temp_dir().join(format!("teasup-net-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("network.json");
        let policy = Policy {
            blocked: true,
            allow_master: true,
            mode: Some(Mode::Whitelist),
            domains: vec!["example.com".into()],
            apps: vec![r"C:\app.exe".into()],
            master_ip: Some("192.168.1.5".into()),
            upstream: vec!["8.8.8.8".into()],
            rules: vec!["TeaSup-App-0".into()],
        };
        save_policy(&path, &policy).unwrap();
        assert_eq!(load_policy(&path), policy);
        assert!(!load_policy(&dir.join("missing.json")).is_active());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn dns_proxy_filters_allowed_and_denied() {
        // Mock upstream: echo with QR/RA set and RCODE=0.
        let upstream = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let up_addr = upstream.local_addr().unwrap();
        tokio::spawn(async move {
            let mut b = [0u8; 512];
            if let Ok((n, peer)) = upstream.recv_from(&mut b).await {
                let mut r = b[..n].to_vec();
                r[2] = 0x81;
                r[3] = 0x80;
                let _ = upstream.send_to(&r, peer).await;
            }
        });
        let shared = Arc::new(DnsShared::default());
        shared.set(Mode::Whitelist, &["allowed.com".into()]);
        let proxy = spawn_proxy("127.0.0.1:0".parse().unwrap(), shared, vec![up_addr])
            .await
            .unwrap();
        let client = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let mut buf = [0u8; 512];

        client
            .send_to(&query_for("www.allowed.com"), ("127.0.0.1", proxy.port))
            .await
            .unwrap();
        let (n, _) = tokio::time::timeout(Duration::from_secs(3), client.recv_from(&mut buf))
            .await
            .unwrap()
            .unwrap();
        assert!(n >= 12);
        assert_eq!(buf[3] & 0x0F, 0, "allowed domain forwards and resolves");

        client
            .send_to(&query_for("blocked.com"), ("127.0.0.1", proxy.port))
            .await
            .unwrap();
        let (n, _) = tokio::time::timeout(Duration::from_secs(3), client.recv_from(&mut buf))
            .await
            .unwrap()
            .unwrap();
        assert!(n >= 12);
        assert_eq!(buf[3] & 0x0F, 3, "blocked domain is NXDOMAIN");

        proxy.stop();
    }
}
