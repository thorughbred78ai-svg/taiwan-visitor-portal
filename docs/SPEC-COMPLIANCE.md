# Spec compliance — taiwan-visitor-portal

- Spec: `hh-spec-v2 (v1 accepted)` (canonical: taiwan-shared-crates/docs/UNIFIED-SPEC.md)
- Kind: web-rust (adoption template for the 56-repo suite)
- Implemented: hh-theme-v1 day/night, hh-i18n-v1 six-language (partial,
  labelled), hh-ai-v1 status card + start/stop gate, >=85C/>=90C guards,
  evidence labels, header rules, spec-check CI.
- Verify: `python3 scripts/check_unified_spec.py .`
- Limits: derived services must re-check applicability (GIS tiles,
  PMTiles, offline) and record exceptions; screen confirmation pending.
Creator: HHHuang. License: MIT.
- v2: international-first mapping, deploy_check.py, migration window (new items WARN).
- A11y target: WCAG 2.2 AA (documented target, not a conformance claim).


## Portal
Adopts hh-spec unified template (theme/i18n/AI card/evidence/deploy+verify scripts). Security-first deviations: no submission endpoint, no personal-data storage.

## hh-spec-v5 personal data protection (hh-pii-v1)
- Adopted 2026-12-31 fleet revamp: `docs/PERSONAL-DATA-PROTECTION.md`, `scripts/check_pii.py`, checker `pii:*` items, verify gate pii-scan step.
- Zero-trust API, rate limit + cumulative anomaly detection, DLP egress scan/redact, data inventory in `docs/PRIVACY.md`; unknown = `cannot_judge`. See PERSONAL-DATA-PROTECTION.md for the full checklist and honest limits.
- VPN/private-network access (hh-vpn-v1): WireGuard mesh/Tailscale, tailnet ACL least privilege, no public exposure, VPN != authorization; see docs/PERSONAL-DATA-PROTECTION.md.
