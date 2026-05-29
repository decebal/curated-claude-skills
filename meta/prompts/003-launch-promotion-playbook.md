<objective>
Produce a concrete, execution-ready launch and promotion playbook for the curated Claude skills repository built in 002, optimized to maximize the realistic chance it gains traction (stars, installs, word-of-mouth) on GitHub. The focus is **developer social** (X/Twitter, LinkedIn, Bluesky) — the matt-pocock-style audience-build motion. The end goal is a plan the author can act on the same week with ready-to-post copy, not a generic marketing essay.

Who this is for: the repo author (a solo developer, not a marketing team) who needs a credible, low-overhead path from "repo is live" to "developers are discovering and sharing it."
</objective>

<context>
Read `./curation/skill-selection.md` (from 001) and the built repo at `./repo/` (from 002), especially `./repo/README.md`. The playbook must reference SPECIFIC skills and the SPECIFIC enabling-technology categories (allsource-prime, chronis, ralph-tui, stack-agnostic) — those uniquely enabling technologies are the most shareable, "I haven't seen this before" hooks, so build the narrative around them.

Study https://github.com/mattpocock/skills (and how matt pocock promotes his work) to model what actually travels in dev social: a strong opinionated thesis, a single crisp demo, generosity, and consistency over volume. Read ./CLAUDE.md if present.

Honesty constraint: this is organic, single-person promotion. Do NOT propose tactics that require a budget, a team, or an existing large following. Plan for someone starting from a modest audience and earning attention with substance.
</context>

<deliverables>
Create `./promotion/launch-playbook.md` containing:

1. **Positioning one-liner** — the single sentence that should appear in every post, the repo description, and the social bios. Derived from 001's curation thesis. Make it about taste + the enabling-tech differentiator, not feature count.

2. **The hero hook** — identify the ONE skill or ONE enabling-technology category most likely to make a developer stop scrolling (likely allsource-prime, chronis, or ralph-tui, since they are unfamiliar and concrete). Explain why, and how to demo it in a single screenshot/clip/GIF.

3. **Launch-day kit (ready to post copy):**
   - An X/Twitter launch thread (5–8 tweets): hook → the curation thesis → 2–3 standout skills with the enabling-tech angle → install line → call to action. Write the actual tweet text.
   - A LinkedIn post (longer-form, narrative, why-I-built-this framing).
   - A Bluesky post (terser, dev-native tone).
   Each post written verbatim, ready to paste.

4. **Two-week cadence** — a day-by-day light schedule (≤1 post/day) of follow-up content: one skill spotlight per category, a "why I rejected X" credibility post (reuse the 001 cut list), a behind-the-curation post. Provide the angle + a one-line draft for each.

5. **Discovery hygiene (do-once, high-leverage):** the non-social actions that compound — GitHub topics/tags to set, a strong repo description + social preview image note, where the curated nature warrants submission (relevant awesome-lists, Anthropic/Claude skill directories) framed honestly as "submit if it genuinely fits." Keep this tight; the primary channel is dev social.

6. **Lightweight success signals** — 3–4 metrics to watch in the first 2 weeks and what each tells the author about whether to keep pushing or rethink positioning.
</deliverables>

<constraints>
- Every piece of copy must be paste-ready, in the author's plausible voice (confident, technical, not hype-y) — because copy the author has to rewrite won't get posted.
- Anchor claims in real repo contents; never reference a skill or capability that isn't actually in ./repo/.
- No fabricated metrics, fake urgency, or growth-hacking gimmicks — they read as inauthentic to a dev audience and damage the curation-trust positioning.
</constraints>

<verification>
Before declaring complete, verify:
- Every skill/category named in the playbook actually exists in ./repo/ (cross-check against README).
- The launch thread, LinkedIn post, and Bluesky post are each complete and paste-ready, not outlines.
- The hero hook is a specific, demonstrable thing — not "the whole repo."
- Nothing in the plan assumes budget, team, or a pre-existing large following.
</verification>

<success_criteria>
- ./promotion/launch-playbook.md exists and could be executed by the author in one focused session.
- The dev-social motion is the clear spine; aggregator/SEO actions are present but secondary.
- The enabling-technology differentiators (allsource-prime, chronis, ralph-tui) are the load-bearing hooks of the narrative.
</success_criteria>
