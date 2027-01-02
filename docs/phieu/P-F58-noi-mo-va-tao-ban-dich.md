# P-F58 · Mở bản dịch cạnh Chương, tạo và đánh dấu bản dịch, trên kho thật

- **Tạo lúc** 2026-12-30 09:37 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Đối chiếu bản dịch.
- **Bản sửa của** Không có. Tách 30/12 từ phần giao diện của [P-B50](P-B50-noi-doi-chieu-ban-dich.md), theo câu 2 ở Bàn giao của [#1175](https://github.com/nguyenvanhoang0/Lilikan/pull/1175): hai phiên liền đều chạm mốc ngữ cảnh. Cách nối chép từ Bàn giao đó. TL sửa 30/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1030.md). TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md). TL sửa 31/12 theo [đối chiếu giao diện 1:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0112-doi-chieu.md). Chủ dự án chốt 1/1 15:11: câu 57 (hàng E). TL sửa 1/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1530.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F62](P-F62-bo-cong-cu-noi-that.md), [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md) ([P-B50](P-B50-noi-doi-chieu-ban-dich.md) đã gộp #1175) ([P-G24](P-G24-doi-ngon-ngu-tai-lieu.md) đã gộp #1487) ([P-G25](P-G25-ban-dich-thuoc-chuong.md) đã gộp #1726); **Mở khóa** [P-F59](P-F59-noi-ra-ban-dich.md), [P-E35](P-E35-chuan-bi-chuong-va-goi-ngu-canh.md)

## Mục lục đọc

**6 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F58`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B50-noi-doi-chieu-ban-dich.md` | dòng 28–70 | 28–70 | 940 |
| 2 | `docs/phieu/P-B50-noi-doi-chieu-ban-dich.md` | dòng 80–112 | 80–112 | 904 |
| 3 | `app/src/lib/features/translation/model.ts` | dòng 1–120 | 1–120 | 484 |
| 4 | `app/src/app/StudioPage.svelte` | dòng 740–820 | 740–820 | 449 |
| 5 | `app/src/lib/bridge/sample-commands.ts` | dòng 1–62 | 1–62 | 358 |
| 6 | `docs/phieu/P-B86-doi-chieu-ban-dich-o-khung-phu.md` | dòng 24–70 | 24–70 | 1.038 |

## Mục tiêu

Đang viết Chương 12, ⋯ › «Đối chiếu bản dịch…», «Tạo bản dịch…», chọn Tiếng Anh: khung thứ hai mở cạnh bên, gõ được ngay. Có sẵn bản tiếng Anh dán ở một bản thảo thì «Đánh dấu là bản dịch…»; app tưởng nó là tiếng Việt thì sửa ngay tại câu báo.

## Bảng ca

Các ca 1 đến 6, 14 đến 19 của [P-B50](P-B50-noi-doi-chieu-ban-dich.md), thêm:

| # | Tình huống | Được |
|---|---|---|
| A | Bản gốc ghi sai ngôn ngữ | câu báo «Chương 12 đang ghi là Tiếng Việt. Đổi thành…» đổi tại chỗ bằng lệnh của P-G24, rồi tiếp tục |
| B | Chương đã có bản dịch EN, tạo thêm EN | cho phép, hỏi «Mở bản đang có?» trước |
| D | Truyện có 30 bản thảo chưa liên kết | hộp chọn vẫn gọn; từ nút mở tới «Mở cạnh bản gốc» không phải Tab qua từng bản thảo |
| C | Bản vừa tạo mở qua hộp «không đủ chỗ» | vẫn nhận quyền sửa khi khung đã hiện |
| E | Bản thảo ngoài Truyện, «Dịch bản thảo ngoài Truyện» đang tắt | khối báo tắt chung của [P-F62](P-F62-bo-cong-cu-noi-that.md), nút mở Cài đặt › Công cụ đúng công tắc đó; bật rồi thì làm như bản thảo trong Truyện |
| F | «Đối chiếu bản dịch» đang tắt mà Chương đã có bản dịch: nay bản dịch không còn ở danh sách bản thảo nên không mở được từ đâu | ⋯ của Chương vẫn có «Bản dịch đang có…»: mở, đọc, sửa như một bản thảo; không có nút tạo, đánh dấu, rà; kèm lối bật lại. Chương chưa có bản dịch thì ẩn như nay. Thay ca 16 của P-B50 ở điểm này |

## Phạm vi sửa

`app/src/lib/features/translation/`, `app/src/app/StudioPage.svelte`, `app/src/app/DocPane.svelte` (báo ra khi lưu xong), `app/src/lib/features/studio-tabs/` (chỗ mở khung), `app/src/lib/bridge/` và cầu mẫu, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- **Cầu và mẫu:** thêm bảy lệnh `tr_*` và `ver_list` vào `WritingCommands`; bản mẫu cần tham số bật `lang.pair` và ngôn ngữ của Doc. Bỏ `reviewed`, dùng `source.review`. `Original.versions` xếp bản đang viết ở cuối.
- **Mở:** `activateTab` tab của bản chính, rồi `StudioTabs.requestFrame`; bản vừa tạo thì xin `takeEdit` **sau** khi khung đã có. Bản dịch đang mở ở tab khác thì `handover.close(closeFrame)` trước; cùng tab thì chỉ hiện ra.
- `tr_draft_list` chỉ gọi khi mở hộp đánh dấu, bỏ bản gốc khỏi danh sách. Gắn cần ID phiên bản: đọc `ver_list` của bản thảo.
- Bản thảo ở Thư viện lấy ID phạm vi từ `libShelfList().library_id`.
- Các mục «Mở» và «Hộp» khác theo Hợp đồng của P-B50.
- Đánh dấu đã rà, dấu cần rà là việc của P-F59: ca nào còn nhắc thì phiếu này chỉ làm tới chỗ gõ được bản dịch.
- ⋯ của khung dịch có «Bỏ đánh dấu bản dịch» (`tr_source_clear` của P-G25, áp cho cả tài liệu), có Hoàn tác (`tr_source_clear_undo`); bỏ xong thì Lưu trữ được như bản thảo.
- **Tên ngôn ngữ** ở cả ba hộp dùng `vietnameseLanguageName` như Thuật ngữ; tên bản ngữ ở dòng phụ, ô lọc khớp cả hai: gõ «Nhật», «ja», «日本語» đều ra (HD-286).
- **Hộp chọn** (HD-287, 288): mỗi bản một ô hai dòng như A26, trên là ngôn ngữ và phiên bản kèm nhãn, dưới là tên và trạng thái, tên dài cắt bằng «…». Hai bản trùng cả ngôn ngữ, số và tên thì thêm `first_line`. Hộp chỉ có **một** nút «Đánh dấu là bản dịch…», chọn bản thảo ở bước sau; không bày 30 thẻ bản thảo. Mở hộp thì focus vào bản đang chọn (HD-289).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Cửa sổ từ 840 px.
- **Ngoài miền:** như P-B50.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca tạo và gắn chạy qua lệnh thật.
- [ ] Màn mẫu `#/p/translation` vẫn chạy.
- [ ] **Người kiểm:** tạo và gõ bản dịch bằng Telex, bằng bàn phím Anh, trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dòng trạng thái, rà, Hoàn tác (P-F59).

## Bàn giao

Điền trước khi mở PR.
