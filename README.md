# TRUS MANAGER (TreeWatch RS)

**Satu dashboard TUI** untuk memantau proses, port, file, storage, dan error sistem — Windows 10/11 & Linux.

| | |
|---|---|
| **Program** | TRUS MANAGER |
| **Binary** | `trus` |
| **Repo** | https://github.com/abrahamdaud/TRUS-MANAGER |
| **Bahasa** | Rust (edition 2021) |
| **Lisensi** | MIT OR Apache-2.0 |

## Fitur

1. **Pohon direktori** dual-panel, lazy load, follow mode
2. **Event file** lapisan A (`notify`) + B (fanotify Linux / kerangka ETW Windows) + PID bila privilege cukup
3. **Proses** — CPU, memori, filter, sort
4. **Port TCP/UDP** + pemilik (Linux `/proc`)
5. **Storage** — volume, % penuh
6. **Error sistem** — journald / dmesg + penjelasan (bukan auto-fix)
7. **Alert** ringan (disk, CPU, port listen baru, log critical)
8. **Ekspor** JSON / CSV (`e` di TUI atau `--headless`)

## Build

```bash
git clone https://github.com/abrahamdaud/TRUS-MANAGER.git
cd TRUS-MANAGER
cargo build -p trus-cli --release
./target/release/trus --single /tmp
```

Butuh **Rust ≥ 1.75**.

## CLI

```bash
trus
trus --single /home/user
trus --headless --export-json snap.json --export-csv procs.csv
sudo trus --single /tmp
```

## Keys

| Key | Aksi |
|-----|------|
| `1`–`7` | Ganti tab |
| `j`/`k` | Navigasi |
| `e` | Ekspor snapshot JSON+CSV |
| `R` | Refresh tab |
| `q` | Keluar |

## Privilege

Tanpa privilege tinggi program **tetap jalan**; fitur dilabeli TERBATAS.

## License

MIT OR Apache-2.0
