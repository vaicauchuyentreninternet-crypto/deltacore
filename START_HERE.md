# DeltaCore | Dùng skill trước, không cần cài Rust

1. Giải nén. Đưa thư mục `deltacore/` có `SKILL.md` và `learnpack.json` vào nơi agent của bạn đọc skill. Nếu agent không có chỗ cài skill, đưa hai file đó vào cuộc làm việc và yêu cầu agent áp dụng skill. Agent phải có sẵn công cụ đọc hoặc tìm trong dự án để lấy bằng chứng.
2. Giao việc thật. Với việc nhỏ, agent làm thẳng. Với việc có nhiều đường, agent dùng gói học để biết nên nhìn đâu trước, rồi dùng code thật để chọn và thực hiện.
3. Chỉ giữ bài học nếu nói được ba điều: cần tìm dấu hiệu nào, nó làm đổi hành động nào, và khi nào nên bỏ qua. Khi góp ý làm đổi hướng, skill đề xuất một file LearnPack mới **thay toàn bộ policy**, không nối thêm câu lệnh. [`learnpack-preview-candidate.json`](learnpack-preview-candidate.json), nằm trong `examples/` ở bản ZIP, là ví dụ từ tình huống xem trước báo đạt nhưng bước thực hiện lại từ chối cùng một quyết định. Đây là bản đề xuất, **chưa nạp làm mặc định**.
4. Đọc và duyệt gói mới. Nếu không dùng CLI, giữ bản cũ ở ngoài thư mục skill rồi thay file `learnpack.json` bằng gói đã duyệt. Để quay lại, khôi phục file cũ. Chỉ chia sẻ gói đã loại dữ liệu riêng và đã được phép chia sẻ.

Nếu đang dùng lõi Rust, giữ nguyên lệnh `import`, `activate`, `context` và `export` của repo. CLI chỉ trả về gói đã kích hoạt; file đi kèm không được nạp chồng lên CLI. Khi nhập gói tải từ người khác, đối chiếu SHA-256 với nguồn phát hành đáng tin riêng, không chỉ tính lại hash của file nhận được.

Nếu sửa xong mà người dùng vẫn nhắc lại cùng một mục tiêu, xem lại hướng làm trước khi sửa tiếp. Gói đề xuất để riêng, không tự kích hoạt. Trên công cụ chỉ có chat, AI có thể trả nội dung JSON để bạn tự lưu; việc đóng tab không chạy skill.

Bản này là skill và gói học có thể chuyển giữa agent. Nó không tự huấn luyện model và chưa chứng minh giúp agent chạy nhanh hơn.

Tác vụ dài có thể dùng [quy trình trạng thái tùy chọn](CONTEXT_WORKFLOW.md). Nó không thay LearnPack mặc định.
