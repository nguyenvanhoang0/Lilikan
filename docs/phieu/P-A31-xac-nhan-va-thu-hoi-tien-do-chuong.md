# P-A31 · Lõi dự án xác nhận và thu hồi tiến độ Chương theo đúng ngôn ngữ và revision

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) (gọi ca dùng này trong cùng giao dịch khi xác nhận Sẵn sàng đăng và ghi lần đăng).
- **Bản sửa của** Không có. Tách từ danh sách đợt 3 ngày 17/12: `work_progress` thuộc N2 nhưng chưa có ca dùng ghi.

- **Làn** A · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** không; **Mở khóa** [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md)

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A31`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.5. Lịch sử lệnh cấu trúc và mốc tiến độ | 289–298 | 463 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1192–1202 | 1192–1202 | 508 |
| 3 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 37–56 | 37–56 | 109 |
| 4 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 92–102 | 92–102 | 79 |

Ngoài bảng: `crates/lilikan-core/src/foundation/n2_library/chapter.rs` để theo kiểu ca dùng nhận `&Transaction` của N2; `n2_library/rebuild_rows.rs` đã có đọc `work_progress` cho dựng lại, không sửa.

## Mục tiêu

N2 có ca dùng ghi và đọc tiến độ Chương: xác nhận một mốc (`draft_done`, `edited`, `ready`, `published`) gắn đúng Chương, ngôn ngữ, Doc và revision; thu hồi mốc; đọc mốc hiện hành theo Chương và ngôn ngữ. Kiểm bằng: xác nhận Chương 8 «Đã biên tập» ở revision r2, sửa tiếp thành r3, đọc lại vẫn thấy «Đã biên tập» gắn r2.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (tệp mới `progress.rs` và `progress/tests.rs`, khai ở `mod.rs`). Không đổi DDL, danh mục, lệnh Tauri. Không ghi `pub_*` (của M9).

## Hợp đồng

- Ca dùng nhận giao dịch của bên gọi để M9 gọi cùng giao dịch: `confirm_progress(tx, &ConfirmProgress) -> Result<Uuid, AppError>` trả `progress_id`; `revoke_progress(tx, progress_id, now) -> Result<(), AppError>`; đọc `current_progress(conn, context_id, chapter_id, language_tag) -> Result<Vec<ProgressRow>, AppError>` (mỗi `stage_code` tối đa một hàng chưa thu hồi). Xem thêm [Quyết định của TL](#quyết-định-của-tl) bên dưới.
- `ConfirmProgress`: `context_id`, `chapter_id`, `language_tag`, `stage_code`, `doc_id` và `revision_id` (bắt buộc với mọi mốc trừ `planned`, `writing`, đúng CHECK của bảng), `now`.
- Xác nhận lại cùng `(context_id, chapter_id, language_tag, stage_code)` khi đã có hàng chưa thu hồi: thu hồi hàng cũ (`revoked_utc_ms = now`) rồi thêm hàng mới; lịch sử giữ cả hai.
- Lỗi: Chương không thuộc ngữ cảnh → `notfound.object`; revision không thuộc Doc, hoặc Doc không gắn Chương qua `chapter_docs` → `input.invalid`; thu hồi hàng đã thu hồi → `conflict.state`.
- Không phát sự kiện mới ở phiếu này.

## Miền hỗ trợ

Áp dụng MHT-02, MHT-04, MHT-05 và MHT-10, kể cả khi P-M24 gọi trong cùng giao dịch. P-M24 ghi riêng miền của đích đăng và lần đăng. Trong miền: một nhánh chính, nhiều ngôn ngữ, mỗi Chương vài chục lần xác nhận. **Ngoài miền:** nhánh phụ (`route_*`), xác nhận theo đích (bảng `pub_readiness` của M9, phiếu P-M24 ghi), đổi nhãn hiển thị (`chapter_status_labels` chỉ là tên).

## Quyết định của TL

- P-A31 dùng đúng chuỗi `language_tag` đã lưu ở Doc làm khóa nội bộ. P-M24 lấy chuỗi này khi có Doc. Với Doc lưu `vi`, xác nhận bằng `vi` thành công, đọc bằng `VI` trả rỗng, xác nhận bằng `VI` trả `input.invalid` và giữ các mốc đã có.
- Thu hồi ID không tồn tại trả `notfound.object`.

## Tiến độ

- [x] Ca đỏ cho bảng Nghiệm thu
- [x] `confirm_progress`, `revoke_progress`
- [x] `current_progress` và lịch sử
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Xác nhận «Đã biên tập» Chương 8 ở r2, lưu r3, đọc lại: một hàng `edited` gắn r2.
- [x] Xác nhận lại «Đã biên tập» ở r3: hàng r2 có `revoked_utc_ms`, hàng r3 hiện hành; lịch sử 2 hàng.
- [x] Hai ngôn ngữ `vi`, `en` cùng Chương: mỗi ngôn ngữ một mốc riêng, thu hồi `en` không đổi `vi`.
- [x] Revision của Doc khác hoặc Doc không thuộc Chương: `input.invalid`, không ghi.
- [x] Thu hồi hai lần: lần hai `conflict.state`.
- [x] Ca dùng chạy trong giao dịch của bên gọi; bên gọi hủy giao dịch thì không còn hàng nào.
- [x] Dọn lịch sử sau cửa sổ tự lưu xóa bản tự lưu đối chứng chưa xác nhận và giữ nội dung revision đã xác nhận.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (xem Checks của PR).

## Không làm

Đích đăng, `pub_readiness`, lần đăng (P-M24); lệnh Tauri và giao diện Tiến độ; nhãn hiển thị Chương.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 4/4 mục phiếu. Đọc thêm Hợp đồng của P-M24 để đối chiếu điểm nối, 17 §5.3, tham số lịch sử, mã và ca thử N4 để chọn cửa sổ dọn và cách đọc revision. Đọc `duyet-pr.md` §1, §7, ghi chú về phiếu dọn dẹp và #232 để đối chiếu lỗi CI và phạm vi sửa.
- **Đã xong** N2 xác nhận, thu hồi và đọc mốc theo Chương, ngữ cảnh và ngôn ngữ. Ghi các quyết định của TL về MHT, thẻ ngôn ngữ và ID thu hồi. Ca `pruning_keeps_the_confirmed_autosave_readable` đọc được bản đã xác nhận sau khi dọn, đồng thời xác nhận bản tự lưu đối chứng đã bị dọn.
- **Kiểm** 795 ca lõi đạt, gồm cả 10 ca P-A31, và một ca bỏ qua có sẵn. Đạt `cargo fmt --check`, Clippy lõi, kiểm SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm. Hai lệnh Rust toàn workspace trên Cloud dừng ở GLib/GObject/GIO. Kết quả toàn workspace ở Checks của PR.
- **Đã gộp** PR #319 (`b670f7c`) trên `fd2f0f9`; TL gỡ Chặn CI sau khi job Rust Windows chạy lại đạt, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49976383165).
- **Còn mở** Theo dõi dấu khởi động chậm của ca mở lại ở #232. Helper lỗi vào lượt dọn mã. P-M24 nối ca dùng với đích đăng và lần đăng. [#232](https://github.com/nguyenvanhoang0/Lilikan/issues/232) · [#324](https://github.com/nguyenvanhoang0/Lilikan/issues/324) · [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md)
- **Tiêu hao** 2 phiên. Cloud không cung cấp số % hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
