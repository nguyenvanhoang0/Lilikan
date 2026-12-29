# P-E83 · Trang Truyện có tab Wiki, Timeline, Ý tưởng và menu ⋯

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Wiki, Ý tưởng, Timeline.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu thiết kế 18:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1810-truyen.md), HD-14, HD-15. P-B20 và P-B79 ghi «phiếu khác», chưa ai nhận. Sửa 29/12 19:35 theo A1.2 #119 (đồng bộ thiết kế ở [#849](https://github.com/nguyenvanhoang0/Lilikan/pull/849)): TL kiểm lại số dòng bản sao A0, B2, A27 khi PR đó gộp.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E82](P-E82-sap-lai-trang-truyen.md) ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md), [P-B46](P-B46-noi-trang-y-tuong.md), [P-E19](P-E19-timeline-va-arc-that.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E83`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 424–459 | 424–459 | 62 |
| 2 | `app/src/app/App.svelte` | dòng 328–358 | 328–358 | 146 |
| 3 | `app/src/app/App.svelte` | dòng 1459–1515 | 1459–1515 | 143 |
| 4 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 1–97 | 1–97 | 467 |
| 5 | `app/src/lib/features/wiki-browse/WikiBrowseView.svelte` | dòng 1–75 | 1–75 | 305 |
| 6 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 166–173 | 166–173 | 123 |
| 7 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 68–90 | 68–90 | 135 |

## Mục tiêu

Ở trang Truyện, bấm tab «Wiki 6» thấy ngay sáu hồ sơ của Truyện này, không phải ra Thư viện rồi lọc lại. Bấm ⋯ › «Xuất Markdown…» thì Truyện đã chọn sẵn. Nay trang Truyện không có lối nào tới Wiki hay Ý tưởng.

## Phạm vi sửa

`app/src/lib/features/library/StoryPage.svelte`, `app/src/app/App.svelte`, `app/src/lib/shell/` (chỗ đặt `story`), `register.ts` của `wiki-browse`, `ideas`, `scene-forms`, `timeline`, `progress`, `review-queue`, `translation` và phần nhận phạm vi của ba màn đầu; `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- **Tab trong trang** (A1.2 #119, chủ dự án chốt 29/12): «Quyển và Chương», Wiki, Timeline, Ý tưởng, Cần xử lý, Tiến độ. Dùng lại dải tab của Thư viện và cách đăng ký của P-B62: trang Truyện không gọi tên mô-đun nào.
- Wiki, Ý tưởng ở đây là **đúng màn của Thư viện với phạm vi khóa ở Truyện này**, không dựng màn thứ hai; bộ lọc phạm vi ẩn đi, có «Xem cả Thư viện».
- **Cần xử lý, Tiến độ, Timeline** của Truyện hết là trang riêng: hiện ngay dưới hàng tab, bỏ tiêu đề lớn và nút «Về <tên Truyện>». Địa chỉ cũ của ba màn mở đúng tab tương ứng, kể cả liên kết từ nơi khác trong app. Công cụ tắt thì không có tab.
- **Hành trình viết, Thuật ngữ bản dịch** theo #119 sẽ là tab trong Soạn thảo, thuộc phiếu khác: ở đây giữ liên kết như nay. Cài đặt của Truyện (hộp từ ⋯), Lịch sử cấu trúc (bảng bên phải) cũng chưa làm.
- Trang Tiến độ còn chữ hay lượt ghi chưa xong mà đổi tab: qua đúng cổng chờ như khi đổi trang nay.
- Số cạnh tab chỉ hiện khi lệnh sẵn có trả tổng; không đọc thêm chỉ để đếm.
- Nhớ tab đang xem của từng Truyện trong phiên; tab nằm ở địa chỉ để Lùi, Tiến chạy đúng.
- **Menu ⋯** cạnh nút chính: Đổi tên, Đổi ảnh bìa…, Xuất Markdown… (mở thẻ xuất với Truyện chọn sẵn). Bộ công cụ… và gói Truyện chỉ hiện khi [P-E04](P-E04-noi-bo-cong-cu.md), [P-E69](P-E69-nut-xuat-goi-mot-truyen.md) đã gộp. «Lưu trữ Truyện» chưa có lệnh ở lõi: không hiện.
- Câu «Đăng và tiến độ ở tab Tiến độ» ở menu nhãn khớp với tên tab.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** trang Quyển ([P-E32](P-E32-wiki-o-trang-quyen.md)); nhiều tab cùng lúc.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím; hai Truyện khác nhau không thấy hồ sơ, ý của nhau.
- [ ] Mở hồ sơ từ tab Wiki rồi quay lại: về đúng tab, đúng chỗ cuộn.
- [ ] Mở bằng địa chỉ cũ của Cần xử lý, Tiến độ, Timeline: đúng tab. Đang ghi ở Tiến độ rồi đổi tab: không mất lượt ghi.
- [ ] Tắt Timeline cho Truyện: tab mất, đang đứng ở tab đó thì về «Quyển và Chương».
- [ ] Kho chỉ đọc: mục ghi ở ⋯ mờ kèm lý do.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh lõi mới; đổi nội dung các màn được đưa vào tab.

## Bàn giao

Điền trước khi mở PR.
