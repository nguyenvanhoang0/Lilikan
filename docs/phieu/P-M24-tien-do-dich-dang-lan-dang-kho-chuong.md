# P-M24 · Tiến độ và đăng kỳ: đích đăng, ghi lần đăng và kho Chương chờ đăng

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** lệnh Tauri Hành trình và Tiến độ (P-B44, dự kiến), giao diện Tiến độ (P-B49, dự kiến).
- **Bản sửa của** Không có. Bước 7E của [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) (ca 60/48/32), danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** [P-A31](P-A31-xac-nhan-va-thu-hoi-tien-do-chuong.md) (ca dùng ghi `work_progress`); **Mở khóa** P-B44 (dự kiến)

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M24`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1181–1208 | 1181–1208 | 646 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.5. Lịch sử lệnh cấu trúc và mốc tiến độ | 289–298 | 463 |
| 3 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | toàn tệp | 1–76 | 486 |
| 4 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 37–56 | 37–56 | 109 |
| 5 | `docs/phieu/P-A31-xac-nhan-va-thu-hoi-tien-do-chuong.md` | Hợp đồng | 31–38 | 149 |

Ngoài bảng: `modules/m02_wiki/mod.rs` (kiểu mô-đun), `foundation/n1_vault/object_registry.rs` (kind `pub_target`). 

## Mục tiêu

Tác giả đặt một đích đăng mặc định có tên cho Truyện, xác nhận Chương Sẵn sàng đăng ở đích đó, ghi lần đăng gắn đúng revision, và đọc tổng hợp tiến độ cùng kho Chương chờ đăng. Kiểm bằng ca 60/48/32 của 09 M9: hiện **60 Xong nháp · 48 Đã biên tập · 32 Đã đăng · 16 trong kho**.

## Điểm nối

`P-A31` (PR #319) → `foundation/n2_library/progress.rs`: `confirm_progress(tx, &ConfirmProgress)` trả `progress_id`, `revoke_progress`, `current_progress(conn, context_id, chapter_id, language_tag)`; kiểu `ConfirmProgress`, `ProgressRow`; bộ thử mẫu ở `n2_library/progress/tests.rs`. Gọi trong giao dịch Workspace của M9, không mở giao dịch riêng.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` (tệp mới theo ca dùng và bộ thử). Ghi `work_progress` chỉ qua ca dùng của P-A31 trong cùng giao dịch. Không sửa phần nền, DDL, migration, lệnh Tauri.

## Hợp đồng

- **Đích:** tạo `objects` kind `pub_target` và hàng `pub_targets` cho Truyện; đặt tên; đích đầu tiên của Truyện là mặc định (`is_default = 1`), đặt đích khác làm mặc định thì bỏ cờ của đích cũ cùng giao dịch.
- **Sẵn sàng đăng:** một ca dùng gọi ca xác nhận của P-A31 với `stage_code = ready` rồi ghi `pub_readiness (progress_id, target_id)` cùng giao dịch; thu hồi qua P-A31, hàng `pub_readiness` giữ để tra lịch sử.
- **Lần đăng:** ghi `pub_records` `record_kind = publish` cho Chương, ngôn ngữ, đích, kèm danh sách revision có thứ tự ở `pub_record_revisions`; không có revision thì ghi `unbound = 1` («Có lần đăng đã xác nhận · Chưa gắn bản»), gắn bản sau bằng ca dùng bổ sung revision (đổi `unbound` về 0). Ghi `stage_code = published` qua P-A31 cùng giao dịch khi có revision.
- **Tổng hợp:** theo ngữ cảnh, ngôn ngữ, đích: số Chương có mốc hiện hành `draft_done`, `edited`, số Chương đã đăng ở đích, **kho** = Chương có `ready` hiện hành ở đích mà chưa có lần đăng nào ở đích đó; đếm một lần mỗi Chương. Chương đã đăng có `ready` hiện hành ở revision khác lần đăng cuối là **bản cập nhật chờ đăng**, đếm riêng, không vào kho (09 M9 «lối đọc riêng»).
- Ghi kiểm `lib.pub` bật; tắt thì `conflict.state`, đọc tổng hợp vẫn chạy.
- Không phát sự kiện mới.

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: một đích mặc định mỗi Truyện, một nhánh chính, nhiều ngôn ngữ. **Ngoài miền:** nhiều đích dùng cùng lúc, edition, lịch đăng (`pub_schedule`), gỡ và đăng lại (`unpublish`, `republish`), nhánh phụ (mức Nâng cao).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Đích đăng
- [x] Sẵn sàng đăng và lần đăng
- [x] Tổng hợp và kho
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca 60/48/32 (dựng dữ liệu bằng ca dùng của P-A31 và phiếu này): tổng hợp ra 60, 48, 32 và 16 trong kho.
- [x] Chương 8 đã đăng ở v2, xác nhận Sẵn sàng v3: Chương 8 ở nhóm «bản cập nhật chờ đăng», không vào kho; lần đăng v2 vẫn đọc đúng revision.
- [x] Ghi lần đăng không có revision: `unbound = 1`; gắn revision sau: `unbound = 0`, cùng `publication_id`.
- [x] Đặt đích B làm mặc định: đích A hết mặc định trong cùng giao dịch.
- [x] Ngôn ngữ `en` không làm đổi số của `vi`.
- [x] `lib.pub` tắt: ghi bị từ chối, tổng hợp vẫn đọc được.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Bộ kiểm cục bộ đạt. Kết quả CI hiện trên PR.

## Không làm

Lịch đăng, edition, gỡ và đăng lại; lệnh Tauri, giao diện Tiến độ; nhãn hiển thị Chương.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 5/5 mục phiếu + 1/1 mục Rust. Đọc thêm Quyết định TL của P-A31 và PR #319, #331 để xác nhận thẻ ngôn ngữ và MHT. Tra sổ chủ, danh mục, `duyet-pr.md` §1–6 và phần hạng phiếu của §7, khung Bàn giao và mẫu PR để kiểm phạm vi và nghiệm thu. Đọc đoạn cần dùng của N1 (giao dịch, sổ đối tượng), N2 (xác nhận, tạo Chương), N3/N4 (tạo bản, giữ mốc theo khóa ngoại), N6 và M10 (cấu hình hiệu lực) để nối và thử các ca dùng.
- **Đã xong** Đích mặc định có tên, xác nhận và thu hồi Sẵn sàng đăng, ghi lần đăng và bổ sung mốc trên cùng ID. Ca 60/48/32 cho 16 Chương trong kho. Bản cập nhật chờ đăng có nhóm riêng và lịch sử giữ tập revision theo thứ tự. Mã ở `1fb6bf3`.
- **Kiểm** Bảy ca M9 đỏ trên nền ở `975badb` và xanh với mã mới. Hai ca giao dịch kiểm đúng trigger khi nâng đích B và thêm revision thứ hai. `quick_check.py`, fmt, Clippy, bộ thử Rust, các bộ kiểm Python và ba lệnh pnpm đạt. CI theo PR.
- **Còn mở** P-B44 nối IPC, P-B49 nối giao diện.
- **Tiêu hao** Một phiên. Môi trường không cung cấp số đo hạn mức 5 giờ đầu/cuối hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Phiếu ghi `conflict.state` khi tắt `lib.pub`. M9 dùng `module.off` theo `loi.toml`, xét Truyện khi thao tác đích và cấu hình hiệu lực nơi đặt Chương khi thao tác mốc. TL có chốt các quy tắc này cho P-B44?
- Lần đăng mới nhất chưa gắn bản tính vào số đã đăng và danh sách chưa gắn bản. Chưa đối chiếu bản cập nhật với lần đó. Mốc N2 dùng revision đầu của lần có bản mới nhất. TL có chốt cách hiển thị này?
