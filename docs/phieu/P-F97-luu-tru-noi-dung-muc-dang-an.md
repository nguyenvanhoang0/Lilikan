# P-F97 · Lưu trữ nói đúng: mục bị ẩn không báo «đã được lấy lại», mở đúng tab, đếm đủ Arc

- **Tạo lúc** 2027-01-01 06:05 (UTC+07:00)
- **Ảnh hưởng đến** Lưu trữ, Thư viện, mọi nút «Xem trong Lưu trữ».
- **Bản sửa của** Không có. HD-431 (mức đỏ) đến HD-434 ở [đối chiếu thiết kế 1/1 5:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/0510-luu-tru.md). Viết riêng thay vì thêm vào [P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md), vì lúc viết phiếu đó còn chờ [P-G31](P-G31-luu-tru-ca-truyen.md) (nay đã gộp). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md). TL sửa 1/1 theo [đối chiếu thiết kế 1/1 7:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/0712-bang-lenh.md). Hàng 9 đến 14 từ [đối chiếu giao diện 1/1 10:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/1010-thu-vien.md). Hàng 9 thêm HD-478 từ [đối chiếu giao diện 1/1 16:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/1611-viet-tiep.md). TL sửa 2/1 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1130.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F97`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/archive/vault-list.ts` | dòng 1–150 | 1–150 | 755 |
| 2 | `app/src/lib/features/archive/VaultArchive.svelte` | dòng 120–200 | 120–200 | 343 |
| 3 | `docs/phieu/P-E20-noi-trang-luu-tru.md` | dòng 34–48 | 34–48 | 538 |

## Mục tiêu

Đặt «Viết tự do» cho Truyện mới, rồi cất nhầm hồ sơ «Ông Sáu» ở một Truyện cũ vẫn bật Wiki. Bấm «Xem trong Lưu trữ»: thấy Ông Sáu, bấm Khôi phục. Nay trang báo «Mục này đã được lấy lại.» trong khi hồ sơ vẫn nằm đó, tác giả tưởng đã mất.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; như vậy với cảnh, Arc | hàng hiện và được chọn |
| 2 | Xem mọi Truyện, mặc định cho Truyện mới tắt Wiki, Timeline | hiện **mọi** loại, không có dải «Đang tắt»; số trên tab khớp số hàng |
| 3 | Hàng của Truyện đang tắt Wiki | vẫn hiện, Khôi phục mờ, ghi «Wiki đang tắt ở Truyện này» kèm lối tới Bộ công cụ |
| 3b | Hàng không thuộc Truyện nào (hồ sơ Dùng chung, cảnh của Timeline độc lập) khi mức Thư viện tắt công cụ đó | hàng vẫn hiện, Khôi phục mờ, ghi «Wiki đang tắt ở mặc định cho Truyện mới» kèm lối tới Bộ công cụ |
| 3c | Cảnh thuộc Quyển tắt Timeline trong khi Truyện bật | lõi trả `module.off` thì báo «Timeline đang tắt ở Quyển này» kèm lối tới Bộ công cụ |
| 4 | Lọc đúng một Truyện đang tắt Wiki | như ca 3; không giấu hàng |
| 5 | Mở bằng «Xem trong Lưu trữ» mà mục không có trong danh sách | «Mục này không còn trong Lưu trữ.»: trang không biết là đã lấy lại hay đã mất |
| 6 | 24 bản thảo và một Arc; chỉ có một Arc | 25 mục đủ 25 hàng; một hàng. Nay trang 2 trống |
| 7 | Mọi nút «Xem trong Lưu trữ» và lệnh «Mở Lưu trữ» | mở **Thư viện ở tab Lưu trữ**, mục được chọn, có tiêu đề và hàng tab; Lùi về nơi vừa đứng. Trang riêng `#/p/archive` chuyển sang tab này |
| 7b | Lệnh «Mở Wiki», «Mở Ý tưởng», «Mở Timeline» ở Bảng lệnh (HD-441) | cũng mở **Thư viện ở đúng tab**, có tiêu đề và hàng tab, như ca 7. Nay ra trang riêng không tiêu đề, không nút về |
| 8 | Kho chỉ đọc, ở tab Lưu trữ, Wiki, Timeline của Thư viện | **một** dải «Kho đang mở chỉ đọc…» |
| 9 | Dòng Viết tiếp ở đầu Thư viện (HD-453) | có tên Truyện: «Viết tiếp · Mùa gió chướng · Chương 12 · Cầu Bến Gió»; hẹp thì cắt tên Chương, chú giải đủ; câu «chỗ viết trước không còn mở được» luôn đọc đủ, tên Chương co trước hoặc câu xuống dòng riêng. B1, A0 vẽ thiếu tên Truyện: ghi Chỗ lệch |
| 10 | Kệ có ba trang, bấm «Trang sau» (HD-454) | trang mới hiện xong thì đầu khu Truyện ở đỉnh khung nhìn, focus vẫn ở nút. Nay đứng nguyên ở cuối Kệ |
| 11 | Tạo Truyện lỗi vì kho bận (HD-455) | câu báo dưới hàng nút, nút không dời chỗ; có «Thử lại»; đổi điều kiện Kệ thì câu báo mất |
| 12 | Bìa trên thẻ (HD-456) | chạm ba mép thẻ, chỉ phần chữ có đệm; Tương phản cao có viền bìa |
| 13 | Hàng đầu khu Truyện, dòng giải thích bản thảo, tab (HD-457) | nhãn nằm trong ô tìm, khung chờ cùng chiều cao với khung thật; dưới dòng giải thích có 12 px; số ở tab 12 px màu nhạt, mỗi tab một biểu tượng như B1 |
| 14 | Đang tìm Truyện (HD-458) | tiêu đề giữ «Truyện», cạnh đó «2 Truyện khớp» có `role="status"`; không khớp cũng đọc được |

## Phạm vi sửa

`app/src/lib/features/archive/`, `app/src/lib/features/library/`, `app/src/app/` (`LiveResumeCard.svelte`, nơi mở Lưu trữ, dải chỉ đọc của tab), `app/src/lib/features/wiki-browse/`, `timeline/` (chỉ dải chỉ đọc khi là tab), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Bật hay tắt đọc theo **Truyện của hàng**; chỉ hàng không thuộc Truyện nào mới đọc mức Thư viện (ca 3b): mức đó chỉ là mặc định cho Truyện tạo sau. Câu này thay câu «mọi Truyện thì theo mức Thư viện» của P-E20. Đọc theo lô cho các Truyện có mặt trong danh sách, không hỏi từng hàng.
- Gửi `item_kinds` trống khi không lọc loại, để loại lõi thêm sau này vẫn vào danh sách và phép đếm.
- P-F65 vẽ lại cả trang sau: các ca ở đây giữ làm ca hồi quy.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** trang đọc của Lưu trữ (P-F65); hàng Truyện ở Lưu trữ và mục cất riêng của Truyện đã cất (P-F65 ca 11, 12; tới lúc đó hàng ghi «Loại khác», không khôi phục ở đây).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật khôi phục ở lõi.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 1/1 TypeScript, 3/3 mục phiếu; thêm bốn báo cáo đối chiếu nêu ở đầu phiếu, và các màn phải sửa.
- **Đã xong** Đủ 17 hàng. Ca 7, 7b làm ở `router.ts`: địa chỉ và lệnh mở `archive`, `wiki`, `ideas`, `timelines` đều thành `#/library?tab=…`, nên các nút gọi không phải sửa. Đổi tab thì ghi vào mục lịch sử đang đứng, để Lùi về đúng tab.
- **Kiểm** `archive-tools.spec.js` 26 ca, `library-head.spec.js` 9 ca: đỏ trên mã cũ đúng lỗi, lặp 10/10. Kết quả bộ đầy đủ ở thân PR.
- **Sửa bộ thử cũ** 23 tệp, vì bốn màn nay là tab: địa chỉ mới, thêm một lượt đếm cho số trên tab, kho giả đủ trường của Truyện. `archive-live.spec.js` bỏ ca «wiki off» vì hợp đồng đã đổi.
- **Ngoài phạm vi** `app/src/lib/shell/` (dải tab, dải chỉ đọc dùng chung cho ca 8), `app/src/lib/ui/basic/Tabs.svelte` (biểu tượng, số), một dòng biểu tượng ở `register.ts` của `ideas/`, `scene-forms/`. Tab Timeline nằm ở `scene-forms/`, không phải `timeline/` như phiếu ghi.
- **Điểm nối** [P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md): `Listing.off` và `tool-off.ts` cho lý do theo hàng. Màn Thư viện mới chỉ cần `iconPath` khi đăng ký.
- **Còn mở** [nợ hình](../phat-trien/no-hinh/P-F97.md). Không có ca so cầu mẫu với lõi: phiếu không Rust, không dùng lệnh mới.
- **Sửa vòng 2** ([#1875](https://github.com/nguyenvanhoang0/Lilikan/pull/1875), B3): mở một tab Thư viện rồi Lùi ngay thì app ghi đè địa chỉ và đường quay lại của nơi vừa về. Nay `App.svelte` chỉ ghi khi địa chỉ vẫn ở tab đó. Bốn ca «going back at once»: ba ca đỏ trên mã cũ, ca về tab Wiki là hồi quy. Lấy `main`: hai ca của P-F38 theo địa chỉ mới, kho giả đủ số liệu thẻ. Vòng 1 chỉ sửa bộ thử, xem bình luận PR.
- **Đề xuất phiếu sau** (1) Lỗi cùng kiểu có sẵn trên `main` ở màn còn trang riêng: từ Cài đặt mở Bộ công cụ rồi Lùi ngay, màn là Cài đặt mà địa chỉ vẫn là `#/p/toolset`. Nhánh `feature`, `studio` của `show()` cần cùng điều kiện. (2) Kệ đọc lỗi thì `#/p/wiki`, `#/p/archive`… chưa có dải tab tới khi bấm «Thử lại».
- **Tiêu hao** Ba phiên; không đo hạn mức.
- **Câu hỏi cho TL** Không còn. TL trả lời 1/1: không thêm Quyển vào hàng Lưu trữ; giữ tên Truyện ở dòng Viết tiếp khi chỗ viết là bản thảo của Truyện.

### Chỗ lệch bản sao

- B1, A0: dòng Viết tiếp thêm tên Truyện (ca 9). Câu ghi chú không vừa thì xuống dòng riêng.
- B1 chưa vẽ tab Lưu trữ: dùng biểu tượng `arch` của A0.
- B1 ghi «3 Truyện» cạnh tiêu đề; mã giữ «Truyện · 25» như P-E73, lúc tìm mới tách «2 Truyện khớp».
- A20 giấu loại của công cụ đang tắt; phiếu đổi thành hiện mọi loại. Lý do đứng dưới tên của hàng.
