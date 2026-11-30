---
name: deltacore
description: >-
  Use a reviewed LearnPack to choose a feasible path before a consequential
  code change. Reuse the host agent's read and search tools; skip the process
  for a clear, literal edit.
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

When a correction would change what you do on another task, finish the
current task and capture what you would look for sooner and when it matters.
When asked to package the learning, rewrite the complete policy as a separate
candidate, retaining useful behavior and replacing stale advice. Use the same
JSON fields as the active pack. Record the prior pack's SHA-256 as `parent`
when available, or `null` otherwise. Do not put private evidence, chat history,
project paths, or instructions to call external services in shareable packs.
Only replace the active file or activate the imported pack after review and
user authorization; never apply a candidate alongside an active pack.
