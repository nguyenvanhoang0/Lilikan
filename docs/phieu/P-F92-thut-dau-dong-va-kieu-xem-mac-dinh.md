# P-F92 · Cài đặt: thụt đầu dòng bật tắt được, kiểu xem mặc định của danh sách

- **Tạo lúc** 2026-12-31 18:15 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, vùng viết, Thư viện.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 31/12 17:59. Cỡ chữ của vùng viết, kèm chiều cao dòng theo cỡ, đã có ở [P-E57](P-E57-cai-dat-soan-thao-that.md) (#1605). TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E57](P-E57-cai-dat-soan-thao-that.md) ([P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md) đã gộp #1564); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F92`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-general/AppearanceGroup.svelte` | dòng 36–131 | 36–131 | 170 |
| 2 | `app/src/lib/features/settings-general/settings.ts` | dòng 10–110 | 10–110 | 376 |
| 3 | `app/src/lib/ui/token/tokens.css` | dòng 28–50 | 28–50 | 121 |
| 4 | `app/src/lib/editor/DocEditor.svelte` | dòng 145–175 | 145–175 | 79 |
| 5 | `app/src/lib/features/library/StoryPage.svelte` | dòng 405–416 | 405–416 | 60 |
| 6 | `app/src/lib/features/library/StoryPage.svelte` | dòng 595–680 | 595–680 | 166 |
| 7 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 305–322 | 305–322 | 535 |

## Mục tiêu

Ở Cài đặt › Soạn thảo, tắt «Thụt đầu dòng»: Chương đang mở hết thụt, các đoạn cách nhau rộng hơn để vẫn tách bạch. Ở Cài đặt › Giao diện, chọn Kiểu xem «Danh sách»: Kệ Truyện và mục Quyển ở trang Truyện đều mở ra dạng danh sách, đóng app mở lại vẫn vậy. Nay thụt đầu dòng là cố định, còn kiểu xem Quyển về «Cột» mỗi lần mở app.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bật (mặc định); tắt «Thụt đầu dòng» | thụt 1,4em, đoạn cách 8 px như nay; không thụt, đoạn cách 16 px |
| 1b | Đổi khi hai khung đang mở, có chữ chưa lưu | cả hai khung đổi ngay; chữ, con trỏ, Hoàn tác còn nguyên; không tạo lượt lưu |
| 1c | Khung bản cũ, So sánh, trang đọc ở Lưu trữ, bài hồ sơ Wiki, chữ mẫu ở Cài đặt | cùng theo thiết lập này |
| 1d | Tiêu đề, dấu phân cảnh, trích dẫn; Sao chép; xuất Markdown | không đổi: đây là kiểu hiện, không vào nội dung |
| 2 | Kiểu xem «Tự chọn» (mặc định) | Kệ Truyện dạng lưới, Quyển dạng cột, như nay |
| 2b | «Danh sách»; «Lưới» | cả hai nơi theo; đóng app mở lại còn đúng |
| 3 | Đổi kiểu ngay tại Kệ hay tại trang Truyện | chỉ nơi đó đổi, nhớ tới khi đóng app; Cài đặt không đổi. Đổi ở Cài đặt sau đó thì thắng lựa chọn tạm |
| 4 | Kệ dạng danh sách | mỗi Truyện một hàng: bìa nhỏ, tên, «2 Quyển · 16 Chương», «Sửa hôm nay · Chương 12»; đủ tìm, sắp, ⋯ và bàn phím như dạng thẻ |
| 5 | Ghi thiết lập lỗi; kho chỉ đọc | về giá trị cũ, có Thử lại; khóa hai dòng này như các thiết lập khác |
| 6 | 200 Truyện ở dạng danh sách, 48 mục mỗi trang | cùng phân trang với dạng thẻ; đổi trang, đổi kiểu xem vẫn ở đúng trang đang đứng |

## Phạm vi sửa

`app/src/lib/features/settings-writing/` (một dòng), `app/src/lib/features/settings-general/`, `app/src/app/App.svelte` (chỗ chọn dòng nào hiện, chỗ truyền kiểu xem), `app/src/lib/ui/token/` (biến thụt và khoảng cách đoạn), `app/src/lib/editor/DocEditor.svelte`, `app/src/lib/features/library/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một khóa mới `ed.first_indent`, kiểu `bool`, mặc định bật; sửa tên của `lib.view`; phiếu cho phép) và tệp sinh.

## Hợp đồng

- Khóa `lib.view` (`auto`, `list`, `grid`) và dòng «Kiểu xem» đã có, đang ẩn ở app thật vì chưa nơi nào dùng: cho hiện, và nối vào hai nơi trên. Câu mô tả thành «Dùng cho Kệ Truyện và mục Quyển ở trang Truyện.»
- Danh sách có trang đọc bên cạnh (Cần xử lý, Lưu trữ, Tiến độ…) luôn là danh sách, không theo thiết lập này; trừ mục Quyển ở trang Truyện khi [P-E82](P-E82-sap-lai-trang-truyen.md) đưa về khung đó: «Danh sách», «Tự chọn» mở khung mới, «Lưới» mở lưới bìa.
- Lưu, hoàn về và Thử lại dùng `live.ts` như P-E57, không viết bộ thứ hai. Thụt đầu dòng chép vào bản `localStorage` để khung đầu không nháy.
- Kệ dạng danh sách chưa có trong thiết kế: theo hàng của khung danh sách chung, ghi Chỗ lệch và nợ hình.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** chọn độ thụt; giãn dòng riêng với cỡ chữ; kiểu xem của Kho ảnh, Wiki, Timeline.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1b trên Soạn thảo thật, ca 2b đóng và mở lại app.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thụt đầu dòng riêng cho từng Truyện.

## Bàn giao

Điền trước khi mở PR.
