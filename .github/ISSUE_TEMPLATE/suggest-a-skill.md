---
name: Suggest a skill
about: Propose a skill for this curated set. You must address the quality bar.
title: "[skill] <one-line value prop with a strong verb>"
labels: ["suggestion", "needs-bar-review"]
---

<!--
This is a curated repo. The value is what it leaves out. Most good ideas don't
clear the bar — answer honestly. Vague or unanswered prompts will be closed.
See CONTRIBUTING.md for the full bar and rejection criteria.
-->

## One-line value prop

<!-- Bold name + a single sentence a stranger can act on without reading the SKILL.md. Strong verb. -->

## The failure mode it kills

<!-- Problem-first: what recurring failure does this prevent? Not a feature list. -->

## What can it do that a one-line prompt can't? (REQUIRED)

<!-- This is the bar. Persistent memory? Enforced proof artifact? A real binary?
A deterministic procedure Claude won't reliably reproduce? If a well-aimed prompt
already does it, this skill will be rejected. -->

## Is it distilled practice you already use?

<!-- "I use this every day to do real engineering" — or is it aspirational? Inclusion
signals trust, not maybe-useful. Link evidence of real usage if you can. -->

## Category

<!-- One of: allsource-prime / chronis / ralph-tui / stack-agnostic.
If it needs an external dependency, name it and describe the graceful no-op path. -->

## Self-check against the rejection criteria

- [ ] Not replaceable by a one-line prompt.
- [ ] Not hardcoded to a single repo, product, or vendor.
- [ ] Not a thin/underdocumented stub — it ships a self-contained procedure.
- [ ] Does not overlap an existing skill's lane.
- [ ] Not a discovery/search/meta utility.
- [ ] Not framework ceremony over composability.
- [ ] Provenance is real (no unbacked "battle-tested" claims).
