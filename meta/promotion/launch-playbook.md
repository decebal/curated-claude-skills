# Launch & Promotion Playbook — Curated Claude Skills

A same-week, execution-ready plan for a solo developer launching
[`decebal/curated-claude-skills`](https://github.com/decebal/curated-claude-skills) on developer social
(X/Twitter, LinkedIn, Bluesky). The motion is matt-pocock-style: an opinionated thesis, one crisp demo,
generosity, and consistency over volume. No budget, no team, no large following assumed. Every claim below
maps to a real skill in the repo.

The repo's editorial thesis — **curation wins by exclusion, every skill does something a stateless prompt
cannot** — is the spine of all copy here. We lead with the three things genuinely uncommon: persistent
review memory (allsource-prime), PRD → dependency-aware task graph (chronis), and specs written for a
machine executor (ralph-tui).

---

## 1. Positioning one-liner

Use this verbatim as the repo description, your bio line, and the closing line of every launch post:

> **Twelve Claude skills I actually use to ship — each one does something a stateless prompt can't: carry memory across sessions, enforce a proof artifact, or wrap a real binary.**

Shorter variant for a 160-char bio / repo "About" field:

> Twelve Claude skills, curated by exclusion. Each does what a one-line prompt can't — memory, proof, or a real binary.

Why this and not a feature count: it sells **taste** (twelve, curated, "I actually use") and the
**enabling-tech differentiator** (memory / proof / binary) in one breath. It never promises "the most
skills" — the repo's value is the no's, and the one-liner says so.

---

## 2. The hero hook

**Hero: `pr-atom-reviewer` + `pr-review-coach` — the allsource-prime "reviews that get smarter across
sessions" pair.**

This is the one thing on the repo that stops a developer scrolling, because it claims something they have
never seen a prompt do: **the reviewer remembers your last review and calibrates the next one.** Everyone
has seen "AI reviews my PR." Almost no one has seen "AI recalls how it split your last three PRs in this
repo, notices the contradiction, and asks you which rule to harden." That gap between expectation and
reality is the scroll-stopper.

Why this over chronis or ralph-tui as the *hero* specifically:
- It is the most legibly novel in a single frame. Persistent cross-session memory is a concrete, surprising
  claim; "dependency-aware task graph" is real and strong but takes more setup to make land visually.
- It pairs a tool with its own retro skill (`pr-review-coach` reads the stored history and tells you what to
  tighten). That second-order loop — *the reviewer that audits its own past reviews* — is the "I haven't
  seen this before" beat.
- It degrades gracefully without `prime_*`, so the hook is honest: strangers can run the reviewer today; the
  memory is the upgrade.

(chronis and ralph-tui are not buried — they get their own spotlight days in §4. The hero is just the
single best opener.)

### How to demo it in one artifact

Produce **one short GIF/clip (15–25s) or a single annotated screenshot** showing the *memory* beat, not a
generic review:

1. Run `pr-atom-reviewer` on a deliberately sprawling branch. Show it splitting into 3 named atoms, each
   with its required proof-artifact line ("screenshot proving the acceptance criterion").
2. Cut to a second run on the same repo where the skill **recalls the prior review** ("calibrating against 4
   past reviews of this repo…") — this is the frame that earns the post.
3. End on `pr-review-coach` surfacing one contradiction across past reviews ("you split on render-vs-fetch
   here but merged them there — pick one").

Caption the artifact with the literal hook: *"Same repo, second review. It remembered."* If a clean clip is
too much for day one, ship the annotated screenshot of step 2 alone — the recall line is the whole point.
Keep it to one artifact; the thesis is restraint.

---

## 3. Launch-day kit (paste-ready)

### X/Twitter launch thread (7 tweets)

**1/**
I shipped a curated set of Claude Code skills.

Not a mega-pack. Twelve. Each one does something a stateless prompt fundamentally *can't* — carry memory across sessions, enforce a proof artifact, or wrap a real binary.

The value is the no's. 🧵

**2/**
The thesis: curation wins by exclusion.

A skill ships only if it'd embarrass me to remove it. If it's just well-worded instructions Claude already knows, it's not in here. I cut more than I kept — testing-trophy, dev-browser, an seo audit, a typescript pack — on purpose.

**3/**
The one that surprises people: a PR reviewer that remembers.

`pr-atom-reviewer` splits a sprawling branch into independently-mergeable atoms, each demanding a screenshot that proves its acceptance criterion. With the prime_* graph, it recalls your past reviews of that repo and calibrates.

**4/**
Its partner, `pr-review-coach`, reads that stored history and tells you how to review better — ingests post-merge outcomes, clusters your repo's real atom vocabulary, surfaces contradictions across past reviews to harden into the skill.

Reviews that get smarter across sessions.

**5/**
Second differentiator: PRD → dependency-aware task graph.

`ralph-tui-cn-prd` writes a PRD wired to the chronis `cn` graph; `ralph-tui-cn-beads` turns it into an epic + child beads an agent drains autonomously. Not a flat checklist — ordering and blocking the executor actually consumes.

**6/**
The stack-agnostic six need none of my toolchain. e.g. `verify-db-change` proves a migration against real Postgres with a PR-ready block — schema per tenant, behavioural SQL inside BEGIN…ROLLBACK, reversibility against a throwaway clone. No more vibes-only "looks fine."

**7/**
A skill is just a folder with a SKILL.md. Install one:

`cp -r skills/stack-agnostic/rust-perf ~/.claude/skills/`

Twelve skills, curated by exclusion. Repo + the full rejection criteria:
github.com/decebal/curated-claude-skills

Tell me which one you'd cut. ⭐

---

### LinkedIn post

I just published a curated set of twelve Claude Code skills, and the part I'm proudest of is everything I left out.

The default move with agent tooling right now is volume — ship fifty skills, call it a pack. I went the other way. The repo is built on one rule: a skill ships only if it does something a stateless prompt fundamentally cannot. Carry memory across sessions. Enforce a proof artifact. Wrap a real binary. If it's just well-worded instructions the model already knows, it isn't in here — and I cut more than I kept.

Three of them are the reason I bothered.

The first is a pull-request reviewer that remembers. `pr-atom-reviewer` takes a sprawling branch and splits it into independently-mergeable atoms — each one a single behaviour you can describe in two or three sentences, each demanding a screenshot or recording that proves its acceptance criterion. On its own that's disciplined. Wired to a persistent semantic graph, it recalls how it reviewed that same repo before and calibrates against it. Its companion, `pr-review-coach`, reads the accumulated history and tells you how to review better — surfacing contradictions across your past reviews so you can decide what to harden. Reviews that get smarter over time is the one thing a one-shot prompt can't give you.

The second is the planning pipeline. `ralph-tui-cn-prd` writes a PRD wired to a `cn` task graph, and `ralph-tui-cn-beads` converts it into a dependency-aware queue of beads an agent drains autonomously — ordering and blocking, not a flat to-do list.

The third is a category, not a skill: six stack-agnostic tools that assume none of my setup. `verify-db-change` proves a database migration against real Postgres and hands you a PR-ready proof block. `rust-perf` profiles and fixes Rust hotspots with a real toolchain. `xlsx-toolkit` reads, diffs, and converts spreadsheets through a single Rust binary. These exist to prove the repo isn't one developer's bespoke rig.

I built this because I was tired of skill lists where the curation was "everything I could think of." Taste is the product. The README ships with the rejection criteria, so you can argue with my no's.

It's MIT-licensed and a skill is just a folder you copy into `~/.claude/skills/`. Link in the comments. Tell me which one you'd cut.

---

### Bluesky post

Shipped: twelve curated Claude Code skills. Not a mega-pack — each one does what a stateless prompt can't.

The hero is a PR reviewer that *remembers*: pr-atom-reviewer splits a branch into mergeable atoms (each needs a screenshot proving its acceptance criterion), and with the prime_* graph it recalls your past reviews of that repo and calibrates. pr-review-coach turns that history into "here's how to review better."

Also: PRD → dependency-aware bead graph (chronis), and six stack-agnostic tools incl. one that proves a Postgres migration against a real DB.

A skill is just a folder. `cp -r` it in.

Curated by exclusion — the README ships the rejection list.
github.com/decebal/curated-claude-skills

---

## 4. Two-week cadence

One post per day maximum; some days are off. Each entry is **angle + a one-line draft** you can expand to
the platform. Mix platforms — not every post needs to go everywhere. Reuse the launch artifact sparingly.

| Day | Platform | Angle | One-line draft |
|---|---|---|---|
| 1 (Mon) | X + LinkedIn + Bluesky | **Launch** — the kit in §3. | (post the launch thread / LinkedIn / Bluesky copy above) |
| 2 (Tue) | X | **Hero deep-dive** — the memory beat, with the GIF/screenshot from §2. | "Same repo, second review — it remembered. Here's how pr-atom-reviewer calibrates against your past reviews of a repo. [clip]" |
| 3 (Wed) | LinkedIn | **Behind the curation** — what "embarrass me to remove it" means. | "My one rule for shipping a skill: would it embarrass me to remove it? Here's how that bar actually decides." |
| 4 (Thu) | — | Off. | — |
| 5 (Fri) | X | **Spotlight: chronis** — PRD → dependency-aware task graph. | "Most 'AI planning' gives you a flat checklist. ralph-tui-cn-beads turns a PRD into an epic + child beads with real ordering and blocking an agent drains autonomously." |
| 6 (Sat) | Bluesky | **Spotlight: stack-agnostic / verify-db-change** — proof over vibes. | "Stop signing off migrations on vibes. verify-db-change proves it against real Postgres: schema per tenant, SQL inside BEGIN…ROLLBACK, reversibility on a throwaway clone." |
| 7 (Sun) | — | Off. | — |
| 8 (Mon) | LinkedIn + X | **"Why I rejected X"** — the credibility post, straight from the 001 cut list. | "I cut more skills than I shipped. testing-trophy was hardcoded to one repo. dev-browser overlapped my verification tooling. article-summarizer is a one-line prompt. Curation is the product." |
| 9 (Tue) | X | **Spotlight: ralph-tui** — specs written for a machine executor. | "ralph-tui-prd writes a PRD where verification criteria and atomicity are first-class — because the reader is an autonomous executor, not a human." |
| 10 (Wed) | — | Off. | — |
| 11 (Thu) | X | **Spotlight: rust-perf** — adapts before it adds. | "rust-perf checks what's already in your repo (criterion, hotpath, a custom allocator) before suggesting tools. flamegraph → pprof → PGO+BOLT, in that disciplined order." |
| 12 (Fri) | Bluesky | **Spotlight: pr-review-coach** — the second-order loop. | "The reviewer that audits its own past reviews: pr-review-coach clusters your repo's real atom vocabulary and surfaces contradictions to harden into the skill." |
| 13 (Sat) | — | Off. | — |
| 14 (Sun) | LinkedIn | **Two-week reflection / generosity** — what landed, invite contribution. | "Two weeks in. The skill people latched onto was [X]. Here's what I learned about what 'curated' has to earn — and how to propose one (CONTRIBUTING.md has the bar)." |

Coverage check: one spotlight for each enabling-tech category (allsource-prime hero day 2, chronis day 5,
ralph-tui day 9, stack-agnostic days 6/11/12), one "why I rejected X" credibility post (day 8, reusing the
001 cut list), and one behind-the-curation post (day 3). All skills named exist in the repo.

---

## 5. Discovery hygiene (do-once, high-leverage)

Dev social is primary; this is the tight, set-and-forget layer underneath it.

- **GitHub topics** (repo → About → ⚙ → Topics): `claude`, `claude-code`, `claude-skills`, `agent-skills`,
  `ai-agents`, `mcp`, `developer-tools`, `rust`. These are how the directory crawlers and search find you.
- **Repo "About" description**: paste the short positioning one-liner from §1. Add the repo URL to the
  Website field if you have a landing page; otherwise leave blank rather than padding.
- **Social preview image** (Settings → Social preview, 1280×640): make it the *hero* frame, not a logo. The
  most shareable single image is the "Same repo, second review — it remembered" calibration line over a dark
  terminal background, with the repo name and "Twelve Claude skills, curated by exclusion." A clean OG image
  is what makes the link unfurl well on X/LinkedIn/Bluesky — this is the highest-leverage do-once item.
- **Pin the launch X thread** to your profile, and **pin the repo** to your GitHub profile.
- **Honest directory submissions** (only where it genuinely fits — no spray):
  - The community **`awesome-claude-code` / awesome-claude-skills** lists on GitHub (search the topic
    `awesome-claude`); open a PR adding your repo under a skills/curated section, with the one-liner.
  - Any **Claude skill directory / registry** that accepts community submissions — submit once with the
    one-liner and the four-category framing; do not resubmit.
  - Post once in a relevant Claude/Anthropic developer community (e.g. an official Discord's
    showcase/share channel) — as a "here's a thing I made and why," not a drop-and-run link.

Skip: paid placement, mass DMing, cross-posting the same link into unrelated subreddits. None fit the
honest single-person motion.

---

## 6. Lightweight success signals (first 2 weeks)

Four metrics, each with what it actually tells you. No fabricated targets — read direction, not absolutes.

1. **GitHub stars trajectory (shape, not number).** A flat line after the launch spike means the *hook*
   didn't land; a slow steady climb between posts means the spotlights are doing real work. Implication: if
   flat, change the opening line (lead harder with "the reviewer that remembers"), not the cadence.

2. **Clone / unique-visitor traffic (Insights → Traffic) vs. star ratio.** High visitors but few stars =
   people look and bounce; the README's first screen isn't converting. Implication: tighten the top of the
   README or the OG image, not the social copy.

3. **Reply quality on the launch thread, especially to the "tell me which one you'd cut" CTA.** Substantive
   replies (people naming a skill, arguing a no, asking how the prime_* memory works) signal the *thesis*
   connected with practitioners — the audience-build that matters more than raw likes. Implication: whoever
   engages here is your earliest word-of-mouth; reply to every one.

4. **Inbound that references a specific skill by name** (a quote-post, a "I tried verify-db-change" reply, a
   CONTRIBUTING-style issue/PR). One of these is worth more than fifty silent stars: it means a skill earned
   a developer's actual trust. Implication: that named skill is your real hero — promote *it* harder in
   weeks 3+, regardless of which one you guessed.

If none of the four move after the full two weeks, the likely cause is reach, not message — repeat the hero
demo (day 2 artifact) as a standalone post and ask one developer whose work you respect to take a look. That
is the honest ceiling of single-person organic launch, and it's enough to start.
