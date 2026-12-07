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


### Sửa sau duyệt vòng 1

Bất biến của cơ chế mở kho, liệt kê trước khi sửa. Mỗi bất biến có một bộ thử trong `src-tauri/src/tests.rs`:

- B1: một thư mục kho ứng với đúng một bản làm việc, kể cả khi hai lượt mở lần đầu chạy đồng thời. Ca `concurrent_first_opens_share_one_workspace`.
- B2: bản làm việc dựng dở (chưa gắn thư mục kho) không được tính khi tự mở kho. Ca `opens_single_bound_vault_beside_interrupted_staging`.
- B3: gửi lại cùng `op_id` dùng lại thư mục dựng dở của lượt đó. Ca `resumes_interrupted_creation_with_the_same_op_id`.
- B4: hai kho khác nhau không dùng chung bản làm việc. Ca `keeps_one_workspace_per_vault`.

Cách sửa và kết quả:

- **C1, C2** (`13365ca`):
  - Tra danh sách, dựng và đổi tên bản làm việc nằm trong khóa tệp `vaults.lock` (khóa giữa các tiến trình bằng `fs2`). Tên đặt theo mẫu `workspace.sqlite3.lock` của N1.
  - Hộp chọn chạy ngoài khóa; danh sách được tra lại sau khi chọn.
  - Tự mở chỉ tính bản làm việc đã gắn thư mục kho.
  - Lệnh `cargo test -q -p lilikan`. Trước khi sửa, hai ca đỏ: C1 ra hai `vault_id` khác nhau, C2 trả `input.invalid` (`vault_folder`). Sau khi sửa, cả hai xanh. Ca B3 xanh cả trước và sau.
- **Nên sửa, quyền sửa** (`ee3ab1f`): đổi sang đích mới thất bại thì adapter nhận lại quyền ở đích cũ. Ca `keeps_edit_rights_when_switching_to_a_missing_doc_fails` đỏ trước khi sửa (`conflict.edit_rights`), xanh sau khi sửa.
- **Nên sửa, bộ thử Rust** (`ee3ab1f`): ca nghiệm thu đếm revision bền sau lượt phát lại (tăng đúng 1) và kiểm nội dung đọc lại bằng `noi_dung.schema.json`.
- **Nên sửa, lỗi thô ở vòng lưu** (`63bcf5c`): hợp đồng lỗi của `SaveDoc` là `AppError`. Lời từ chối ngoài hợp đồng được ánh xạ thành `internal.bug` như bridge, nên khi dừng luôn báo đúng một `AppError`. Ca lỗi thô đỏ trước khi sửa (`onError` 0 lần), xanh sau khi sửa.
- **Nên sửa, ca hẹn giờ** (`63bcf5c`): thêm ca nhịp yên, nhịp tối đa và tự gửi lại khi không gõ thêm (`mock.timers`). Ca này xanh ngay trên mã cũ.
- **Nên sửa, nhật ký và `local_panes`:** chuyển sang Tiến độ của P-B10. Việc nối bộ ghi phiên (17 §6.6) và lưu `local_panes` (P-A09, A09-Q2) thuộc phần nối giao diện.
- **Nên sửa, kiểu lặp với lõi:** chưa sửa (B05-Q14). `EditorSaveKind`, `EdDocSaveRes` và `utc_now_ms` lặp kiểu lõi vì `SaveKind`, `EdDocSaveRes` của N3 không sinh TS và `utc_now` của N1/N3 không công khai. Dùng chung cần sửa API lõi làn A.

Kiểm sau bản sửa (cục bộ, Linux):

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: lõi 294 ca, adapter 16 ca, danh mục lỗi 1 ca.
- `kiem_tra.py` đạt 1868/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 151/0, `check_generated_ts.py` đạt, `python3 -m unittest tools/test_generated_ts.py` đạt.
- `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `node --test` (16 ca) và `git diff --check` đều đạt.
- CI đạt 5/5 trên Linux và Windows tại `429b7c3`: [run 47742108623](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47742108623).

### Sửa sau duyệt vòng 2

Nhánh đã rebase lên `main` có P-A13 và P-C09, không xung đột. Bất biến B1–B4 giữ nguyên, thêm một bất biến:

- B5: chỉ tự mở khi xác nhận được đúng một kho đã gắn thư mục. Lỗi khi dò trước lúc có đường dẫn (ví dụ `vault.locked` của kho khác) trả điều khiển về hộp chọn. Ca `locked_vault_does_not_block_the_startup_picker`.

C3, sửa ở `74a68f0`:

- `open_single` coi lỗi dò như "không xác nhận được đích" và trả về hộp chọn. Lượt dò lại theo thư mục sau hộp chọn vẫn nằm trong khóa `vaults.lock` (giữ B1), vẫn bỏ qua bản dựng dở (giữ B2).
- Ca thử: hai kho đăng ký, một handle tệp riêng giữ khóa N1 của kho xếp sau, hộp chọn trả kho xếp trước.
- `cargo test -q -p lilikan locked_vault`: trước khi sửa đỏ (hộp chọn được gọi 0 lần, lỗi khóa lan ra); sau khi sửa xanh (gọi 1 lần, mở đúng kho rảnh).
- Hằng tạm của vòng lưu chưa thay bằng `params.ts` của P-C09, vì đó là đầu việc của P-B10.

Kiểm sau bản sửa vòng 2 (cục bộ, Linux):

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: lõi 296 ca, adapter 17 ca, danh mục lỗi 1 ca.
- `kiem_tra.py` đạt 1868/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 152/0, `check_generated_ts.py` đạt, `test_generated_ts.py` đạt.
- `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `node --test` (16 ca) và `git diff --check` đều đạt.
- CI đạt 5/5 trên Linux và Windows tại `0cfc881`: [run 47746917907](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47746917907).

### Sửa sau duyệt vòng 3

Nhánh đã rebase lên `main` có #75, #76, P-A13 và P-C09, không xung đột. Làm theo quyết định B05-Q9a–d của #75 và MHT-05 (07/12). Cơ chế quét bản làm việc được thay hẳn bằng sổ đăng ký kho.

Bất biến sau vòng 3, kèm ca thử giữ từng bất biến:

- B1 (C1): mỗi kho đúng một bản làm việc kể cả khi hai lượt mở đồng thời. Tra và tạo mục dưới khóa `vaults.lock` của sổ; bản mới dựng xong mới ghi mục. Ca `concurrent_first_opens_share_one_workspace`.
- B2 (C2): bản dựng dở không có mục trong sổ nên không được tính; gửi lại cùng `op_id` dùng lại thư mục dựng dở. Ca `opens_single_bound_vault_beside_interrupted_staging`, `resumes_interrupted_creation_with_the_same_op_id`.
- B5 (C3): kho gần nhất không mở được (ví dụ bị tiến trình khác khóa) thì hiện hộp chọn. Ca `locked_vault_does_not_block_the_startup_picker`.
- B6 (C4): khởi động với `vault_folder: null` mở kho mở thành công gần nhất trong sổ, không gọi hộp chọn. Ca `startup_opens_the_most_recently_opened_vault`.
- B7 (C5): mọi tra cứu đi qua sổ; adapter chỉ lấy khóa của đúng kho được yêu cầu, `vault.locked` chỉ trả cho kho đó. Ca `opening_a_free_vault_ignores_locks_on_other_vaults`.
- B8 (C6): bấm Hủy hộp chọn trả `{ "status": "cancelled" }`, không phải lỗi. Ca `returns_cancelled_when_the_picker_is_cancelled`.
- B9 (C7): mỗi lượt lưu chờ tối đa `[luu] cho_ket_qua_toi_da`; quá hạn thì gửi lại nguyên lượt cùng `op_id`, tính vào `gui_lai_toi_da`; hết lượt thì `flush` kết thúc bằng lỗi, giữ chữ, `onError` một lần. Ca node `session_end flush resends a save left unanswered past cho_ket_qua_toi_da`.

C4–C7, sửa ở `f36b708`:

- `vault.rs`: sổ `<vùng dữ liệu>/vaults.json` (thư mục kho tuyệt đối → `vault_id` → thư mục bản làm việc, kèm `last_opened_utc_ms`). Ghi tệp tạm rồi đổi tên. Lượt mở mục đã có nhả khóa sổ trước khi mở kho, rồi ghi lại lần mở thành công.
- `VaultOpenRes` của IPC là kiểu adapter có nhãn `status` (`opened` / `cancelled`). Bỏ `TS` khỏi `VaultOpenRes` của lõi (làn A, chỉ một dòng derive) để tên kiểu sinh ra không trùng, như đã làm với `VaultOpenReq`. Đã sinh lại `VaultOpenRes.ts`.
- `autosave.ts` đọc `tu_luu_lang`, `tu_luu_toi_da`, `gui_lai_toi_da`, `cho_ket_qua_toi_da` từ `params.ts` (bỏ hằng tạm B05-Q4).
- Đỏ trước khi sửa (ca mới chạy trên `HEAD` cũ): C3 và C5 nhận `vault.locked` của kho khác; C4 hộp chọn bị gọi 1 lần thay vì 0; C6 nhận `input.invalid` (`vault_folder`, `required`); C7 chỉ 1 lượt gửi, `flush` còn chờ sau 70.000 ms. Sau khi sửa cả năm ca xanh.

Kiểm sau bản sửa vòng 3 (cục bộ, Linux):

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -q --workspace`: lõi 296 ca, adapter 20 ca, danh mục lỗi 1 ca.
- `kiem_tra.py` đạt 1869/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 152/0, `check_generated_ts.py` đạt, `test_generated_ts.py` đạt.
- `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `node --test` (17 ca) đạt. `git diff --check` chỉ báo khoảng trắng cuối dòng trong `VaultOpenRes.ts` do ts-rs sinh, như các tệp sinh khác.
- CI đạt 5/5 trên Linux và Windows tại `99ebbae`: [run 47780076851](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47780076851).

### Sửa sau duyệt vòng 4

Nhánh đã rebase lên `main` có #71 và #77, không xung đột. Làm theo quyết định của chủ dự án sau duyệt vòng 4 (không tách phiếu) và thiết kế sổ ở MHT-05 (a)–(c), Hợp đồng §2.

Bất biến thêm hoặc đổi ở vòng 4, kèm ca thử:

- B3 và B10 (C8): tiến trình dừng ở bất kỳ bước dựng kho nào (sau ghi `pending`, sau dựng xong, sau đổi tên), gửi lại cùng `op_id` vẫn cho đúng một bản làm việc của thư mục kho, cùng `vault_id`, không còn thư mục tạm. Ca `resending_after_an_interrupted_creation_keeps_one_workspace` (ngắt bằng điểm dừng chỉ có trong bộ thử, lượt bị ngắt trả lỗi mà không dọn gì). Ca B3 cũ (thư mục dựng dở dưới `vaults/`) bỏ vì thư mục tạm đã chuyển sang `vaults.staging/`; ca mới thay nó.
- B11 (C9): kho gần nhất là mục có `open_seq` lớn nhất; giờ UTC chỉ để hiển thị. Ca `startup_follows_open_order_when_the_clock_moves_back`: sửa mốc UTC của A trong sổ lớn hơn của B, như giờ hệ thống lùi 60 phút trước khi mở B.
- B6 bổ sung (C4): tự mở kho gần nhất mà `folder_exists = false` thì hiện hộp chọn, không trả `opened`, không ghi lần mở. Ca `startup_shows_the_picker_when_the_recent_vault_folder_is_gone`.
- B12 (C10): vòng lưu nhận kết quả thành công đầu tiên của bất kỳ lượt nào cùng `op_id`, kể cả lượt đã quá hạn, rồi dừng gửi lại; hạn chờ và `gui_lai_toi_da` giữ nguyên. Ca node `accepts a late success of an earlier attempt while the same op_id is resent`.
- B1, B2, B5, B7–B9 giữ nguyên; các ca cũ vẫn xanh.

C4, C8–C10, sửa ở `467c0b7`:

- Dựng kho mới dưới khóa sổ: ghi mục `pending` (đường dẫn chuẩn hóa, `op_id`, thư mục tạm `vaults.staging/<op_id>`), dựng bản làm việc, ghi `vault_id` vào `pending`, đổi tên thành `vaults/<vault_id>`, rồi chốt mục. Mỗi lần lấy khóa sổ: mục `pending` nào có bản làm việc đã dựng đủ (mở được và đã gắn thư mục kho) thì hoàn tất, không thì bỏ; thư mục tạm còn lại bị dọn.
- Sổ có `open_seq` của sổ và của từng mục; mỗi lần mở thành công tăng thêm một.
- `autosave.ts`: mỗi lượt gửi gắn vào một `firstSuccess` chung của lượt lưu; lỗi chỉ tính cho lượt đang chờ.
- Đỏ trước khi sửa: C4 hộp chọn được gọi 0 lần (mong 1); C8 bước đổi tên cho hai bản làm việc của cùng thư mục; C9 mở A thay vì B; C10 gửi 4 lượt và `flush` trả `op.timeout` dù lượt đầu đã thành công ở 16.000 ms. Sau khi sửa cả bốn xanh.

Kiểm sau bản sửa vòng 4 (cục bộ, Linux):

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -q --workspace`: lõi 312 ca, adapter 22 ca, danh mục lỗi 1 ca.
- `kiem_tra.py` đạt 1869/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 158/0, `check_generated_ts.py` đạt, `test_generated_ts.py` đạt.
- `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `node --test` (18 ca) và `git diff --check` đều đạt.
- CI đạt 5/5 trên Linux và Windows tại `6f8e288`: [run 47788487315](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47788487315).

### Sửa sau duyệt vòng 5

Nhánh đã rebase lên `main` có #78, không xung đột. Theo quyết định của chủ dự án sau duyệt vòng 5, vòng này chỉ sửa C10 và mục Nên sửa về bộ nhớ, cùng ở `autosave.ts`. C8 (ngắt hai lần) và C11 (chốt mục phục hồi tăng `open_seq`) hạ xuống Nên sửa và chuyển sang P-B11. Mã `pending`/`recover` giữ nguyên. Cho tới khi P-B11 gộp, tiến trình bị ngắt giữa lúc tạo kho lần đầu nằm ngoài miền của P-B05 (MHT-05).

Bất biến của vòng lưu (Hợp đồng §2, #78), kèm ca thử:

- B12 (C10): việc chờ kết quả gắn với yêu cầu, không với từng lượt gửi. Từ lượt gửi đầu tới khi thành công hoặc hết `gui_lai_toi_da`, lỗi có thể thử lại hay quá hạn của một lượt không bỏ kết quả của lượt khác cùng `op_id`. Hạn chờ từng lượt giữ nguyên.
  - Lượt *k* thành công sau khi lượt *j* > *k* quá hạn: ca `accepts a late success of an earlier attempt while the same op_id is resent`.
  - Lượt *k* thành công sau khi lượt *j* > *k* trả lỗi có thể thử lại: ca `accepts a late success after a retryable error of a later attempt` (ca của người duyệt).
- B13 (Nên sửa, bộ nhớ): mọi nhánh chờ của các lượt gửi treo vào Promise của yêu cầu, được giải phóng khi yêu cầu thành công hoặc bị bỏ; không còn Promise cấp mô-đun không bao giờ kết thúc. Ca `heap does not grow with the number of saves`: 6 lô × 4.000 lần lưu, chạy GC giữa các lô, heap của lô cuối không vượt lô thứ hai quá 1 MiB.

C10 và mục bộ nhớ, sửa ở `2dd68ce`:

- `autosave.ts`: yêu cầu đang chờ (`PendingSave`) giữ nội dung gửi và một Promise `settled`, sống qua các lần gọi `#drain` và `#send`. Thành công của bất kỳ lượt nào gọi `#complete`, chỉ có tác dụng một lần cho yêu cầu còn chờ. Lượt đang chờ đua giữa `settled`, lỗi của chính nó và hạn chờ.
- Đỏ trước khi sửa:
  - Ca C10 gửi lượt bốn lúc 31.700 ms; gửi lúc `[0, 15000, 16700, 31700]` thay vì `[0, 15000, 16700]`.
  - Ca bộ nhớ: heap tăng khoảng 20.500 KiB.
- Sau khi sửa cả hai xanh; heap tăng 5 KiB (ba lần chạy).

Kiểm sau bản sửa vòng 5 (cục bộ, Linux):

- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -q --workspace`: lõi 312 ca, adapter 22 ca, danh mục lỗi 1 ca.
- `kiem_tra.py` đạt 1869/0, `kiem_hop_dong.py` đạt 211/0, `check_boundaries.py` đạt 158/0, `check_generated_ts.py` đạt, `test_generated_ts.py` đạt.
- `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `node --test` (20 ca) và `git diff --check` đều đạt.
- CI đạt 5/5 trên Linux và Windows tại `925878c`: [run 47794944178](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47794944178).

### Câu hỏi cho chủ dự án

- B05-Q1 đến Q8 đã chốt 07/12 (PR #72).
- **B05-Q9.** Bỏ trống `vault_folder` khi có nhiều bản làm việc thì adapter mở hộp chọn, vì chưa có nơi ghi kho mở gần nhất. Kho đang được tiến trình khác giữ (`vault.locked`) làm dừng cả lượt tìm theo thư mục. Như vậy không dựng trùng bản làm việc cho cùng thư mục, nhưng tác giả cũng không mở được kho khác cho tới khi kho kia nhả khóa.
- **B05-Q10** (câu hỏi 1 của người duyệt, nối B05-Q9): khởi động với `vault_folder: null` khi có nhiều kho đã gắn thư mục. V0 giữ hộp chọn, hay nhớ kho mở thành công gần nhất trên máy để tự mở?
- **B05-Q11** (câu hỏi 2): sau khi đã có đường dẫn (truyền thẳng, hoặc từ hộp chọn), lượt tra theo thư mục mà gặp kho khác đang bị khóa thì adapter dừng cả lượt bằng `vault.locked`. Lượt dò lúc khởi động khi chưa có đường dẫn đã sửa ở vòng 2 (C3, B5). Làm vậy để giữ B1, vì chưa biết thư mục của kho bị khóa khi chưa mở được nó. Muốn chỉ trả `vault.locked` cho đúng kho được yêu cầu thì cần một ánh xạ thư mục → bản làm việc đọc được mà không lấy khóa kho.
- **B05-Q12** (câu hỏi 3): tác giả hủy hộp chọn thì adapter trả `input.invalid` với trường `vault_folder` (`required`), cùng mã mà lõi dùng khi thiếu thư mục. P-B10 nên hiểu đó là "chưa chọn" và trở lại trạng thái trước khi mở, hay xin chọn lại? Trước khi có quyết định, P-B10 dùng đúng hợp đồng này.
- **B05-Q13** (câu hỏi 4): lượt lưu IPC không bao giờ trả kết quả thì vòng lưu chờ mãi, vì gửi lại chỉ chạy sau khi Promise bị từ chối. Hạn chờ nên đặt ở bridge hay ở vòng lưu, và hạn nào? Chưa có tham số trong `[luu]`.
- **B05-Q14:** dùng chung `SaveKind`, `EdDocSaveRes` và hàm mốc UTC với lõi cần thêm `TS` và công khai hàm ở N1/N3 (làn A). Đề nghị đưa vào phiếu TL dọn dẹp của đợt.
- B05-Q9 đến Q13 đã chốt 07/12 (#75, B05-Q9a–d), áp ở vòng 3.
- **B05-Q15:** biến thể `opened` của `VaultOpenRes` cần nhãn `status`, mà lõi đã dùng `status` cho trạng thái kho. Adapter đổi tên trường đó thành `vault_status`, các trường khác giữ như lõi. Cần tên khác thì báo.
- **B05-Q16** đã chốt 07/12 (#77): dùng lại `op.timeout`, nghĩa mã đã mở rộng trong `loi.toml`.
- **B05-Q17:** tên và dạng sổ đăng ký kho chưa có trong tài liệu. Adapter dùng `vaults.json` (JSON) cạnh `vaults.lock` trong vùng dữ liệu, khóa của mục là đường dẫn tuyệt đối như lõi lưu đích (`absolute`, không giải liên kết). Sổ hỏng (JSON sai) trả `internal.bug`. Mục trỏ tới bản làm việc đã bị xóa thì lượt mở theo thư mục trả lỗi của lõi, chưa tự dựng lại. Vòng 4 thêm thư mục tạm `vaults.staging/` cạnh sổ (tách khỏi `vaults/` để chỉ dọn thư mục tạm, không bao giờ đụng bản làm việc) và trường `open_seq`, `pending` trong sổ; tên thư mục này cũng chưa có trong tài liệu.
