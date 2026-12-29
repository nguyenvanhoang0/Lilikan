# P-E89 · Dọn lỗi nhỏ sau duyệt 29/12: thuật ngữ, phím cuộn, Tìm và thay

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** Thuật ngữ bản dịch, mọi trang có cuộn, thanh Tìm và thay.
- **Bản sửa của** Không có. Tách 29/12 (TL) từ [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md) theo mô phỏng [#1221](https://github.com/nguyenvanhoang0/Lilikan/pull/1221). Nguồn: duyệt [#1156](https://github.com/nguyenvanhoang0/Lilikan/pull/1156), [#1158](https://github.com/nguyenvanhoang0/Lilikan/pull/1158), [#1176](https://github.com/nguyenvanhoang0/Lilikan/pull/1176), [#1166](https://github.com/nguyenvanhoang0/Lilikan/pull/1166).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E12](P-E12-thuat-ngu-ban-dich.md), [P-E18](P-E18-sua-hinh-khung-cua-so.md), [P-E56](P-E56-don-loi-nho-tren-man.md) đã gộp #1201); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E89`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/translation-terms/TermsPage.svelte` | dòng 253–274 | 253–274 | 87 |
| 2 | `app/src/lib/features/translation-terms/TermsPage.svelte` | dòng 363–396 | 363–396 | 81 |
| 3 | `app/src/lib/features/translation-terms/ProfileCombo.svelte` | dòng 46–120 | 46–120 | 269 |
| 4 | `app/src/app/App.svelte` | dòng 1170–1184 | 1170–1184 | 57 |
| 5 | `app/src/lib/editor/FindBar.svelte` | dòng 98–111 | 98–111 | 64 |

## Mục tiêu

Mỗi hàng ở bảng dưới hết lỗi, kèm một ca đỏ trước khi sửa. Không đổi hành vi nào khác.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Thuật ngữ: bỏ gắn hồ sơ đã xóa vĩnh viễn rồi Hoàn tác thì dừng ở bước đầu | trả nội dung và trạng thái, không gắn lại, câu báo «Đã hoàn tác. Hồ sơ Wiki không còn nên mục này không gắn lại.»; mục đã bị gỡ hẳn cũng trả `notfound.object`: phải phân biệt |
| 2 | Thuật ngữ: đổi cặp mà đọc lỗi thì hiện cả lỗi lẫn «Chưa có thuật ngữ» | chỉ hiện lỗi |
| 3 | Ô chọn hồ sơ của thuật ngữ: tìm xong trước khi trang đầu về thì trùng hàng, màn hỏng | mỗi hồ sơ một hàng |
| 4 | Ca `keeps row height and readable labels` ở `picker.spec.js` có thể đo chủ đề mặc định | đặt chủ đề sau khi app đã áp chủ đề đã lưu; ca kiểm đúng chủ đề đang đo |
| 5 | Vừa mở trang, focus ở `body` hoặc ở thanh điều hướng: Page Down, Space, End không cuộn trang; ca `E18-6 scroll keys` ở `page-scroll.spec.js` chập chờn khi máy tải nặng | Page Up, Page Down, Home, End, Space cuộn vùng chính khi focus ở `body` hoặc thanh điều hướng (Space trên nút thì bấm nút); bỏ qua khi phím đã được xử lý, có hộp thoại, hoặc ở Soạn thảo; ca `E18-6` đạt 50/50 lượt có tải |
| 6 | Tìm và thay: thay chỗ khớp cuối cùng rồi giữ Enter thì chèn đoạn trống vào bài (`FindBar.svelte`) | Enter bị giữ không tới vùng viết; focus chỉ về bài sau khi nhả phím |

## Phạm vi sửa

`app/src/lib/features/translation-terms/`, `app/src/app/App.svelte`, `app/src/lib/shell/scroll-pane.ts`, `app/src/lib/editor/FindBar.svelte`, `app/src/lib/i18n/vi.json`, bộ thử tương ứng ở `app/tests/`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi hình.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Sáu hàng đạt; hàng 1, 2, 3, 5, 6 có ca đỏ trước khi sửa. Bấm Thay bằng chuột thì focus vẫn về bài ngay. Home, End ở dải tab không cuộn trang.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Mã lõi.

## Bàn giao

Điền trước khi mở PR.
