# P-A09 · Mở kho, trạng thái kho và điểm Viết tiếp

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A04](P-A04-vong-ghi-ban-van.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md), [P-A11](P-A11-don-dep-lan-a.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Ca dùng cho `vault_open`, `vault_status` (N1) và `ed_resume_get`, `ed_resume_set` (N3): lần đầu tạo bản làm việc và ghi thư mục kho tác giả chọn, lần sau mở thẳng; Viết tiếp trả đúng Doc, revision và vị trí đã lưu; Mở gần nhất theo lần mở thành công.

## Đọc

- [Quyết định Kho · 02/12](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-12-02) và [Đặc tả luồng dữ liệu §5 Kho](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#kho)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §2.1 (bản làm việc và bảng `local_*`)
- [09 · N2](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-01) mục "Mở tài liệu và Viết tiếp"
- `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` bảng `local_resume_points`, `local_doc_opens`
- `docs/phat-trien/hop-dong/loi.toml` các mã `vault.*`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (mở kho), `crates/lilikan-core/src/foundation/n3_editor/` (Viết tiếp); kiểu Req/Res sinh vào `app/src/lib/types/gen/`.

## Hợp đồng

Theo `lenh_nen_v0.toml`. Lõi nhận đường dẫn do adapter đưa (thư mục dữ liệu ứng dụng cho bản làm việc, thư mục kho tác giả chọn); lõi không mở hộp chọn tệp. Lỗi: `vault.locked` khi tiến trình khác đang giữ kho; `vault.not_found` khi thư mục kho đã ghi không còn; `vault.format_newer`, `vault.read_only` theo `vault_capabilities`.

## Dữ liệu

Bộ tệp trong thư mục kho thuộc bước 5 (sao lưu); phiếu này chỉ ghi và kiểm đường dẫn. `ed_doc_open` thành công ở khung chính cập nhật `local_doc_opens`.

## Miền hỗ trợ

- MHT-02 và MHT-05 áp dụng cho bản làm việc SQLite và khóa tiến trình. Thư mục bộ tệp bị dời hoặc đổi đích liên kết trong lượt mở được báo qua trạng thái.
- MHT-01, MHT-03, MHT-04 và MHT-06 áp dụng cho kiểu số, mã lỗi, mốc UTC và lượt gửi lại trước mutation tiếp theo trên cùng đích.
- Điểm Viết tiếp cục bộ dùng đích, phiên bản và revision của Lilikan; Doc đã Lưu trữ hoặc mất trả rỗng kèm lý do.

## Tiến độ

- [x] `vault_open` lần đầu và lần sau, khóa tiến trình
- [x] `vault_status`
- [x] `ed_resume_set`, `ed_resume_get`
- [x] Ghi `local_doc_opens` khi mở thành công

## Nghiệm thu

- [x] Lần đầu `vault_open` trên thư mục trống: tạo bản làm việc, dựng đủ bảng; mở lại không chạy lại migration
- [x] Hai tiến trình cùng mở một kho: tiến trình sau nhận `vault.locked`
- [x] Đổi tên thư mục kho bên ngoài: `vault_status` báo thiếu thư mục, bản làm việc vẫn mở được
- [x] `ed_resume_set` rồi đóng, mở lại: `ed_resume_get` trả đúng Doc, revision, vị trí; Doc đã bị lưu trữ thì trả rỗng kèm lý do, không lỗi
- [x] Mở gần nhất xếp theo lần mở thành công, lần mở lỗi không tính
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không ghi bộ tệp, không sao lưu, không dựng lại thư mục kho (`vault_rebuild_folder`, bước 5).

## Bàn giao

- Commit nhận phiếu `d629e46`, mở và kiểm trạng thái kho `cff504c`, Viết tiếp và Mở gần nhất `1d260b0`. Nhánh bắt đầu từ `bed1a95` đã ghi P-A04, P-A07 và P-A11 là `xong`.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` đạt cục bộ với 258 ca Rust. Hai bộ kiểm Python đạt 1.865 mục SQLite và 211 mục hợp đồng. Mọi `tools/check_*.py`, `pnpm run check`, `pnpm run lint` và `pnpm run format:check` trong `app/` đều đạt.
- Khóa hệ điều hành ở cạnh `workspace.sqlite3` được giữ đến khi đóng kết nối. `fs2` hỗ trợ khóa này trên Windows và Linux, tương thích phiên bản Rust tối thiểu của workspace. Khi mở kho ghi, N1 dọn tệp ảnh tạm đúng mẫu của P-A06 theo A06-Q4.
- P-B05 nối adapter thật và cấp `workspace_key`, `is_main_pane` cùng định dạng vị trí của editor. Adapter mẫu P-B01 vẫn dùng các kiểu IPC `vault_status` hiện có. Snapshot đầy đủ của N1 có kiểu riêng để tránh trùng lúc sinh mã. Wrapper trong `app/src/lib/bridge/gen/` được sinh lại từ công cụ có sẵn.
- Phiếu kế [P-B05](P-B05-dau-luong-viet.md).

### Câu hỏi cho chủ dự án

- **A09-Q1** · Phiếu nêu `vault.not_found` khi thư mục đã lưu mất, còn đặc tả §5 yêu cầu tác giả vẫn viết được. Lõi trả mã này trong snapshot trạng thái và mở bản làm việc bình thường. P-B05 sẽ hiển thị trạng thái sao lưu tạm dừng từ snapshot này chứ?
- **A09-Q2** · §09 ưu tiên Doc hợp lệ ở khung chính khi thiếu đích Viết tiếp của không gian. Ca nghiệm thu yêu cầu điểm trỏ tới Doc đã Lưu trữ trả rỗng kèm lý do. Lõi trả rỗng và danh sách Mở gần nhất còn hợp lệ trong ca Lưu trữ. P-B05 có dùng danh sách này để đề xuất mở mục khác không?
- **A09-Q3** · DDL lưu `caret` dưới dạng JSON. N3 giữ nguyên vị trí đã lưu cho revision còn hợp lệ và dùng đầu Doc khi phải quay về đích Mở thông thường. P-B05 sẽ chốt dạng neo và quy tắc chọn neo gần nhất khi editor không thể dùng vị trí cũ chứ?
- **A09-Q4** · Lõi phát hiện liên kết đổi đích so với vị trí đã quan sát trong cùng lượt mở. Việc nhận dạng bộ tệp bị thay tại đúng đường dẫn qua các lượt mở cần mã kho từ kê khai của bước 5. Khi có kê khai, dùng nó làm căn cứ kiểm đích chứ?
- **A09-Q5** · Mở gần nhất xếp theo UTC mili giây. Cùng mốc thì phân thứ tự bằng ID để kết quả ổn định. Có cần lưu thứ tự thực thi riêng để phân biệt các lượt mở cùng mili giây không?
