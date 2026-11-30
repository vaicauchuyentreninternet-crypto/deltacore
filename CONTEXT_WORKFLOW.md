# Lưu và tiếp tục tác vụ dài

**Nguồn ý tưởng.** Lớp quản lý trạng thái này bổ sung theo các bài viết của
Anthropic về [context engineering](https://www.anthropic.com/research/effective-context-engineering-for-ai-agents),
[harness cho tác vụ dài](https://www.anthropic.com/research/effective-harnesses-for-long-running-agents)
và [Agent Skills](https://www.anthropic.com/research/equipping-agents-for-the-real-world-with-agent-skills).
Đây là cách DeltaCore triển khai các ý tưởng đó; không phải bản sao mã
Anthropic. Chu kỳ 10 bước và mục tiêu khoảng 5.000 token là cấu hình thiết kế
của DeltaCore, không phải số liệu hay cam kết của Anthropic.

**Phần gốc của tác giả DeltaCore** vẫn là cách chọn đường từ kết quả cần đạt,
chỉ tìm dữ kiện làm đổi quyết định, học từ góp ý và chuyển cách làm giữa các
agent bằng LearnPack. LearnPack là bài học dùng lại giữa dự án; `./state` là
trạng thái riêng của một lần chạy. Không nhập hay đồng bộ hai thứ này với nhau.

## Cách tích hợp

1. **State to Disk.** Sau mỗi bước có kết quả, ghi tệp vào thư mục làm việc
   rồi chạy `record`. Nội dung nằm trong `./state/objects/`; mã tham chiếu
   ngắn và ghi chú nằm trong `./state/run.log`. Một tiến trình ghi cho mỗi run.
2. **Flat Window.** Host đưa `resume` vào phiên mới thay vì nạp lại hội thoại.
   Phần bàn giao có checkpoint và tối đa 10 ghi chú mới, giới hạn 12.000 byte.
   Khoảng 5.000 token là mục tiêu cho lớp bàn giao; số token thực còn phụ thuộc
   bộ tách token, prompt hệ thống và công cụ. Dữ liệu cần thiết đọc theo mã
   bằng `read`; không nạp cả log vào prompt.
3. **Checkpoint and Reset.** Khi `resume` trả `reset_due: true` (mặc định sau
   10 bước), host gọi `checkpoint` rồi tạo **phiên mới**, chỉ nạp phần bàn
   giao và hướng dẫn còn hiệu lực. Trước khi reset giữ mục tiêu, phần đã kiểm
   chứng, ràng buộc còn hiệu lực và việc kế tiếp. Helper không tự xóa context
   của phiên đang mở. Tác vụ ngắn không phải dùng lớp này.
4. **Cheap Recap.** Mặc định dùng ghi chú ngắn, không gọi model. Có thể nối
   một adapter do người dùng chọn bằng `--recap-exe`; adapter nhận phần bàn
   giao giới hạn qua stdin và trả tóm tắt tối đa 4.000 byte. Có thể dùng model
   nhỏ tại đó. Nếu adapter lỗi, không ghi đè checkpoint trước; có thể chạy
   lại không có adapter. Không có nhà cung cấp AI được bật sẵn.
5. **Replay Log.** `replay` chỉ đọc lại bản ghi để biết bước nào đã hoàn
   thành; không chạy lại lệnh hoặc hành động bên ngoài. Cùng ID và cùng nội
   dung có thể ghi lại an toàn. Nếu tiến trình dừng sau một hành động có tác
   động nhưng trước khi ghi ID, host phải đối chiếu kết quả trước khi thử lại.
6. **Skills.** Đóng gói việc phụ thật sự lặp lại thành mã hoặc skill cục bộ
   mà host có thể gọi, rồi dùng lại tên và đường dẫn ở bước liên quan. Host
   chỉ đọc skill được chọn. Log và LearnPack không tự cài hay thực thi mã từ
   bên ngoài, và không tự cấp quyền.

```sh
python context_state.py record sample ./result.json --note "Validated sample"
python context_state.py resume
python context_state.py checkpoint --goal "Validate export" --next "Check error path"
python context_state.py replay
```

Không ghi mật khẩu, token xác thực, toàn bộ lịch sử chat hay dữ liệu không
cần thiết. Giữ `state/` cục bộ và ngoài bản phát hành. Không dùng mô hình để
tóm tắt bước có tác động bên ngoài nếu điều đó làm mất thông tin xác minh.

## Đo tác động

Để đo riêng chi phí LearnPack, chạy Codex thường và Codex + LearnPack tuần tự
trên cùng đề ở hai phiên sạch; giữ nguyên đối số model và bộ test. Kiểm tra
nhánh thường không tự nhận DeltaCore từ thư mục cha hay thư mục skill của
người dùng. Đo lớp context riêng bằng cùng một tác vụ dài đủ qua checkpoint,
có và không dùng helper. Báo token thật từ host và chi phí recap riêng, không
suy từ số dòng hoặc chỉ số lần reset.
