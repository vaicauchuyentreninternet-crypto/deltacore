# DeltaCore

**Replace agent behavior. Don't stack instructions.**

When an agent fails, keep the lesson that prevents the mistake in another project.
Publish it as a replacement snapshot, not another paragraph tacked onto the old prompt.

DeltaCore 0.1 is a Rust CLI and an experimental LearnPack format. The CLI keeps
exactly one active snapshot per local store. A newer snapshot carries its lineage
but never loads the parent as a runtime dependency. You can activate an archived
snapshot to roll back.

## Try the demo

Install Rust and Cargo, clone the repository, then run:

```sh
cargo test
cargo run -- --store demo-store demo
```

Use a new store name to rerun the demo. No model, API key, or live application is used.

| Synthetic case | Old snapshot | New snapshot |
| --- | --- | --- |
| Background refresh before a form's first keystroke | No recommendation | Preserve user state |
| Order sync while a note is held by the user | Not evaluated in demo | Preserve user state |
| User explicitly clicks Reset | Not evaluated in demo | No recommendation |
| Background update to unowned data | Not evaluated in demo | No recommendation |

The new principle is about ownership, not a particular form: background work
preserves user-owned state. Tests include an explicit-reset negative control.
Both domains deliberately share the same normalized input; this proves snapshot
replacement and rule portability, **not** that an LLM can infer ownership from an
unseen repository.

## Integration boundary

See [the skill](SKILL.md) for how to supply the active snapshot to an agent.
`deltacore active` and `deltacore decide SIGNAL.json` emit JSON. Import checks an
expected SHA-256 digest and schema without activating or executing the pack;
`activate DIGEST` explicitly replaces the active snapshot. `export NEW_FILE`
re-emits the active pack's original bytes. Trust the source independently: a
digest verifies bytes, not authorship. Review shared packs before showing text
to an agent. A pack never grants permissions.

Example for a checked-out, trusted fixture:

```sh
id=$(cargo run --quiet -- digest pack-v2.json)
cargo run --quiet -- import pack-v2.json "$id"
cargo run --quiet -- activate "$id"
cargo run --quiet -- active
```

The demo can be run offline once dependencies are fetched. Rust 1.70+ language
features are used; use current stable Rust for dependencies. The project is
experimental. No model fine-tuning, autonomous lesson extraction, patching,
marketplace or benchmark improvement is claimed.

## Contribute a transferable lesson

Propose an old principle and a **replacement**, a case from a different
project/domain, and a case where the replacement must not apply. Use synthetic
or appropriately licensed examples. No private chats, credentials or customer
code. A stronger proposal includes first-patch results, a baseline under the
same budget and a held-out case.

Next experiment: same agent and model, unseen repositories, compare no pack,
static notes and one replacement snapshot. Record first-patch quality before
feedback, repeated errors, total tokens and time. Do not infer generalization
from the bundled demo.
