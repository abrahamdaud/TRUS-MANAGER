# TRUS MANAGER (TreeWatch RS)

Real-time system monitor and task manager for **Windows 10/11** and **Linux**.

Single TUI dashboard with tabs: Overview, Processes, Ports, Files, Storage, Errors, Timeline.

## Repository

- **GitHub:** https://github.com/abrahamdaud/TRUS-MANAGER
- Program name: **TRUS MANAGER** · binary: `trus`

## Status (Phase 0–5)

- Lazy dual-panel directory tree
- File events layer A (`notify`) + follow mode
- Processes (sysinfo): sort, filter, detail
- Ports TCP/UDP (Linux `/proc/net/*` + inode→PID)
- File events layer B: fanotify (Linux, needs CAP_SYS_ADMIN) + ETW stub (Windows)
- Open-file snapshot, collector status in header

## Build

```bash
git clone https://github.com/abrahamdaud/TRUS-MANAGER.git
cd TRUS-MANAGER
cargo build -p trus-cli --release
./target/release/trus --single /tmp
```

## License

MIT OR Apache-2.0
