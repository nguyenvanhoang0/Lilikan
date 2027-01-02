# P-F37 · «Chuyển cho…» ở Quan hệ, và lưới Wiki × Timeline hiện ai sở hữu, ai đang giữ

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Wiki × Timeline.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-87 phần màn. TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 7. TL sửa 1/1 theo [đối chiếu mục đích 1/1 2:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0222-quan-he.md). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). TL sửa 2/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0430.md).

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K45](P-K45-quan-he-hieu-moc-canh.md), [P-E38](P-E38-noi-man-quan-he.md), [P-E44](P-E44-noi-wiki-x-timeline.md) ([P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md) đã gộp #1786); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F37`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-E38-noi-man-quan-he.md` | dòng 30–61 | 30–61 | 1.165 |
| 2 | `docs/phieu/P-E44-noi-wiki-x-timeline.md` | dòng 25–65 | 25–65 | 1.354 |
| 3 | `app/src/lib/features/relations/RelationList.svelte` | dòng 1–90 | 1–90 | 237 |

## Mục tiêu

Ở dòng «Cha Hạnh đang giữ Lá thư» bấm «Chuyển cho…», chọn Ông Sáu, từ Chương 9: một lượt, có Hoàn tác. Mở lưới Wiki × Timeline của Lá thư thấy hai hàng «Sở hữu», «Đang giữ» đổi đúng ở Chương 9, không phải tự tạo trường «Người giữ».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | Mở từ một Chương; người nhận chưa có hồ sơ | mốc đặt sẵn Chương đó; tạo hồ sơ ngay tại hộp như [P-E38](P-E38-noi-man-quan-he.md) |
| 3 | Trùng đúng Chương lần giữ cũ bắt đầu | mời sửa lần giữ đó |
| 3b | Chuyển từ Chương trước lần giữ đầu tiên | «Trước Chương 5 chưa ghi ai giữ», kèm nút mở lần giữ đầu |
| 3c | Chưa chắc ai đang giữ (`uncertain_span`); hai người đang cùng giữ | nêu đúng khoảng mà lõi trả, kèm nút mở khoảng đó để sửa; không đoán |
| 3d | Cha Hạnh giữ tới Chương 13, chuyển từ Chương 9 | hộp ghi trước khi bấm: «Ông Sáu giữ từ Chương 9, còn tiếp», hoặc «tới Chương 19» khi có lần giữ sau |
| 4 | Loại không giới hạn số người | không có nút |
| 4b | Cha Hạnh giữ «tới Chương 8» | ô Chương 8 còn tên Cha Hạnh, ô Chương 9 là Ông Sáu |
| 4c | Dòng «đang ở», «đặt tại», «nằm trong» (MD-318) | có «Chuyển tới…», như «Chuyển cho…» nhưng giữ hồ sơ, đổi nơi |
| 5 | Hai hàng trên lưới, **chỉ ở hồ sơ vật phẩm**; hồ sơ nhân vật có một hàng «Đang ở» | chỉ đọc, ghi «từ Quan hệ», bấm thì mở tab Quan hệ; `wiki.rel` tắt thì không có |
| 6 | Mất phản hồi, gửi lại; kho chỉ đọc | một lượt; mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/relations/`, `app/src/lib/features/facts-timeline/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Dùng `rel_transfer` của [P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md); hai hàng đọc `rel_list` của các hồ sơ đang hiện, theo lô tối đa 100, không gọi từng ô.
- **Cuối khoảng tính khác nhau:** quan hệ ghi «tới Chương 8» là hết Chương 8, dữ kiện ghi cuối là đầu Chương đó. Đổi về một cách trước khi vẽ.
- Lưới chỉ hiện hồ sơ có bản ghi theo Chương: dùng ô «Thêm hồ sơ vào lưới» của [P-E44](P-E44-noi-wiki-x-timeline.md) để thấy Lá thư.
- A9, A18 chưa vẽ: ghi Chỗ lệch bản sao.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 100 hồ sơ, 300 Chương.
- **Ngoài miền:** sửa quan hệ ngay trên lưới.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Vị trí cất đồ.

## Bàn giao

Điền trước khi mở PR.
