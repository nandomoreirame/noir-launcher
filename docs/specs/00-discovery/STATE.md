---
phase: discovery-complete
started_at: 2026-12-11
updated_at: 2026-12-11
project: noir-launcher
product_name: noir-launcher
depth: compact
---

# Discovery State

Strategic documents approved at Checkpoint 2 (scope and risks). Grilling skipped (Compact).

## Decisions

- Public open-source repository on GitHub. All documentation, code, comments, identifiers and commits are in English. Chat stays pt-BR.
- Rust, GTK4 and `gtk4-layer-shell`; Terminal Noir (Noir variant) theme.
- POC code migrates into this project; the hub `pocs/noir-launcher` copy is archived by the author.
- MVP is F1 to F4; submenus and daemon mode are P1.
- Done: the five POC criteria measured, plus 14 days of use without Vicinae. Kill: cold open above ~150 ms, or Vicinae still needed after 2 weeks.

## Blockers and Risks

- Cold open under 50 ms is unmeasured (RISK-001).
- Layer-shell behavior on Umbriel/niri must be confirmed on the real shortcut (RISK-002).

## Update 2026-12-11

PRD.md and DESIGN.md (status: draft) added in "complete what is missing" mode. BRIEF, MVP-SCOPE and PRODUCT were left untouched. LANDING-PAGE-SPEC skipped (no landing page).

## Update 2026-12-11 (after cold-open measurement)

- Cold open measured at 261 ms median; H1 refuted. Resident daemon (F6) adopted as P0, INV4 rewritten.
- F8 (backdrop with light blur, P1) documented in PRD, MVP-SCOPE and DESIGN; RISK-005 added.
- Workflow changed from /rpi to /dev for every stage.
