# DeltaCore

**Make a correction change what your agent does next time.**

An agent fixes a mistake in one project, then makes the same kind of mistake in
the next. DeltaCore turns the correction into a portable **LearnPack** that
tells the agent what evidence to look for before choosing a fix. It uses the
agent's existing tools and keeps one active policy rather than stacking rules.

## Try it

1. [Download DeltaCore Portable](DeltaCore-Portable.zip) and unzip it.
2. Put the `deltacore/` folder where your agent loads skills. If it has no skill
   installer, give it [SKILL.md](SKILL.md) and [learnpack.json](learnpack.json)
   together as context. No Rust or extra code reader is needed.
3. Give the agent a real task. For a clear edit, it should do just that edit.
   For a choice where a wrong assumption would cause rework, it should use
   DeltaCore without waiting for you to name it, if the host supports automatic
   skill selection.

See [START_HERE.md](START_HERE.md) for replacing and rolling back a pack.

## What makes a lesson worth keeping?

A lesson should answer three practical questions:

- **What should the agent look for?** Name a signal it can find with its tools.
- **What does that change?** The evidence should change a read, a decision, or
  the first edit. If it changes only the explanation, leave it out.
- **When should it skip the lesson?** Name a case where applying it would waste
  time or produce the wrong result.

**Example.** A preview said a change passed, but the final approval rejected
the same evidence. The lesson is not “check previews more.” When both steps
promise the same decision, read both call sites and find the requirement they
should share before changing either one. Skip this lesson when the preview is
intentionally allowed to be more permissive.

[View the example replacement pack](learnpack-preview-candidate.json) for a
complete policy, not a patch layered over the default. Review a candidate
before replacing the active pack; the example is not activated by default.

## Optional Rust CLI

The CLI validates pack format and digest, imports without activating, and
allows switching back to an earlier pack. It does not judge whether a lesson
is correct. Try it with an unused local store:

```sh
cargo test
cargo run -- --store demo-store demo
```

For a reviewed pack, use `digest FILE`, `import FILE SHA256`, `activate SHA256`,
`context`, and `export NEW_FILE`. Put `--store DIR` before the command to use a
specific store. For a downloaded pack, get the expected digest from a trusted
release source independently and review its policy. With an active CLI pack,
the agent uses its policy **instead of** the bundled file, never both.

## Evidence and limits

[CI](https://github.com/vaicauchuyentreninternet-crypto/deltacore/actions/runs/46221071832)
verified switching packs and rolling back. In one small five-task comparison,
both agents met the requirements that could be checked; DeltaCore caught a
mismatch earlier in one case. That does not demonstrate a general advantage,
fewer tokens, or a faster workflow. The skill guides decisions; it cannot
guarantee that the host follows it or automatically train the model.
`benchmark.py` is an optional starter for comparisons, not a per-task step.

Share a complete replacement policy only after review. Keep private code,
logs and conversations out of shared packs. Include one example where the
lesson changes the first move and one where it should be ignored.

[Project field note on Medium](https://medium.com/@thienvunguyen131/my-ai-agent-kept-adding-steps-to-a-plan-that-couldnt-work-5f7f782c2ef1)
