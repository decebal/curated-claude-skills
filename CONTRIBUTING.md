# Contributing

This is a *curated* repo. Its value is the no's. Before you open a PR or suggest a skill, hold it against the bar below — most good ideas don't clear it, and that's the point.

## The bar (every skill must pass all five)

1. **Problem-first, not feature-first.** Lead with the recurring failure mode the skill kills, then the verb you use it for. "Split a sprawling branch into mergeable atoms," not "supports commits, diffs, and labels."
2. **Distilled practice, not aspirational theory.** The skill must be something you *already use to do real engineering*. Inclusion signals "I trust this," not "this might be useful someday."
3. **Composable and hackable, not process-heavy.** Prefer small tools that preserve the developer's control and combine with others. Reject framework-style ceremony.
4. **Curation wins by exclusion.** A skill ships only if removing it would be embarrassing. Volume is a liability — adding one is a cost, not a freebie.
5. **One-line value prop with a strong verb.** A stranger must be able to act on the value without opening `SKILL.md`.

## Rejection criteria (any one of these is an automatic no)

- **A one-line prompt already does it.** If well-aimed instructions Claude already knows produce the same result, the skill adds nothing. (Cut examples: article-summarizer.)
- **Hardcoded to one repo or product.** Skills tied to a specific monorepo, project, or vendor setup aren't reusable by strangers. (Cut: testing-trophy-jbt, workout-flow-verify, longhand-dev-update.)
- **Thin or underdocumented.** A stub like "Frontend Review Gates" with no self-contained procedure. (Cut: frontend-review, design-system.)
- **Overlaps an existing skill's lane.** We don't ship two browser-automation or three spec-writing skills at seed. (Cut: dev-browser, feature-spec.)
- **Meta-noise.** Discovery/search utilities undercut a curated repo whose whole point is you don't have to search. (Cut: find-skills.)
- **Process ceremony over composability.** Planning/prompt-pipeline meta-skills that add ceremony against the "composable not process-heavy" north star. (Cut: create-plans, create-meta-prompts.)
- **Unproven provenance.** Claiming "battle-tested" without real usage to back it.

## How to propose a skill

1. Open a [Suggest a skill](.github/ISSUE_TEMPLATE/suggest-a-skill.md) issue and answer every prompt — especially "what can this do that a one-line prompt can't?"
2. If discussion lands on yes, submit a PR that:
   - Places the skill folder under the correct `skills/<category>/<skill-name>/`.
   - Includes a valid `SKILL.md` with frontmatter (`name`, `description` with triggers) and any supporting files needed to run it.
   - Adds the one-line value prop to the matching `README.md` category and bumps the count table.
3. Use [skill-creator](skills/stack-agnostic/skill-creator/SKILL.md) to author the `SKILL.md` so it stays on-brand.

## Categories

Skills are grouped by the **enabling technology** they lean on: `allsource-prime`, `chronis`, `ralph-tui`, or `stack-agnostic` (needs none of the above). If your skill needs an external dependency, document it and provide a graceful no-op path where possible.
