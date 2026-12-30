# P-G19 · Phiên bản đổi tên được, tạo nhầm thì hoàn tác được (lõi và lệnh)

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** Phiên bản.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-104; đặc tả 09 dòng 1251 «Tên phiên bản dùng để đọc và đổi được». TL sửa 30/12 theo mô phỏng [#1350](https://github.com/nguyenvanhoang0/Lilikan/pull/1350). Số phiên bản nhảy sau khi bỏ là TL chọn, chủ dự án đổi được. TL chốt 30/12 theo mô phỏng vòng 2 [#1379](https://github.com/nguyenvanhoang0/Lilikan/pull/1379).

- **Làn** C · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng · **Mô phỏng** #1379 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-F46](P-F46-cot-phien-ban-luot-hai.md)

## Mục lục đọc

**8 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G19`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/create.rs` | dòng 1–183 | 1–183 | 600 |
| 2 | `src-tauri/src/version.rs` | dòng 1–121 | 1–121 | 383 |
| 3 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 43–92 | 43–92 | 202 |
| 4 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 1–122 | 1–122 | 734 |
| 5 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 40–66 | 40–66 | 192 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 197–270 | 197–270 | 234 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 652–715 | 652–715 | 189 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/list.rs` | dòng 168–195 | 168–195 | 94 |

## Mục tiêu

Đặt tên «Bản gửi thi» cho v1, sửa «Sửa đoạn kêt» thành «Sửa đoạn kết». Bấm nhầm «Tạo phiên bản…» thì Hoàn tác: v3 biến mất, đang viết lại ở v2. Nay tên chỉ gõ được một lần lúc tạo, v1 không bao giờ có tên, v3 nhầm nằm đó mãi.

## Bất biến

1. Đổi tên không đổi chữ, mốc, bản chính, thứ tự hay giờ của phiên bản.
2. Hoàn tác tạo chỉ chạy khi phiên bản đó **chưa có chữ nào được ghi** và chưa gì khác trỏ tới; trả đúng bản **đang viết** trước đó, không phải bản nguồn. Bản chính không đổi, vì tạo phiên bản không đụng bản chính.
3. Số phiên bản đã dùng **không bao giờ** cấp lại: bỏ v3 thì bản kế là v4. Cấp lại thì gói cũ hay máy khác có thể mang hai v3 khác nhau.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 1b | Đang viết v2, tạo v3 từ một mốc cũ của v1, rồi Hoàn tác | về đầu của v2, không phải v1 |
| 2 | Tên trống, toàn khoảng trắng | bỏ tên, về «v1» |
| 2b | Tên quá 200 ký tự, có xuống dòng; cả ở `ver_create` | `input.invalid` |
| 3 | Đổi tên khi nơi khác vừa đổi | so tên đã thấy, khác thì `conflict.stale`; áp lại cùng tên là thành công |
| 4 | Hoàn tác tạo sau khi đã gõ, đã đặt làm bản chính, đã đăng, đã có bản dịch, đã gắn neo, ghi chú, cảnh, đã là nguồn của phiên bản khác | `conflict.state`, nêu lý do |
| 5 | Hoàn tác tạo khi Chương đang mở để viết | quyền sửa và con trỏ về bản cũ, không mất chữ đang chờ lưu |
| 6 | Gửi lại cùng `op_id`, cả khi v3 đã bỏ | kết quả cũ, không phải `notfound.object` |
| 7 | Sao lưu, phục hồi, Sao chép Truyện, cả khi có phiên bản đã bỏ | tên đi theo; phiên bản đã bỏ không hiện lại |
| 7b | Nhập gói vào kho đã có cùng phiên bản mà tên khác; nhập lại gói cũ vào chính kho vừa đổi tên | tên theo quyết định của Doc; không chọn thì giữ tên ở máy, **không** báo xung đột (mô phỏng: nay `conflict.state` ở mọi lựa chọn) |
| 8 | Kho chỉ đọc | `vault.read_only` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/` và bộ thử; tệp adapter của lệnh `ver_*` ở `src-tauri/src/`, `main.rs`; `crates/lilikan-core/src/foundation/n1_vault/import/` (`records.rs`, `items.rs`, `apply.rs`, `reconcile.rs`), `n1_vault/package/snapshot.rs`, `n1_vault/rebuild/` và bộ thử; các chỗ đếm phiên bản (`n2_library/archive_preview.rs`, `archive_list.rs`, `n4_versions/empty_history.rs`); `docs/phat-trien/sqlite/danh_muc_ma.toml` (hai mã sự kiện `version.renamed`, `version.removed`, phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh `ver_rename`, `ver_create_undo`, phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration: `doc_versions.label` đã có.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** kê mọi bảng có thể trỏ một phiên bản và cách ca 4 nhận ra.
- `ver_rename` nhận `expected_label`. `ver_create_undo` nhận `return_revision_id` do giao diện giữ từ trước lúc tạo; lõi kiểm đó còn là đầu của một phiên bản dùng được của Doc. Tác giả đã rời v3 thì giữ nguyên nơi đang viết.
- Bỏ phiên bản là **ẩn**: giữ dòng `doc_versions`, đối tượng thành `purged_stub` (trigger `objects_no_delete` chặn xóa), gỡ ghim nguồn và tip. `ver_list` đã tự lọc.
- **Gói mang cả dấu «đã bỏ»:** gói xuất dòng đối tượng `purged_stub` của phiên bản; phục hồi, nhập gói, Sao chép Truyện dựng lại đúng dấu đó. Nay gói bỏ dòng này nên phục hồi làm v3 đã bỏ sống lại. Không được giải quyết bằng cách bỏ v3 khỏi gói: số v3 sẽ bị cấp lại (Bất biến 3).
- **Nhập gói khi khác tên:** không chọn hay giữ bản ở máy thì giữ tên, không coi là vướng; lấy bản gói thì cập nhật tên qua hàm của N4, một chủ ghi.
- Chương từng tạo v2 rồi hoàn tác vẫn được coi là lịch sử trống khi các phiên bản còn lại trống.
- Lỗi tên trả ở trường `label`.
- Tên dùng `checked_title` và `[thu_vien].ten_toi_da`. Đã sao lưu có v3 rồi vẫn được hoàn tác.
- Quyền sửa đang giữ trên v3 phải nhả, theo khuôn `ver_restore`.
- Lưu trữ phiên bản không thuộc bản đầu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** xóa phiên bản đã có chữ.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch): bình luận ở PR #1401
- [x] Lõi `n4_versions/`, hai lệnh, danh mục, tệp sinh: ca 1, 1b, 2, 2b, 3, 5, 6, 8 và ca 4 trên bảng của lõi
- [ ] Ca 4 trên bảng thật của mô-đun (đăng, bản dịch, neo, ghi chú, cảnh)
- [ ] Gói, phục hồi, nhập gói, Sao chép Truyện: ca 7, 7b
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 5 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút trên màn (P-F46).

## Bàn giao

**Trạng thái:** dừng theo mốc ngữ cảnh (phien-code.md §3). Lõi và hai lệnh đã xong, **ca 7 và 7b chưa có mã**, nên PR #1401 giữ nháp và chưa gộp được: nay phục hồi gói vẫn làm phiên bản đã bỏ hiện lại. Tiếp tục bằng bước `tiep-tuc`.

- **Đã có:** `rename.rs`, `create_undo.rs`, bộ thử `tests/rename_undo.rs` (14 ca) và ba ca lệnh thật ở `src-tauri/src/tests/version.rs`. Sáu ca đỏ khi trả phần `ver_create`, lịch sử trống và số đếm về cách cũ; các ca của hai lệnh mới không có mã cũ để so.
- **Lý do từ chối hoàn tác** nằm ở `fields`, trường `version_id`: `has_content`, `main_version`, `referenced`. P-F46 dùng ba khóa này.
- **Ngoài Phạm vi sửa:** thêm `touch_object`, `purge_unused_object` vào `n1_vault/object_registry.rs`, vì chỉ N1 được ghi `objects`.

**Bước kế, đã đọc mã nhưng chưa thử** (thư mục `n1_vault/`)

1. `package/snapshot.rs`, `collect`: sau `collect_documents`, thêm dòng `object` của `doc_version` có `purged_stub` thuộc `documents`, `presence` là `present`. `seed_objects` nạp dòng này trước `ensure_object`, nên phục hồi có vẻ không phải sửa.
2. `import/apply.rs`, nhánh `state == Purged` (dòng 542): cho nạp `doc_version` khi bảng `doc_versions` chưa có dòng. Nay bị `keep_local` nên revision của nó hỏng khóa ngoại.
3. Cùng chỗ: kho còn v3 mà gói đã bỏ thì `keep_local` (TL chốt). Kho đã bỏ v3 mà gói cũ còn thì không chèn lại tip, ghim, và `doc_head` không được trỏ vào v3.
4. `import/records.rs`, `compare`: bỏ `label` của `doc_version` khỏi phép so. Doc chọn `TakeIncoming` thì cập nhật tên qua một hàm mới ở `n4_versions/rename.rs`; còn lại `reuse`. `items.rs` vẫn nêu Doc là khác, không `blocked`.
5. Ca 4 với bảng thật của mô-đun, rồi bộ kiểm đầy đủ.

- **Kiểm đã chạy:** clippy, `cargo test` cả workspace, `check`, `lint`, `format:check` và mọi bộ kiểm Python đều đạt. Ba ca `p_c13` đỏ khi chạy bằng root, xanh bằng tài khoản thường.
- **Môi trường:** `tools/setup_env.sh` báo lỗi vì máy chặn tải Chromium; `cargo`, `pnpm`, `python3` vẫn chạy.
- **TL đã trả lời** hai câu hỏi cũ (bình luận 30/12 ở #1401), mã làm đúng theo đó. Không có câu hỏi mới.
- **Tiêu hao:** 2 phiên; phiên đầu lên khoảng 210k ngữ cảnh, phiên hai khoảng 200k (ước lượng); không đo được % hạn mức.
