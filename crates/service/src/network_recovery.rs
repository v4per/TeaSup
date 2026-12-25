//! Write-ahead recovery journal for network settings.
//!
//! The caller must persist a complete snapshot before making any OS changes.
//! A failed restore leaves the journal in place for a later retry.
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DnsConfiguration {
    Automatic,
    Static(Vec<String>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdapterDns {
    pub interface_guid: String,
    pub configuration: DnsConfiguration,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirewallProfile {
    pub profile: i32,
    pub enabled: bool,
    pub outbound_action: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkSnapshot {
    pub version: u32,
    #[serde(default)]
    pub generation: u64,
    pub adapters: Vec<AdapterDns>,
    pub firewall_profiles: Vec<FirewallProfile>,
    pub owned_rule_names: Vec<String>,
}

impl NetworkSnapshot {
    fn validate(&self) -> io::Result<()> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid recovery journal");
        if self.version != 1
            || self.adapters.len() > 256
            || self.firewall_profiles.len() != 3
            || self.owned_rule_names.len() > 2048
        {
            return Err(invalid());
        }
        for adapter in &self.adapters {
            uuid::Uuid::parse_str(&adapter.interface_guid).map_err(|_| invalid())?;
            if let DnsConfiguration::Static(servers) = &adapter.configuration {
                if servers.is_empty()
                    || servers.len() > 32
                    || servers
                        .iter()
                        .any(|server| server.parse::<std::net::Ipv4Addr>().is_err())
                {
                    return Err(invalid());
                }
            }
        }
        for id in [1, 2, 4] {
            if self
                .firewall_profiles
                .iter()
                .filter(|profile| profile.profile == id)
                .count()
                != 1
            {
                return Err(invalid());
            }
        }
        if self
            .firewall_profiles
            .iter()
            .any(|p| !matches!(p.profile, 1 | 2 | 4) || !matches!(p.outbound_action, 0 | 1))
            || self.owned_rule_names.iter().any(|name| {
                !name.starts_with("TeaSup-") || name.len() > 255 || name.chars().any(char::is_control)
            })
        {
            return Err(invalid());
        }
        Ok(())
    }
}

/// The backend must make each operation safe to retry after an interruption.
pub trait RestoreBackend {
    fn remove_owned_rule(&mut self, name: &str) -> io::Result<()>;
    fn restore_dns(&mut self, adapter: &AdapterDns) -> io::Result<()>;
    fn restore_firewall(&mut self, profile: &FirewallProfile) -> io::Result<()>;
}

/// This marker must live in storage writable only by the service and trusted
/// administrators. The journal and marker must not share an untrusted ACL.
pub trait ReplayGuard {
    fn pending_generation(&mut self) -> io::Result<Option<u64>>;
    fn mark_completed(&mut self, generation: u64) -> io::Result<()>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GenerationState {
    last: u64,
    pending: Option<u64>,
}

/// Durable generation marker. This type does not establish a trust boundary:
/// callers must supply a directory whose ACL and ancestors are already verified.
/// A deny-sharing handle serializes users of this store across processes.
pub struct GenerationStore {
    path: std::path::PathBuf,
    _lock: fs::File,
    state: GenerationState,
}

impl GenerationStore {
    /// Provision a fresh store explicitly; never reset an existing counter.
    pub fn initialize(trusted_directory: &Path) -> io::Result<()> {
        let _lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(trusted_directory.join("generation.lock"))?;
        if trusted_directory.join("network-recovery.dpapi").try_exists()? {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "journal already exists",
            ));
        }
        let plain = serde_json::to_vec(&GenerationState {
            last: 0,
            pending: None,
        })
        .map_err(io::Error::other)?;
        let protected = teasup_crypto::dpapi::protect(&plain).map_err(io::Error::other)?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(trusted_directory.join("generation.dpapi"))?;
        file.write_all(&protected)?;
        file.sync_all()
    }

    pub fn open(trusted_directory: &Path) -> io::Result<Self> {
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(0)
            .open(trusted_directory.join("generation.lock"))?;
        let path = trusted_directory.join("generation.dpapi");
        let state = {
            let bytes = fs::read(&path)?;
            {
                if bytes.len() > 4096 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "generation marker too large",
                    ));
                }
                let plain = teasup_crypto::dpapi::unprotect(&bytes).map_err(io::Error::other)?;
                let value: GenerationState = serde_json::from_slice(&plain).map_err(io::Error::other)?;
                if value
                    .pending
                    .is_some_and(|generation| generation == 0 || generation != value.last)
                {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "invalid pending generation",
                    ));
                }
                value
            }
        };
        Ok(Self {
            path,
            _lock: lock,
            state,
        })
    }

    fn persist(&mut self, next: GenerationState) -> io::Result<()> {
        let plain = serde_json::to_vec(&next).map_err(io::Error::other)?;
        let protected = teasup_crypto::dpapi::protect(&plain).map_err(io::Error::other)?;
        let temp = self
            .path
            .with_file_name(format!("generation-{}.tmp", uuid::Uuid::new_v4()));
        let result = (|| {
            let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)?;
            file.write_all(&protected)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &self.path)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result?;
        self.state = next;
        Ok(())
    }

    /// Reserve a new generation before creating the journal or changing the OS.
    pub fn begin(&mut self) -> io::Result<u64> {
        if self.state.pending.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "recovery already pending",
            ));
        }
        if self.path.with_file_name("network-recovery.dpapi").try_exists()? {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "journal already exists",
            ));
        }
        let generation = self
            .state
            .last
            .checked_add(1)
            .ok_or_else(|| io::Error::other("generation counter exhausted"))?;
        self.persist(GenerationState {
            last: generation,
            pending: Some(generation),
        })?;
        Ok(generation)
    }
}

impl ReplayGuard for GenerationStore {
    fn pending_generation(&mut self) -> io::Result<Option<u64>> {
        Ok(self.state.pending)
    }

    fn mark_completed(&mut self, generation: u64) -> io::Result<()> {
        if self.state.pending != Some(generation) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "unexpected generation",
            ));
        }
        self.persist(GenerationState {
            last: self.state.last,
            pending: None,
        })
    }
}

/// Windows operations are only invoked when a caller explicitly supplies the
/// adapter IDs and a validated recovery journal.
pub mod windows_backend {
    use super::*;
    use windows::core::{BSTR, GUID, PWSTR};
    use windows::Win32::Foundation::{VARIANT_FALSE, VARIANT_TRUE};
    use windows::Win32::NetworkManagement::IpHelper::{
        FreeInterfaceDnsSettings, GetInterfaceDnsSettings, SetInterfaceDnsSettings, DNS_INTERFACE_SETTINGS,
        DNS_INTERFACE_SETTINGS_VERSION1, DNS_SETTING_NAMESERVER,
    };
    use windows::Win32::NetworkManagement::WindowsFirewall::{
        INetFwPolicy2, NET_FW_ACTION, NET_FW_PROFILE_TYPE2,
    };
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
    };

    const POLICY_CLSID: GUID = GUID::from_u128(0xE2B3C97F_6AE1_41AC_817A_F6F92166D7DD);

    fn win_error(context: &str, error: impl std::fmt::Display) -> io::Error {
        io::Error::other(format!("{context}: {error}"))
    }

    fn guid(value: &str) -> io::Result<GUID> {
        uuid::Uuid::parse_str(value)
            .map(|id| GUID::from_u128(id.as_u128()))
            .map_err(|error| win_error("interface GUID", error))
    }

    fn with_firewall<T>(f: impl FnOnce(&INetFwPolicy2) -> io::Result<T>) -> io::Result<T> {
        unsafe {
            let hr = CoInitializeEx(None, COINIT_MULTITHREADED);
            if hr.is_err() {
                return Err(win_error("COM initialization", hr));
            }
            let result = CoCreateInstance::<_, INetFwPolicy2>(&POLICY_CLSID, None, CLSCTX_INPROC_SERVER)
                .map_err(|error| win_error("firewall policy", error))
                .and_then(|policy| f(&policy));
            CoUninitialize();
            result
        }
    }

    /// Read all three profile settings before changing any firewall policy.
    pub fn snapshot_firewall() -> io::Result<Vec<FirewallProfile>> {
        with_firewall(|policy| {
            [1, 2, 4]
                .into_iter()
                .map(|profile| unsafe {
                    let id = NET_FW_PROFILE_TYPE2(profile);
                    Ok(FirewallProfile {
                        profile,
                        enabled: policy
                            .get_FirewallEnabled(id)
                            .map_err(|e| win_error("firewall enabled", e))?
                            .0
                            != 0,
                        outbound_action: policy
                            .get_DefaultOutboundAction(id)
                            .map_err(|e| win_error("firewall action", e))?
                            .0,
                    })
                })
                .collect()
        })
    }

    /// Do not remove or replace a pre-existing rule with the same name.
    pub fn ensure_rules_absent(names: &[String]) -> io::Result<()> {
        with_firewall(|policy| unsafe {
            let rules = policy
                .Rules()
                .map_err(|error| win_error("firewall rules", error))?;
            for name in names {
                match rules.Item(&BSTR::from(name.as_str())) {
                    Ok(_) => {
                        return Err(io::Error::new(
                            io::ErrorKind::AlreadyExists,
                            format!("firewall rule already exists: {name}"),
                        ))
                    }
                    Err(error) if error.code().0 as u32 == 0x8007_0002 => {}
                    Err(error) => return Err(win_error("check firewall rule", error)),
                }
            }
            Ok(())
        })
    }

    /// Read the configured adapter IPv4 DNS, rather than effective DHCP servers.
    /// Profile-specific settings are rejected until they can be restored.
    pub fn snapshot_dns(interface_guid: &str) -> io::Result<AdapterDns> {
        let id = guid(interface_guid)?;
        unsafe {
            let mut settings = DNS_INTERFACE_SETTINGS {
                Version: DNS_INTERFACE_SETTINGS_VERSION1,
                ..Default::default()
            };
            let status = GetInterfaceDnsSettings(id, &mut settings);
            if status.0 != 0 {
                return Err(win_error("GetInterfaceDnsSettings", status.0));
            }
            let parse = || -> io::Result<DnsConfiguration> {
                if !settings.ProfileNameServer.is_null()
                    && !settings
                        .ProfileNameServer
                        .to_string()
                        .map_err(|e| win_error("profile DNS", e))?
                        .is_empty()
                {
                    return Err(io::Error::other("profile-specific DNS is not yet supported"));
                }
                let raw = if settings.NameServer.is_null() {
                    String::new()
                } else {
                    settings
                        .NameServer
                        .to_string()
                        .map_err(|e| win_error("adapter DNS", e))?
                };
                let servers: Vec<String> = raw
                    .split([',', ' '])
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                Ok(if servers.is_empty() {
                    DnsConfiguration::Automatic
                } else {
                    DnsConfiguration::Static(servers)
                })
            };
            let configuration = parse();
            FreeInterfaceDnsSettings(&mut settings);
            Ok(AdapterDns {
                interface_guid: interface_guid.to_owned(),
                configuration: configuration?,
            })
        }
    }

    pub struct WindowsRestore;

    impl RestoreBackend for WindowsRestore {
        fn remove_owned_rule(&mut self, name: &str) -> io::Result<()> {
            with_firewall(|policy| unsafe {
                let rules = policy.Rules().map_err(|e| win_error("firewall rules", e))?;
                match rules.Remove(&BSTR::from(name)) {
                    Ok(()) => Ok(()),
                    Err(error) if error.code().0 as u32 == 0x8007_0002 => Ok(()),
                    Err(error) => Err(win_error("remove firewall rule", error)),
                }
            })
        }

        fn restore_dns(&mut self, adapter: &AdapterDns) -> io::Result<()> {
            let id = guid(&adapter.interface_guid)?;
            let names = match &adapter.configuration {
                DnsConfiguration::Automatic => String::new(),
                DnsConfiguration::Static(servers) => servers.join(","),
            };
            let mut wide: Vec<u16> = names.encode_utf16().chain(std::iter::once(0)).collect();
            let settings = DNS_INTERFACE_SETTINGS {
                Version: DNS_INTERFACE_SETTINGS_VERSION1,
                Flags: DNS_SETTING_NAMESERVER as u64,
                NameServer: PWSTR(wide.as_mut_ptr()),
                ..Default::default()
            };
            let status = unsafe { SetInterfaceDnsSettings(id, &settings) };
            if status.0 != 0 {
                return Err(win_error("SetInterfaceDnsSettings", status.0));
            }
            Ok(())
        }

        fn restore_firewall(&mut self, profile: &FirewallProfile) -> io::Result<()> {
            with_firewall(|policy| unsafe {
                let id = NET_FW_PROFILE_TYPE2(profile.profile);
                policy
                    .put_DefaultOutboundAction(id, NET_FW_ACTION(profile.outbound_action))
                    .map_err(|e| win_error("restore firewall action", e))?;
                policy
                    .put_FirewallEnabled(
                        id,
                        if profile.enabled {
                            VARIANT_TRUE
                        } else {
                            VARIANT_FALSE
                        },
                    )
                    .map_err(|e| win_error("restore firewall enabled", e))
            })
        }
    }
}

/// Refuses to replace an unfinished recovery journal.
pub fn prepare(path: &Path, snapshot: &NetworkSnapshot) -> io::Result<()> {
    snapshot.validate()?;
    let plain = serde_json::to_vec(snapshot).map_err(io::Error::other)?;
    let bytes = teasup_crypto::dpapi::protect(&plain).map_err(io::Error::other)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    if let Err(error) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(())
}

/// Restore every entry even when one fails, retaining the journal on failure.
fn read_snapshot(path: &Path) -> io::Result<NetworkSnapshot> {
    let bytes = fs::read(path)?;
    if bytes.len() > 1024 * 1024 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "recovery journal too large",
        ));
    }
    let plain = teasup_crypto::dpapi::unprotect(&bytes).map_err(io::Error::other)?;
    let snapshot: NetworkSnapshot = serde_json::from_slice(&plain).map_err(io::Error::other)?;
    snapshot.validate()?;
    Ok(snapshot)
}

fn restore_snapshot(snapshot: &NetworkSnapshot, backend: &mut impl RestoreBackend) -> io::Result<()> {
    let mut first_error = None;
    for rule in &snapshot.owned_rule_names {
        if let Err(error) = backend.remove_owned_rule(rule) {
            first_error.get_or_insert(error);
        }
    }
    for adapter in &snapshot.adapters {
        if let Err(error) = backend.restore_dns(adapter) {
            first_error.get_or_insert(error);
        }
    }
    for profile in &snapshot.firewall_profiles {
        if let Err(error) = backend.restore_firewall(profile) {
            first_error.get_or_insert(error);
        }
    }
    if let Some(error) = first_error {
        return Err(error);
    }
    Ok(())
}

pub fn restore(path: &Path, backend: &mut impl RestoreBackend) -> io::Result<()> {
    let snapshot = read_snapshot(path)?;
    restore_snapshot(&snapshot, backend)?;
    fs::remove_file(path)
}

/// A completed or mismatched generation is never executed, even if a valid
/// DPAPI blob is replayed. A failed operation retains its pending marker.
pub fn restore_guarded(
    path: &Path,
    backend: &mut impl RestoreBackend,
    guard: &mut impl ReplayGuard,
) -> io::Result<()> {
    let snapshot = read_snapshot(path)?;
    if snapshot.generation == 0 || guard.pending_generation()? != Some(snapshot.generation) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "replayed or unexpected journal",
        ));
    }
    restore_snapshot(&snapshot, backend)?;
    guard.mark_completed(snapshot.generation)?;
    fs::remove_file(path)
}

/// Reconcile the protected marker and journal before the service starts.
pub fn recover_guarded_if_pending(
    path: &Path,
    backend: &mut impl RestoreBackend,
    guard: &mut impl ReplayGuard,
) -> io::Result<()> {
    let pending = guard.pending_generation()?;
    let exists = path.try_exists()?;
    match (pending, exists) {
        (None, false) => Ok(()),
        (Some(_), true) => restore_guarded(path, backend, guard),
        (None, true) => Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "unexpected recovery journal",
        )),
        (Some(_), false) => Err(io::Error::new(
            io::ErrorKind::NotFound,
            "pending recovery journal is missing",
        )),
    }
}

/// Retry an unfinished journal at startup. Missing journal is a normal case.
pub fn recover_if_present(path: &Path, backend: &mut impl RestoreBackend) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(metadata) if !metadata.file_type().is_file() || metadata.file_type().is_symlink() => Err(
            io::Error::new(io::ErrorKind::InvalidData, "invalid recovery journal file"),
        ),
        Ok(_) => restore(path, backend),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        operations: Vec<String>,
        fail_dns: bool,
    }

    struct MockGuard(Option<u64>);

    impl ReplayGuard for MockGuard {
        fn pending_generation(&mut self) -> io::Result<Option<u64>> {
            Ok(self.0)
        }
        fn mark_completed(&mut self, generation: u64) -> io::Result<()> {
            if self.0 != Some(generation) {
                return Err(io::Error::other("unexpected generation"));
            }
            self.0 = None;
            Ok(())
        }
    }

    impl RestoreBackend for Mock {
        fn remove_owned_rule(&mut self, name: &str) -> io::Result<()> {
            self.operations.push(format!("rule:{name}"));
            Ok(())
        }
        fn restore_dns(&mut self, adapter: &AdapterDns) -> io::Result<()> {
            self.operations.push(format!("dns:{}", adapter.interface_guid));
            if self.fail_dns {
                return Err(io::Error::other("adapter unavailable"));
            }
            Ok(())
        }
        fn restore_firewall(&mut self, profile: &FirewallProfile) -> io::Result<()> {
            self.operations.push(format!("firewall:{}", profile.profile));
            Ok(())
        }
    }

    fn snapshot() -> NetworkSnapshot {
        NetworkSnapshot {
            version: 1,
            generation: 1,
            adapters: vec![
                AdapterDns {
                    interface_guid: "00000000-0000-0000-0000-000000000001".into(),
                    configuration: DnsConfiguration::Automatic,
                },
                AdapterDns {
                    interface_guid: "00000000-0000-0000-0000-000000000002".into(),
                    configuration: DnsConfiguration::Static(vec!["192.0.2.1".into()]),
                },
            ],
            firewall_profiles: [1, 2, 4]
                .into_iter()
                .map(|profile| FirewallProfile {
                    profile,
                    enabled: false,
                    outbound_action: 0,
                })
                .collect(),
            owned_rule_names: vec!["TeaSup-test".into()],
        }
    }

    #[test]
    fn successive_generations_restore_original_dns_and_firewall() {
        struct Machine(NetworkSnapshot);
        impl RestoreBackend for Machine {
            fn remove_owned_rule(&mut self, name: &str) -> io::Result<()> {
                self.0.owned_rule_names.retain(|rule| rule != name);
                Ok(())
            }
            fn restore_dns(&mut self, adapter: &AdapterDns) -> io::Result<()> {
                let entry = self
                    .0
                    .adapters
                    .iter_mut()
                    .find(|a| a.interface_guid == adapter.interface_guid)
                    .unwrap();
                *entry = adapter.clone();
                Ok(())
            }
            fn restore_firewall(&mut self, profile: &FirewallProfile) -> io::Result<()> {
                let entry = self
                    .0
                    .firewall_profiles
                    .iter_mut()
                    .find(|p| p.profile == profile.profile)
                    .unwrap();
                *entry = profile.clone();
                Ok(())
            }
        }
        let dir = std::env::temp_dir().join(format!("teasup-cycle-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        GenerationStore::initialize(&dir).unwrap();
        let mut store = GenerationStore::open(&dir).unwrap();
        let path = dir.join("network-recovery.dpapi");
        let mut original = snapshot();
        original.owned_rule_names.clear();
        original.firewall_profiles[0].enabled = true;
        let mut machine = Machine(original.clone());
        for rule in ["TeaSup-first", "TeaSup-second"] {
            let mut journal = machine.0.clone();
            journal.generation = store.begin().unwrap();
            journal.owned_rule_names = vec![rule.into()];
            prepare(&path, &journal).unwrap();
            machine.0.owned_rule_names.push(rule.into());
            for adapter in &mut machine.0.adapters {
                adapter.configuration = DnsConfiguration::Static(vec!["127.0.0.1".into()]);
            }
            for profile in &mut machine.0.firewall_profiles {
                profile.enabled = true;
                profile.outbound_action = 1;
            }
            restore_guarded(&path, &mut machine, &mut store).unwrap();
            assert_eq!(machine.0, original);
            assert!(!path.exists());
        }
        drop(store);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn failed_restore_preserves_journal_and_retries_every_entry() {
        let dir = std::env::temp_dir().join(format!("teasup-recovery-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("recovery.json");
        let original = snapshot();
        prepare(&path, &original).unwrap();
        assert_eq!(
            prepare(&path, &original).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let mut backend = Mock {
            fail_dns: true,
            ..Default::default()
        };
        assert!(restore(&path, &mut backend).is_err());
        assert!(path.exists());
        assert!(backend.operations.contains(&"firewall:1".to_string()));
        assert_eq!(
            serde_json::from_slice::<NetworkSnapshot>(
                &teasup_crypto::dpapi::unprotect(&fs::read(&path).unwrap()).unwrap()
            )
            .unwrap(),
            original
        );
        backend.fail_dns = false;
        restore(&path, &mut backend).unwrap();
        assert!(!path.exists());
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn invalid_journal_never_applies_or_deletes_anything() {
        let dir = std::env::temp_dir().join(format!("teasup-recovery-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("recovery.json");
        fs::write(&path, b"broken").unwrap();
        let mut backend = Mock::default();
        assert!(restore(&path, &mut backend).is_err());
        assert!(backend.operations.is_empty());
        assert!(path.exists());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn startup_recovers_pending_journal_and_noops_when_missing() {
        let dir = std::env::temp_dir().join(format!("teasup-recovery-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("recovery.dpapi");
        let mut backend = Mock::default();
        recover_if_present(&path, &mut backend).unwrap();
        assert!(backend.operations.is_empty());
        prepare(&path, &snapshot()).unwrap();
        recover_if_present(&path, &mut backend).unwrap();
        assert!(!path.exists());
        assert_eq!(backend.operations.len(), 6);
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn completed_journal_cannot_be_replayed() {
        let dir = std::env::temp_dir().join(format!("teasup-replay-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("recovery.dpapi");
        prepare(&path, &snapshot()).unwrap();
        let copy = fs::read(&path).unwrap();
        let mut backend = Mock::default();
        let mut guard = MockGuard(Some(1));
        restore_guarded(&path, &mut backend, &mut guard).unwrap();
        assert_eq!(guard.0, None);
        fs::write(&path, copy).unwrap();
        backend.operations.clear();
        assert_eq!(
            restore_guarded(&path, &mut backend, &mut guard)
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        assert!(backend.operations.is_empty());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn failed_guarded_recovery_keeps_pending_generation() {
        let dir = std::env::temp_dir().join(format!("teasup-replay-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("recovery.dpapi");
        prepare(&path, &snapshot()).unwrap();
        let mut backend = Mock {
            fail_dns: true,
            ..Default::default()
        };
        let mut guard = MockGuard(Some(1));
        assert!(restore_guarded(&path, &mut backend, &mut guard).is_err());
        assert_eq!(guard.0, Some(1));
        assert!(path.exists());
        backend.fail_dns = false;
        restore_guarded(&path, &mut backend, &mut guard).unwrap();
        assert_eq!(guard.0, None);
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn persisted_generation_survives_restart_and_rejects_replayed_journal() {
        let dir = std::env::temp_dir().join(format!("teasup-store-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        assert!(GenerationStore::open(&dir).is_err());
        GenerationStore::initialize(&dir).unwrap();
        assert!(GenerationStore::initialize(&dir).is_err());
        let path = dir.join("network-recovery.dpapi");
        let mut store = GenerationStore::open(&dir).unwrap();
        let generation = store.begin().unwrap();
        assert!(GenerationStore::open(&dir).is_err());
        let mut journal = snapshot();
        journal.generation = generation;
        prepare(&path, &journal).unwrap();
        let replay = fs::read(&path).unwrap();
        drop(store);

        let mut store = GenerationStore::open(&dir).unwrap();
        let mut backend = Mock::default();
        recover_guarded_if_pending(&path, &mut backend, &mut store).unwrap();
        drop(store);
        fs::write(&path, replay).unwrap();
        let mut store = GenerationStore::open(&dir).unwrap();
        backend.operations.clear();
        assert!(restore_guarded(&path, &mut backend, &mut store).is_err());
        assert!(backend.operations.is_empty());
        assert!(store.begin().is_err());
        fs::remove_file(&path).unwrap();
        assert_eq!(store.begin().unwrap(), generation + 1);
        drop(store);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn startup_rejects_missing_or_unexpected_journal() {
        let dir = std::env::temp_dir().join(format!("teasup-startup-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("network-recovery.dpapi");
        let mut backend = Mock::default();
        let mut guard = MockGuard(Some(1));
        assert_eq!(
            recover_guarded_if_pending(&path, &mut backend, &mut guard)
                .unwrap_err()
                .kind(),
            io::ErrorKind::NotFound
        );
        assert!(backend.operations.is_empty());
        prepare(&path, &snapshot()).unwrap();
        guard.0 = None;
        assert_eq!(
            recover_guarded_if_pending(&path, &mut backend, &mut guard)
                .unwrap_err()
                .kind(),
            io::ErrorKind::PermissionDenied
        );
        assert!(backend.operations.is_empty());
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
