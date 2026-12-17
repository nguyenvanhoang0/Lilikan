# P-A31 · Lõi dự án xác nhận và thu hồi tiến độ Chương theo đúng ngôn ngữ và revision

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) (gọi ca dùng này trong cùng giao dịch khi xác nhận Sẵn sàng đăng và ghi lần đăng).
- **Bản sửa của** Không có. Tách từ danh sách đợt 3 ngày 17/12: `work_progress` thuộc N2 nhưng chưa có ca dùng ghi.

- **Làn** A · **Bước** Đợt 3 (7E) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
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
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (xem Checks của PR).

## Không làm

Đích đăng, `pub_readiness`, lần đăng (P-M24); lệnh Tauri và giao diện Tiến độ; nhãn hiển thị Chương.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu + 1/1 mục Rust. Đọc thêm các mục vận hành của phiếu và `SO_HUU.toml` để chốt phạm vi, danh mục TOML để tra mã, khung Bàn giao, danh sách tự duyệt L2, mẫu PR và PR #317 để đối chiếu quyết định. Đọc đoạn tạo Chương/Doc và chữ ký Editor để dựng dữ liệu thử bằng ca dùng có sẵn.
- **Đã xong** N2 xác nhận, thu hồi và đọc mốc theo Chương, ngữ cảnh và ngôn ngữ. Lưu tiếp từ r2 lên r3 giữ xác nhận ở r2. Xác nhận lại giữ hàng cũ trong lịch sử. Lỗi chèn hàng mới khôi phục mốc cũ ngay trong giao dịch của bên gọi. Commit mã `2d8b093`.
- **Kiểm** 794 ca lõi đạt, 1 ca bỏ qua theo bộ thử có sẵn. Cả chín ca P-A31 đạt. Sáu ca nghiệm thu đỏ trước khi có ca dùng. Ca chèn lỗi đỏ khi bỏ điểm hoàn tác và xác nhận đã qua bước thu hồi. `cargo fmt --check`, Clippy và test của `lilikan-core`, kiểm SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đều đạt. Cloud thiếu GLib/GObject/GIO cho hai lệnh Rust toàn workspace. Kết quả toàn workspace trên Linux và Windows ở Checks của PR.
- **Còn mở** [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) nối ca dùng N2 với đích đăng và lần đăng.
- **Tiêu hao** 1 phiên. Cloud không cung cấp số % hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án.** Phiếu để trống danh sách mã MHT. Tôi dùng MHT-02, MHT-04, MHT-05 và MHT-10. Với lần thu hồi có ID không tồn tại, tôi dùng `notfound.object`. Khi có Doc, tôi đối chiếu thẻ ngôn ngữ đúng giá trị đã lưu ở Doc. Nhờ xác nhận các cách hiểu này.
