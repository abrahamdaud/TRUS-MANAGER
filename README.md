# TRUS MANAGER (TreeWatch RS)

Real-time system monitor and task manager for **Windows 10/11** and **Linux**.

Single TUI dashboard with tabs: Overview, Processes, Ports, Files, Storage, Errors, Timeline.

## Status (Phase 0–5)

- Lazy dual-panel directory tree
- File events layer A (`notify`) + follow mode
- Processes (sysinfo): sort, filter, detail
- Ports TCP/UDP (Linux `/proc/net/*` + inode→PID)
- File events layer B: fanotify (Linux, needs CAP_SYS_ADMIN) + ETW stub (Windows)
- Open-file snapshot, collector status in header

## Build

```bash
cargo build -p trus-cli --release
./target/release/trus --single /tmp
```

Binary name: `trus` · Program: **TRUS MANAGER**

## License

MIT OR Apache-2.0
