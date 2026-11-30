# DeltaCore

[English version](#english)

## Vì sao có DeltaCore?

Bạn vừa mất vài vòng để chỉ cho AI vì sao một cách sửa không đúng. Sang cuộc trò chuyện mới hoặc đổi công cụ, AI lại chọn cách cũ. Bạn phải giải thích lại, dù bài học từ lần trước vẫn áp dụng được.

Ví dụ, màn hình xem trước báo một thay đổi hợp lệ, nhưng tới bước xác nhận thì hệ thống từ chối. Nếu hai bước phải cho cùng kết quả với cùng dữ liệu, hãy đọc điều kiện của cả hai trước khi sửa một bên. Nếu màn hình xem trước chỉ báo bản nháp đã sẵn sàng để duyệt, việc hai bước cho kết quả khác nhau có thể là đúng.

DeltaCore giúp lưu những bài học kiểu này vào một tệp gọi là **LearnPack**: dấu hiệu cần tìm, việc nên làm khác đi và khi nào không nên áp dụng. Bạn có thể đưa cùng tệp đó cho AI khác mà không cần chuyển cả lịch sử chat.

## Cách dùng

1. Tải và giải nén [DeltaCore Portable](DeltaCore-Portable.zip).
2. Đưa thư mục `deltacore/` vào nơi công cụ của bạn đọc skill. Nếu công cụ không hỗ trợ cài skill, hãy đưa [SKILL.md](SKILL.md) và [learnpack.json](learnpack.json) vào cuộc làm việc, rồi yêu cầu AI áp dụng.
3. Thử trên một việc trong dự án mà AI có quyền đọc. Với thay đổi đã rõ, cứ sửa thẳng. Khi có nhiều cách và chọn sai sẽ phải làm lại, dùng LearnPack để biết nên đọc đúng chỗ nào trước.

Skill dùng công cụ AI đã có, không cần cài Rust. Việc tự nhận skill tùy vào công cụ bạn dùng.

### Trên ChatGPT Web

Tạo một [Project trong ChatGPT](https://help.openai.com/en/articles/10169521-projects-in-chatgpt), thêm LearnPack đang dùng vào nguồn của Project và đưa nội dung [SKILL.md](SKILL.md) vào phần hướng dẫn của Project. Nếu không tải lên được tệp JSON, có thể dán nội dung gói làm nguồn văn bản.

Giữ tệp gốc trên máy. Bản trong Project không tự đồng bộ về máy. Khi đổi AI, đưa lại skill và LearnPack đang dùng. Nếu AI không đọc được dự án, bạn cần cung cấp phần mã hoặc dữ kiện liên quan.

## Cập nhật và quay về bản cũ

Chỉ giữ bài học nếu nó thay đổi một việc AI sẽ làm ở lần sau. Xem lại LearnPack mới rồi dùng nó thay toàn bộ bản cũ, không nạp hai bản cùng lúc. Giữ bản cũ để khôi phục khi cần. [Gói ví dụ](learnpack-preview-candidate.json) chưa bật mặc định. Xem [hướng dẫn cập nhật](START_HERE.md); không đưa mã riêng, nhật ký hay nội dung chat vào gói chia sẻ.

CLI viết bằng Rust là phần tùy chọn. Nó kiểm tra tệp và mã SHA-256, nhập gói mà chưa kích hoạt, và cho phép chuyển về bản trước. Lệnh dùng nằm ở [phần CLI](#optional-rust-cli).

## Đã kiểm chứng gì?

[CI](https://github.com/vaicauchuyentreninternet-crypto/deltacore/actions/runs/46221071832) đã kiểm tra việc đổi gói và quay về bản cũ. Trong một lần so sánh trên 5 việc, cả hai agent đều đạt các yêu cầu kiểm tra được. Ở một việc, agent dùng DeltaCore phát hiện lỗi ngay ở bước xem trước, trước khi tới bước phê duyệt cuối. Chưa đủ dữ liệu để kết luận chất lượng tốt hơn nói chung, chạy nhanh hơn hay dùng ít token hơn.

Bản hiện tại cập nhật LearnPack thủ công. Chưa tự ghi bài học khi kết thúc phiên, chưa tự chọn bản thay thế và không huấn luyện lại mô hình.

---

## English

### Why DeltaCore?

You spend a few rounds showing an AI why a fix is wrong. In a new chat or a different tool, it makes the same choice and you have to explain it again.

Suppose a preview accepts a change that the final step rejects. If both steps promise the same decision on the same input, read both decision paths before editing either one. If the preview only checks whether a draft is ready for review, the difference may be intentional.

DeltaCore records that kind of lesson in a **LearnPack**: what to look for, what to do differently, and when to skip it. You can give the same pack to another agent without transferring your chat history.

### Use it with an agent

1. Download and extract [DeltaCore Portable](DeltaCore-Portable.zip).
2. Put the extracted `deltacore/` folder where your agent loads skills. If
   your agent does not support skill folders, give it [SKILL.md](SKILL.md)
   and [learnpack.json](learnpack.json) as context and ask it to apply them.
3. Give the agent a task in a repository it can read. For a clear edit, it
   should make the edit directly. For a decision that could cause rework, it
   should use the pack to identify what to read before choosing a fix.

The portable skill uses the agent's existing tools. It does not require Rust.
Whether the skill is picked up automatically depends on the agent.

#### Use it in ChatGPT Web

In a [ChatGPT Project](https://help.openai.com/en/articles/10169521-projects-in-chatgpt),
add the active LearnPack as a source and use the project instructions to tell
ChatGPT to apply [SKILL.md](SKILL.md). Add the skill as a source too, or paste
its contents into the instructions. If the file picker does not accept JSON,
paste the pack as a text source.

Keep the original pack on your machine. The Project holds a copy; it does not
sync changes back to your file. To use another AI, give it the skill and the
same active pack. A chat without access to your repository can only work with
the code or evidence you supply.

### Update or roll back a pack

Keep a lesson when you can name the signal to look for, the first action it
changes, and when it should be skipped. If it only changes how the agent
explains its work, leave it out.

Review the next pack as a complete replacement rather than adding it on top of
the old one. Keep one pack active and archive the previous version for rollback.
The [preview example](learnpack-preview-candidate.json) shows a replacement
pack; it is not enabled by default. See [START_HERE.md](START_HERE.md) for the
manual update. Remove private code, logs, and conversations before sharing a
pack.

### Optional Rust CLI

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

### Current status

[CI](https://github.com/vaicauchuyentreninternet-crypto/deltacore/actions/runs/46221071832)
verified pack switching and rollback. In a five-task comparison, both agents
met the requirements we could check. On one task, the agent using DeltaCore
also rejected an invalid preview before the final approval step. We have not
established a general improvement in quality, speed, or token use.

The current release supports manual pack updates. It does not capture lessons
automatically when a session ends, promote new packs on its own, or train the
underlying model. [Project field note](https://medium.com/@thienvunguyen131/my-ai-agent-kept-adding-steps-to-a-plan-that-couldnt-work-5f7f782c2ef1).
