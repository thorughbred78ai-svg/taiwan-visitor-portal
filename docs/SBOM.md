# SBOM / 軟體物料清單

Generate a CycloneDX SBOM from the locked dependency tree:

```sh
cargo install cargo-cyclonedx   # once
cargo cyclonedx --format json   # writes *.cdx.json next to each Cargo.toml
```

`Cargo.lock` is committed and CI builds with `--locked`, so the SBOM for a
given commit is reproducible. Regenerate and attach it to releases of
derived services.

## 繁體中文
以 `cargo cyclonedx` 從鎖定的依賴樹產生 CycloneDX SBOM；`Cargo.lock` 已進版控、
CI 以 `--locked` 建置，同一 commit 的 SBOM 可重現。衍生服務發版時重新產生並附上。
