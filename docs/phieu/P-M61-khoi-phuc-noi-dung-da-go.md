# P-M61 · Ý tưởng: khôi phục nơi dùng đã gỡ

- **Tạo lúc** 2026-12-23 10:07 (UTC+07:00)
- **Ảnh hưởng đến** nút Hoàn tác của «Gỡ nơi dùng này» ([P-B68](P-B68-trang-y-tuong.md)); phiếu lệnh cho nơi dùng (chưa viết).
- **Bản sửa của** Không có. Tách từ câu 6 của mô phỏng #626, chủ dự án đồng ý 23/12 10:05. Sửa 23/12 (TL) theo báo cáo định kì 13:30, chủ dự án đồng ý 14:01: Truyện của đích không còn.

- **Làn** D · **Bước** Đợt 3 (3f) · **Cỡ** S · **Hạng** Thường · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M61`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 45–209 | 45–209 | 712 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 299–312 | 299–312 | 49 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/copy.rs` | dòng 24–43 | 24–43 | 97 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/tests/m17.rs` | dòng 160–204 | 160–204 | 148 |

## Mục tiêu

Ý «Ngọn đèn dưới chân cầu» đang «Đã dùng» ở cảnh «Đêm trước khi đi». Tác giả gỡ nơi dùng đó rồi bấm Hoàn tác: nơi dùng trở lại, vẫn «Đã dùng», cùng ID, và không có hàng thứ hai.

## Nguyên nhân

Lõi chỉ có `detach_idea_use`. Gắn lại bằng `attach_idea_use` thì tạo hàng mới ở «Tham khảo», mất trạng thái cũ, dấu từng dùng (`was_used`) và các mốc gieo, thu hoạch gắn với hàng cũ.

## Bất biến

1. **Trả đúng hàng cũ.** Chỉ xóa `detached_utc_ms`. ID, trạng thái, `was_used`, thời điểm tạo và mốc liên quan giữ nguyên.
2. **Một đích có một nơi dùng hiện hành.** Sau khi gỡ, tác giả đã gắn lại cùng đích thì trả `conflict.state`, không ghi.
3. **Gửi lại an toàn.** Nơi dùng đang gắn thì thành công, không ghi, không phát sự kiện.
4. **Cùng cổng với gỡ.** Ý đang Lưu trữ trả `conflict.state`; `idea.quick` tắt trả `module.off`; ID lạ trả `notfound.object`.
5. **Không đòi đích còn dùng được.** Đích đã Lưu trữ hoặc đã mất thì vẫn khôi phục; danh sách nơi dùng đã biết báo tình trạng đích.
6. **Dùng chung đi kèm.** Ý của Thư viện khôi phục nơi dùng ở một Truyện mà tham chiếu Dùng chung đã bị gỡ thì thêm lại trong cùng giao dịch, như lúc gắn. Lỗi giữa chừng thì không còn gì của cả hai. Truyện của đích không còn thì chỉ khôi phục nơi dùng, không thêm Dùng chung (`add_shared_ref` từ chối phạm vi không phải Truyện).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa hai bước | như Mục tiêu; tổng «Đã dùng» về như trước khi gỡ |
| 2 | Khôi phục hai lần | lần hai thành công, không thêm sự kiện `idea.changed` |
| 3 | Gỡ, gắn lại cùng đích, rồi khôi phục hàng cũ | `conflict.state`; chỉ còn hàng mới |
| 4 | Đích vào Lưu trữ sau khi gỡ | khôi phục được, đích ghi `Archived` |
| 5 | Ý vào Lưu trữ sau khi gỡ; `idea.quick` tắt; ID lạ | `conflict.state`; `module.off`; `notfound.object` |
| 6 | Ý Thư viện gắn ở Truyện, gỡ, gỡ Dùng chung, khôi phục | nơi dùng và tham chiếu Dùng chung cùng trở lại |
| 7 | Như ca 6, ép lỗi ở câu ghi `idea_uses` | không có gì đổi |
| 8 | Ý Thư viện gắn ở cảnh của Truyện B, gỡ, Truyện B bị xóa, khôi phục | được, đích báo đã mất, không thêm Dùng chung |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/uses.rs`, `mod.rs` (xuất hàm), `tests/m17.rs`. Không migration, không sửa N2, không sửa codec.

## Hợp đồng

`restore_idea_use(vault, op_id, id, now) -> Result<(), AppError>`, đặt cạnh `detach_idea_use`. Ghi thật thì phát `idea.changed` như lúc gỡ. Không đổi hàm công khai đang có, không thêm mã lỗi, không đăng ký lệnh Tauri.

## Miền hỗ trợ

MHT-02, MHT-06. Hàng do `attach_idea_use` và `detach_idea_use` ghi, hoặc do nhập gói.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Hàm khôi phục, Bàn giao

## Nghiệm thu

- [x] Tám ca của Bảng ca đạt. Dữ liệu ghi qua hàm công khai của lõi, không chèn hàng tay.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #685, duyệt vòng 1 Đạt, CI xanh sau một lần chạy lại job Windows, gộp `d6c4275` 23/12. Một mục Nên sửa để phiếu dọn dẹp: ca mở lại so thêm thời điểm tạo và mốc gieo, thu hoạch)

## Không làm

Lệnh Tauri cho nơi dùng (phiếu lệnh sau); khôi phục mốc gieo, thu hoạch đã xóa; giao diện.

## Bàn giao

**Đã đọc 12/12 mục bước + 4/4 mục phiếu**, thêm 1/1 mục Rust. Ngoài mục lục đã tra SO_HUU, danh mục mã, tham số, lỗi và lệnh để kiểm phạm vi, mẫu PR và duyet-pr §7 để tự duyệt L2. Đọc thêm phần đọc đích trong uses.rs, xuất hàm ở mod.rs, fixture ở tests.rs và m17.rs, DDL ngữ cảnh, package/storage.rs và N2 shared_refs.rs để xác định Truyện. Tra N1 object_registry, archive, storage và N2 story để dựng ca xóa và kiểm lỗi SQLite.

**Đã xong** — Khôi phục đúng ID bằng cách xóa dấu gỡ. Giữ trạng thái, dấu từng dùng, thời điểm tạo và mốc. Kiểm lượt thay thế trước khi ghi. Khôi phục Dùng chung trong cùng giao dịch nếu Truyện còn tồn tại. Gửi lại không phát thêm sự kiện.

**Kiểm** — Tám ca đỏ qua đường gắn lại cũ, tám ca xanh qua hàm mới. Ca 7 ép lỗi sau khi thấy Dùng chung, phân biệt chèn với cập nhật. Dùng API sổ đối tượng cho cảnh và API Lưu trữ cho xóa Truyện. Đạt quick_check 6/6 gồm fmt, Clippy, cargo test, mọi check_*.py. SQLite 2.370, hợp đồng 506, app check/lint/format đạt. Dùng môi trường sẵn có vì setup_env thiếu sudo.

**Còn mở** — Chờ CI xanh. Không còn việc trong phạm vi lõi. Lệnh Tauri thuộc phiếu sau.

**Tiêu hao** — 1 phiên. Không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án** — Không có.
