# P-B05 · Adapter Tauri thật và vòng tự lưu

- **Làn** B · **Bước** 4 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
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
- [ ] Thêm 07/12 (B05-Q1): bản làm việc theo `vault_id`; kiểu IPC của `vault_open` bỏ `workspace_directory`, adapter tự điền
- [ ] Thêm 07/12 (B05-Q2): đọc sức chứa hàng đợi chẩn đoán từ `tham_so_mac_dinh.toml` `[chan_doan] hang_doi_chan_doan`
- [ ] Thêm 07/12 (B05-Q8): gửi lại tối đa 3 lần (`[luu] gui_lai_toi_da`), sau đó dừng vòng lưu, giữ chữ, báo lỗi

## Nghiệm thu

- [x] Bộ thử tích hợp (adapter thật, kho tạm): tạo Truyện, Chương, lưu, mở lại Viết tiếp đúng Doc và vị trí
- [ ] Hai kho khác nhau mở lần lượt không dùng chung bản làm việc
- [ ] Lỗi lặp lại ở `ed_doc_save`: gửi lại đúng 3 lần cùng `op_id` rồi dừng; không tạo revision thứ hai
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không sao lưu, tìm kiếm. Không nối giao diện (P-B10).

## Bàn giao

**Phiên dừng giữa chừng (PR nháp), trạng thái giữ `dang_lam`.** Ngữ cảnh phiên chạm ngưỡng dừng nên phần giao diện chưa làm. Chưa tick ô Tiến độ nào vì cả bốn ô còn phần giao diện.

- Commit: `8d8b2fb` nhận phiếu; `287b147` adapter Tauri thật; `7175ffb` vòng tự lưu.
- Phiếu cần có trước: README còn ghi P-A09, P-B03 là `cho_duyet` nhưng cả hai đã gộp vào `main` (#61, #58) nên phiên vẫn làm.

### Đã xong

- `src-tauri/`: bỏ `vault_status` giả của P-B01. Đăng ký 15 lệnh gọi lõi thật: `vault_open`, `vault_status`, 8 lệnh `lib_*` có ca dùng lõi, `ed_doc_open`, `ed_doc_save`, `ed_resume_get`, `ed_resume_set`, `cfg_diag_mark`. Không thêm lệnh mới. Các lệnh `lib_*` chưa có ca dùng lõi (`lib_story_update`, `lib_draft_to_chapter`, `lib_review_*`) chưa đăng ký.
- Hộp chọn thư mục kho dùng `tauri-plugin-dialog`, gọi từ Rust. Khi lõi báo thiếu `vault_folder`, `vault_open` mở hộp chọn rồi gửi lại cùng `op_id`. Tác giả hủy hộp chọn thì nhận lại lỗi `input.invalid` của lõi.
- Quyền sửa: `ed_doc_open` ở khung chính nhận quyền, trả quyền của đích cũ nếu có, và adapter giữ mã quyền. `ed_doc_save` qua IPC không có `edit_token` (kiểu `EdDocSaveReq` do adapter khai, sinh TS). Khung chưa có quyền nhận `conflict.edit_rights`.
- Bộ ghi chẩn đoán khởi động trong `setup` với mốc `Instant` lấy đầu `main`. Khi thoát bình thường, bộ ghi chốt `clean` rồi đóng.
- `capabilities/default.json`: `core:default` và `core:window:allow-destroy` cho bước chốt khi đóng cửa sổ (giao diện sẽ dùng).
- `app/src/lib/workspace/autosave.ts`: vòng tự lưu theo `[luu]` với hàng đợi theo đích. Lượt chưa có kết quả được gửi lại nguyên văn, cùng `op_id`, trước lượt mới (MHT-06). Lỗi không thử lại được làm dừng vòng lưu nhưng giữ chữ.
- Thư viện mới: `tauri-plugin-dialog` (hộp chọn thư mục chuẩn của Tauri 2); `tempfile`, `rusqlite` chỉ dùng trong bộ thử. Đã commit `Cargo.lock`.

### Còn lại cho phiên sau

- B05-R1, bridge TS: adapter thật `LibraryAdapter` cho Thư viện, dùng thật trong Tauri (`isTauri()`) và mẫu trên trình duyệt. Thêm nút Truyện mới, Chương mới (`lib_story_create`, `lib_chapter_create`). Trang hiện gõ kiểu theo `samples/`, cần giao diện đọc hẹp hơn ở `features/library` (xem B05-Q5, B05-Q6).
- B05-R2, `workspace/`: Studio mở Doc bằng `DocEditor` và nối `Autosave`. Chốt `session_end` khi đổi đích, rời trang và `onCloseRequested`. Ghi `ed_resume_set` cho cả phạm vi Doc và Space, con trỏ dạng `{paragraph_id, offset}` theo đơn vị UTF-16.
- B05-R3: lúc khởi động gọi `vault_open` rồi `ed_resume_get(space)`. Có điểm thì vào Studio, không có thì vào Thư viện.
- B05-R4: báo `first_window`, `library_ready`, `resume_editable` và mẫu SD-02 qua `cfg_diag_mark`.
- Phần nối giao diện cần sửa `app/src/app/` (tuyến Studio, chọn adapter thật). Thư mục này ngoài Phạm vi sửa nên phải ghi lý do trong PR.

### Kiểm đã chạy (cục bộ, Linux)

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q`: lõi 295 ca, adapter 9 ca, kiểm danh mục lỗi 1 ca. Tất cả đạt.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1866/0. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211/0. `tools/check_boundaries.py` đạt 151/0. `tools/check_generated_ts.py` đạt.
- Trong `app/`: `pnpm run check`, `pnpm run lint`, `pnpm run format:check` và `node --test` (13 ca) đều đạt.
- CI chưa chạy: PR nháp [#69](https://github.com/nguyenvanhoang0/Lilikan/pull/69) không có check nào ở commit đầu nhánh. Kiểm cục bộ không thay được CI.

### Câu hỏi cho chủ dự án

- **B05-Q1.** Bản làm việc SQLite và tệp theo máy (`diagnostics.sqlite3`) cùng đặt ở `app_local_data_dir`, không đặt tên thư mục con. Đặc tả chưa nêu thư mục. `workspace_directory` từ giao diện bị adapter thay vì giao diện không biết đường dẫn hệ điều hành. Có nên bỏ trường này khỏi `VaultOpenReq` không?
- **B05-Q2.** Sức chứa hàng đợi của bộ ghi chẩn đoán chưa có trong `tham_so_mac_dinh.toml`, nên tạm đặt 8 như bộ thử P-C05.
- **B05-Q3.** Chưa có khóa thiết lập bật tắt chẩn đoán trong `danh_muc_ma.toml`, nên bản v0 luôn bật. `RunKind` luôn là `cold`, vì chưa có tín hiệu phân biệt `warm` hay `after_sleep`.
- **B05-Q4.** `[luu] tu_luu_lang` và `tu_luu_toi_da` chưa được sinh sang TS, nên tạm chép 1500 và 10000 ms vào `autosave.ts`. Đề nghị `gen_ts.py` (làn C) sinh `tham_so`.
- **B05-Q5.** `Chapter` của `lib_chapter_list` không có `doc_id`, nên không mở được Chương cũ từ danh sách. Chỉ vào được qua Chương mới, Viết tiếp hoặc Mở gần nhất. Đề nghị phiếu làn A thêm trường này.
- **B05-Q6.** `lib_shelf_list` không trả `context_id` hay `library_id`, trong khi kiểu `LibraryAdapter` của `samples/` đòi các trường đó. Đề nghị cho trang Thư viện gõ kiểu theo giao diện đọc hẹp hơn, đặt ở `features/library`, thay vì bịa giá trị.
- **B05-Q7.** `workspace_key` của Viết tiếp chưa có quy ước. Đề nghị dùng nhãn cửa sổ (`main`).
- **B05-Q8.** Lỗi IPC bị bridge sinh đổi thành `internal.bug`, nên vòng lưu coi `internal.bug` là chưa có kết quả và gửi lại cùng `op_id`. Lõi chống trùng nên không tạo revision thứ hai.

### Phiếu kế

Tiếp P-B05 (B05-R1 đến R4) sau khi chốt B05-Q5 và Q6.

Hạn mức đã dùng: chưa có số đo.
