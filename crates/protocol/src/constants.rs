use teasup_common::Error;

/// Stable module identifiers (namespace = module string in Envelope).
pub mod module {
    pub const SYSTEM: &str = "system";
    pub const CAPTURE: &str = "capture";
    pub const INPUT: &str = "input";
    pub const CLIPBOARD: &str = "clipboard";
    pub const TERMINAL: &str = "terminal";
    pub const USB: &str = "usb";
    pub const NETWORK: &str = "network";
    pub const TRAFFIC: &str = "traffic";
    pub const POWER: &str = "power";
    pub const CHAT: &str = "chat";
    pub const DEMO: &str = "demo";
    pub const CLASSROOM: &str = "classroom";
    pub const DESKTOP: &str = "desktop";
    pub const FILES: &str = "files";
    pub const WINDOWS: &str = "windows";
    pub const DISCOVERY: &str = "discovery";
}

/// Stable action identifiers.
pub mod action {
    // system
    pub const PING: &str = "ping";
    pub const INFO: &str = "info";
    pub const SESSIONS: &str = "sessions";
    pub const HELLO: &str = "hello";
    pub const AUTH_OK: &str = "auth_ok";
    // capture
    pub const START: &str = "start";
    pub const STOP: &str = "stop";
    pub const UPDATE: &str = "update";
    pub const MONITORS: &str = "monitors";
    // input
    pub const LOCK: &str = "lock";
    pub const UNLOCK: &str = "unlock";
    pub const INJECT: &str = "inject";
    pub const STATE: &str = "state";
    // clipboard
    pub const SET: &str = "set";
    pub const GET: &str = "get";
    pub const SET_BLOCKED: &str = "set_blocked";
    pub const SYNC_CONFIG: &str = "sync_config";
    // terminal
    pub const OPEN: &str = "open";
    pub const ATTACH: &str = "attach";
    pub const WRITE: &str = "write";
    pub const RESIZE: &str = "resize";
    pub const CLOSE: &str = "close";
    pub const EXEC: &str = "exec";
    // usb
    pub const SET_BLOCKED_USB: &str = "set_blocked";
    pub const EJECT: &str = "eject";
    pub const STATUS: &str = "status";
    // network
    pub const BLOCK_INTERNET: &str = "block_internet";
    pub const SET_FILTER_MODE: &str = "set_filter_mode";
    pub const SET_APP_RULES: &str = "set_app_rules";
    pub const SET_DOMAIN_FILTER: &str = "set_domain_filter";
    pub const BLOCK_DOMAIN: &str = "block_domain";
    pub const UNBLOCK_DOMAIN: &str = "unblock_domain";
    pub const BLOCK_APP: &str = "block_app";
    pub const UNBLOCK_APP: &str = "unblock_app";
    // traffic
    pub const WATCH: &str = "watch";
    pub const SNAPSHOT: &str = "snapshot";
    pub const CLEAR: &str = "clear";
    pub const HISTORY: &str = "history";
    // power
    pub const REBOOT: &str = "reboot";
    pub const POWER_OFF: &str = "power_off";
    pub const LOGOFF: &str = "logoff";
    pub const LOCK_WORKSTATION: &str = "lock_workstation";
    // chat
    pub const SEND: &str = "send";
    pub const BROADCAST: &str = "broadcast";
    // demo
    pub const SHOW: &str = "show";
    pub const HIDE: &str = "hide";
    pub const PAUSE: &str = "pause";
    pub const RESUME: &str = "resume";
    pub const SWITCH_SOURCE: &str = "switch_source";
    pub const ANNOTATE: &str = "annotate";
    pub const CLEAR_ANNOTATIONS: &str = "clear_annotations";
    // classroom
    pub const REGISTER_PROMPT: &str = "register_prompt";
    pub const REGISTER_SUBMIT: &str = "register_submit";
    pub const SET_DISPLAY_NAME: &str = "set_display_name";
    pub const HELP_REQUEST: &str = "help_request";
    pub const HELP_CLEAR: &str = "help_clear";
    // desktop
    pub const LAUNCH_APP: &str = "launch_app";
    pub const OPEN_URL: &str = "open_url";
    pub const COBROWSE_APPLY: &str = "cobrowse_apply";
    pub const PRESETS: &str = "presets";
    // files
    pub const DISTRIBUTE: &str = "distribute";
    pub const COLLECT: &str = "collect";
    pub const CANCEL: &str = "cancel";
    pub const RETRY: &str = "retry";
    // windows
    pub const LIST: &str = "list";
    pub const KILL: &str = "kill";
    pub const GET_ICON: &str = "get_icon";
    pub const FOREGROUND: &str = "foreground";
    pub const FOREGROUND_CHANGED: &str = "foreground_changed";
    // ipc
    pub const SHUTDOWN: &str = "shutdown";
}

/// Marker types (doc-only guidance for callers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Module {
    System,
    Capture,
    Input,
    Clipboard,
    Terminal,
    Usb,
    Network,
    Traffic,
    Power,
    Chat,
    Demo,
    Classroom,
    Desktop,
    Files,
    Windows,
    Discovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Ping,
    Info,
    Start,
    Stop,
    Lock,
    Unlock,
    Inject,
    Set,
    Get,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProtocolError {
    TooLarge { len: usize, max: usize },
    Empty,
}

impl From<ProtocolError> for Error {
    fn from(e: ProtocolError) -> Self {
        Error::Protocol(match e {
            ProtocolError::TooLarge { len, max } => format!("frame too large: {len} > {max}"),
            ProtocolError::Empty => "empty frame".into(),
        })
    }
}
