<objective>
Curate an opinionated, quality-first selection of Claude skills to seed a public GitHub repository that has a real chance of becoming popular. The end goal is a repo in the spirit of https://github.com/mattpocock/skills — small, taste-driven, battle-tested, where every single skill earns its place. This prompt produces ONLY the curation decision document; later prompts scaffold the repo (002) and write the launch playbook (003), so the quality of every downstream artifact depends on the rigor of the selection you make here.

Who this is for: developers using Claude Code who are drowning in "awesome-list" noise and want a trustworthy, curated set of skills they can install with confidence. The differentiator is curation taste, not volume.
</objective>

<context>
Three skill sources feed this selection:

1. **Reference for tone/structure (NOT for content):** https://github.com/mattpocock/skills/blob/main/README.md — study how it frames value, how terse and opinionated it is, how each entry is justified. We are emulating its editorial standard, not copying its skills.

2. **Primary source:** https://github.com/decebal/decebal-claude-skills — the author's existing skills. Fetch and inventory every skill here.

3. **Current Claude Code skills available in this environment** — inventory the skills currently loaded/available (e.g. ralph-tui-*, pr-atom-reviewer, pr-review-coach, ralph-tui-cn-beads, skill-creator, brainstorming, create-plans, testing-trophy-*, rust-perf, verify-db-change, proofshot, and others). List them and note which are genuinely reusable by others vs. project-specific.

A central organizing principle: the repo must be **categorized by uniquely enabling technologies** that make these skills more than generic prompts. Map every candidate skill to whichever of these it depends on or showcases:
  - **allsource-prime** — the `prime_*` MCP graph (semantic recall/embedding, persistent review memory). Skills: pr-atom-reviewer, pr-review-coach, and prompt recall/indexing flows.
  - **chronis** — the `cn` CLI / `.beads/` task graph. Skills: ralph-tui-cn-beads, ralph-tui-cn-prd.
  - **ralph-tui** — autonomous bead-driven execution. Skills: ralph-tui-prd, ralph-tui-create-beads-rust, ralph-tui-cn-beads, ralph-tui-cn-prd.
  - **stack-agnostic** — high-quality skills that need none of the above (e.g. skill-creator, brainstorming, rust-perf). Keep a category for these too.

Read ./CLAUDE.md if present for any project conventions.
</context>

<research>
Thoroughly explore before deciding. For maximum efficiency, when fetching multiple independent sources, fetch them in parallel rather than one at a time.

1. WebFetch the mattpocock README and extract its editorial pattern: entry length, justification style, what it omits, how it signals quality.
2. WebFetch the decebal-claude-skills repo (README + skill list) and inventory every skill: name, one-line purpose, dependencies, maturity.
3. Inventory the current-environment Claude Code skills the same way.
4. For each candidate, deeply assess against the quality bar (below). Be ruthless — a popular curated repo wins by what it EXCLUDES.
</research>

<quality_bar>
A skill makes the cut ONLY if it satisfies all of these. Explain WHY each matters so the bar is defensible in the repo's CONTRIBUTING later:

- **Reusable by strangers** — works in someone else's repo without hidden setup. (A skill hardwired to one private project erodes trust on install.)
- **Demonstrably battle-tested** — there's evidence it has been used for real work, not just written.
- **Distinct value** — does something a one-line prompt cannot. (Curated repos die when entries are obvious.)
- **Self-contained & documented** — clear trigger, clear inputs/outputs.
- **Maps to a category** — either showcases an enabling technology (allsource-prime / chronis / ralph-tui) or is a strong stack-agnostic skill. Anything that maps nowhere and isn't excellent is cut.

Target a SMALL set — aim for roughly 8–15 skills total. If you find yourself keeping more than 15, the bar isn't tight enough.
</quality_bar>

<output>
Create `./curation/skill-selection.md` containing:

1. **Editorial north star** (3–5 bullets) — the mattpocock-derived standard this repo will hold itself to.
2. **The selection** — a table with columns: Skill | Source | Category (allsource-prime / chronis / ralph-tui / stack-agnostic) | One-line value prop | Why it clears the bar.
3. **The cut list** — skills considered and rejected, each with a one-line reason. (This list is itself a trust signal and feeds CONTRIBUTING.)
4. **Category narrative** — for each of the four categories, 2–3 sentences on why that enabling technology is a genuine differentiator a reader hasn't seen packaged before.
5. **Open questions** — any skill where reusability/licensing is uncertain and needs the author to confirm before publishing.

Use relative paths. Create the ./curation/ directory if it does not exist.
</output>

<verification>
Before declaring complete, verify:
- Every selected skill maps to exactly one category and has a non-generic "why it clears the bar" line.
- The total selected count is within the 8–15 target, or you explicitly justify going outside it.
- Each enabling-technology category (allsource-prime, chronis, ralph-tui) has at least one skill, or the gap is flagged in Open questions.
- The cut list is non-empty (a curated repo that rejected nothing is not curated).
</verification>

<success_criteria>
- ./curation/skill-selection.md exists and is internally consistent.
- A reader could, from this file alone, understand exactly what the repo will contain and why each skill belongs.
- 002 (scaffold) can be executed using ONLY this document as its selection input.
</success_criteria>
