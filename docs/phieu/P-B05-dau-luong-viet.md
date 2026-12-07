# P-B05 · Adapter Tauri thật và vòng tự lưu

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-A03](P-A03-cau-truc-thu-vien.md), [P-A04](P-A04-vong-ghi-ban-van.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md), [P-A09](P-A09-mo-kho-va-viet-tiep.md), [P-C05](P-C05-bo-ghi-chan-doan.md), [P-C01](P-C01-sinh-ts-lenh-va-ma.md), [P-B03](P-B03-vo-app-thu-vien.md), [P-B04](P-B04-editor-toi-thieu.md), [P-A10](P-A10-tach-kho-theo-may.md), [P-A12](P-A12-chuong-co-doc-trong.md), [P-C06](P-C06-sqlite-va-kiem-trong-ci.md) · **Mở khóa** —

## Mục tiêu

Adapter Tauri thật gọi lõi cho `vault_*`, `lib_*`, `ed_*`, `cfg_diag_mark`; vòng tự lưu theo nhịp `tham_so [luu]` có hàng đợi theo đích (MHT-06).

**Tách 07/12** ([Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 6): phiên đầu dừng ở nửa phiếu vì ngữ cảnh. Phần giao diện (B05-R1 đến R4: adapter Thư viện, Studio, Viết tiếp lúc khởi động, báo mốc SD-02/HP-01) và hai ca Người kiểm chuyển sang [P-B10](P-B10-noi-giao-dien-luong-viet.md).

## Đọc

- [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4 dòng bước 4
- [05](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md) §2.2 dòng SD-02, §2.5 dòng HP-01; [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.5 hai dòng tương ứng
- `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` mục `[luu]`
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2

## Phạm vi sửa

`app/src/lib/bridge/`, `app/src/lib/workspace/`, `src-tauri/`

## Hợp đồng

Dùng lệnh `vault_*`, `lib_*`, `ed_*`, `cfg_diag_mark` đã có; không thêm lệnh. Hộp chọn thư mục kho ở adapter Tauri.

## Dữ liệu

Kho thật trong thư mục tác giả chọn. Bản làm việc mỗi kho một thư mục con `app_local_data_dir/vaults/<vault_id>/`; `diagnostics.sqlite3` theo máy ở gốc `app_local_data_dir` (B05-Q1).

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06. Theo MHT-06, adapter gửi lại cùng `op_id` chỉ khi lượt đầu chưa trả kết quả, và gửi lại trước mọi mutation khác lên cùng đích (giữ hàng đợi theo đích). Cờ ghi nhật ký truyền cho bộ ghi là giá trị hiệu lực theo từng đích do N6 trả (17 §6.6, quyết định 06/12).
- Ngoài miền: như các phiếu lõi phụ thuộc.

## Tiến độ

- [x] Adapter Tauri thật: 15 lệnh lõi, hộp chọn thư mục kho, quyền sửa, bộ ghi chẩn đoán
- [x] Vòng tự lưu `autosave.ts` theo `[luu]`, hàng đợi theo đích, gửi lại cùng `op_id` trước lượt mới
- [x] Thêm 07/12 (B05-Q1): bản làm việc theo `vault_id`; kiểu IPC của `vault_open` bỏ `workspace_directory`, adapter tự điền
- [x] Thêm 07/12 (B05-Q2): đọc sức chứa hàng đợi chẩn đoán từ `tham_so_mac_dinh.toml` `[chan_doan] hang_doi_chan_doan`
- [x] Thêm 07/12 (B05-Q8): gửi lại tối đa 3 lần (`[luu] gui_lai_toi_da`), sau đó dừng vòng lưu, giữ chữ, báo lỗi

## Nghiệm thu

- [x] Bộ thử tích hợp (adapter thật, kho tạm): tạo Truyện, Chương, lưu, mở lại Viết tiếp đúng Doc và vị trí
- [x] Hai kho khác nhau mở lần lượt không dùng chung bản làm việc
- [x] Lỗi lặp lại ở `ed_doc_save`: gửi lại đúng 3 lần cùng `op_id` rồi dừng; không tạo revision thứ hai
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không sao lưu, tìm kiếm. Không nối giao diện (P-B10).

## Bàn giao

- Commit sau khi dựng lại nhánh trên `main` (#72): `03cecdc` adapter Tauri thật; `5f8f399` vòng tự lưu; `4dd59f2` nhận phiếu theo bản tách 07/12; `9495fdc` B05-Q8; `a7e6c95` B05-Q2; `ae4a521` B05-Q1. Commit gộp `main` của chủ dự án được thay bằng rebase; tệp phiếu giữ đúng bản chủ dự án đã sửa.
- Đã xong:
  - Adapter `src-tauri/` gọi lõi cho 15 lệnh: `vault_open`, `vault_status`, 8 lệnh `lib_*` có ca dùng lõi, `ed_doc_open`, `ed_doc_save`, `ed_resume_get`, `ed_resume_set`, `cfg_diag_mark`.
  - Hộp chọn thư mục kho dùng `tauri-plugin-dialog`, gọi từ Rust. Quyền sửa do adapter giữ; `EdDocSaveReq` qua IPC không có `edit_token`. Bộ ghi chẩn đoán chốt `clean` khi thoát.
  - `app/src/lib/workspace/autosave.ts` chạy vòng tự lưu theo `[luu]`, có hàng đợi theo đích (MHT-06).
- B05-Q1:
  - Mỗi kho một bản làm việc ở `app_local_data_dir/vaults/<vault_id>/`; `diagnostics.sqlite3` ở gốc `app_local_data_dir`. Kiểu IPC `VaultOpenReq` do adapter khai, bỏ `workspace_directory`.
  - Có `vault_folder` thì tìm bản làm việc đã gắn thư mục đó; không có thì dựng mới dưới tên `op_id`, rồi đóng và đổi tên theo `vault_id`. Gửi lại cùng `op_id` dùng lại thư mục đó.
  - Bỏ trống `vault_folder` thì mở bản làm việc duy nhất; chưa có hoặc có nhiều thì mở hộp chọn.
  - Ca `keeps_one_workspace_per_vault` đỏ trước khi sửa (`missing field workspace_directory`), xanh sau khi sửa.
- B05-Q2: sức chứa hàng đợi đọc từ `[chan_doan] hang_doi_chan_doan`, tệp tham số nhúng lúc biên dịch. Đọc lỗi thì chạy không có bộ ghi. Ca `reads_diagnostics_queue_capacity_from_defaults` đỏ trước khi sửa (chưa có hàm), xanh sau khi sửa.
- B05-Q8: gửi lại cùng `op_id` tối đa `AUTOSAVE_MAX_RESENDS = 3` lần, rồi dừng vòng lưu, giữ chữ và báo lỗi một lần. Hằng tạm có chú thích dẫn `tham_so_mac_dinh.toml`, P-C09 sẽ thay. Ca Node `stops after resending the same op_id gui_lai_toi_da times` đỏ trước khi sửa (5 lượt gửi thay vì 4), xanh sau khi sửa. Ca Rust `reopens_resume_point_at_saved_doc_and_caret` cho thấy gửi lại cùng `op_id` không tạo revision thứ hai.
- Kiểm đã chạy (cục bộ, Linux):
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: lõi 294 ca (bớt một ca vì ts-rs không còn xuất `VaultOpenReq` từ lõi), adapter 12 ca, danh mục lỗi 1 ca.
  - `kiem_tra.py` đạt 1868/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 151/0, `check_generated_ts.py` đạt.
  - `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `node --test` (14 ca) đều đạt.
- CI đạt 5/5 trên Linux và Windows tại `e0d7b15`: [run 47740098508](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47740098508).
- Ngoài phạm vi sửa: bỏ `TS` khỏi `VaultOpenReq` của lõi (`crates/lilikan-core/src/foundation/n1_vault/opening.rs`, làn A). Nếu không, lõi và adapter cùng ghi `VaultOpenReq.ts`. Thêm `toml` vào dependencies thường của `src-tauri` (thư viện đã có ở workspace).
- Phiếu kế: [P-B10](P-B10-noi-giao-dien-luong-viet.md) sau P-A13 và P-C09.
- Hạn mức đã dùng: chưa có số đo.

### Câu hỏi cho chủ dự án

- B05-Q1 đến Q8 đã chốt 07/12 (PR #72).
- **B05-Q9.** Bỏ trống `vault_folder` khi có nhiều bản làm việc thì adapter mở hộp chọn, vì chưa có nơi ghi kho mở gần nhất. Kho đang được tiến trình khác giữ (`vault.locked`) làm dừng cả lượt tìm theo thư mục. Như vậy không dựng trùng bản làm việc cho cùng thư mục, nhưng tác giả cũng không mở được kho khác cho tới khi kho kia nhả khóa.
