# P-A31 · Lõi dự án xác nhận và thu hồi tiến độ Chương theo đúng ngôn ngữ và revision

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) (gọi ca dùng này trong cùng giao dịch khi xác nhận Sẵn sàng đăng và ghi lần đăng).
- **Bản sửa của** Không có. Tách từ danh sách đợt 3 ngày 17/12: `work_progress` thuộc N2 nhưng chưa có ca dùng ghi.

- **Làn** A · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- Ca dùng nhận giao dịch của bên gọi để M9 gọi cùng giao dịch: `confirm_progress(tx, &ConfirmProgress) -> Result<Uuid, AppError>` trả `progress_id`; `revoke_progress(tx, progress_id, now) -> Result<(), AppError>`; đọc `current_progress(conn, context_id, chapter_id, language_tag) -> Result<Vec<ProgressRow>, AppError>` (mỗi `stage_code` tối đa một hàng chưa thu hồi). Tên cuối người làm chọn theo kiểu N2.
- `ConfirmProgress`: `context_id`, `chapter_id`, `language_tag`, `stage_code`, `doc_id` và `revision_id` (bắt buộc với mọi mốc trừ `planned`, `writing`, đúng CHECK của bảng), `now`.
- Xác nhận lại cùng `(context_id, chapter_id, language_tag, stage_code)` khi đã có hàng chưa thu hồi: thu hồi hàng cũ (`revoked_utc_ms = now`) rồi thêm hàng mới; lịch sử giữ cả hai.
- Lỗi: Chương không thuộc ngữ cảnh → `notfound.object`; revision không thuộc Doc, hoặc Doc không gắn Chương qua `chapter_docs` → `input.invalid`; thu hồi hàng đã thu hồi → `conflict.state`.
- Không phát sự kiện mới ở phiếu này.

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: một nhánh chính, nhiều ngôn ngữ, mỗi Chương vài chục lần xác nhận. **Ngoài miền:** nhánh phụ (`route_*`), xác nhận theo đích (bảng `pub_readiness` của M9, phiếu P-M24 ghi), đổi nhãn hiển thị (`chapter_status_labels` chỉ là tên).

## Tiến độ

- [ ] Ca đỏ cho bảng Nghiệm thu
- [ ] `confirm_progress`, `revoke_progress`
- [ ] `current_progress` và lịch sử
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Xác nhận «Đã biên tập» Chương 8 ở r2, lưu r3, đọc lại: một hàng `edited` gắn r2.
- [ ] Xác nhận lại «Đã biên tập» ở r3: hàng r2 có `revoked_utc_ms`, hàng r3 hiện hành; lịch sử 2 hàng.
- [ ] Hai ngôn ngữ `vi`, `en` cùng Chương: mỗi ngôn ngữ một mốc riêng, thu hồi `en` không đổi `vi`.
- [ ] Revision của Doc khác hoặc Doc không thuộc Chương: `input.invalid`, không ghi.
- [ ] Thu hồi hai lần: lần hai `conflict.state`.
- [ ] Ca dùng chạy trong giao dịch của bên gọi; bên gọi hủy giao dịch thì không còn hàng nào.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đích đăng, `pub_readiness`, lần đăng (P-M24); lệnh Tauri và giao diện Tiến độ; nhãn hiển thị Chương.

## Bàn giao

