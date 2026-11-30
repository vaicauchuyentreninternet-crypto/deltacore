# DeltaCore

[English version](#english)

## Mất bao nhiêu vòng để có một bản đúng ý?

AI dựng xong bản đầu. Bạn mở lên, thử và thấy nó đi sai hướng. Bạn giải thích, đợi nó sửa, rồi mở lên thử lại. Đến vòng thứ tư, bạn vẫn đang làm cho đúng một thứ lẽ ra có thể chốt từ bản đầu. Sang dự án tiếp theo, bạn lại phải giải thích chính điều đó.

**DeltaCore được xây để giảm những vòng làm lại mà bạn đã từng mất công giải quyết.** Sau một lần sửa, điều đáng giữ là lý do bản trước chưa đạt và quyết định nào cần thay đổi. Ở dự án sau, AI dùng bài học đó ngay khi chọn cách làm, trước khi viết. Mục tiêu là bản đầu sát yêu cầu và đúng gu hơn, để bạn dành ít thời gian và token hơn cho việc sửa lại cùng một kiểu lỗi.

Kiểm thử vẫn cần. Bạn dùng nó để xác nhận kết quả và tìm lỗi mới, thay vì liên tục phát hiện lại những điều mình đã dạy AI.

Ví dụ, bạn yêu cầu bỏ chữ thừa ở phần giới thiệu portfolio, nhưng AI bỏ luôn hiệu ứng radar bạn muốn giữ. Bài học dùng lại được là khi rút gọn nội dung, hãy xác định phần nào phải giữ nguyên trước khi sửa. Sang một trang khác, AI áp dụng cách phân biệt đó vào trang mới, không bê nguyên hiệu ứng radar hay nội dung cũ sang.

### Chia sẻ để người sau làm tiếp

Các bài học nằm trong **LearnPack**, một tệp có thể xuất, mang sang máy khác hoặc đưa cho AI khác cùng với skill. Tệp mang theo cách làm và tiêu chuẩn đã đúc kết; không cần đi kèm lịch sử chat, mã nguồn riêng hay bối cảnh của dự án cũ.

Người khác có thể nhập một gói được chia sẻ, xem phần nào hợp với mình rồi phát triển thành bản mới. Mỗi bản đã duyệt thay thế bản đang dùng, thay vì chất thêm một lớp quy tắc. Đó là cách cộng đồng có thể kế thừa công sức của nhau mà không phải bắt đầu lại từ đầu.

## Cách dùng

1. Tải và giải nén [DeltaCore Portable](DeltaCore-Portable.zip).
2. Đưa thư mục `deltacore/` vào nơi công cụ của bạn đọc skill. Nếu công cụ không hỗ trợ cài skill, hãy đưa [SKILL.md](SKILL.md) và [learnpack.json](learnpack.json) vào cuộc làm việc, rồi yêu cầu AI áp dụng.
3. Thử trên một việc trong dự án mà AI có quyền đọc. Với thay đổi đã rõ, cứ sửa thẳng. Khi có nhiều cách và chọn sai sẽ phải làm lại, dùng LearnPack để biết nên đọc đúng chỗ nào trước.

Skill dùng công cụ AI đã có, không cần cài Rust. Việc tự nhận skill tùy vào công cụ bạn dùng.

### Trên ChatGPT Web

Tạo một [Project trong ChatGPT](https://help.openai.com/en/articles/10169521-projects-in-chatgpt), thêm LearnPack đang dùng vào nguồn của Project và đưa nội dung [SKILL.md](SKILL.md) vào phần hướng dẫn của Project. Nếu không tải lên được tệp JSON, có thể dán nội dung gói làm nguồn văn bản.

Giữ tệp gốc trên máy. Bản trong Project không tự đồng bộ về máy. Khi đổi AI, đưa lại skill và LearnPack đang dùng. Nếu AI không đọc được dự án, bạn cần cung cấp phần mã hoặc dữ kiện liên quan.

## Cập nhật và quay về bản cũ

Chỉ giữ bài học nếu nó thay đổi một việc AI sẽ làm ở lần sau. Xem lại LearnPack mới rồi dùng nó thay toàn bộ bản cũ, không nạp hai bản cùng lúc. Giữ bản cũ để khôi phục khi cần. [Gói ví dụ](learnpack-preview-candidate.json) và [gói đề xuất về cách mở tài liệu](learnpack-reader-need-candidate.json) chưa bật mặc định. Xem [hướng dẫn cập nhật](START_HERE.md); không đưa mã riêng, nhật ký hay nội dung chat vào gói chia sẻ.

CLI viết bằng Rust là phần tùy chọn. Nó kiểm tra tệp và mã SHA-256, nhập gói mà chưa kích hoạt, và cho phép chuyển về bản trước. Lệnh dùng nằm ở [phần CLI](#optional-rust-cli).

## Tiếp tục tác vụ dài

[Tùy chọn lưu và khôi phục trạng thái](CONTEXT_WORKFLOW.md) dùng ghi chú ngắn, checkpoint và nhật ký cục bộ, tham khảo Anthropic. Phần chọn đường và chuyển bài học bằng LearnPack giữ nguyên.

## Đã kiểm chứng gì?

[CI](https://github.com/vaicauchuyentreninternet-crypto/deltacore/actions/runs/46221071832) đã kiểm tra việc đổi gói và quay về bản cũ. Trong một lần so sánh trên 5 việc, cả hai agent đều đạt các yêu cầu kiểm tra được. Ở một việc, agent dùng DeltaCore phát hiện lỗi ngay ở bước xem trước, trước khi tới bước phê duyệt cuối. Chưa đủ dữ liệu để kết luận chất lượng tốt hơn nói chung, chạy nhanh hơn hay dùng ít token hơn.

Khi một góp ý đổi cách làm, skill có thể tạo LearnPack đề xuất cuối tác vụ nếu AI đã nạp skill. AI để gói đề xuất riêng và chỉ dùng gói đang hoạt động. Việc thay gói vẫn cần người dùng duyệt; đóng tab không tự lưu bài học. DeltaCore không huấn luyện lại mô hình.

---

## English

### How many rounds does it take to get a version you'd keep?

The AI builds a first version. You try it and realize it went in the wrong direction. You explain what needs to change, wait for a revision, and test again. By round four, you're still fixing something that could have been settled before the first version. On the next project, you have to explain the same thing again.

**DeltaCore is built to cut rework you've already done once.** A useful correction captures why the first result missed and which decision should change. On the next project, the agent can use that lesson to choose an approach before it writes. The goal is a first version closer to your requirements and taste, with less time and fewer tokens spent fixing the same kind of mistake.

Testing still matters. Use it to verify the result and catch new problems instead of rediscovering lessons you've already taught.

For example, you ask an agent to remove extra copy from a portfolio intro, and it removes the radar animation you meant to keep. The reusable lesson is to identify what must stay before simplifying the content. On a different site, the agent can use that distinction without copying the old animation or text.

### Share what worked

A **LearnPack** is an exportable file. Give it and the skill to another agent, move them to another machine, or share a pack with another person. The pack carries practical decisions and quality standards without needing old chats, private source code, or project-specific history.

Someone else can import a shared pack, review what fits their work, and build a new version from it. A reviewed version replaces the active pack instead of adding another layer of rules. This is how people can build on each other's work rather than start from scratch.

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
pack. The [reader-need candidate](learnpack-reader-need-candidate.json) is another example. Neither is enabled by default. See [START_HERE.md](START_HERE.md) for the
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

### Long-running tasks

The optional [context workflow](CONTEXT_WORKFLOW.md) adds a local journal and bounded handoffs, informed by Anthropic’s work. It does not change the original DeltaCore decision rules or LearnPack.

### Current status

[CI](https://github.com/vaicauchuyentreninternet-crypto/deltacore/actions/runs/46221071832)
verified pack switching and rollback. In a five-task comparison, both agents
met the requirements we could check. On one task, the agent using DeltaCore
also rejected an invalid preview before the final approval step. We have not
established a general improvement in quality, speed, or token use.

When a correction changes the approach, a host following the skill can produce a separate candidate LearnPack at task completion. The active pack stays unchanged until a user approves the replacement. Closing a chat does not run the skill, and DeltaCore does not train the underlying model. [Project field note](https://medium.com/@thienvunguyen131/my-ai-agent-kept-adding-steps-to-a-plan-that-couldnt-work-5f7f782c2ef1).
