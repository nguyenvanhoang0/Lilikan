# P-F33 · Cài đặt chung: tìm ra mọi việc, đủ phím tắt, đặt lại được từng mục

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 3:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0310-cai-dat.md), HD-102 đến HD-105, HD-107 đến HD-110. TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 3, 13. TL sửa 30/12 theo [đối chiếu giao diện 21:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2112-nhap-xuat.md). TL sửa 30/12 theo [đối chiếu giao diện 22:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/2210-bo-cong-cu.md). TL sửa 31/12 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2230.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 10:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1009-khung-app.md), HD-334. TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 13:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1309-cai-dat.md), HD-352.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E57](P-E57-cai-dat-soan-thao-that.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F33`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-general/settings.ts` | dòng 1–82 | 1–82 | 311 |
| 2 | `app/src/lib/features/settings-general/SettingsGeneral.svelte` | dòng 1–200 | 1–200 | 645 |
| 3 | `app/src/lib/features/settings-general/ShortcutsGroup.svelte` | dòng 28–116 | 28–116 | 275 |
| 4 | `app/src/lib/features/settings-general/AppearanceGroup.svelte` | dòng 40–184 | 40–184 | 255 |
| 5 | `app/src/lib/ui/basic/SegmentedControl.svelte` | dòng 1–120 | 1–120 | 331 |
| 6 | `app/src/lib/features/settings-general/SettingRow.svelte` | dòng 1–93 | 1–93 | 206 |

## Mục tiêu

Bấm Ctrl+, rồi gõ «sao lưu», Enter: tới đúng chỗ sao lưu trong nhóm Dữ liệu. Lỡ đổi chủ đề thì bấm ↺ ở dòng đó là về mặc định. Esc thì về chỗ đang viết. Nay gõ vào khoảng không, tự bấm vào ô rồi gõ thì app nói «Không có thiết lập khớp».

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Tìm không ra «sao lưu», «phục hồi», «xuất markdown», «nhập», «kho», «in đậm», «ctrl+b», «tối», «màu» | ra từng việc của nhóm Dữ liệu, từng lệnh ở Phím tắt; so cả mô tả, tên lựa chọn và phím; bấm thì tới đúng dòng |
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

## Phạm vi sửa

`app/src/lib/features/settings-general/`, `app/src/lib/features/transfer/` (hàng 10), `app/src/lib/features/settings/` (chỉ chỗ nhận «tới dòng nào»), `app/src/lib/features/settings-writing/` (↺), `app/src/lib/ui/basic/SegmentedControl.svelte`, chỗ nhận phím ở `app/src/lib/features/studio-tabs/`, `features/tool-rail/`, `app/src/lib/editor/`, `app/src/app/` (Esc, nơi mở, phím), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi, không thêm khóa.

## Hợp đồng

- Danh sách để tìm sinh từ chính các dòng và lệnh đang hiện, không chép tay danh sách thứ hai.
- Hàng 4 chạm nhiều màn: chạy đủ bộ thử giao diện, kể ở PR ca ảnh hay ca màu nào đổi.
- [P-E57](P-E57-cai-dat-soan-thao-that.md) đặt phông của khung; phiếu này đặt cỡ, màu. [P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md) thêm Ctrl+Shift+F, [P-F19](P-F19-trang-ung-dung-thanh-tab.md) mở Cài đặt thành tab: Esc không đóng tab.
- A22 không vẽ ↺ còn A0, A1.1 có: làm theo A1.1, ghi Chỗ lệch bản sao.
- HD-111: V1 chỉ có tiếng Việt, ngày giờ và chuyển động theo Windows, nên không thêm dòng nào (TL 30/12).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Thêm 1.366 × 768 và 1.100 × 600; kho chỉ đọc.
- **Ngoài miền:** đổi phím tắt; «Đặt lại tất cả»; nhóm Dữ liệu bên trong.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng đạt, đỏ trước khi sửa.
- [ ] Đi hết Mục tiêu chỉ bằng bàn phím.
- [ ] **Người kiểm:** xem hình trên Windows, cả Tương phản cao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Thư viện chức năng, tab con.

## Bàn giao

Điền trước khi mở PR.
