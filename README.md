# DeltaCore

DeltaCore is a skill for carrying lessons from one coding task to the next.
It stores reusable guidance in a file called a **LearnPack**. You can give the
same file to a different agent without transferring your chat history.

For example, suppose a preview accepts a change that the final step rejects.
If both steps promise the same decision on the same input, the agent should
read both decision paths before editing either one. If the preview only checks
whether a draft is ready for review, the difference may be intentional. A
LearnPack records both the first action to take and the exception.

## Use it with an agent

1. Download and extract [DeltaCore Portable](DeltaCore-Portable.zip).
2. Put the extracted `deltacore/` folder where your agent loads skills. If
   your agent does not support skill folders, give it [SKILL.md](SKILL.md)
   and [learnpack.json](learnpack.json) as context and ask it to apply them.
3. Give the agent a task in a repository it can read. For a clear edit, it
   should make the edit directly. For a decision that could cause rework, it
   should use the pack to identify what to read before choosing a fix.

The portable skill uses the agent's existing tools. It does not require Rust.
Whether the skill is picked up automatically depends on the agent.

### Use it in ChatGPT Web

In a [ChatGPT Project](https://help.openai.com/en/articles/10169521-projects-in-chatgpt),
add the active LearnPack as a source and use the project instructions to tell
ChatGPT to apply [SKILL.md](SKILL.md). Add the skill as a source too, or paste
its contents into the instructions. If the file picker does not accept JSON,
paste the pack as a text source.

Keep the original pack on your machine. The Project holds a copy; it does not
sync changes back to your file. To use another AI, give it the skill and the
same active pack. A chat without access to your repository can only work with
the code or evidence you supply.

## Update or roll back a pack

Keep a lesson when you can name the signal to look for, the first action it
changes, and when it should be skipped. If it only changes how the agent
explains its work, leave it out.

Review the next pack as a complete replacement rather than adding it on top of
the old one. Keep one pack active and archive the previous version for rollback.
The [preview example](learnpack-preview-candidate.json) shows a replacement
pack; it is not enabled by default. See [START_HERE.md](START_HERE.md) for the
manual update. Remove private code, logs, and conversations before sharing a
pack.

## Optional Rust CLI

The CLI checks the pack's format and SHA-256 digest, imports it without making
it active, and lets you switch between versions. It does not assess the
quality of a lesson. Try it in an unused local store:

```sh
cargo test
cargo run -- --store demo-store demo
```

The commands are `digest FILE`, `import FILE SHA256`, `activate SHA256`,
`context`, and `export NEW_FILE`. Set `--store DIR` before the command to
select a store. Before importing a downloaded pack, compare its digest with a
trusted release source and review its guidance. When the agent uses an active
CLI pack, it does not also load the bundled pack.

## Current status

[CI](https://github.com/vaicauchuyentreninternet-crypto/deltacore/actions/runs/46221071832)
verified pack switching and rollback. In a five-task comparison, both agents
met the requirements we could check. On one task, the agent using DeltaCore
also rejected an invalid preview before the final approval step. We have not
established a general improvement in quality, speed, or token use.

The current release supports manual pack updates. It does not capture lessons
automatically when a session ends, promote new packs on its own, or train the
underlying model. [Project field note](https://medium.com/@thienvunguyen131/my-ai-agent-kept-adding-steps-to-a-plan-that-couldnt-work-5f7f782c2ef1).
