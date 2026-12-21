# P-A48 · Nhập gói: «Lấy bản gói» cho bản ghi mô-đun có dòng `objects` riêng đã có ở máy

- **Tạo lúc** 2026-12-21 14:10 (UTC+07:00)
- **Ảnh hưởng đến** [P-M36](P-M36-codec-goi-tien-do-dang-ky.md) (ca 8, ca 13: đích đăng), mọi codec có bản ghi mô-đun mang dòng `objects` riêng sau này.
- **Bản sửa của** Không có. Lựa chọn E do chủ dự án chốt 21/12 13:54 (cách E2). Mô phỏng P-M36 (#500, câu 1) và báo cáo định kì 02:30 ngày 21/12 (🟠 1) chỉ ra: `standalone_module_action` (`import/apply/modules.rs`) chỉ có nhánh «Giữ bản máy». Chọn «Lấy bản gói» cho bản ghi đã có ở máy mà khác gói thì lượt nhập trả `conflict.state`, và bản ghi con của nó bị chặn. Theo P-A46, giữ bản máy thì bỏ bản ghi con của gói, nên nhập lại bản sao lưu cũ sẽ mất lần đăng của đích đó.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md) đã gộp 21/12 #480); **Mở khóa** [P-M36](P-M36-codec-goi-tien-do-dang-ky.md)

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A48`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | toàn tệp | 1–282 | 768 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/children.rs` | toàn tệp | 1–198 | 529 |
| 3 | `docs/phieu/P-M36-codec-goi-tien-do-dang-ky.md` | Bảng ca | 35–54 | 337 |

## Mục tiêu

Tác giả nhập lại bản sao lưu cũ của Truyện A. Đích đăng T1 có ở máy nhưng đã đổi tên, còn gói mang tên cũ và ba lần đăng mà máy không còn. Tác giả chọn «Lấy bản gói» cho T1: T1 mang tên của gói, ba lần đăng của gói được nạp, không còn `conflict.state`. Chọn «Giữ bản máy» thì vẫn như hiện nay.

## Bất biến

1. **Nhánh mới.** Bản ghi mô-đun có dòng `objects` riêng, đã có ở máy (không phải chỗ giữ chỗ, không xóa vĩnh viễn), khác bản gói, và quyết định của bản ghi là `TakeIncoming`: N1 thay bản ghi ở máy bằng bản gói **trong cùng giao dịch nạp**, qua codec của mô-đun (N1 không ghi bảng mô-đun; một chủ ghi). Kết quả đối chiếu của bản ghi là `take_incoming`.
2. **Bản ghi con đi theo cha.** Cha lấy bản gói thì bản ghi con của gói được nạp theo đường `Action::Replace` đã có của P-A45, P-A46; con chỉ có ở máy giữ hay bỏ theo quy tắc hiện hành của P-A46.
3. **Không đổi các nhánh khác:** chưa có ở máy, chỗ giữ chỗ, xóa vĩnh viễn, giống nhau, giữ bản máy, chưa quyết định (`conflict.state`) giữ nguyên.
4. **Cách codec thay bản ghi** do người làm đề xuất trong kế hoạch (ví dụ một phương thức mặc định của `RestoreCodec` mà codec ghi đè, hoặc dùng lại đường thay của bản ghi con), kèm lý do; TL duyệt trước khi viết mã. Không đổi chữ ký các phương thức đã có của trait.

## Bảng ca

Bộ thử dùng codec giả tối thiểu (khuôn bộ thử P-A46) có một bản ghi mô-đun mang dòng `objects` và một loại bản ghi con.

| # | Tình huống | Mong đợi |
|---|---|---|
| 1 | Bản ghi ở máy khác gói, chọn «Lấy bản gói» | bản ghi theo gói; kết quả `take_incoming`; không `conflict.state` |
| 2 | Như ca 1, gói có hai bản ghi con mà máy không có | hai bản ghi con được nạp |
| 3 | Như ca 1, chọn «Giữ bản máy» | như hiện nay: giữ bản máy, bỏ bản ghi con của gói |
| 4 | Như ca 1, không chọn | `conflict.state` như hiện nay |
| 5 | Codec báo lỗi khi thay | cả lượt nạp quay lui, kho như trước |
| 6 | Bản ghi giống nhau | `reuse` như hiện nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` (nhánh trong `apply/modules.rs`, phần trait nếu kế hoạch được duyệt, bộ thử).

## Hợp đồng

- Kết quả đối chiếu của bản ghi lấy bản gói là `take_incoming`, cùng tên với nhánh chưa có ở máy.
- Codec chưa cài cách thay thì N1 trả `conflict.state` như hiện nay (không đổi hành vi codec cũ).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; gói do Lilikan tạo.
- Ngoài miền: gói sửa tay; bản ghi mô-đun không có dòng `objects` (đi theo cha, P-A45).

## Tiến độ

- [x] Kế hoạch (phiên đầu): cách codec thay bản ghi
- [x] Ca đỏ theo Bảng ca
- [x] Nhánh mới và bộ thử
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Sáu ca của Bảng ca đạt; các ca của P-A45, P-A46 vẫn đạt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #527, Hà Đạt vòng 1, CI 5/5, gộp `be6f191` 21/12).

## Không làm

Cài cách thay cho codec `m09_pub` (P-M36 làm, ca 8 và ca 13); giao diện chọn quyết định (P-B24, P-B28).

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 tiếp tục, 3/3 mục phiếu, 1/1 Rust. Đọc thêm yêu cầu P-A48, mẫu PR và dòng N1 của SO_HUU.toml để kiểm phạm vi. Đối chiếu `package/{codecs,objects}.rs`, `object_registry`, `import/{mod,apply,parents,reconcile}.rs`, `reconcile/children.rs`, `apply/receipts.rs` để phân biệt tạo, thay, tiếp tục. Xem bộ thử nhập gói để dùng lại kho, codec và biên nhận. Tra hàm process của check_phieu_doc.py để cập nhật riêng mục lục P-A48.
- **Đã xong** Cả hai điều kiện duyệt kế hoạch. (1) Codec nhận cả lô đã ánh xạ, tập ID cần thay và ngữ cảnh con trong cùng giao dịch. Lô không thay giữ đường cũ. Codec cũ từ chối lô hỗn hợp. Ca 5 đọc lại tên đã thay và ba con trước lỗi, sau quay lui còn tên và con cũ, không có biên nhận lô lỗi. (2) Phân biệt Replace với Add qua ngữ cảnh con. Mở lại cùng việc sau commit giữ ID, biên nhận và kết quả hai con.
- **Kiểm** Trên mã cũ ca 1, 2, 5 và lô hỗn hợp đỏ. Ca 3, 4, 6 và tạo mới là hồi quy xanh. Đạt 110 ca nhập gói gồm P-A45/A46, fmt, Clippy, cargo test, SQLite, hợp đồng, mọi tools/check_*.py và ba lệnh pnpm. Máy thiếu sudo nên dùng Rust, pnpm và thư viện Tauri trong thư mục tạm.
- **Còn mở** Chờ duyệt PR #527. M9 thuộc P-M36.
- **Tiêu hao** 2 phiên. Môi trường không hiển thị % hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không có.
