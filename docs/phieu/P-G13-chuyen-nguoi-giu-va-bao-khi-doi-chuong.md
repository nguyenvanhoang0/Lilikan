# P-G13 · Giao đồ trong một bước, và dời Chương làm mất khoảng quan hệ thì có báo (lõi, lệnh)

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Cần xử lý.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-87 phần lõi, MD-88. P-M68 để lại «lệnh chuyển người giữ trong một bước». TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 4, 5. Chủ dự án chốt 31/12 08:03, câu 34 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1730.md). TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 2:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0222-quan-he.md). TL sửa 31/12 theo mô phỏng [#1738](https://github.com/nguyenvanhoang0/Lilikan/pull/1738). TL sửa 1/1 theo mô phỏng [#1738](https://github.com/nguyenvanhoang0/Lilikan/pull/1738).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng · **Mô phỏng** #1738 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E36](P-E36-lenh-tauri-quan-he.md) đã gộp #1607) ([P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md) đã gộp #1638) ([P-G62](P-G62-diem-goi-truoc-khi-doi-chuong.md) đã gộp #1649); **Mở khóa** [P-G77](P-G77-cat-chuong-giu-moc-bac-ky-nang-quan-he.md), [P-F37](P-F37-giao-do-va-hang-chu-giu-o-luoi.md)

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

`crates/lilikan-core/src/modules/m03_rel/` và bộ thử; `crates/lilikan-core/src/foundation/n2_library/review.rs` (hàm mở, đóng loại việc mới, ghi lý do trong PR); `src-tauri/src/relation.rs`, `module_hooks.rs`, `main.rs` và bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại việc, một loại sự kiện), `lenh_nen_v0.toml` (`rel_transfer`, `rel_transfer_undo`), phiếu cho phép; `app/src/lib/features/review-queue/` (`kinds.ts`, câu dịch); tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `rel_transfer` { `op_id`, `context_id`, `relation_id`, `to_profile_id`, `from_chapter_id` }: mốc là **Chương** (cảnh thì `input.invalid`, vì phép kiểm trùng người bỏ qua biên cảnh). Chỉ loại có hướng, tối đa **một**, và thuộc nhóm **chặn** khi vượt (`LimitPolicy::Block`); vợ chồng, sư phụ, cha mẹ thì `input.invalid`. Giữ đầu bị giới hạn của loại, đổi đầu kia: «đang giữ» giữ đồ vật đổi người, «đang ở» giữ người đổi nơi.
- **Gửi lại và Hoàn tác, không migration:** ghi một loại sự kiện mới `rel.transferred` ở `core_events` mang `op_id`, các khoảng trước và sau. Gửi lại cùng `op_id` thì trả kết quả cũ. `rel_transfer_undo` { `op_id`, `target_op_id` } trả đúng hai khoảng cũ trong một giao dịch; quan hệ đã đổi tiếp thì `conflict.state`.
- **Việc ở Cần xử lý:** một loại `rel_shift_impact`, `source_part` là `m03_rel`, mỗi quan hệ một việc (khóa theo ID quan hệ); `payload` có ID quan hệ và mã lý do. `target_id` là hồ sơ ở đầu bị giới hạn, loại không giới hạn thì đầu nguồn. Đổi `ShiftReview` ở `review.rs` thành hàm chung cho hai mô-đun, không chép. Gộp hồ sơ dời `target_id`, nhật ký gộp nhớ ID việc để Hoàn tác trả lại.
- Lý do `conflict` chỉ xét loại nhóm chặn; loại chỉ nhắc thì không mở việc.
- Dời **cảnh**: chỉ xét `empty_range`, `boundary_missing`. `gap` chỉ xét khi dời Chương.
- Phép kiểm trùng người đang đọc cả Chương ở Lưu trữ: lọc Chương đang dùng, trong phiếu này.
- Lý do `gap` so với thứ tự đọc ở **lần gọi trước** của P-G62; lượt xét lại sau khi nhập gói không mở việc `gap`.
- Phần báo dời Chương chép khuôn `FactsShift`, dùng chung `scenes_of_chapters`; không viết phép đọc mạch kể thứ hai.
- Áp dụng cho mọi loại quan hệ có khoảng, không riêng «đang giữ».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương, 5.000 quan hệ.
- **Ngoài miền:** cất Chương mà mốc bậc, kỹ năng, quan hệ trỏ vào ([P-G77](P-G77-cat-chuong-giu-moc-bac-ky-nang-quan-he.md)); báo khi trạng thái **dùng ở** Chương bị dời khác trước ([P-G55](P-G55-doi-chuong-ma-trang-thai-khac-truoc.md)); vị trí cất đồ.

## Tiến độ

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
