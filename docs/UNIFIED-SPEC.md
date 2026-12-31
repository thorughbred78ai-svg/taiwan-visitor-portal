# Unified spec

Canonical: taiwan-shared-crates/docs/UNIFIED-SPEC.md (hh-spec-v2, international rules first: OpenSSF/SLSA/SPDX/OGC/WCAG 2.2 AA/SemVer). v1 markers accepted. Deploy: build low-parallel -> restart -> `scripts/deploy_check.py` -> screenshot. Creator: HHHuang. MIT.

## hh-spec-v3 — verification gate, vulnerability scan, low-cost analysis/visual (2026-12-31)

Frank directive: next version bundles verification into every revamp, adopts
the low-cost strengths of AquaScope (analysis), Mini Taiwan (visual),
tileserver-rs / fastgeoapi (serve OGC/PMTiles/GeoParquet in place) and
deck.gl/Cesium only where GPU/3D is truly needed. Anti-churn still applies:
v1/v2 markers accepted, repos migrate at their next revamp, v3-only gaps are
WARN during the migration window — no flag-day rewrite of 56 repos.

1. **Verification gate** `scripts/verify_project.py` (sequential, stdlib,
   per-step timeouts, CPU guard pause >=85C / abort >=90C, unreadable =
   cannot_judge): spec-check -> secret-pattern scan (values never printed)
   -> RustSec `cargo audit` (offline DB, stale labelled) -> optional
   `cargo test` (CARGO_BUILD_JOBS=2) -> optional `deploy_check.py --port`
   (binary freshness + socket + health). After visible changes also:
   Playwright computed-style day/night check + real screenshot, never
   fabricated. A revamp is not done until the gate passes or each FAIL is
   recorded as an explicit exception.
2. **Vulnerability scan**: RustSec + Dependabot (Renovate stays disabled),
   OpenSSF Scorecard, SPDX SBOM, SLSA/cosign on release without claiming
   unmet levels; secret scan before every commit/push.
3. **Analysis (low cost)**: unified collector/schema, evidence labels
   (observed/satellite/model/registry/statistics/mixed/cannot_judge),
   reproducible pipelines only on real data; missing source = cannot_judge.
4. **Visual (low cost)**: situation-dashboard convergence, MapLibre +
   PMTiles/GeoParquet served in place (no second copy, no tile server to
   operate), inline SVG/canvas sparklines by default, no CDN, no heavy
   dependencies; deck.gl/Cesium lazy-loaded only for proven GPU/3D need.
5. **AI default**: local `qwen3.5:0.8b` with `think:false`, concurrency 1,
   in every tier (busy only tightens timeout and turns cloud off);
   confidence <0.80 or complex may consider cloud; confidential/personal/
   unknown never escalates; >=85C cloud off, >=90C defer; `qwen3.5:2b`
   only by explicit operator choice for a named task.
