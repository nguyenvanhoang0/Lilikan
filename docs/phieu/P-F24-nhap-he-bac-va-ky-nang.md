# P-F24 · Tạo hệ bậc và ghi ai lên bậc

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, hồ sơ Wiki.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 0:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0020-quan-he.md), MD-47: lõi và lệnh đã có phiếu, chưa phiếu nào làm chỗ nhập. 09 dòng 797: thang bậc và cây kỹ năng thuộc Cơ bản. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 8, 9. TL sửa 31/12 theo [đối chiếu mục đích 1:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0111-quan-he.md). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). Chủ dự án chốt 31/12 08:03, câu 27 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md). Chủ dự án chốt 1/1 07:20, câu 47 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). Tên lệnh ở ca 7b theo [đối chiếu mục đích 1/1 15:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1516-luu-tru-xoa.md) (MD-367). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md). [đối chiếu mục đích 2/1 4:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0422-quan-he.md), MD-399.

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K45](P-K45-quan-he-hieu-moc-canh.md), [P-E38](P-E38-noi-man-quan-he.md) ([P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md) đã gộp #1806), [P-K41](P-K41-ban-rieng-keo-theo-ky-nang-thuat-ngu.md); **Mở khóa** [P-F30](P-F30-nhap-cay-ky-nang.md)

## Mục lục đọc

**4 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F24`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-E62-lenh-tauri-cap-bac-va-ky-nang.md` | dòng 20–62 | 20–62 | 577 |
| 2 | `docs/phieu/P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md` | dòng 34–93 | 34–93 | 1.269 |
| 3 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 272–302 | 272–302 | 481 |
| 4 | `app/src/lib/features/relations/AddRelationDialog.svelte` | dòng 1–80 | 1–80 | 312 |

## Mục tiêu

Tác giả tiên hiệp mở Quan hệ › Cấp bậc, bấm «Tạo hệ bậc…», gõ tên «Cảnh giới tu luyện» rồi mỗi dòng một bậc: Luyện Khí, Trúc Cơ, Kim Đan. Ở hồ sơ Hạnh bấm «Lên bậc…», chọn Trúc Cơ, từ Chương 5. Mở Chương 7 thấy Hạnh ở Trúc Cơ. Nay lõi làm được nhưng không màn nào cho nhập.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | Chưa có hệ nào | khung trống nói một câu và có nút tạo ngay đó |
| 3 | Dán 20 dòng tên bậc; dòng trống, tên trùng | 20 bậc đúng thứ tự; bỏ dòng trống; trùng thì chỉ rõ dòng nào, chưa ghi gì |
| 4 | Đổi tên, đổi thứ tự, thêm bậc ở giữa khi đã có người giữ | người giữ không mất bậc; bỏ bậc có người **từng** giữ thì nói ai đã giữ, từ Chương nào, gồm cả hồ sơ ở Lưu trữ |
| 5 | Ghi «Lên bậc» khi đang giữ bậc khác của cùng hệ | bậc cũ kết thúc ở Chương đó, hộp nói trước điều này; trùng đúng Chương bậc cũ bắt đầu thì mời sửa lần giữ đó (`rel_rank_holding_update`) |
| 6 | «Rời hệ…» ở hồ sơ đang có bậc, từ Chương 20 | lần giữ kết thúc ở đó; trước đó còn nguyên |
| 7 | Xóa một lần giữ | có Hoàn tác |
| 7b | Tạo nhầm một hệ, hay chọn nhầm loại hồ sơ | ⋯ của hệ có «Bỏ hệ…», có Hoàn tác; cuối phần Hệ bậc có «Hệ đã bỏ (1)» để khôi phục, cách làm như «Quan hệ đã gỡ» của [P-E38](P-E38-noi-man-quan-he.md). Hộp tạo hệ nói rõ loại hồ sơ không đổi được về sau |
| 8 | Hai màn cùng sửa một hệ | `conflict.stale`: đọc lại, giữ điều đang nhập |
| 1b | Chưa có nhân vật nào | trang Wiki của Truyện có mục «Hệ bậc và kỹ năng»: tạo hệ, xem ai đang ở bậc nào, không cần chọn hồ sơ (MD-216; 09 xếp Cơ bản). Có ô chọn mốc như tab Quan hệ, mặc định Chương cuối của mạch kể, ghi «Tính tới Chương 31»; chưa có Chương thì vẫn kê người ở từng bậc theo các lần ghi chưa rõ từ khi nào, ghi «Trước Chương đầu» ([P-K45](P-K45-quan-he-hieu-moc-canh.md) ca 8) |
| 1c | Hệ «Phẩm cấp đan dược» áp cho Vật phẩm; mở «Trúc Cơ Đan» | có cách xem Cấp bậc và «Lên bậc…», ghi được Tam phẩm (MD-215) |
| 5b | Chương 40 hồi tưởng ngày mới nhập môn | «Chỉ trong Chương này» ở «Lên bậc…» (lõi ở [P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md)); Chương 41 vẫn Kim Đan |
| 9 | Kho chỉ đọc; `wiki.stat` tắt | nút mờ kèm lý do; ẩn cả phần |

## Phạm vi sửa

`app/src/lib/features/relations/`, `app/src/lib/features/wiki-browse/` (một lối vào), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. `docs/phat-trien/hop-dong/loi.toml` (một câu). Không sửa lõi.

## Hợp đồng

- Trang Lưu trữ có dòng chỉ chỗ lấy lại ([P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md) ca 10f): thêm «hệ bậc đã bỏ» vào danh sách loại của dòng đó, nếu P-F65 đã gộp.
- Hộp «Tạo hệ bậc…» có ô loại hồ sơ áp dụng, chọn sẵn Nhân vật (lõi bắt buộc).
- Dùng lệnh `rel_rank_*` của [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md); mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó. Luật lên bậc là của lõi, không viết lại ở giao diện.
- Mở từ hồ sơ hoặc từ Chương đang viết thì ô «Từ» đặt sẵn Chương đó.
- Ai đã giữ, kỹ năng nào đang dùng, vòng đi qua đâu nằm trong `detail` dạng JSON (`RelRanksHeld`; TL giữ cách của P-E62). Đọc không được thì hiện câu chung. `loi.toml` thêm ngoại lệ cho các kiểu này (phiếu cho phép): `detail` có tên nhân vật nên không ghi vào nhật ký lỗi.
- A18 chưa vẽ chỗ nhập: dựng theo hộp thêm quan hệ, ghi Chỗ lệch bản sao; phần hình vào nợ hình.
- **Hồ sơ Dùng chung ở mọi ô chọn hồ sơ:** hiện mờ, dòng phụ «Chưa dùng được với hồ sơ Dùng chung», kèm «Sao chép để chỉnh riêng» (`wiki_profile_copy` của [P-F16](P-F16-ho-so-dung-chung-vao-truyen.md)); gửi `take_over` và hộp nêu số chỗ sẽ nối sang bản riêng, như [P-E38](P-E38-noi-man-quan-he.md) ([P-G82](P-G82-ban-rieng-nhan-cho-noi-cua-truyen.md) chưa gộp thì bên gộp sau nối); chép xong thì chọn luôn bản sao, điều đã nhập còn nguyên. Bản beta giữ như vậy. P-F16 chưa gộp thì chỉ làm phần mờ kèm lý do. Một ca.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 20 hệ.
- **Ngoài miền:** bậc con (tầng 1 đến 9), nối hai hệ, trục năm; cây kỹ năng ([P-F30](P-F30-nhap-cay-ky-nang.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] **Người kiểm:** đi hết Mục tiêu trên Windows với kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Xem bậc ([P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md)).

## Bàn giao

Điền trước khi mở PR.
