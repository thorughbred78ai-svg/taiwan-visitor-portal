# Build / 建置

```sh
cargo build --release --locked   # binary: target/release/taiwan-visitor-portal
cargo test --workspace --locked              # workspace tests (service-core + skeleton)
cargo fmt --check && cargo clippy --all-targets -- -D warnings
```

- Rust stable, edition 2021. CI matrix: Linux/macOS/Windows × stable + beta (fmt/clippy on Linux).
- mimalloc is on by default (`--no-default-features` to disable). At runtime set
  `MIMALLOC_PURGE_DELAY=0` (and optionally `MIMALLOC_ARENA_EAGER_COMMIT=0`) so idle
  RSS actually returns to the OS — critical for the socket-activation pattern.
- Release profile: `panic=abort`, fat LTO, stripped. Because panic aborts, code must
  handle bind/runtime errors gracefully (exit 1 + message), never `unwrap` on I/O paths.
- systemd: copy `systemd/*.socket` + `systemd/*.service` to `~/.config/systemd/user/`,
  adjust paths/port, then `systemctl --user enable --now <name>.socket`.
  Test-launching the binary while its `.socket` holds the port will fail to bind —
  use the running service (`curl http://127.0.0.1:8939/healthz`) instead.
- Releases: release-plz opens version/changelog PRs from conventional commits
  (`.github/workflows/release-plz.yml`); merging publishes. See `release-plz.toml`.

## 繁體中文
- Rust stable、edition 2021。CI matrix：Linux/macOS/Windows × stable＋beta（fmt/clippy 在 Linux）。
- mimalloc 預設啟用（`--no-default-features` 停用）。執行時設 `MIMALLOC_PURGE_DELAY=0`，
  閒置 RSS 才會真的還給 OS——socket activation 模式的關鍵。
- Release 為 `panic=abort`＋fat LTO＋strip。因 panic 會 abort，I/O 路徑必須優雅處理錯誤
  （exit 1＋訊息），不可 `unwrap`。
- systemd：把 `systemd/` 兩個 unit 複製到 `~/.config/systemd/user/`、改路徑與埠後啟用 `.socket`。
  `.socket` 佔用埠時直接啟動 binary 會綁定失敗——改用已運行的服務測試。
