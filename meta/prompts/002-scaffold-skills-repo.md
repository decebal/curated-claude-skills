<objective>
Scaffold a public, install-ready GitHub repository of curated Claude skills, using the selection decided in 001. The repository must look and read like a deliberately curated project (in the editorial spirit of https://github.com/mattpocock/skills) — not an auto-generated dump. The end goal: a first-time visitor understands the value within 10 seconds of the README and can install any skill in one step. This repo is the artifact 003's launch playbook will promote, so its first impression carries the whole launch.

Who this is for: developers browsing GitHub who land cold on the repo. Every structural and copy decision optimizes for "would a stranger star and install this?"
</objective>

<context>
Read `./curation/skill-selection.md` (produced by 001) — it is the single source of truth for which skills are included, their categories, and their value props. Do NOT re-curate; if a skill there is unclear, note it but build to the selection as given.

Categorization is by uniquely enabling technology, exactly as defined in 001:
- **allsource-prime** (prime_* semantic graph / persistent memory)
- **chronis** (cn CLI / .beads task graph)
- **ralph-tui** (autonomous bead-driven execution)
- **stack-agnostic** (excellent skills needing none of the above)

WebFetch https://github.com/mattpocock/skills/blob/main/README.md once more to calibrate tone: terse, confident, value-first, no filler. Read ./CLAUDE.md if present for conventions.
</context>

<requirements>
Build a complete, self-contained repository tree. For each selected skill, vendor the actual SKILL.md (and any supporting files) — pulling from the decebal-claude-skills source or the current environment as identified in 001. Where a skill's source content cannot be retrieved, create a clearly-marked placeholder SKILL.md stub with its frontmatter and a TODO, and list it under a "needs content" note rather than silently omitting it.

Go beyond a bare file dump — make this a project a maintainer would be proud to publish.
</requirements>

<output>
Create the following under `./repo/` (create directories as needed; use relative paths):

- `./repo/README.md` — the centerpiece. Must include, in this order:
  1. A one-line hook + a 2–3 sentence "why this exists / why these and not others" curation thesis.
  2. An install line showing how to add a skill (e.g. drop into `.claude/skills/` or the documented Claude Code install path — verify the correct mechanism before writing it).
  3. Skills grouped under the four enabling-technology category headings. Under each category: a 1–2 sentence explanation of why that technology is a differentiator, then a table/list of its skills with one-line value props and links to each SKILL.md.
  4. A short "The bar" section summarizing the quality standard (sourced from 001's editorial north star).
  5. Badges (stars, license), a table of contents if >10 skills, and a footer crediting sources.
- `./repo/skills/<category>/<skill-name>/SKILL.md` — one folder per skill, grouped by category, with valid frontmatter (name, description, triggers).
- `./repo/CONTRIBUTING.md` — codifies the quality bar from 001 (including the "what gets rejected" criteria) so contributions don't dilute curation.
- `./repo/LICENSE` — MIT unless ./CLAUDE.md or 001's open questions indicate otherwise; flag the choice for author confirmation.
- `./repo/.github/` — an issue template for "suggest a skill" that forces submitters to address the quality bar.
</output>

<verification>
Before declaring complete, verify:
- Every skill in 001's selection has a corresponding folder + SKILL.md (real content or a clearly-marked stub), and none were silently dropped.
- README category counts match the selection exactly.
- The install instruction is accurate for Claude Code skills — do not invent a path; confirm it.
- README reads in the calibrated terse/value-first tone, not as boilerplate. Re-read it as a cold visitor and confirm the value is clear within the first three lines.
- Run a tree/listing of ./repo/ and confirm structure matches this spec.
</verification>

<success_criteria>
- ./repo/ is a coherent, publishable repository a stranger could clone, understand, and install from.
- The four enabling-technology categories are visibly the organizing spine of the README.
- 003 can write a launch playbook referencing concrete repo contents (specific skills, specific category hooks) without guessing.
</success_criteria>
