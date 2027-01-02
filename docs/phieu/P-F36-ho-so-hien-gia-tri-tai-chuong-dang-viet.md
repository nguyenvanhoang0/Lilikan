# P-F36 · Hồ sơ mở từ Chương hiện giá trị tại Chương đó, không phải giá trị nền

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** hồ sơ Wiki, khung bên.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-83 (đỏ). TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 6, 9. TL sửa 31/12 theo [đối chiếu mục đích 5:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0514-du-kien-theo-moc.md). Chủ dự án chốt 31/12 08:03, câu 35 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 6:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0616-du-kien-theo-moc.md). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md). Ca 9 từ Bàn giao [#1788](https://github.com/nguyenvanhoang0/Lilikan/pull/1788) (P-F76). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md). TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md). [đối chiếu mục đích 2/1 8:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0816-du-kien-theo-moc.md), MD-415.

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) ([P-F15](P-F15-goi-ho-so-khi-dang-viet.md) đã gộp #1434); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F36`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-browse/WikiProfile.svelte` | dòng 90–352 | 90–352 | 676 |
| 2 | `docs/phieu/P-F15-goi-ho-so-khi-dang-viet.md` | dòng 28–77 | 28–77 | 701 |
| 3 | `docs/thiet-ke/van-ban/A9-Ho-so-Wiki.md` | dòng 60–120 | 60–120 | 1.380 |

## Mục tiêu

Hạnh nền «Sức khỏe: khỏe», đã ghi «cụt hai ngón» từ Chương 12. Đang viết Chương 30, mở hồ sơ ở khung bên: «Sức khỏe: cụt hai ngón · từ Chương 12». Đang sửa Chương 5 thì thấy «khỏe». Nay cả hai chỗ hiện «khỏe» dưới tên «Tình trạng tại mốc», tức chính app chỉ sai.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 1b | Hạnh mất ngón ở cảnh 12.2, đang viết cảnh 12.3, rồi lên cảnh 12.1 | «cụt hai ngón»; «khỏe» |
| 1c | Con trỏ ở nửa sau của một cảnh đã kéo sang Chương 15 ([P-K46](P-K46-canh-keo-sang-chuong-sau.md)) | tra theo Chương 15, không theo chỗ bắt đầu của cảnh ở Chương 14 |
| 1d | Xem theo Chương (Chương chưa chia cảnh, hoặc chọn Chương ở ca 5) | đầu nhóm ghi «Tính tới Chương 12»: giá trị tính tới hết Chương |
| 1e | Mốc ở Chương đã cất | «từ Chương 12 (đang ở Lưu trữ), tạm tính từ Chương 13», kèm dấu chưa chắc; không ghi «Chương đã mất» |
| 2 | Trường không có bản ghi theo Chương | giá trị nền như nay, không ghi thêm gì |
| 3 | Có bản ghi nhưng chỗ đang viết trống: trước bản ghi đầu, hay sau khi bản ghi cuối đã hết | giá trị nền, chữ nhạt, «giá trị chung của hồ sơ»; riêng chỗ trống **do gỡ** thì ghi «chưa có bản ghi», không hiện giá trị nền (P-G71 ca 15b); trường nhiều điều thì theo ca 3b |
| 3b | Trường nhiều điều: hồ sơ ghi «con dao, đèn bão», thêm «lá thư» từ Chương 3 (MD-334) | từ Chương 3: «lá thư», và dòng nhạt «Giá trị chung của hồ sơ: con dao, đèn bão». Nay hai món kia biến mất |
| 4 | Con trỏ sang Chương khác, đổi khung đang sửa | khung bên đổi theo; đang đọc dở thì không nháy, không mất chỗ cuộn |
| 5 | Mở từ Thư viện, từ Wiki | có ô chọn Chương, mặc định «Giá trị chung»; trường có bản ghi thêm «đổi theo Chương» |
| 6 | Cần đối chiếu; chưa xác định; nhiều điều cùng lúc | nói đúng như lưới Wiki × Timeline |
| 7 | Hồ sơ Dùng chung; bản thảo chưa thuộc Chương | giá trị nền; không có ô chọn |
| 8 | `wiki.time` tắt; đọc mốc lỗi | như trước phiếu này; giá trị nền kèm câu «chưa đọc được theo Chương» và Thử lại |
| 9 | Hồ sơ mở ở khung bên của Soạn thảo, Thuật ngữ đang bật | có dòng «Tên theo ngôn ngữ» dạng chữ, không liên kết, vì khung đó chỉ đọc |
| 10 | Bấm «từ Chương 12» | mở Chương 12 |

## Phạm vi sửa

`app/src/lib/features/wiki-browse/`, khung bên của [P-F15](P-F15-goi-ho-so-khi-dang-viet.md), `app/src/lib/bridge/`, `app/src/app/` (Chương đang viết), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Đọc `moc_state_get` của [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) một lượt cho cả hồ sơ (để trống thuộc tính), tại **cảnh** chứa con trỏ; Chương chưa chia cảnh thì theo Chương. Kết quả cũ không đè kết quả mới.
- Tên nhóm theo P-F15 ca 11, giữ nguyên (chủ dự án chốt 29/12 23:05).
- Sửa giá trị ở trang hồ sơ khi đang xem tại một Chương: ô nền chỉ sửa giá trị nền và nói rõ vậy; ghi theo Chương thì mở hộp của [P-E44](P-E44-noi-wiki-x-timeline.md) nếu đã gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Hồ sơ 60 trường.
- **Ngoài miền:** đọc theo giờ của cảnh hồi tưởng ([P-K01](P-K01-du-kien-theo-moc-the-gioi.md) Phần 2; gộp xong thì màn hiện dấu «đọc theo thứ tự Chương» khi lõi trả); thanh mốc kéo được.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3 đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ghi dữ kiện mới từ khung bên.

## Bàn giao

Điền trước khi mở PR.
