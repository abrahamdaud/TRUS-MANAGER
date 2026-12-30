//! TRUS MANAGER core.

pub mod collector;
pub mod error;
pub mod event;
pub mod open_files;
pub mod port;
pub mod process;
pub mod state;
pub mod tree;
pub mod util;
pub mod watcher;

pub use collector::{Capability, CollectorMsg, CollectorStatus, ReceiverCancel};
pub use error::{CoreError, Result};
pub use event::{
    Confidence, EventRing, EventSource, FileEvent, FileEventKind, FocusRateLimiter,
};
pub use open_files::{snapshot_as_events, snapshot_open_files, OpenFile};
pub use port::{
    collect_sockets, is_sensitive_port, refresh_ports, PortFilter, PortSort, PortTable, Proto,
    SocketInfo, SocketScope,
};
pub use process::{
    ProcessCollector, ProcessFilter, ProcessInfo, ProcessKind, ProcessSort, ProcessTable,
};
pub use state::{AppState, PanelFocus, ViewTab};
pub use tree::{DirNode, DirTree, NodeId, TreePanel};
pub use watcher::{start_watching, WatchHandle, WatchMsg};
