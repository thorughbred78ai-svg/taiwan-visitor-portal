# AGENTS.md — taiwan-visitor-portal

Adoption template for hh-spec-v1 (canonical: taiwan-shared-crates/docs/UNIFIED-SPEC.md).
Creator: HHHuang. License: MIT.

- Additive changes only; original layout/operations of derived services stay.
- cannot_judge never means safe. No header logo; header/title/h1 must not
  contain 水務局/桃園市政府/桃園市.
- Local AI first; confidential data never escalates to cloud; high risk =
  human confirmation; AI output needs expert final judgement.
- Verify: python3 scripts/check_unified_spec.py . ; cargo test; cargo audit.
- Commit/push only after Frank confirms. Sequential low-parallel builds
  (>=85C pause/downshift, >=90C defer).
