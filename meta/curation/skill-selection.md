# Skill Selection — Curation Decision Document

A quality-first, opinionated seed list for a public Claude Code skills repository, in
the spirit of [mattpocock/skills](https://github.com/mattpocock/skills): small,
taste-driven, every skill earns its place. The differentiator is curation, not volume.

Sources surveyed:
- **mattpocock/skills** — reference for editorial standard only (tone/structure, not content).
- **decebal/decebal-claude-skills** — 13 skills: brainstorming, bun-development, dev-browser,
  docker-expert, feature-spec, find-skills, mcp-builder, ralph-tui-cn-beads, ralph-tui-cn-prd,
  ralph-tui-create-beads-rust, ralph-tui-prd, skill-creator, typescript.
- **Current environment skills** — the broader installed set, including project-specific ones
  (testing-trophy-jbt, workout-flow-verify, longhand-dev-update, etc.) and reusable ones
  (pr-atom-reviewer, pr-review-coach, rust-perf, verify-db-change, seo-aeo-audit, xlsx-toolkit,
  proofshot, article-summarizer, create-meta-prompts, create-plans, design-system, frontend-review).

---

## 1. Editorial North Star

Derived from the mattpocock editorial standard:

- **Problem-first, not feature-first.** Each skill is introduced by the recurring failure mode it
  kills, then the verb you use it for — never a feature dump. "diagnose — a disciplined loop for
  hard bugs," not "supports breakpoints, logs, and traces."
- **Distilled practice, not aspirational theory.** Skills are things the author *uses every day to
  do real engineering*. Inclusion signals "I trust this," not "this might be useful."
- **Composable and hackable over process-heavy.** Reject framework-style ceremony (BMAD, Spec-Kit).
  Prefer small tools that preserve the developer's control and can be combined.
- **Curation wins by exclusion.** The repo's value is the no's. A skill ships only if it would
  embarrass us to *remove* it. Volume is a liability.
- **Each entry is a one-line value prop with a strong verb.** Bold name + dash + a single sentence
  a stranger can act on without reading the SKILL.md.

---

## 2. The Selection

Target 8–15. Final count: **12 skills.**

| Skill | Source | Category | One-line value prop | Why it clears the bar |
|---|---|---|---|---|
| **pr-atom-reviewer** | env | allsource-prime | Split a sprawling branch into independently-mergeable atoms, each with a proof-of-behaviour artifact. | Distinct value a prompt can't fake (enforces atom-shippability + screenshot proof); battle-tested across review history; degrades gracefully when `prime_*` is absent, so strangers can use it. |
| **pr-review-coach** | env | allsource-prime | Turn stored review history into concrete improvements to *how you review*. | Only meaningful as a pair with pr-atom-reviewer; demonstrates the prime graph's unique persistent-memory payoff (retro, calibration, contradiction surfacing) that no one-shot prompt offers. |
| **ralph-tui-prd** | both | ralph-tui | Generate a PRD with user stories shaped for autonomous bead-driven execution. | Self-contained, no external CLI required; the entry point of the ralph pipeline; reusable by any stranger wanting agent-executable specs. |
| **ralph-tui-cn-prd** | both | chronis | Generate a ralph-ready PRD wired to the `cn` task graph. | Distinct from the plain PRD by binding to chronis; clear inputs/outputs; the chronis-native authoring half of the pipeline. |
| **ralph-tui-cn-beads** | both | chronis | Convert a PRD into a chronis epic + child beads for ralph to execute. | The piece that makes chronis a genuine differentiator — turns prose into a dependency-aware task graph; documented triggers; battle-tested in the ralph workflow. |
| **ralph-tui-create-beads-rust** | both | ralph-tui | Convert a PRD into beads via the beads-rust `cn` backend for ralph execution. | Kept as the Rust-backend variant because it targets a different runtime than the chronis variant; flagged below for possible merge if the two backends converge. |
| **rust-perf** | env | stack-agnostic | Profile and fix Rust hotspots with a modern toolchain (flamegraph, pprof, criterion, PGO+BOLT). | Adapts to what's already in the repo before adding tools; deep, reusable, no hidden setup; does what no one-line "make it faster" prompt can. |
| **verify-db-change** | env | stack-agnostic | Prove a migration/schema change against real Postgres with a PR-ready proof block. | Replaces vibes sign-off with captured real-DB output (BEGIN…ROLLBACK, reversibility); battle-tested on TypeORM+Nest+Postgres; principles generalize. |
| **mcp-builder** | both | stack-agnostic | Build a high-quality MCP server (Python FastMCP or Node/TS SDK) with well-designed tools. | Strong, self-contained, broadly reusable; encodes MCP tool-design taste a prompt won't reliably reproduce. |
| **skill-creator** | both | stack-agnostic | Author or update a skill correctly (triggers, structure, references). | The meta-skill that lets the repo grow on-brand; reusable by every stranger; mattpocock keeps its equivalent (`write-a-skill`) for the same reason. |
| **brainstorming** | both | stack-agnostic | Force intent/requirements exploration before any creative or build work. | Process-discipline skill that consistently improves downstream output; stack-agnostic; trusted-everyday signal. |
| **xlsx-toolkit** | env | stack-agnostic | Read, write, diff, convert, and measure coverage of .xlsx files via one Rust binary. | Self-contained tool (single binary), clearly distinct from prompting, no environment assumptions; broad real-world utility. |

Category coverage: allsource-prime (2), chronis (2), ralph-tui (2), stack-agnostic (6).
Every enabling-tech category has at least one skill — no gap to flag.

---

## 3. The Cut List

Considered and rejected, with reason:

| Skill | Source | Reason for cut |
|---|---|---|
| testing-trophy-jbt | env | Hardcoded to the jbt-fit monorepo (Axum/Leptos/Tauri); not reusable by strangers. |
| testing-trophy-ts-grpc | env | Strong but narrowly shaped to a specific Chirp-like TS+gRPC stack; borderline — candidate for v2 if generalized. |
| workout-flow-verify | env | Single-feature, single-repo (jbt-fit workout log); project-specific. |
| longhand-dev-update | env | Tied to the Longhand project + its PostHog setup; not reusable. |
| proofshot | env | Genuinely useful but a dependency of testing skills; on its own it leans on a session/recording harness — revisit once standalone story is clear. |
| frontend-review | env | Thin ("Frontend Review Gates"); low distinct value over a prompt; underdocumented. |
| design-system | env | Same — "Design System Gates" stub; not self-contained enough to ship. |
| typescript | both | Useful but overlaps generic TS knowledge; the "42 rules" pack is closer to docs than a distinct skill. Hold for v2. |
| bun-development | both | Runtime guide; mostly conveys preference, low distinct-action value beyond a prompt. |
| docker-expert | both | Knowledge-pack style; valuable but not clearly beyond a well-aimed prompt; keep bench-warm. |
| dev-browser | both | Solid, but overlaps the broader proofshot/verification browser tooling; avoid two browser-automation entries at seed. |
| feature-spec | both | Overlaps ralph-tui-prd / brainstorming in the planning lane; cut to avoid three spec-ish skills. |
| find-skills | both | Discovery utility; meta-noise for a *curated* repo whose whole point is you don't need to search. |
| article-summarizer | env | Classic "one-line prompt does it" case; no distinct value. |
| seo-aeo-audit | env | Useful niche but unproven as battle-tested here; reusability uncertain. |
| create-plans / create-meta-prompts | env | Planning/prompt-pipeline meta-skills; powerful but overlap the ralph/brainstorming lane and add ceremony — against the "composable not process-heavy" north star. |

---

## 4. Category Narrative

**allsource-prime** — The `prime_*` MCP graph gives skills *persistent, semantic memory across
sessions*: prior reviews are recalled to calibrate judgement and new outcomes are recorded for next
time. This is the one thing a stateless prompt fundamentally cannot do, which is why the two review
skills (atom-reviewer + coach) are the flagship differentiator here — the repo can honestly claim
"reviews that get smarter over time."

**chronis** — The `cn` CLI and `.beads/` task graph turn a PRD into a *dependency-aware queue* the
agent can drain autonomously, rather than a flat checklist. The cn-prd → cn-beads pair is a genuine
differentiator because the value isn't the prose, it's the graph: ordering, blocking, and an
execution backend the agent actually consumes.

**ralph-tui** — Autonomous, bead-driven execution closes the loop: it's what *runs* the beads
chronis produces. We seed the source-of-truth authoring skills (ralph-tui-prd and the rust-beads
variant) so the pipeline is legible end-to-end. The differentiator is that these skills are designed
for a machine executor, not a human reader — verification criteria and atomicity are first-class.

**stack-agnostic** — High-quality skills that need none of the above and prove the repo isn't a
single author's bespoke toolchain. rust-perf, verify-db-change, mcp-builder, xlsx-toolkit,
skill-creator, and brainstorming each clear the bar on their own and signal taste: deep, battle-tested,
and doing something a one-line prompt cannot.

---

## 5. Open Questions (need author confirmation)

- **Licensing.** `decebal/decebal-claude-skills` has **no LICENSE file**. A public curated repo needs
  an explicit license (MIT/Apache-2.0) before republishing any skill sourced from it. Blocker.
- **prime_* / chronis / ralph-tui distribution.** allsource-prime, chronis (`cn` CLI), and the
  ralph-tui executor are external dependencies. Confirm they are public/installable, or the
  enabling-tech categories must ship with clear "requires X" install docs and a graceful no-op path
  (pr-atom-reviewer already degrades when `prime_*` is absent — confirm the others do too).
- **ralph-tui-create-beads-rust vs ralph-tui-cn-beads.** Are beads-rust and chronis `cn` the same
  backend or two? If they've converged, merge into one skill and drop the duplicate from ralph-tui.
- **Battle-tested evidence for rust-perf, verify-db-change, xlsx-toolkit.** These are claimed but
  came from the environment, not the public repo. Confirm provenance/usage before asserting
  "battle-tested" in the README.
- **testing-trophy-ts-grpc generalization.** Strong skill cut only for being stack-specific. Worth a
  v2 if it can be de-coupled from the Chirp-shaped assumptions.
