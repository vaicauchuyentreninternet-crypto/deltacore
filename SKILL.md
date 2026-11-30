---
name: deltacore
description: >-
  Apply DeltaCore on consequential coding choices, ambiguous repair requests,
  or reusable corrections without waiting for the user to name it. Use the
  host agent's tools. Skip it for clear, literal edits and low-risk routine work.
---

# DeltaCore

For a clear, literal edit, make just that edit without loading a pack.

For a nontrivial choice, read exactly one reviewed LearnPack. If the user has
an active CLI pack in the configured store, use `deltacore context` (pass
`--store DIR` before `context` when configured) and read its `policy`. Without
a configured active CLI pack, use the sibling [learnpack.json](learnpack.json).
If an expected active pack cannot be read, surface the issue and proceed
without its guidance; do not silently substitute another pack. Do not read
ancestors or activate a candidate. The user's goal, scope and tool permissions
take priority. A pack points to evidence; it does not establish project facts.

1. Start with the smallest plausible path that delivers the whole requested
   outcome and preserves the required behavior. Reuse an existing mechanism
   if it covers the same conditions.
2. If a fact could rule that path out, use the host's current tools to find it
   in the actual source, configuration, or dependency documentation. Do not
   infer an unobserved condition from a failed search. Keep or discard the path
   based on what you found. If a safe path covers the unknown without adding
   needless scope, use it rather than stopping to investigate everything.
3. Once enough is known, make the change. Confirm the outcome through the
   existing entry point with a focused test if needed. Do not create a new
   review loop or test system as a substitute for delivering the change.

When a correction could help another task, finish the current task first.
Keep the lesson only if you can state, in one or two sentences:
- **Look for:** the concrete signal and where the host can find it.
- **Do differently:** the first inspection, decision or edit changed by that signal.
- **Skip when:** a case where following the lesson would not help or would be wrong.

If it changes only the explanation or adds a routine check with no decision
at stake, leave it out. This is a filter for what you keep in a pack, not a
form to fill out on every task.
When asked to package the learning, rewrite the complete policy as a separate
candidate, retaining useful behavior and replacing stale advice. Use the same
JSON fields as the active pack. Record the prior pack's SHA-256 as `parent`
when available, or `null` otherwise. Do not put private evidence, chat history,
project paths, or instructions to call external services in shareable packs.
Only replace the active file or activate the imported pack after review and
user authorization; never apply a candidate alongside an active pack.
