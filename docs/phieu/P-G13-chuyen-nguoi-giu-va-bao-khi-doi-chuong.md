# P-G13 · Giao đồ trong một bước, và dời Chương làm mất khoảng quan hệ thì có báo (lõi, lệnh)

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Cần xử lý.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-87 phần lõi, MD-88. P-M68 để lại «lệnh chuyển người giữ trong một bước». TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 4, 5. Chủ dự án chốt 31/12 08:03, câu 34 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1730.md). TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 2:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0222-quan-he.md).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E36](P-E36-lenh-tauri-quan-he.md) đã gộp #1607) ([P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md) đã gộp #1638) ([P-G62](P-G62-diem-goi-truoc-khi-doi-chuong.md) đã gộp #1649); **Mở khóa** [P-F37](P-F37-giao-do-va-hang-chu-giu-o-luoi.md)

## Mục lục đọc

**4 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G13`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 1–332 | 1–332 | 1.165 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 72–173 | 72–173 | 341 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/reader.rs` | dòng 1–120 | 1–120 | 372 |
| 4 | `docs/phieu/P-M69-doi-moc-anh-huong-du-kien.md` | dòng 30–75 | 30–75 | 949 |

## Mục tiêu

Lá thư: Cha Hạnh giữ, tới Chương 9 đưa cho Ông Sáu, Ông Sáu giữ tới Chương 13. Một lệnh «chuyển» kết thúc lần giữ cũ và thêm lần mới. Về sau tác giả dời Chương 9 ra sau Chương 13: Cần xử lý có «Dời Chương 9 làm mất khoảng Ông Sáu đang giữ Lá thư». Nay phải sửa hai chỗ, và dời Chương xong thì không ai giữ lá thư mà không câu nào báo.

## Bất biến

1. Chuyển là **một** giao dịch; Hoàn tác trả đúng hai khoảng cũ.
2. Chuyển không bao giờ để hai người cùng giữ, hay một Chương không ai giữ, trừ khi tác giả chọn vậy.
3. Lượt dời Chương không sửa quan hệ nào, không bị chặn; chỉ mở hoặc đóng việc, theo đúng các luật 1 đến 8 của P-M69.
4. Chỉ xét quan hệ có khoảng trỏ Chương hay cảnh bị động tới.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; rồi dời Chương 9 về chỗ cũ | một việc; việc đóng |
| 2 | Chuyển khi chưa ai giữ; chuyển cho chính người đang giữ | thêm một lần giữ; báo đã giữ, không ghi |
| 3 | Chuyển ở đúng Chương lần giữ cũ bắt đầu; trước Chương đó | `conflict.state` kèm khoảng đang có, để màn mời sửa |
| 4 | Người giữ cũ đã có khoảng kết thúc sau Chương chuyển; người giữ về sau (Chương 20) đã ghi | cắt đúng chỗ; khoảng mới kết thúc trước Chương 20 |
| 5 | Biên «Chưa rõ», «Trước truyện» | chuyển được nếu khoảng phủ chắc chắn Chương đó; không thì nói vì sao |
| 6 | Loại khác: sở hữu; vợ chồng; loại không giới hạn | dùng cho «sở hữu»; hai loại sau `input.invalid` (vợ chồng không có hướng, đó là kết thúc rồi thêm mới) |
| 6b | «đang ở», «đặt tại», «nằm trong»: tối đa một ở **đầu nguồn** (MD-318). Hạnh ở Bến Gió từ Chương 1, chuyển tới Kinh thành từ Chương 9 | giữ nhân vật, đổi nơi: Bến Gió hết Chương 8, Kinh thành từ Chương 9, một lượt, một Hoàn tác. Nay `max_count_exceeded` |
| 7 | Dời Chương làm đầu đứng sau cuối; Lưu trữ Chương là biên; khôi phục | một việc mỗi quan hệ, lý do `empty_range`, `boundary_missing`; đóng khi hết |
| 7b | Dời Chương 8, chỗ Cha Hạnh thôi giữ, ra sau: hai người cùng giữ | lý do `conflict`, khi vượt số người tối đa của loại |
| 7c | Loại tối đa một người, hai lần giữ liền nhau; dời Chương 9 ra sau Chương 13 khi Ông Sáu còn giữ tiếp | lý do mới `gap`: Chương 10 đến 13 không ai giữ. Trước lượt dời đã hở sẵn thì không báo |
| 7d | Chỗ hở có sẵn từ Chương 10 đến 13, dời Chương 9 | không có việc |
| 7f | Người giữ cũ không có khoảng nào, tức suốt Truyện | thành từ Chương đầu tới Chương liền trước; chuyển ngay ở Chương đầu thì lần cũ thành «Trước truyện» ([P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md)) |
| 7e | Người nhận từng giữ trước đó | thêm khoảng vào quan hệ cũ, không tạo quan hệ thứ hai |
| 8 | Tác giả đã bỏ qua, dời thêm một chỗ mà lý do như cũ | vẫn bỏ qua |
| 9 | Gộp hồ sơ khi đang có việc, rồi hoàn tác | việc trỏ hồ sơ đích, rồi trỏ lại |
| 10 | Gửi lại cùng `op_id`; `wiki.rel` tắt; kho chỉ đọc | một kết quả; `module.off`; `vault.read_only` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` và bộ thử; `crates/lilikan-core/src/foundation/n2_library/review.rs` (hàm mở, đóng loại việc mới, ghi lý do trong PR); `src-tauri/src/relation.rs`, `module_hooks.rs`, `main.rs` và bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại việc), `lenh_nen_v0.toml` (một lệnh `rel_transfer`), phiếu cho phép; câu dịch ở `app/src/lib/features/review-queue/`; tệp sinh. Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** `rel_transfer` nhận quan hệ đang có, người nhận, mốc là **Chương** (cảnh thì `input.invalid`, vì phép kiểm trùng người bỏ qua biên cảnh); chỉ loại có hướng, tối đa một; trả hai khoảng trước và sau để Hoàn tác.
- Lý do `gap` so với thứ tự đọc ở **lần gọi trước** của P-G62; lượt xét lại sau khi nhập gói không mở việc `gap`.
- Phần báo dời Chương chép khuôn `FactsShift`, dùng chung `scenes_of_chapters`; không viết phép đọc mạch kể thứ hai.
- Áp dụng cho mọi loại quan hệ có khoảng, không riêng «đang giữ».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương, 5.000 quan hệ.
- **Ngoài miền:** báo khi trạng thái **dùng ở** Chương bị dời khác trước ([P-G55](P-G55-doi-chuong-ma-trang-thai-khac-truoc.md)); vị trí cất đồ.

## Phần 2 · Cất Chương thì mốc của bậc và kỹ năng cũng được lo

Hạnh lên bậc 3 ở Chương 5. Cất Chương 5: nay mọi Chương sau đọc ra bậc 2 kèm dấu chưa chắc, không việc nào ở Cần xử lý, hộp cất Chương cũng không nhắc.

| # | Tình huống | Được |
|---|---|---|
| 11 | Ca trên; kỹ năng học ở Chương 5 cũng vậy | Chương 6 trở đi vẫn bậc 3, kèm «không chắc» ở đúng mốc đó; một việc ở Cần xử lý; khôi phục Chương thì hết dấu, việc tự đóng |
| 12 | Mốc «chỉ trong Chương này» ở Chương bị cất | bỏ qua khi đọc, không mở việc |
| 13 | Chuyển mốc của Chương 5 sang Chương 6 | một giao dịch, một Hoàn tác, gồm bậc, kỹ năng và **biên của quan hệ**; trả số mốc đã chuyển |
| 13b | «Cha Hạnh giữ Lá thư từ Chương 12», cất Chương 12 và chuyển mốc sang 13 | giữ từ Chương 13, không có việc «mất biên» |
| 14 | Hỏi số mốc đang trỏ một Chương | hai số như [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md): chuyển được, và ở lại |

- Phạm vi thêm: `crates/lilikan-core/src/modules/m03_rel/ranks/`, `skills/`; lệnh `rel_chapter_marks_move`, `rel_chapter_marks_count` ở `lenh_nen_v0.toml` (phiếu cho phép). Không migration.
- Cùng luật với dữ kiện ở [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md): mốc ở Chương đã cất tính là Chương kế còn lại. Dùng hàm đọc đơn vị kể kèm Lưu trữ của phiếu đó; chưa gộp thì bên gộp sau nối.
- Hộp cất Chương ở [P-E44](P-E44-noi-wiki-x-timeline.md) gọi hai lệnh này.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 7, 7b, 7c đỏ trước khi sửa.
- [ ] Bộ thử của P-M42, P-M68, P-M69 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút trên màn.

## Bàn giao

Điền trước khi mở PR.
