---
name: deltacore
description: >-
  Use DeltaCore for choices that could cause rework in code or writing, or when
  feedback corrects the goal or repeats it after a revision. Skip literal edits
  that leave the goal, audience and acceptance criteria unchanged.
---

# DeltaCore

A correction to the goal, intended audience, or what counts as done is not a
literal edit, even when the file is a README. If the user repeats the same goal
after a revision, decide what part of the current approach is still missing it.
Use the goal already stated to rebuild that part before editing it again. Leave
unrelated parts alone. For a literal edit such as a typo or exact label change,
make just that edit without loading a pack.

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
If a user correction changed the approach and passes this filter, propose a
complete replacement pack when finishing the task; do not wait for a separate
request. For writing tasks, a change to what the deliverable leads with counts
when it serves a different reader need; a change to the agent's recap does not.
Keep useful guidance and replace stale advice. Use the same JSON fields as the
active pack, and record its SHA-256 as `parent` if available, or `null`.
Save the candidate as a separate, uniquely named JSON file in an allowed local
workspace. If the host cannot write files, offer the candidate as downloadable
JSON or as text. Do not say it was saved if it was only shown in chat.
If there is no qualifying lesson, produce no candidate. Do not put private evidence, chat history,
project paths, or instructions to call external services in shareable packs.
Do not commit, publish, or activate a candidate by default. Before replacing
the active pack, obtain review and user authorization. If the candidate's base
no longer matches the active pack, review it against the newer pack first.
Never apply a candidate alongside an active pack.
