---
project: noir-launcher
generated_at: 2026-12-11
current_sprint: 6
completed_features:
  - cold-open-baseline
  - centered-input
  - desktop-app-search
  - daemon-mode
  - inline-calculator
  - dotfiles-scripts
  - backdrop-blur
  - category-submenus
  - design-refinement
  - public-release
  - usage-ranking
  - global-install
reference_specs:
  - 00-discovery
total_sprints: 6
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
| 7 dias | 12 | 12 | 1.71 | 81 | 1 | 3857 |
| 14 dias | 12 | 12 | 0.86 | 81 | 1 | 3857 |
| 28 dias | 12 | 12 | 0.43 | 81 | 1 | 3857 |
| Total | 12 | 12 | 12.00 | 81 | 1 | 3857 |

Velocidade realista: **0.86 pontos de esforço por dia corrido** (faixa de 0.43 a 12.00). Mede planos com `Status: done` ou `reviewed`; o esforço de cada um vem da coluna `Pontos`.

### Por app

| App | Progresso | Pronto (pts) | Falta (pts) | Entrega estimada | Faixa |
|---|---|---|---|---|---|
| Cold | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Centered | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Desktop | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Inline | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Dotfiles | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Backdrop | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Category | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Daemon | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Design | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Public | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Usage | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| Global | `████████████████████` 100% | 1 | 0 | concluído | concluído a concluído |
| **Total** | `████████████████████` **100%** | 12 | 0 | **concluído** | concluído a concluído |

### Como ler

- Pontos medem esforço, não tempo. O prazo em dias vem da data: pontos restantes, mais a folga, divididos pela velocidade em pontos por dia.
- A entrega de cada app é a data em que a última linha dele termina, seguindo a coluna `Order` do Feature Index.
- A faixa vai do cenário otimista (maior velocidade medida) ao pessimista (menor).
- O esforço pronto é a linha de base (`progress_baseline`) mais as linhas de `completed_features`.
- As datas incluem folga de 25% sobre o esforço restante (`forecast_buffer` no front matter), para revisões, correções e deploys.
- O histórico da velocidade e da previsão fica em [`00-roadmap-velocity.md`](00-roadmap-velocity.md).
- A velocidade vem de planos já concluídos. Planos de banco, segurança e integração tendem a andar mais devagar que os de interface que dominam o histórico: reavalie a cada plano fechado.

### Grafo de dependências

**Caminho crítico:** nenhuma linha em aberto.

**Pode começar agora:** nenhuma linha em aberto.

A coluna "Depends on" do Feature Index gera o diagrama. Linhas concluídas não aparecem.

```mermaid
flowchart LR
  classDef critical stroke:#e5484d,stroke-width:3px
```

<!-- roadmap:progress:end -->

## Sprint Table

| Sprint | Slug | Goal | Features | Depends on | Done criteria |
|--------|------|------|----------|------------|---------------|
| 1 | cold-open-baseline | Measure cold open of the POC and confirm layer-shell on the real niri shortcut | cold-open-baseline (F1) | none | DONE 2026-12-11: median 261 ms recorded in MVP-SCOPE (M1); `Mod+D` bound to the dev build; H1 refuted, so F6 (daemon) became P0 |
| 2 | core-launcher | Harden open, type, pick and close, with the window resident | centered-input (F1), desktop-app-search (F2), daemon-mode (F6) | sprint-1 | F1.1 to F1.5 and F2.1 to F2.4 covered by tests; hidden `.desktop` entries never listed; F6.1 and F6.2 work; shortcut-to-visible time measured and recorded; `GSK_RENDERER=cairo` evaluated; fmt and clippy clean |
| 3 | calculator-and-scripts | Deliver the two remaining MVP jobs and the differentiator | inline-calculator (F3), dotfiles-scripts (F4) | sprint-2 | `2+2*10` shows 22 and copies it; symlink outside scripts directory rejected (EC-005); 10 scripts annotated and launching (M2); Q3 and Q4 resolved |
| 4 | backdrop-and-browsing | Visual polish and category navigation without hurting cold open | backdrop-blur (F8), category-submenus (F5) | sprint-3 | F8 measured with and without backdrop, with a transparency fallback if blur looks wrong; F5 works |
| 5 | design-refinement | Refine the launcher visuals against the Paper layout, including the app and script icons on the left of each row | design-refinement | sprint-4 | Built UI matches `docs/design/paper/` in the results, calculator and empty states; app and script icons sit in the left slot; Q5 (border and radius) and Q6 (blur and scrim) resolved; `docs/DESIGN.md` extracted from the built UI as `status: final` |
| 6 | release-and-trial | Publish the repository and meet the Definition of Done | public-release | sprint-5 | Public repo with README, LICENSE and security note; CI runs test, clippy and fmt; Q1 (license) resolved; 14 days without opening Vicinae (M3) |

## Feature Index

Each feature below becomes a future `/dev plan <slug>` run. Rows are sorted by sprint, then by Order (execution order inside the sprint).

| Slug | Issue | PRD ID | Priority | Sprint | Description | Order |
| ------ | ------- | -------- | ---------- | -------- | ------------- | ------- |
| cold-open-baseline |  | F1 | P0 | 1 | Measure cold open with `hyperfine`, bind the niri shortcut, decide on daemon mode | 1 |
| centered-input |  | F1 | P0 | 2 | Centered layer-shell input, no list until typing, Escape and focus-loss close | 2 |
| desktop-app-search |  | F2 | P0 | 2 | Index XDG `.desktop` entries, match and launch with field codes stripped | 3 |
| inline-calculator |  | F3 | P0 | 3 | Evaluate math inline, copy the result on Enter | 5 |
| dotfiles-scripts |  | F4 | P0 | 3 | Read `# @launcher.*` headers, list by title, run with path validation | 6 |
| backdrop-blur |  | F8 | P1 | 4 | Full-screen backdrop behind the box with light blur; fallback to plain transparency | 7 |
| category-submenus |  | F5 | P1 | 4 | Apps, Scripts, Install, Webapps and System submenus with a badge | 8 |
| daemon-mode |  | F6 | P0 | 2 | Resident process that toggles the window from the shortcut; accepted by the author after H1 was refuted | 4 |
| design-refinement |  | n/a | P1 | 5 | Final design pass against the Paper layout: left icons for apps and scripts, row anatomy, backdrop and tokens; ends with `/design document` | 9 |
| public-release |  | n/a | P0 | 6 | README, LICENSE, security note, CI and Dependabot; from the Definition of Done | 10 |
| usage-ranking |  | F7 | P2 | backlog | Break ties by launch count; only after the trial | 11 |
| global-install |  | n/a | P1 | backlog | Install the binary in `~/.local/bin`, start it hidden at login and bind Super+D and Ctrl+Space; added after the six sprints | 12 |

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
- 2026-12-11: Added `design-refinement` as Sprint 5, after the feature sprints and before the release. It applies the Paper layout (`docs/design/paper/`), including the icons on the left of apps and scripts, to the built launcher. `release-and-trial` moved to Sprint 6.
- 2026-12-11: The Order column is now one global sequence (1 to 11) across sprints, so the number in an issue title is the execution order of the plan and sorts correctly by title.
- 2026-12-11: `/roadmap sync` marked the 11 sprint features and `global-install` as done after their plan reviews, and added `global-install` as a `backlog` row because the global install was planned after the sprints. `dotfiles-scripts` closed with 6 of 10 annotated scripts, accepted by the maintainer in its review.
