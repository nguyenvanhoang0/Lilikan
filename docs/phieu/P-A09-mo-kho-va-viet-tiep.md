# P-A09 · Mở kho, trạng thái kho và điểm Viết tiếp

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A04](P-A04-vong-ghi-ban-van.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md), [P-A11](P-A11-don-dep-lan-a.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Ca dùng cho `vault_open`, `vault_status` (N1) và `ed_resume_get`, `ed_resume_set` (N3): lần đầu tạo bản làm việc và ghi thư mục kho tác giả chọn, lần sau mở thẳng; Viết tiếp giữ đúng Doc và nhánh, trả vị trí trên revision sẽ ghi tiếp. Mở gần nhất theo thứ tự ghi bền của lần mở thành công.

## Đọc

- [Quyết định Kho · 02/12](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-12-02) và [Đặc tả luồng dữ liệu §5 Kho](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#kho)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §2.1 (bản làm việc và bảng `local_*`)
- [09 · N2](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-01) mục "Mở tài liệu và Viết tiếp"
- `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` bảng `local_resume_points`, `local_doc_opens`
- `docs/phat-trien/hop-dong/loi.toml` các mã `vault.*`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (mở kho), `crates/lilikan-core/src/foundation/n3_editor/` (Viết tiếp); kiểu Req/Res sinh vào `app/src/lib/types/gen/`.

## Hợp đồng

Theo `lenh_nen_v0.toml`. Lõi nhận đường dẫn do adapter đưa (thư mục dữ liệu ứng dụng cho bản làm việc, thư mục kho tác giả chọn); lõi không mở hộp chọn tệp. `vault.locked` báo tiến trình khác đang giữ kho. `vault_status` trả `vault.not_found` trong snapshot khi thư mục bộ tệp đã lưu mất, bản làm việc vẫn mở được. `vault.format_newer` và `vault.read_only` theo `vault_capabilities`.

## Dữ liệu

Bộ tệp trong thư mục kho thuộc bước 5 (sao lưu); phiếu này chỉ ghi và kiểm đường dẫn. `ed_doc_open` thành công ở khung chính cập nhật `local_doc_opens`.

## Miền hỗ trợ

- MHT-02 và MHT-05 áp dụng cho bản làm việc SQLite và khóa tiến trình. Thư mục bộ tệp bị dời hoặc đổi đích liên kết trong lượt mở được báo qua trạng thái. v0 nhận diện thư mục theo đường dẫn, ca thay thư mục vào cùng đường dẫn nằm ngoài miền.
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
- [x] `ed_resume_set` rồi đóng, mở lại: `ed_resume_get` trả đúng Doc và vị trí trên revision sẽ ghi tiếp. Doc đã Lưu trữ trả rỗng kèm lý do
- [x] Mở gần nhất xếp theo lần mở thành công, lần mở lỗi không tính
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không ghi bộ tệp, không sao lưu, không dựng lại thư mục kho (`vault_rebuild_folder`, bước 5).

## Bàn giao

- Commit nhận phiếu `9c4ad4e`, mở và kiểm trạng thái kho `7371189`, Viết tiếp và Mở gần nhất `d3d6ef9`. Rebase lên `708c60d` giữ các phụ thuộc đã gộp ở main và `fs2` từ lượt nhận phiếu. `0267c00` bổ sung giá trị mặc định vào ba lời gọi thử N2/N5 để dùng chữ ký mở Doc trên nhánh. `14a4ff0` là bản sửa nghiệp vụ sau duyệt.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` toàn workspace đạt cục bộ, gồm 276 ca Rust. Hai bộ kiểm Python đạt 1.865 mục SQLite và 211 mục hợp đồng. Mọi `tools/check_*.py` đều đạt, gồm 144 mục ranh giới và kiểm mã sinh. `pnpm run check`, `pnpm run lint`, `pnpm run format:check` và 8 ca `node --test` đều đạt. `git diff --check 4367b2c..HEAD` đạt cho bản sửa.
- Khóa hệ điều hành ở cạnh `workspace.sqlite3` được giữ đến khi đóng kết nối. `fs2` hỗ trợ khóa này trên Windows và Linux, tương thích phiên bản Rust tối thiểu của workspace. Khi mở kho ghi, N1 dọn tệp ảnh tạm đúng mẫu của P-A06 theo A06-Q4.
- P-B05 nối adapter thật, cấp `workspace_key`, `is_main_pane` và lưu trạng thái khung theo DDL `local_panes` hiện có. Adapter mẫu P-B01 vẫn dùng các kiểu IPC `vault_status` hiện có. Snapshot đầy đủ của N1 có kiểu riêng để tránh trùng lúc sinh mã. Wrapper trong `app/src/lib/bridge/gen/` được sinh lại từ công cụ có sẵn.
- Phiếu kế [P-B05](P-B05-dau-luong-viet.md).

### Sửa sau duyệt vòng 1

Bất biến ghi trước khi sửa trên `4367b2c`, sau rebase lên `708c60d`.

- A09-1 · Nội dung, phiên bản, revision và vị trí trả về cùng thuộc đích sẽ ghi tiếp. Điểm ở đúng revision giữ vị trí đã lưu.
- A09-1 · Khi revision đã đổi, còn đoạn cùng ID thì giữ đoạn, kẹp offset vào độ dài hiện tại và báo đã dò. Khi mất đoạn, về đầu Doc và báo đã dò.
- A09-Q2 · Khi thiếu điểm cấp không gian, chọn Doc của khung chính theo `workspace_key` và tab đang hoạt động. Điểm đã Lưu trữ vẫn trả rỗng kèm lý do.
- A09-4 · Mở gần nhất theo thứ tự ghi thành công, kể cả khi UTC lùi, trùng mili giây hoặc mở lại Doc đã có trong danh sách. Giữ UTC để hiển thị và giữ tổng số lượt mở.

Lệnh hồi quy `cargo test --locked -q -p lilikan-core foundation::n3_editor::tests::resume::review_` cho năm ca đỏ trên `0267c00` với bộ thử mới, và 5/5 xanh trên `14a4ff0`.

| Mục | Bộ thử | Đỏ trước sửa |
| --- | --- | --- |
| A09-1 | `review_resume_rejoins_the_opened_revision_and_clamps_offset_after_reopen` | Điểm vẫn trỏ revision cũ và offset cũ. |
| A09-1 | `review_resume_uses_the_document_start_when_the_paragraph_is_gone` | Nội dung thuộc revision hiện hành, điểm vẫn trỏ revision có đoạn đã mất. |
| A09-4 | `review_recent_follows_open_order_when_the_clock_moves_back` | Lượt cũ đứng đầu sau khi đồng hồ lùi. |
| A09-4 | `review_recent_follows_open_order_at_equal_utc_and_moves_reopened_docs` | Hai lượt cùng UTC xếp theo ID, chưa theo thứ tự mở. |
| A09-Q2 | `review_space_falls_back_to_the_main_pane_of_its_active_tab` | Doc mở sau ở không gian khác được chọn thay Doc khung chính. |

### Sửa sau duyệt vòng 2

Bất biến A09-5 ghi trước khi sửa trên `c58df00`, sau rebase lên `7a2457e`. [Quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/61#issuecomment-7468860629)

- Điểm Viết tiếp giữ Doc và nhánh. `ed_resume_get` và `ed_doc_open` dùng cùng revision sẽ ghi tiếp và báo `resume_relocated` khi dò lại.
- Vị trí dò lại thuộc cùng đoạn và nằm ở biên ký tự trong tọa độ UTF-16. Khi hai biên cách đều, chọn biên đứng trước. Ca mất đoạn vẫn dùng đầu Doc.
- Gõ từ vị trí đã dò rồi lưu với `expected_rev` của revision trả về giữ nguyên ký tự ngoài BMP và tạo revision mới hợp lệ.

- Bản sửa A09-5 ở `a49aa03`. Bản sửa nghiệp vụ vòng 1 có commit `21f20f6` sau rebase.
- `cargo test --locked -q -p lilikan-core review_resume_relocates_to_a_utf16_boundary_and_can_save_the_next_edit` đỏ trên `c58df00` với bộ thử mới. Đổi `x🚀` thành `🚀` giữ offset 1, nên gõ tiếp gặp `LoneSurrogate`.
- `cargo test --locked -q -p lilikan-core foundation::n3_editor::tests::resume` đạt 8/8 ca sau sửa. Ca A09-5 xác nhận cả hai lệnh trả offset 0, gõ `Z` giữ nguyên emoji và lưu được `Z🚀` thành revision mới. Thử chèn chữ qua `TextSelection` của ProseMirror tại biên này cũng đạt.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` toàn workspace đạt. Lần chạy đầu dùng danh mục sự kiện sinh còn cũ sau rebase. Sau `cargo clean -p lilikan-core` trong thư mục build của phiên, chạy lại đạt 277 ca Rust.
- `kiem_tra.py` đạt 1.866 mục SQLite, `kiem_hop_dong.py` đạt 211 mục, `check_boundaries.py` đạt 144 mục và `check_generated_ts.py` xác nhận mã sinh. `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đều đạt.

### Câu hỏi cho chủ dự án

Các câu hỏi vòng 1 đã được chốt ở [PR #63](https://github.com/nguyenvanhoang0/Lilikan/pull/63) và [quyết định trên PR #61](https://github.com/nguyenvanhoang0/Lilikan/pull/61#issuecomment-7458782366).

- **A09-Q1/Q4** · Snapshot của kho báo mất thư mục bộ tệp, bản làm việc vẫn dùng được. Nhận dạng qua kê khai thuộc bước 5. A09-2 là ca ngoài MHT-05 khi một thư mục khác được đặt vào đúng chỗ cũ.
- **A09-Q2/Q3** · N3 đọc Doc dự phòng từ `local_panes` của cùng `workspace_key`, ưu tiên tab đang hoạt động và giữ lý do khi điểm đã Lưu trữ. `ed_resume_get` và `ed_doc_open` có cờ `resume_relocated`. N3 giữ đoạn còn ID, kẹp offset theo UTF-16 và dùng vị trí rỗng để về đầu Doc khi mất đoạn.
- **A09-Q5** · Mở gần nhất dùng `rowid` tăng theo lượt được ghi thành công. UTC phục vụ hiển thị. A09-3 theo Hợp đồng §2, lịch sử mở cục bộ có thể tăng khi gửi lại một lệnh đọc, ngoài quy tắc mutation MHT-06.
- **Việc theo phiếu** · P-B05 thống nhất kiểu của adapter mẫu và thật. TL dọn dẹp xử lý xác thực kiểu vị trí tại biên lưu và khoảng trắng sẵn có trong mã ts-rs. Các fixture của ca hồi quy dùng neo hợp lệ và kiểm schema đầu ra.
