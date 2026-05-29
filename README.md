# Curated Claude Skills

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Stars](https://img.shields.io/github/stars/decebal/curated-claude-skills?style=flat)](https://github.com/decebal/curated-claude-skills/stargazers)
[![Skills](https://img.shields.io/badge/skills-12-blue.svg)](#skills)

**Twelve agent skills I actually use to ship — picked for what a one-line prompt can't do.**

This is a deliberately small set. Every skill here earns its place by doing something a stateless prompt fundamentally cannot: carrying memory across sessions, enforcing a proof artifact, or wrapping a real binary. The value is the curation — the no's. If a skill is just well-worded instructions Claude already knows, it isn't here.

## Install

A Claude Code skill is a folder with a `SKILL.md` inside. To install one, drop its folder into a skills directory:

```bash
# Personal — available in every project
cp -r skills/stack-agnostic/rust-perf ~/.claude/skills/

# or Project — committed to one repo
cp -r skills/stack-agnostic/rust-perf .claude/skills/
```

Claude Code watches `~/.claude/skills/` and `.claude/skills/` and picks up the new skill within the current session (no restart for an existing skills directory). Verify with `/rust-perf` or by asking Claude to do the thing the skill describes.

> Some skills carry a Rust source tree (`xlsx-toolkit`) or templates (`rust-perf`) — copy the whole folder, not just `SKILL.md`.

## Skills

Grouped by the enabling technology each one leans on.

| Category | Count | Differentiator |
|---|---|---|
| [allsource-prime](#allsource-prime) | 2 | Reviews that get smarter across sessions |
| [chronis](#chronis) | 2 | PRD → dependency-aware task graph |
| [ralph-tui](#ralph-tui) | 2 | Specs written for a machine executor |
| [stack-agnostic](#stack-agnostic) | 6 | Deep, self-contained, no toolchain assumed |

### allsource-prime

The `prime_*` MCP graph gives these skills **persistent, semantic memory across sessions** — prior reviews are recalled to calibrate judgement and new outcomes are recorded for next time. That is the one thing a stateless prompt cannot do, which makes the review pair the flagship of this repo. Both degrade gracefully when `prime_*` is absent.

- **[pr-atom-reviewer](skills/allsource-prime/pr-atom-reviewer/SKILL.md)** — Split a sprawling branch into independently-mergeable atoms, each describable in 2-3 sentences and each demanding a screenshot/video proving its acceptance criterion.
- **[pr-review-coach](skills/allsource-prime/pr-review-coach/SKILL.md)** — Turn stored review history into concrete improvements to *how you review*: ingest post-merge outcomes, cluster your team's real atom vocabulary, and surface contradictions to harden into the SKILL.md.

### chronis

The `cn` CLI and `.beads/` task graph turn a PRD into a **dependency-aware queue** an agent can drain autonomously, rather than a flat checklist. The value isn't the prose — it's the graph: ordering, blocking, and an execution backend the agent actually consumes.

- **[ralph-tui-cn-prd](skills/chronis/ralph-tui-cn-prd/SKILL.md)** — Generate a ralph-ready PRD with user stories wired to the chronis `cn` task graph.
- **[ralph-tui-cn-beads](skills/chronis/ralph-tui-cn-beads/SKILL.md)** — Convert a PRD into a chronis epic plus child beads for ralph to execute.

### ralph-tui

Autonomous, bead-driven execution closes the loop — it's what *runs* the beads chronis produces. These are the source-of-truth authoring skills, designed for a machine executor rather than a human reader: verification criteria and atomicity are first-class.

- **[ralph-tui-prd](skills/ralph-tui/ralph-tui-prd/SKILL.md)** — Generate a PRD with user stories shaped for autonomous bead-driven execution. No external CLI required; the entry point of the pipeline.
- **[ralph-tui-create-beads-rust](skills/ralph-tui/ralph-tui-create-beads-rust/SKILL.md)** — Convert a PRD into beads via the beads-rust `cn` backend for ralph execution.

### stack-agnostic

High-quality skills that need none of the above — proof the repo isn't one author's bespoke toolchain. Each clears the bar on its own: deep, battle-tested, and doing something a one-line prompt can't.

- **[rust-perf](skills/stack-agnostic/rust-perf/SKILL.md)** — Profile and fix Rust hotspots with a modern toolchain (flamegraph, pprof, criterion, PGO+BOLT), adapting to what's already in the repo before adding tools.
- **[verify-db-change](skills/stack-agnostic/verify-db-change/SKILL.md)** — Prove a migration against real Postgres with a PR-ready proof block: schema applied per tenant, behavioural SQL inside `BEGIN…ROLLBACK`, reversibility against a throwaway clone.
- **[mcp-builder](skills/stack-agnostic/mcp-builder/SKILL.md)** — Build a high-quality MCP server (Python FastMCP or Node/TS SDK) with well-designed tools.
- **[skill-creator](skills/stack-agnostic/skill-creator/SKILL.md)** — Author or update a skill correctly — triggers, structure, references — so this repo can grow on-brand.
- **[brainstorming](skills/stack-agnostic/brainstorming/SKILL.md)** — Force intent/requirements exploration before any creative or build work.
- **[xlsx-toolkit](skills/stack-agnostic/xlsx-toolkit/SKILL.md)** — Read, write, diff, convert, and measure coverage of `.xlsx` files through one self-contained Rust binary.

## The bar

A skill ships here only if it would embarrass us to *remove* it. The standard, in five lines:

- **Problem-first, not feature-first.** Introduced by the failure mode it kills, then the verb you use it for — never a feature dump.
- **Distilled practice, not aspirational theory.** Things used every day to do real engineering. Inclusion means "I trust this."
- **Composable and hackable over process-heavy.** Small tools that preserve developer control. No framework ceremony.
- **Curation wins by exclusion.** Volume is a liability. The repo's value is what it leaves out.
- **Each entry is a one-line value prop with a strong verb** a stranger can act on without opening the SKILL.md.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full bar and rejection criteria.

## Requirements

- **allsource-prime** skills use the `prime_*` MCP server for cross-session memory. They run without it (no recall/record), but the differentiating value needs it.
- **chronis** skills use the `cn` CLI and a `.beads/` task graph.
- **ralph-tui** skills produce specs for the ralph-tui executor; `ralph-tui-create-beads-rust` uses the beads-rust `cn` backend.
- **rust-perf** and **xlsx-toolkit** assume a Rust toolchain (`cargo`) for their binaries/templates.

## Credits

Skills sourced from [`decebal/decebal-claude-skills`](https://github.com/decebal) and the author's working environment. `mcp-builder` and `skill-creator` originate from Anthropic's official skill examples (see each skill's frontmatter license note). Editorial standard and structure calibrated against [mattpocock/skills](https://github.com/mattpocock/skills).
