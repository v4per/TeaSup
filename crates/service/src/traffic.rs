//! Host-level traffic monitor (T17): active TCP/UDP connections with process
//! attribution, TCP byte counters (per-connection ESTATS) and DNS IP→domain
//! mapping fed by the loopback DNS proxy.
//!
//! * `traffic.snapshot` — aggregate report now (apps, sites, totals).
//! * `traffic.watch {interval_ms, top_n}` — configure periodic sampling; while
//!   `interval_ms > 0` a uni-stream emits `traffic.summary` events.
//! * `traffic.history` — recent reports (oldest first, bounded by CONTROL_MAX).
//! * `traffic.clear` — reset counters, history and the domain map.
//! * Privileged masters only; changes are audited.
//!
//! Limitations: UDP flows have no remote/byte counters in the connection
//! table; IPv6 TCP flows are counted without bytes; DoH/DoT and direct IP
//! bypass the domain map.

use std::collections::{HashMap, HashSet, VecDeque};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::{Mutex as StdMutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use prost::Message;
use teasup_common::{limits::CONTROL_MAX, Error, Result};
use teasup_protocol::{
    action, module, Envelope, TrafficApp, TrafficHistory, TrafficReport, TrafficSite, TrafficWatch,
};

use crate::Host;

const MAX_DOMAINS: usize = 4096;
const MAX_HISTORY: usize = 240;
const DEFAULT_TOP_N: u32 = 20;
const MIN_INTERVAL_MS: u32 = 250;
const MAX_INTERVAL_MS: u32 = 60_000;
const MAX_TOP_N: u32 = 100;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn reply(env: &Envelope, code: i32, msg: &str, body: Vec<u8>) -> Envelope {
    let mut resp = teasup_protocol::response(&env.request_id, code, msg, body);
    resp.module = env.module.clone();
    resp.action = env.action.clone();
    resp
}

fn domain_map() -> &'static StdMutex<HashMap<String, String>> {
    static MAP: OnceLock<StdMutex<HashMap<String, String>>> = OnceLock::new();
    MAP.get_or_init(|| StdMutex::new(HashMap::new()))
}

/// Remember which domain resolved to `ip` (called by the DNS proxy on A answers).
pub(crate) fn record_domain(ip: &str, name: &str) {
    let mut map = domain_map().lock().unwrap();
    if map.len() >= MAX_DOMAINS && !map.contains_key(ip) {
        return;
    }
    map.insert(ip.to_owned(), name.to_ascii_lowercase());
}

fn domain_snapshot() -> HashMap<String, String> {
    domain_map().lock().unwrap().clone()
}

/// Clamp a watch request; `interval_ms == 0` stops watching.
fn normalize_watch(interval_ms: u32, top_n: u32) -> (u32, u32) {
    let interval = if interval_ms == 0 {
        0
    } else {
        interval_ms.clamp(MIN_INTERVAL_MS, MAX_INTERVAL_MS)
    };
    let top_n = if top_n == 0 {
        DEFAULT_TOP_N
    } else {
        top_n.clamp(1, MAX_TOP_N)
    };
    (interval, top_n)
}

/// One active connection before aggregation. `bytes` are cumulative per
/// connection (TCP ESTATS); the aggregator converts them to deltas.
#[derive(Debug, Clone)]
struct RawConn {
    app: String,
    remote_ip: String,
    estats: Option<EstatsKey>,
    bytes: Option<(u64, u64)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct EstatsKey {
    local_ip: u32,
    local_port: u32,
    remote_ip: u32,
    remote_port: u32,
}

#[derive(Default)]
struct Aggregator {
    prev: HashMap<EstatsKey, (u64, u64)>,
    apps: HashMap<String, (u64, u64)>,
    sites: HashMap<(String, String), (u64, u64)>,
}

impl Aggregator {
    fn update(
        &mut self,
        rows: Vec<RawConn>,
        domains: &HashMap<String, String>,
        top_n: usize,
        interval_ms: u32,
    ) -> TrafficReport {
        let mut app_conns: HashMap<String, u32> = HashMap::new();
        let mut site_conns: HashMap<(String, String), u32> = HashMap::new();
        let mut seen = HashSet::new();
        for row in rows {
            let (mut din, mut dout) = (0u64, 0u64);
            if let Some(key) = &row.estats {
                seen.insert(key.clone());
                if let Some((bin, bout)) = row.bytes {
                    let (pin, pout) = self.prev.get(key).copied().unwrap_or((0, 0));
                    din = bin.saturating_sub(pin);
                    dout = bout.saturating_sub(pout);
                    self.prev.insert(key.clone(), (bin, bout));
                }
            }
            let app = self.apps.entry(row.app.clone()).or_default();
            app.0 += din;
            app.1 += dout;
            *app_conns.entry(row.app).or_default() += 1;
            if !row.remote_ip.is_empty() {
                let domain = domains.get(&row.remote_ip).cloned().unwrap_or_default();
                let key = (row.remote_ip, domain);
                let site = self.sites.entry(key.clone()).or_default();
                site.0 += din;
                site.1 += dout;
                *site_conns.entry(key).or_default() += 1;
            }
        }
        self.prev.retain(|key, _| seen.contains(key));

        let mut apps: Vec<TrafficApp> = self
            .apps
            .iter()
            .map(|(app, (bytes_in, bytes_out))| TrafficApp {
                app: app.clone(),
                bytes_in: *bytes_in,
                bytes_out: *bytes_out,
                connections: app_conns.get(app).copied().unwrap_or(0),
            })
            .collect();
        apps.sort_by(|a, b| {
            (b.bytes_in + b.bytes_out)
                .cmp(&(a.bytes_in + a.bytes_out))
                .then_with(|| a.app.cmp(&b.app))
        });
        apps.truncate(top_n);

        let mut sites: Vec<TrafficSite> = self
            .sites
            .iter()
            .map(|((remote_ip, domain), (bytes_in, bytes_out))| TrafficSite {
                domain: domain.clone(),
                remote_ip: remote_ip.clone(),
                bytes_in: *bytes_in,
                bytes_out: *bytes_out,
                connections: site_conns
                    .get(&(remote_ip.clone(), domain.clone()))
                    .copied()
                    .unwrap_or(0),
            })
            .collect();
        sites.sort_by(|a, b| {
            (b.bytes_in + b.bytes_out)
                .cmp(&(a.bytes_in + a.bytes_out))
                .then_with(|| a.remote_ip.cmp(&b.remote_ip))
        });
        sites.truncate(top_n);

        let total_in = self.apps.values().map(|v| v.0).sum();
        let total_out = self.apps.values().map(|v| v.1).sum();
        TrafficReport {
            ts_ms: now_ms(),
            apps,
            sites,
            total_in,
            total_out,
            connections: app_conns.values().sum(),
            watching: interval_ms > 0,
            interval_ms,
            top_n: top_n as u32,
        }
    }
}

/// Active connections from the IP Helper tables; TCP IPv4 rows carry ESTATS bytes.
mod collect {
    use super::*;
    use windows::core::PWSTR;
    use windows::Win32::Foundation::{CloseHandle, ERROR_INSUFFICIENT_BUFFER};
    use windows::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, GetExtendedUdpTable, GetPerTcpConnectionEStats, SetPerTcpConnectionEStats,
        TCP_ESTATS_DATA_ROD_v0, TCP_ESTATS_DATA_RW_v0, TcpConnectionEstatsData, MIB_TCP6ROW_OWNER_PID,
        MIB_TCPROW_LH, MIB_TCPROW_LH_0, MIB_TCPROW_OWNER_PID, MIB_UDP6ROW_OWNER_PID, MIB_UDPROW_OWNER_PID,
        TCP_TABLE_OWNER_PID_ALL, UDP_TABLE_OWNER_PID,
    };
    use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6};
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };

    const TCP_ESTABLISHED: u32 = 5;
    const TCP_LISTEN: u32 = 2;

    fn tcp_table(family: u32) -> Vec<u8> {
        let mut size = 0u32;
        unsafe {
            let mut status = GetExtendedTcpTable(None, &mut size, false, family, TCP_TABLE_OWNER_PID_ALL, 0);
            if status != ERROR_INSUFFICIENT_BUFFER.0 || size == 0 {
                return Vec::new();
            }
            for _ in 0..3 {
                let mut buf = vec![0u8; size as usize];
                status = GetExtendedTcpTable(
                    Some(buf.as_mut_ptr().cast()),
                    &mut size,
                    false,
                    family,
                    TCP_TABLE_OWNER_PID_ALL,
                    0,
                );
                if status == 0 {
                    return buf;
                }
                if status != ERROR_INSUFFICIENT_BUFFER.0 {
                    return Vec::new();
                }
            }
        }
        Vec::new()
    }

    fn udp_table(family: u32) -> Vec<u8> {
        let mut size = 0u32;
        unsafe {
            let mut status = GetExtendedUdpTable(None, &mut size, false, family, UDP_TABLE_OWNER_PID, 0);
            if status != ERROR_INSUFFICIENT_BUFFER.0 || size == 0 {
                return Vec::new();
            }
            for _ in 0..3 {
                let mut buf = vec![0u8; size as usize];
                status = GetExtendedUdpTable(
                    Some(buf.as_mut_ptr().cast()),
                    &mut size,
                    false,
                    family,
                    UDP_TABLE_OWNER_PID,
                    0,
                );
                if status == 0 {
                    return buf;
                }
                if status != ERROR_INSUFFICIENT_BUFFER.0 {
                    return Vec::new();
                }
            }
        }
        Vec::new()
    }

    fn rows<T: Copy>(buf: &[u8]) -> Vec<T> {
        let Some(count) = buf.get(0..4).map(|b| u32::from_ne_bytes(b.try_into().unwrap())) else {
            return Vec::new();
        };
        let row_size = std::mem::size_of::<T>();
        let mut out = Vec::new();
        for i in 0..count as usize {
            let off = 4 + i * row_size;
            if off + row_size > buf.len() {
                break;
            }
            out.push(unsafe { std::ptr::read_unaligned(buf[off..].as_ptr() as *const T) });
        }
        out
    }

    fn process_path(pid: u32, cache: &mut HashMap<u32, String>) -> String {
        if let Some(path) = cache.get(&pid) {
            return path.clone();
        }
        let path = query_path(pid).unwrap_or_else(|| format!("pid:{pid}"));
        cache.insert(pid, path.clone());
        path
    }

    fn query_path(pid: u32) -> Option<String> {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok =
                QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len)
                    .is_ok();
            let _ = CloseHandle(handle);
            if !ok || len == 0 {
                return None;
            }
            Some(String::from_utf16_lossy(&buf[..len as usize]))
        }
    }

    fn estats4(row: &MIB_TCPROW_OWNER_PID, key: &EstatsKey) -> Option<(u64, u64)> {
        unsafe {
            let lh = MIB_TCPROW_LH {
                Anonymous: MIB_TCPROW_LH_0 { dwState: row.dwState },
                dwLocalAddr: row.dwLocalAddr,
                dwLocalPort: row.dwLocalPort,
                dwRemoteAddr: row.dwRemoteAddr,
                dwRemotePort: row.dwRemotePort,
            };
            let rw = TCP_ESTATS_DATA_RW_v0 {
                EnableCollection: true,
            };
            let rw_bytes = std::slice::from_raw_parts(
                &rw as *const _ as *const u8,
                std::mem::size_of::<TCP_ESTATS_DATA_RW_v0>(),
            );
            if SetPerTcpConnectionEStats(&lh, TcpConnectionEstatsData, rw_bytes, 0, 0) != 0 {
                return None;
            }
            let mut rod = TCP_ESTATS_DATA_ROD_v0::default();
            let rod_bytes = std::slice::from_raw_parts_mut(
                &mut rod as *mut _ as *mut u8,
                std::mem::size_of::<TCP_ESTATS_DATA_ROD_v0>(),
            );
            if GetPerTcpConnectionEStats(&lh, TcpConnectionEstatsData, None, 0, None, 0, Some(rod_bytes), 0)
                != 0
            {
                return None;
            }
            let _ = key;
            Some((rod.DataBytesIn, rod.DataBytesOut))
        }
    }

    pub fn connections() -> Vec<RawConn> {
        let mut cache = HashMap::new();
        let mut out = Vec::new();
        for row in rows::<MIB_TCPROW_OWNER_PID>(&tcp_table(AF_INET.0 as u32)) {
            let remote = Ipv4Addr::from(row.dwRemoteAddr.to_ne_bytes());
            let remote_port = u16::from_be((row.dwRemotePort & 0xffff) as u16);
            if remote.is_unspecified()
                || remote.is_loopback()
                || remote_port == 0
                || row.dwState == TCP_LISTEN
            {
                continue;
            }
            let key = EstatsKey {
                local_ip: row.dwLocalAddr,
                local_port: row.dwLocalPort,
                remote_ip: row.dwRemoteAddr,
                remote_port: row.dwRemotePort,
            };
            let bytes = if row.dwState == TCP_ESTABLISHED {
                estats4(&row, &key)
            } else {
                None
            };
            out.push(RawConn {
                app: process_path(row.dwOwningPid, &mut cache),
                remote_ip: remote.to_string(),
                estats: Some(key),
                bytes,
            });
        }
        for row in rows::<MIB_TCP6ROW_OWNER_PID>(&tcp_table(AF_INET6.0 as u32)) {
            let remote = Ipv6Addr::from(row.ucRemoteAddr);
            let remote_port = u16::from_be((row.dwRemotePort & 0xffff) as u16);
            if remote.is_unspecified()
                || remote.is_loopback()
                || remote_port == 0
                || row.dwState == TCP_LISTEN
            {
                continue;
            }
            out.push(RawConn {
                app: process_path(row.dwOwningPid, &mut cache),
                remote_ip: remote.to_string(),
                estats: None,
                bytes: None,
            });
        }
        for row in rows::<MIB_UDPROW_OWNER_PID>(&udp_table(AF_INET.0 as u32)) {
            out.push(RawConn {
                app: process_path(row.dwOwningPid, &mut cache),
                remote_ip: String::new(),
                estats: None,
                bytes: None,
            });
        }
        for row in rows::<MIB_UDP6ROW_OWNER_PID>(&udp_table(AF_INET6.0 as u32)) {
            out.push(RawConn {
                app: process_path(row.dwOwningPid, &mut cache),
                remote_ip: String::new(),
                estats: None,
                bytes: None,
            });
        }
        out
    }
}

struct Shared {
    agg: Aggregator,
    history: VecDeque<TrafficReport>,
    interval_ms: u32,
    top_n: u32,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    generation: u64,
}

fn shared() -> &'static tokio::sync::Mutex<Shared> {
    static SHARED: OnceLock<tokio::sync::Mutex<Shared>> = OnceLock::new();
    SHARED.get_or_init(|| {
        tokio::sync::Mutex::new(Shared {
            agg: Aggregator::default(),
            history: VecDeque::new(),
            interval_ms: 0,
            top_n: DEFAULT_TOP_N,
            stop: None,
            generation: 0,
        })
    })
}

async fn sample() -> TrafficReport {
    let rows = tokio::task::spawn_blocking(collect::connections)
        .await
        .unwrap_or_default();
    let domains = domain_snapshot();
    let mut s = shared().lock().await;
    let top_n = s.top_n.clamp(1, MAX_TOP_N) as usize;
    let interval = s.interval_ms;
    let report = s.agg.update(rows, &domains, top_n, interval);
    s.history.push_back(report.clone());
    while s.history.len() > MAX_HISTORY {
        s.history.pop_front();
    }
    report
}

async fn watch(conn: &quinn::Connection, payload: &[u8], master: &str, host: &Host) -> Result<Vec<u8>> {
    let req =
        TrafficWatch::decode(payload).map_err(|e| Error::InvalidInput(format!("traffic.watch: {e}")))?;
    let (interval, top_n) = normalize_watch(req.interval_ms, req.top_n);
    {
        let mut s = shared().lock().await;
        if let Some(stop) = s.stop.take() {
            let _ = stop.send(());
        }
        s.interval_ms = interval;
        s.top_n = top_n;
    }
    if interval == 0 {
        host.audit.record(master, "traffic.watch", "stopped");
        return Ok(sample().await.encode_to_vec());
    }
    let mut send = conn
        .open_uni()
        .await
        .map_err(|e| Error::Transport(format!("open_uni: {e}")))?;
    let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel();
    let generation = {
        let mut s = shared().lock().await;
        s.stop = Some(stop_tx);
        s.generation += 1;
        s.generation
    };
    tokio::spawn(async move {
        let mut seq = 0u64;
        loop {
            tokio::select! {
                _ = &mut stop_rx => break,
                _ = tokio::time::sleep(Duration::from_millis(interval as u64)) => {}
            }
            let report = sample().await;
            let env = teasup_protocol::event(module::TRAFFIC, "summary", seq, report.encode_to_vec());
            let mut bytes = Vec::new();
            if env.encode(&mut bytes).is_err() {
                break;
            }
            if teasup_transport::framing::write_frame(&mut send, &bytes, CONTROL_MAX)
                .await
                .is_err()
            {
                break;
            }
            seq += 1;
        }
        let _ = send.finish();
        // A dropped stream must not leave the host in the "watching" state.
        let mut s = shared().lock().await;
        if s.generation == generation {
            s.interval_ms = 0;
            s.stop = None;
        }
    });
    host.audit.record(
        master,
        "traffic.watch",
        &format!("interval_ms={interval} top_n={top_n}"),
    );
    Ok(sample().await.encode_to_vec())
}

async fn snapshot(payload: &[u8]) -> Result<Vec<u8>> {
    if !payload.is_empty() {
        let req = TrafficWatch::decode(payload)
            .map_err(|e| Error::InvalidInput(format!("traffic.snapshot: {e}")))?;
        shared().lock().await.top_n = normalize_watch(0, req.top_n).1;
    }
    Ok(sample().await.encode_to_vec())
}

async fn history() -> Result<Vec<u8>> {
    let mut reports: Vec<TrafficReport> = shared().lock().await.history.iter().cloned().collect();
    loop {
        let encoded = TrafficHistory {
            reports: reports.clone(),
        }
        .encode_to_vec();
        if encoded.len() <= CONTROL_MAX || reports.len() <= 1 {
            return Ok(encoded);
        }
        reports.remove(0);
    }
}

async fn clear(master: &str, host: &Host) -> Result<Vec<u8>> {
    {
        let mut s = shared().lock().await;
        s.agg = Aggregator::default();
        s.history.clear();
    }
    domain_map().lock().unwrap().clear();
    host.audit.record(master, "traffic.clear", "cleared");
    Ok(sample().await.encode_to_vec())
}

/// Route one `traffic.*` request. Only privileged masters pass.
pub async fn dispatch(
    conn: &quinn::Connection,
    env: &Envelope,
    payload: &[u8],
    master: &str,
    host: &Host,
) -> Envelope {
    if !host.auth.is_privileged(master) {
        host.audit
            .record(master, &format!("traffic.{}", env.action), "denied");
        return reply(env, -1, "forbidden: privileged master required", vec![]);
    }
    let result: Result<Vec<u8>> = match env.action.as_str() {
        action::WATCH => watch(conn, payload, master, host).await,
        action::SNAPSHOT => snapshot(payload).await,
        action::CLEAR => clear(master, host).await,
        action::HISTORY => history().await,
        _ => return reply(env, -1, "unsupported traffic action", vec![]),
    };
    match result {
        Ok(body) => reply(env, 0, "ok", body),
        Err(e) => reply(env, -1, &e.to_string(), vec![]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conn(app: &str, ip: &str, key: Option<u32>, bytes: Option<(u64, u64)>) -> RawConn {
        RawConn {
            app: app.into(),
            remote_ip: ip.into(),
            estats: key.map(|n| EstatsKey {
                local_ip: 1,
                local_port: 2,
                remote_ip: n,
                remote_port: 3,
            }),
            bytes,
        }
    }

    #[test]
    fn watch_values_are_clamped() {
        assert_eq!(normalize_watch(0, 0), (0, DEFAULT_TOP_N));
        assert_eq!(normalize_watch(1, 1), (MIN_INTERVAL_MS, 1));
        assert_eq!(normalize_watch(999_999, 999), (MAX_INTERVAL_MS, MAX_TOP_N));
        assert_eq!(normalize_watch(2000, 10), (2000, 10));
    }

    #[test]
    fn estats_are_accumulated_as_deltas() {
        let mut agg = Aggregator::default();
        let mut domains = HashMap::new();
        domains.insert("203.0.113.1".to_string(), "example.com".to_string());
        let first = agg.update(
            vec![conn("chrome.exe", "203.0.113.1", Some(1), Some((100, 50)))],
            &domains,
            10,
            0,
        );
        assert_eq!(first.total_in, 100);
        assert_eq!(first.total_out, 50);
        assert_eq!(first.apps[0].app, "chrome.exe");
        assert_eq!(first.sites[0].domain, "example.com");
        assert_eq!(first.connections, 1);
        // Second sample: cumulative counters grew; only the delta is added.
        let second = agg.update(
            vec![conn("chrome.exe", "203.0.113.1", Some(1), Some((160, 70)))],
            &domains,
            10,
            0,
        );
        assert_eq!(second.total_in, 160);
        assert_eq!(second.total_out, 70);
        // A vanished connection keeps the session total but drops its counter.
        let third = agg.update(vec![], &domains, 10, 0);
        assert_eq!(third.total_in, 160);
        assert_eq!(third.connections, 0);
    }

    #[test]
    fn top_n_and_unmapped_sites() {
        let mut agg = Aggregator::default();
        let rows = vec![
            conn("a.exe", "198.51.100.1", Some(1), Some((10, 0))),
            conn("b.exe", "198.51.100.2", Some(2), Some((100, 0))),
            conn("c.exe", "", None, None),
        ];
        let report = agg.update(rows, &HashMap::new(), 1, 2000);
        assert_eq!(report.apps.len(), 1);
        assert_eq!(report.apps[0].app, "b.exe");
        assert_eq!(report.sites.len(), 1);
        assert_eq!(report.sites[0].remote_ip, "198.51.100.2");
        assert_eq!(report.sites[0].domain, "");
        assert_eq!(report.total_in, 110);
        assert!(report.watching);
    }

    #[test]
    fn domain_map_records_last_resolution() {
        record_domain("203.0.113.9", "Example.COM");
        assert_eq!(
            domain_snapshot().get("203.0.113.9").map(String::as_str),
            Some("example.com")
        );
        domain_map().lock().unwrap().remove("203.0.113.9");
    }
}
