# P-M24 · Tiến độ và đăng kỳ: đích đăng, ghi lần đăng và kho Chương chờ đăng

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** lệnh Tauri Hành trình và Tiến độ (P-B44, dự kiến), giao diện Tiến độ (P-B49, dự kiến).
- **Bản sửa của** Không có. Bước 7E của [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) (ca 60/48/32), danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** Nam349256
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
- **Lần đăng:** ghi `pub_records` `record_kind = publish` cho Chương, ngôn ngữ, đích, kèm danh sách revision có thứ tự ở `pub_record_revisions`; không có revision thì ghi `unbound = 1` («Có lần đăng đã xác nhận · Chưa gắn bản»), gắn bản sau bằng ca dùng bổ sung revision (đổi `unbound` về 0). Revision đầu của lần đăng đã gắn bản mới nhất là mốc đại diện N2 (`stage_code = published` qua P-A31 trong cùng giao dịch). Gắn bản cho lần cũ giữ mốc đại diện mới hơn.
- **Tổng hợp:** theo ngữ cảnh, ngôn ngữ và đích. Tính `draft_done`, `edited`, kho và bản cập nhật cho Chương còn trong mạch theo N2. Kho gồm Chương có `ready` hiện hành tại đích và chưa từng đăng tại đó. Đếm một lần mỗi Chương. Giữ lịch sử và số đã đăng khi Chương hoặc Quyển rời mạch.
- **Bản cập nhật chờ đăng:** mốc `ready` hiện hành của chính Doc phải mới hơn revision của Doc đó trong lần đăng cuối tại đích. So số phiên bản. Trong cùng ngữ cảnh, Doc và phiên bản, dùng thứ tự ghi bền của N4 trong Workspace (A08-Q1). Revision đã đăng tại đích vẫn nằm trong lịch sử. Thiếu bản đối chiếu hoặc lần đăng cuối chưa gắn bản thì tạm ẩn bản cập nhật, vẫn tính vào số đã đăng và báo riêng lần chưa gắn.
- Thao tác đích kiểm `lib.pub` tại Truyện. Thao tác mốc kiểm ở Quyển đặt Chương, hoặc ở Truyện nếu Chương nằm ngoài Quyển. Tắt tính năng trả `module.off` với `detail = "lib.pub"`. Tổng hợp vẫn đọc được.
- Không phát sự kiện mới.

## Miền hỗ trợ

Áp dụng MHT-02, MHT-04, MHT-05 và MHT-10. Trong miền: một đích mặc định mỗi Truyện, một nhánh chính, nhiều ngôn ngữ. **Ngoài miền:** nhiều đích dùng cùng lúc, edition, lịch đăng (`pub_schedule`), gỡ và đăng lại (`unpublish`, `republish`), nhánh phụ (mức Nâng cao).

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
- [x] `lib.pub` tắt: ghi trả `module.off`, tổng hợp vẫn đọc được. Có thể bật lại thao tác mốc tại Quyển qua cấu hình hiệu lực.
- [x] Ready v2 rồi đăng v3 cho cùng Doc: không hiện bản cập nhật. Ready mới hơn trong cùng phiên bản hiện khi lần cuối đã gắn bản và revision chưa đăng tại đích.
- [x] Lưu trữ rồi khôi phục Quyển: ẩn rồi trả lại tiến độ, kho và bản cập nhật. Lịch sử và số đã đăng giữ nguyên.
- [x] Dọn mốc tự lưu trung gian giữ nguyên bản cập nhật và hai mốc nghiệp vụ. Trong cùng phiên bản, giờ UTC trùng hoặc lùi vẫn giữ thứ tự ghi.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lịch đăng, edition, gỡ và đăng lại; lệnh Tauri, giao diện Tiến độ; nhãn hiển thị Chương.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 5/5 mục phiếu. Đọc thêm báo cáo vòng 2, quyết định TL, P-A08 (A08-Q1) và 17 §5.3 để đối chiếu thứ tự ghi và dọn mốc. Tra DDL, đường dọn N4 và đường chụp, nhập, dựng lại gói N1 để kiểm nguồn thứ tự.
- **Đã xong** Rebase lên `70fbe0a`. Vòng 2 đã xác nhận B1 và B2. B3 ở `502e878` dùng thứ tự ghi N4 (`doc_revisions.rowid`) cho cùng Doc, ngữ cảnh và phiên bản trong Workspace. Hai mốc nghiệp vụ giữ thứ tự khi dọn mốc tự lưu giữa chúng. Giữ các quyết định TL về lần chưa gắn bản, mốc đại diện N2 và `module.off`.
- **Kiểm** `cargo test -p lilikan-core --lib modules::m09_pub::tests` đỏ ở `5126d7a`: dọn một trong 13 mốc tự lưu, vẫn đọc được hai mốc nghiệp vụ mà bản cập nhật giảm từ 1 xuống 0. Sau sửa đạt 13/13, giữ một bản cập nhật sau dọn và so đúng khi UTC trùng hoặc lùi. Kiểm nhanh đạt 6/6, SQLite 2.319 ca, hợp đồng 225 ca và ba lệnh pnpm đạt. [CI của PR](https://github.com/nguyenvanhoang0/Lilikan/pull/332/checks)
- **Đã gộp** PR #332 (`783a118`), lethihaha Đạt phần lõi M9 khi kiểm lại trên `8bf2af5` theo quyết định TL 18/12, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50311723970).
- **Còn mở** B4 chuyển P-M36, B5 chuyển P-A38 (quyết định TL 18/12). Hai điểm đếm theo mức đã đạt và lần đăng chưa gắn bản thuộc P-M37. P-B44 nối IPC, P-B49 nối giao diện. Helper lỗi một trường theo [#324](https://github.com/nguyenvanhoang0/Lilikan/issues/324).
- **Tiêu hao** Ba phiên làm phiếu. Môi trường chưa cung cấp số đo tỷ lệ hạn mức 5 giờ hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án** Gọi `capture_package` với phạm vi Truyện và codec mặc định thành công trước khi tạo đích. Sau khi tạo `pub_target`, N1 trả `io.unreadable` vì thiếu bản ghi codec. TL chốt phạm vi codec M9 trước khi nối luồng sử dụng. Gói v2 hiện sắp revision theo ID. Khi thêm đường gói giữ lần đăng hoặc cho chọn lại hai mốc cùng phiên bản đã dựng, cần chốt điểm nối N4 để giữ thứ tự gốc. B3 dùng thứ tự Workspace theo A08-Q1. [Quyết định TL vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/332#issuecomment-7841294773)
