# P-F33 · Cài đặt chung: tìm ra mọi việc, đủ phím tắt, đặt lại được từng mục; thụt đầu dòng và kiểu xem mặc định

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt.
- **Bản sửa của** Không có. Gộp P-F92 vào phiếu này 31/12 22:10 để làm trong một PR (chủ dự án 31/12 22:03). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu giao diện 30/12 3:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0310-cai-dat.md), HD-102 đến HD-105, HD-107 đến HD-110. TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 3, 13. TL sửa 30/12 theo [đối chiếu giao diện 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2112-nhap-xuat.md). TL sửa 30/12 theo [đối chiếu giao diện 22:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2210-bo-cong-cu.md). TL sửa 31/12 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2230.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 10:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1009-khung-app.md), HD-334. TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 13:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1309-cai-dat.md), HD-352. TL thêm hàng 14 đến 17 ngày 1/1 theo [đối chiếu giao diện 1/1 21:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/2111-cai-dat.md). [đối chiếu mục đích 2/1 15:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1510-cai-dat.md), MD-440. TL sửa 2/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1630.md), mục 4, 5, 8.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-E57](P-E57-cai-dat-soan-thao-that.md) đã gộp #1605); **Mở khóa** —

## Mục lục đọc

**13 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F33`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-general/settings.ts` | dòng 1–82 | 1–82 | 395 |
| 2 | `app/src/lib/features/settings-general/SettingsGeneral.svelte` | dòng 1–200 | 1–200 | 709 |
| 3 | `app/src/lib/features/settings-general/ShortcutsGroup.svelte` | dòng 28–116 | 28–116 | 275 |
| 4 | `app/src/lib/features/settings-general/AppearanceGroup.svelte` | dòng 40–184 | 40–184 | 255 |
| 5 | `app/src/lib/ui/basic/SegmentedControl.svelte` | dòng 1–120 | 1–120 | 331 |
| 6 | `app/src/lib/features/settings-general/SettingRow.svelte` | dòng 1–93 | 1–93 | 230 |
| 7 | `app/src/lib/features/settings-general/AppearanceGroup.svelte` | dòng 36–131 | 36–131 | 170 |
| 8 | `app/src/lib/features/settings-general/settings.ts` | dòng 10–110 | 10–110 | 440 |
| 9 | `app/src/lib/ui/token/tokens.css` | dòng 28–50 | 28–50 | 121 |
| 10 | `app/src/lib/editor/DocEditor.svelte` | dòng 145–175 | 145–175 | 70 |
| 11 | `app/src/lib/features/library/StoryPage.svelte` | dòng 405–416 | 405–416 | 34 |
| 12 | `app/src/lib/features/library/StoryPage.svelte` | dòng 595–680 | 595–680 | 188 |
| 13 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 305–322 | 305–322 | 466 |

## Mục tiêu

Bấm Ctrl+, rồi gõ «sao lưu», Enter: tới đúng chỗ sao lưu trong nhóm Dữ liệu. Lỡ đổi chủ đề thì bấm ↺ ở dòng đó là về mặc định. Esc thì về chỗ đang viết. Nay gõ vào khoảng không, tự bấm vào ô rồi gõ thì app nói «Không có thiết lập khớp».

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Tìm không ra «sao lưu», «phục hồi», «xuất markdown», «nhập», «kho», «in đậm», «ctrl+b», «tối», «màu» | ra từng việc của nhóm Dữ liệu, từng lệnh ở Phím tắt; so cả mô tả, tên lựa chọn và phím; bấm thì tới đúng dòng |
| 1b | Đổi «Kiểu ngoặc kép» ở Cài đặt: câu cạnh ô không nói đúng Truyện nào đổi theo (MD-440). Truyện tạo sau P-G69 giữ kiểu lúc tạo; Truyện cũ hơn, chưa đặt riêng, vẫn theo ô này | câu thành «Dùng cho Truyện tạo từ nay, bản thảo ở Thư viện, hồ sơ Wiki và Truyện chưa có kiểu riêng.»; vào Cài đặt từ một Truyện thì ngay dưới ô có «Truyện đang viết cũng đổi theo.» hoặc «Truyện đang viết vẫn dùng ngoặc cong.» kèm «Cài đặt của Truyện…» mở hộp sẵn có. Ca cho cả hai loại Truyện |
| 1c | «Cài đặt của Truyện…» chỉ có ở ⋯ của trang Truyện | có ở Bảng lệnh cho Truyện đang viết, hộp mở tại chỗ, không rời Soạn thảo; tìm trong Cài đặt «số chương», «chương đầu» ra cùng lối |
| 2 | Mở trang thì con trỏ ở vùng trang; Enter, ↓ trong ô tìm không làm gì | con trỏ vào ô tìm; Enter mở kết quả đầu và focus vào điều khiển; ↓ xuống danh sách; đang ghép chữ thì Enter thuộc bộ gõ |
| 3 | Danh sách Phím tắt ghi cứng 10 lệnh, thiếu mười phím đang chạy | đủ mọi phím app nhận. Mỗi nơi nhận phím lấy tổ hợp từ `COMMANDS` ở `shortcuts.ts` theo mã lệnh; lệnh đang chạy có dấu «đã nối». Ca thử bấm từng phím «đã nối», và đỏ khi có tệp tự so `event.key` với Ctrl ngoài hàm chung |
| 4 | Nút đoạn: vòng focus trùng màu nền; viền 1,28 đến 1,60 : 1 | vòng focus ngoài ô, viền và vạch ngăn từ 3 : 1 ở sáu chủ đề, sửa ngay ở **kiểu mặc định** của `SegmentedControl` để mọi màn cùng hết |
| 5 | Đổi rồi không biết mặc định là gì, không có đường về | dòng khác mặc định có nút ↺, tên «Đặt lại Chủ đề», chú giải «Mặc định: Theo hệ thống»; bấm xong focus ở lại dòng |
| 6 | Esc không quay lại | Esc quay lại nơi mở khi không có hộp, menu, chú giải đang mở và ô tìm trống; ô tìm có chữ thì Esc xóa chữ như nay; đang ghép chữ thì Esc thuộc bộ gõ |
| 7 | Cửa sổ thấp: cột nhóm và «Trở lại» cuộn mất | cột nhóm đứng yên, chỉ nội dung cuộn, như nhóm Dữ liệu |
| 8 | Chữ 16 px (phông và màu đã sửa ở #1388); lề phải và cột phím lệch | cỡ theo A22 (bảng ở HD-110) |
| 9 | Bộ công cụ: thông báo có nút Hoàn tác đứng nguyên khi kho chuyển sang chỉ đọc (`ToolsetScreen.svelte`, duyệt P-E04) | gỡ nút, hoặc mờ kèm lý do |
| 10 | Từ Xuất Markdown, Nhập gói bấm Hủy, Đóng | về đúng nút đã mở, không về đầu trang Dữ liệu; tiêu đề cửa sổ «Cài đặt · Dữ liệu · Xuất Markdown»; Esc như Hủy khi không có việc đang chạy (HD-261) |
| 11 | Mọi màn mô-đun: tiêu đề cửa sổ chỉ là «Lilikan» | tên màn đã đăng ký, thêm tên Truyện hay Quyển khi có: «Mùa gió chướng · Bộ công cụ», có Quyển thì «Truyện · Quyển · tên màn» (từ ngoài vào trong như A19); sửa một lần ở `App.svelte` (HD-268) |
| 13 | Chú giải «?» ở Thanh trạng thái nhắc ô Ngôn ngữ mà mười ô không có; kho chỉ đọc vẫn ghi «Thay đổi áp dụng ngay cho kho đang mở» (HD-352) | bỏ vế Ngôn ngữ khi mục đó đang ẩn; kho chỉ đọc thì ẩn câu dẫn của nhóm Giao diện |
| 12 | F6, Shift+F6 chỉ chạy ở Soạn thảo; ở Thư viện, Truyện, Tìm kiếm, Cài đặt, Lưu trữ bấm không có gì (HD-334) | vỏ nhận phím ở mọi trang ngoài Soạn thảo: thanh điều hướng (mục đang ở) ↔ nội dung (chỗ vừa đứng); hộp hay menu đang mở thì không chạy; màn đã tự nhận F6 thì vỏ nhường |
| 14 | Ở Trợ giúp bấm «Xem công cụ» rồi «Quay lại», hay mở một mục ở Thư viện chức năng rồi lùi: về đầu trang, mất chữ đang tìm, Truyện đang chọn đổi sang Truyện khác (HD-498) | về đúng nút đã bấm, đúng chỗ cuộn; chữ tìm và Truyện giữ trong địa chỉ của trang; Esc như «Quay lại» khi ô tìm trống |
| 15 | Khối «Tab và khung soạn thảo» có ở cả nhóm Giao diện lẫn nhóm Soạn thảo, mỗi nơi một dòng (HD-501) | một khối ở nhóm **Soạn thảo**, đủ hai dòng (TL chốt); A0 đặt ở Giao diện: ghi Chỗ lệch |
| 16 | Sáu câu hỏi ở Trợ giúp dài tới 128 ký tự một dòng, chữ nhỏ và mờ (HD-502) | mô tả của dòng rộng tối đa 540 px; phần hỏi đáp chữ 14 px, rộng khoảng 620 px |
| 17 | Bấm «Sao chép phiên bản»: câu báo hiện ở đầu kia của dòng và đẩy cả trang xuống 22 px (HD-503) | câu báo cạnh nút, chỗ đã chừa sẵn, như mục «Báo lỗi» |

## Phạm vi sửa

`app/src/lib/features/settings-general/`, `app/src/lib/features/transfer/` (hàng 10), `app/src/lib/features/settings/` (chỉ chỗ nhận «tới dòng nào»), `app/src/lib/features/settings-writing/` (↺), `app/src/lib/ui/basic/SegmentedControl.svelte`, chỗ nhận phím ở `app/src/lib/features/studio-tabs/`, `features/command-palette/`, `features/tool-rail/`, `app/src/lib/editor/`, `app/src/app/` (Esc, nơi mở, phím), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Phần này không sửa lõi, không thêm khóa. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Danh sách để tìm sinh từ chính các dòng và lệnh đang hiện, không chép tay danh sách thứ hai.
- Hàng 4 chạm nhiều màn: chạy đủ bộ thử giao diện, kể ở PR ca ảnh hay ca màu nào đổi.
- [P-E57](P-E57-cai-dat-soan-thao-that.md) đặt phông của khung; phiếu này đặt cỡ, màu. [P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md) thêm Ctrl+Shift+F, [P-F19](P-F19-trang-ung-dung-thanh-tab.md) mở Cài đặt thành tab: Esc không đóng tab.
- A22 không vẽ ↺ còn A0, A1.1 có: làm theo A1.1, ghi Chỗ lệch bản sao.
- HD-111: ngày giờ và chuyển động theo Windows, không thêm dòng. Ô ngôn ngữ giao diện do [P-U05](P-U05-chon-ngon-ngu-giao-dien.md) thêm vào thư mục này; tìm «ngôn ngữ», «language» ra ô đó; bên gộp sau nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Thêm 1.366 × 768 và 1.100 × 600; kho chỉ đọc.
- **Ngoài miền:** đổi phím tắt; «Đặt lại tất cả»; nhóm Dữ liệu bên trong.

## Phần 2 · Cài đặt: thụt đầu dòng bật tắt được, kiểu xem mặc định của danh sách (từ P-F92 cũ)

### Mục tiêu

Ở Cài đặt › Soạn thảo, tắt «Thụt đầu dòng»: Chương đang mở hết thụt, các đoạn cách nhau rộng hơn để vẫn tách bạch. Ở Cài đặt › Giao diện, chọn Kiểu xem «Danh sách»: Kệ Truyện và mục Quyển ở trang Truyện đều mở ra dạng danh sách, đóng app mở lại vẫn vậy. Nay thụt đầu dòng là cố định, còn kiểu xem Quyển về «Cột» mỗi lần mở app.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bật (mặc định); tắt «Thụt đầu dòng» | thụt 1,4em, đoạn cách 8 px như nay; không thụt, đoạn cách 16 px |
| 1b | Đổi khi hai khung đang mở, có chữ chưa lưu | cả hai khung đổi ngay; chữ, con trỏ, Hoàn tác còn nguyên; không tạo lượt lưu |
| 1c | Khung bản cũ, trang đọc ở Lưu trữ, chữ mẫu ở Cài đặt | cùng theo thiết lập này |
| 1d | Bài hồ sơ Wiki, So sánh | không thụt, không đổi khi bật hay tắt: bài Wiki thẳng mép với các trường ([P-E53](P-E53-viet-bai-o-muc-ho-so.md)), So sánh cần thẳng cột ([P-C50](P-C50-don-sau-cac-dot-01-01.md) hàng 23) |
| 1d | Tiêu đề, dấu phân cảnh, trích dẫn; Sao chép; xuất Markdown | không đổi: đây là kiểu hiện, không vào nội dung |
| 2 | Kiểu xem «Tự chọn» (mặc định) | Kệ Truyện dạng lưới, Quyển dạng cột, như nay |
| 2b | «Danh sách»; «Lưới» | cả hai nơi theo; đóng app mở lại còn đúng |
| 3 | Đổi kiểu ngay tại Kệ hay tại trang Truyện | chỉ nơi đó đổi, nhớ tới khi đóng app; Cài đặt không đổi. Đổi ở Cài đặt sau đó thì thắng lựa chọn tạm |
| 4 | Kệ dạng danh sách | mỗi Truyện một hàng: bìa nhỏ, tên, «2 Quyển · 16 Chương», «Sửa hôm nay · Chương 12»; đủ tìm, sắp, ⋯ và bàn phím như dạng thẻ |
| 5 | Ghi thiết lập lỗi; kho chỉ đọc | về giá trị cũ, có Thử lại; khóa hai dòng này như các thiết lập khác |
| 6 | 200 Truyện ở dạng danh sách, 48 mục mỗi trang | cùng phân trang với dạng thẻ; đổi trang, đổi kiểu xem vẫn ở đúng trang đang đứng |

### Phạm vi sửa

`app/src/lib/features/settings-writing/` (một dòng), `app/src/lib/features/settings-general/`, `app/src/app/App.svelte` (chỗ chọn dòng nào hiện, chỗ truyền kiểu xem), `app/src/lib/ui/token/` (biến thụt và khoảng cách đoạn), `app/src/lib/editor/DocEditor.svelte`, `app/src/lib/features/library/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một khóa mới `ed.first_indent`, kiểu `bool`, mặc định bật; sửa tên của `lib.view`; phiếu cho phép) và tệp sinh.

### Hợp đồng

- Khóa `lib.view` (`auto`, `list`, `grid`) và dòng «Kiểu xem» đã có, đang ẩn ở app thật vì chưa nơi nào dùng: cho hiện, và nối vào hai nơi trên. Câu mô tả thành «Dùng cho Kệ Truyện và mục Quyển ở trang Truyện.»
- Danh sách có trang đọc bên cạnh (Cần xử lý, Lưu trữ, Tiến độ…) luôn là danh sách, không theo thiết lập này; trừ mục Quyển ở trang Truyện khi [P-E82](P-E82-sap-lai-trang-truyen.md) đưa về khung đó: «Danh sách», «Tự chọn» mở khung mới, «Lưới» mở lưới bìa.
- Lưu, hoàn về và Thử lại dùng `live.ts` như P-E57, không viết bộ thứ hai. Thụt đầu dòng chép vào bản `localStorage` để khung đầu không nháy.
- Kệ dạng danh sách chưa có trong thiết kế: theo hàng của khung danh sách chung, ghi Chỗ lệch và nợ hình.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** chọn độ thụt; giãn dòng riêng với cỡ chữ; kiểu xem của Kho ảnh, Wiki, Timeline.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng đạt, đỏ trước khi sửa.
- [ ] Đi hết Mục tiêu chỉ bằng bàn phím.
- [ ] **Người kiểm:** xem hình trên Windows, cả Tương phản cao.
- [ ] Phần 2: Mọi ca của Bảng ca; ca 1b trên Soạn thảo thật, ca 2b đóng và mở lại app.
- [ ] Phần 2: **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thư viện chức năng, tab con.

## Bàn giao

Điền trước khi mở PR.
