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
- **Lần đăng:** ghi `pub_records` `record_kind = publish` cho Chương, ngôn ngữ, đích, kèm danh sách revision có thứ tự ở `pub_record_revisions`; không có revision thì ghi `unbound = 1` («Có lần đăng đã xác nhận · Chưa gắn bản»), gắn bản sau bằng ca dùng bổ sung revision (đổi `unbound` về 0). Revision đầu của lần đăng đã gắn bản mới nhất là mốc đại diện N2 (`stage_code = published` qua P-A31 trong cùng giao dịch). Gắn bản cho lần cũ giữ mốc đại diện mới hơn.
- **Tổng hợp:** theo ngữ cảnh, ngôn ngữ và đích. Tính `draft_done`, `edited`, kho và bản cập nhật cho Chương còn trong mạch theo N2. Kho gồm Chương có `ready` hiện hành tại đích và chưa từng đăng tại đó. Đếm một lần mỗi Chương. Giữ lịch sử và số đã đăng khi Chương hoặc Quyển rời mạch.
- **Bản cập nhật chờ đăng:** mốc `ready` hiện hành của chính Doc phải mới hơn revision của Doc đó trong lần đăng cuối tại đích. So số phiên bản hoặc chuỗi cha trong cùng phiên bản. Revision đã đăng tại đích vẫn nằm trong lịch sử. Thiếu bản đối chiếu hoặc lần đăng cuối chưa gắn bản thì tạm ẩn bản cập nhật, vẫn tính vào số đã đăng và báo riêng lần chưa gắn.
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
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Bộ kiểm cục bộ đạt. Kết quả CI hiện trên PR.

## Không làm

Lịch đăng, edition, gỡ và đăng lại; lệnh Tauri, giao diện Tiến độ; nhãn hiển thị Chương.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 5/5 mục phiếu. Đọc thêm quyết định TL và báo cáo vòng 1 trên #332, đặc tả 02/12 §3.2 để xác định dữ liệu rời mạch, DDL và đường đọc N2/N4 để đối chiếu trạng thái, thứ tự revision và cấu hình hiệu lực. Tra `loi.toml`, #324 và `duyet-pr.md` §1 cho góp ý về mã lỗi, helper và CI.
- **Đã xong** Rebase lên `be81954`. Commit `615eb50` dùng điều kiện còn trong mạch của N2 cho tiến độ và kho. Chỉ báo cập nhật khi Ready mới hơn bản đã đăng của cùng Doc theo số phiên bản hoặc chuỗi cha. Nếu chuỗi cha cùng phiên bản bị đứt thì chưa đủ căn cứ kết luận. Giữ lịch sử, số đã đăng và quyết định TL về lần chưa gắn bản, mốc đại diện N2 và `module.off`.
- **Kiểm** `cargo test -p lilikan-core --lib modules::m09_pub::tests` đỏ ở `3d6127f`: Ready v2 bị báo cập nhật sau khi đăng v3, và Lưu trữ Quyển vẫn cho tiến độ 2/2, còn kho và bản cập nhật. Sau sửa đạt 11/11, gồm khôi phục Quyển, gắn bản qua API và bật lại ở Quyển. Kiểm nhanh đạt 6/6, SQLite đạt 2.319 ca, hợp đồng 225 ca và ba lệnh pnpm đạt. [CI của PR](https://github.com/nguyenvanhoang0/Lilikan/pull/332/checks)
- **Còn mở** P-B44 nối IPC và chuyển nguyên `module.off`; P-B49 nối giao diện. Helper tạo lỗi một trường theo phiếu TL [#324](https://github.com/nguyenvanhoang0/Lilikan/issues/324).
- **Tiêu hao** Hai phiên làm phiếu. Môi trường chưa cung cấp số đo tỷ lệ hạn mức 5 giờ hoặc đỉnh ngữ cảnh.
