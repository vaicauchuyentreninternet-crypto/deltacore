# DeltaCore

**Learn a better way to solve the problem. Replace the old way.**

A Rust engine plus a portable LearnPack for coding and general-purpose agents.
A correction should help with an unfamiliar task, not just explain how the last
project was fixed. The agent sees one complete behavior snapshot, not a history
of accumulated rules.

## What's different in v0.2

The first prototype hard-coded the decision in Rust and fed two renamed copies
of the same input to the demo. That tested loading, not transfer. This version
removes the hard-coded choices. Rust verifies and selects the snapshot; the
host agent receives the active policy and the **raw task**. An entirely new
policy can be imported without a source change or predefined task labels.

```sh
cargo test
cargo run -- --store demo-store demo
```

This deterministic smoke test shows replacement and rollback. It does not call
a model or establish that the policy improves an agent.

## Use the active snapshot

```sh
id=$(cargo run --quiet -- digest pack-v2.json)
cargo run --quiet -- import pack-v2.json "$id"
cargo run --quiet -- activate "$id"
cargo run --quiet -- context
```

For a downloaded pack, obtain the expected digest from a separately trusted
release source; computing a digest of an unknown download does not authenticate
it. Review the policy before activating it. Import does not activate or execute
anything. The agent's existing permissions and user requirements always win.
`context` contains only the current policy and digest, never its ancestors.

To move a v0.1 pack forward, use `migrate OLD_JSON NEW_JSON` and review the new
file before import. Migration extracts the descriptive prose and records the
source digest; it does not emulate v0.1's hard-coded commands. The original
bytes and previous implementation remain separate. See [SKILL.md](SKILL.md).

## Measure transfer, not just loading

```sh
python3 benchmark.py prepare trial
# Run each prompts.json item once, in a fresh context, with the same model and
# budget. Put the actual first answers in blind-review.json or a copy.
# An independent reviewer fills "checks" without viewing private-key.json.
python3 benchmark.py score trial trial/graded.json
```

The starter covers unrelated raw tasks and a negative control where only a small
revision is called for. The labels appear only after reviewing. Record the model,
token use and latency separately and report prompt overhead. The included cases
are public smoke cases, **not held-out evidence** once seen: use cases written by
someone who hasn't seen the pack and keep them out of the learning data. No model
results are shipped with this version. No model training is implemented.

## Contribute

Send a synthetic or properly licensed correction and a complete replacement
policy. Show one different project where it helps and one case where applying it
would be wrong. Do not include private conversations, credentials, or client
code. Better results on fresh tasks matter more than a longer policy.
