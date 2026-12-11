---
project: noir-launcher
generated_at: 2026-12-11
current_sprint: 1
completed_features: []
total_sprints: 5
source_docs:
  - docs/BRIEF.md
  - docs/PRD.md
  - docs/MVP-SCOPE.md
  - docs/PRODUCT.md
  - docs/DESIGN.md
---

# Roadmap: noir-launcher

## Overview

The author needs a fast launcher for apps, quick math and dotfiles scripts, but Vicinae carries an extension ecosystem and a daemon that go unused. noir-launcher is one small Rust binary (GTK4 and `gtk4-layer-shell`) that opens a centered input on niri, searches `.desktop` apps, evaluates math inline and runs scripts annotated with `# @launcher.*` headers. The MVP hypothesis: a small purpose-built binary replaces Vicinae for these three jobs, opening in under 50 ms. The POC already covers F1 to F4 in raw form, so the early sprints harden and measure instead of building from scratch.

<!-- roadmap:progress:start -->
## Progresso e prazo

Atualizado em 11/12/2026 por `/roadmap`. Não edite entre os marcadores: o próximo `/roadmap` reescreve este bloco.

### Velocidade medida

| Janela | Planos fechados | Pontos de esforço | Pontos por dia corrido | Commits | Dias com commit | Linhas de código |
|---|---|---|---|---|---|---|
| 7 dias | 0 | 0 | 0.00 | 3 | 1 | 1321 |
| 14 dias | 0 | 0 | 0.00 | 3 | 1 | 1321 |
| 28 dias | 0 | 0 | 0.00 | 3 | 1 | 1321 |
| Total | 0 | 0 | 0.00 | 3 | 1 | 1321 |

Ainda sem planos concluídos no histórico: não há como estimar a velocidade. Feche um plano (`Status: done`) e rode `/roadmap` de novo.

### Grafo de dependências

**Caminho crítico (1 pontos):** `cold-open-baseline`

**Pode começar agora:** `cold-open-baseline`, `centered-input`, `inline-calculator`, `backdrop-blur`, `public-release`, `desktop-app-search`, `dotfiles-scripts`, `category-submenus`, `daemon-mode`, `usage-ranking`

A coluna "Depends on" do Feature Index gera o diagrama. Linhas concluídas não aparecem.

```mermaid
flowchart LR
  subgraph Cold["Cold"]
    cold_open_baseline["cold-open-baseline<br/>1 pts"]
  end
  subgraph Centered["Centered"]
    centered_input["centered-input<br/>1 pts"]
  end
  subgraph Inline["Inline"]
    inline_calculator["inline-calculator<br/>1 pts"]
  end
  subgraph Backdrop["Backdrop"]
    backdrop_blur["backdrop-blur<br/>1 pts"]
  end
  subgraph Public["Public"]
    public_release["public-release<br/>1 pts"]
  end
  subgraph Desktop["Desktop"]
    desktop_app_search["desktop-app-search<br/>1 pts"]
  end
  subgraph Dotfiles["Dotfiles"]
    dotfiles_scripts["dotfiles-scripts<br/>1 pts"]
  end
  subgraph Category["Category"]
    category_submenus["category-submenus<br/>1 pts"]
  end
  subgraph Daemon["Daemon"]
    daemon_mode["daemon-mode<br/>1 pts"]
  end
  subgraph Usage["Usage"]
    usage_ranking["usage-ranking<br/>1 pts"]
  end
  classDef critical stroke:#e5484d,stroke-width:3px
  class cold_open_baseline critical
```

<!-- roadmap:progress:end -->

## Sprint Table

| Sprint | Slug | Goal | Features | Depends on | Done criteria |
|--------|------|------|----------|------------|---------------|
| 1 | cold-open-baseline | Measure cold open of the POC and confirm layer-shell on the real niri shortcut | cold-open-baseline (F1) | none | DONE 2026-12-11: median 261 ms recorded in MVP-SCOPE (M1); `Mod+D` bound to the dev build; H1 refuted, so F6 (daemon) became P0 |
| 2 | core-launcher | Harden open, type, pick and close, with the window resident | centered-input (F1), desktop-app-search (F2), daemon-mode (F6) | sprint-1 | F1.1 to F1.5 and F2.1 to F2.4 covered by tests; hidden `.desktop` entries never listed; F6.1 and F6.2 work; shortcut-to-visible time measured and recorded; `GSK_RENDERER=cairo` evaluated; fmt and clippy clean |
| 3 | calculator-and-scripts | Deliver the two remaining MVP jobs and the differentiator | inline-calculator (F3), dotfiles-scripts (F4) | sprint-2 | `2+2*10` shows 22 and copies it; symlink outside scripts directory rejected (EC-005); 10 scripts annotated and launching (M2); Q3 and Q4 resolved |
| 4 | backdrop-and-browsing | Visual polish and category navigation without hurting cold open | backdrop-blur (F8), category-submenus (F5) | sprint-3 | F8 measured with and without backdrop, with a transparency fallback if blur looks wrong; F5 works |
| 5 | release-and-trial | Publish the repository and meet the Definition of Done | public-release | sprint-4 | Public repo with README, LICENSE and security note; CI runs test, clippy and fmt; Q1 (license) resolved; 14 days without opening Vicinae (M3) |

## Feature Index

Each feature below becomes a future `/dev plan <slug>` run. Rows are sorted by sprint, then by Order (execution order inside the sprint).

| Slug | PRD ID | Priority | Sprint | Description | Order |
|------|--------|----------|--------|-------------|-------|
| cold-open-baseline | F1 | P0 | 1 | Measure cold open with `hyperfine`, bind the niri shortcut, decide on daemon mode | 1 |
| centered-input | F1 | P0 | 2 | Centered layer-shell input, no list until typing, Escape and focus-loss close | 1 |
| desktop-app-search | F2 | P0 | 2 | Index XDG `.desktop` entries, match and launch with field codes stripped | 2 |
| inline-calculator | F3 | P0 | 3 | Evaluate math inline, copy the result on Enter | 1 |
| dotfiles-scripts | F4 | P0 | 3 | Read `# @launcher.*` headers, list by title, run with path validation | 2 |
| backdrop-blur | F8 | P1 | 4 | Full-screen backdrop behind the box with light blur; fallback to plain transparency | 1 |
| category-submenus | F5 | P1 | 4 | Apps, Scripts, Install, Webapps and System submenus with a badge | 2 |
| daemon-mode | F6 | P0 | 2 | Resident process that toggles the window from the shortcut; accepted by the author after H1 was refuted | 3 |
| public-release | n/a | P0 | 5 | README, LICENSE, security note, CI and Dependabot; from the Definition of Done | 1 |
| usage-ranking | F7 | P2 | backlog | Break ties by launch count; only after the trial | n/a |

**F8 was added at kickoff** and is now documented in `PRD.md`, `MVP-SCOPE.md` and `DESIGN.md` (scrim token and backdrop component).

## How to Use This Roadmap

1. Run `/dev plan <feature-slug>` for the first feature in the current sprint.
2. After `/dev implement` completes, add the slug to `completed_features` in the frontmatter and bump `current_sprint` if the sprint is done.
3. Repeat until all sprints complete.

## Decision Log

- 2026-12-11: No mandatory spike is declared in the docs; sprint 1 measures cold open because H1 and RISK-001 gate the daemon decision (F6).
- 2026-12-11: F8 (backdrop with light blur) added at kickoff by the author as P1. niri 26.04 supports blur for layer-shell surfaces through `ext-background-effect-v1`; the fallback is plain transparency if blur looks wrong in tests.
- 2026-12-11: RISK-005 raised: a full-screen backdrop can slow cold open. Mitigation: measure with and without it and keep it optional.
- 2026-12-11: F6 is conditional on the sprint 1 result. F7 stays in the backlog until after the 14-day trial.
- 2026-12-11: `public-release` has no PRD ID; it comes from the Definition of Done and Launch Foundations in MVP-SCOPE.
- 2026-12-11: The maintainer dropped the RPI flow for this project; every stage runs through `/dev` (plan, then implement).
- 2026-12-11: Cold open measured at 261 ms (142 ms with `GSK_RENDERER=cairo`), H1 refuted. The author accepts an always-running process, so F6 moved from P1 (sprint 4) to P0 (sprint 2) and INV4 was rewritten.
