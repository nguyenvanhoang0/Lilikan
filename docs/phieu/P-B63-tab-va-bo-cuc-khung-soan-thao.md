# P-B63 · Soạn thảo: thanh tab và bố cục khung

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; mọi màn `place: "tab"` ([P-B66](P-B66-wiki-tao-va-soan-ho-so.md), [P-B70](P-B70-tab-timeline-va-cot-arc.md), [P-B72](P-B72-hanh-trinh-viet.md), [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md)).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** phiếu nối tab với Doc thật (dự kiến)

## Mục lục đọc

**7 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B63`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 31–66 | 402 |
| 2 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 4 · Vai trò khung | 45–58 | 276 |
| 3 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 5 · Đổi vai trò, đổi chỗ, đóng | 59–72 | 292 |
| 4 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 6 · Tab soạn thảo | 73–80 | 182 |
| 5 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 7 · Bố cục trong tab | 81–94 | 262 |
| 6 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 66–112 | 66–112 | 381 |
| 7 | `app/src/lib/ui/basic/Tabs.svelte` | toàn tệp | 1–155 | 522 |

## Mục tiêu

Trên dữ liệu mẫu, tác giả đang viết Chương 12, bấm ＋ mở thêm tab Timeline, đổi tab viết sang Hai cột để đặt Chương 11 bên cạnh chỉ đọc, kéo khe cho khung chính rộng hơn, rồi Ctrl+W đóng tab Timeline. Lúc nào cũng thấy rõ khung nào đang giữ quyền sửa.

## Phạm vi sửa

`app/src/lib/features/studio-tabs/` (mới), `app/tests/studio-tabs.spec.js` (mới), một dòng nợ hình. Không chạm `StudioPage.svelte`, `writing-session.ts`: Soạn thảo thật giữ một Doc cho tới phiếu nối. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A0-Trang-tong.dc.html` (phần Soạn thảo: dải tab, menu Bố cục), `L3-Quy-tac-bo-cuc.dc.html` mục 4–7, `A24-Lenh-cua-so-phien-ban.dc.html` mục 3 (tên tab, ⋯ khung Phụ).

## Hợp đồng

- **Không chờ [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md):** làm mô hình và thành phần trước; thêm `register.sample.ts` (`studio`, `page`) khi P-B62 gộp, trước khi mời duyệt. Chữ khóa `studio_tabs.`.
- **Mô hình** ở `tabs.ts`, hàm thuần không phụ thuộc Svelte: mở, đóng, đổi tên tab; đổi bố cục; đổi vai trò, đổi chỗ khung; chuyển quyền sửa. Phiếu nối dây dùng lại nguyên mô hình.
- **Hai điều luôn đúng:** cả không gian có tối đa một khung Chính; tối đa một khung giữ quyền sửa.
- **Năm bố cục** theo L3 mục 7, tối đa ba khung một tab. Hẹp hơn ngưỡng thì khung thừa thành tab con của ô cuối, không bị đóng; rộng lại thì trở về.
- **Khe** kéo được, nhận focus, mũi tên đổi 5 %, Home và nhấp đúp về tỷ lệ đầu.
- **Khoảng cách giữa các khung** (A1.2 #98): Có khe (mặc định) hoặc Liền khung, chọn ở menu Bố cục. Liền khung: đường kẻ 1 px, không lề, không bo, không bóng; khung giữ quyền sửa có chấm màu nhấn ở đầu khung thay viền.
- **＋ ở dải tab** liệt kê mọi màn `place: "tab"`; mở màn đã có tab thì chuyển tới tab đó. Nhóm «Trang ứng dụng» có Tìm kiếm và Cài đặt (A1.2 #99), mỗi loại một tab, bỏ tiêu đề lớn và nút Quay lại.
- **Đổi tên tab** tại chỗ: nhấp đúp hoặc ⋯; Enter chốt, Esc hủy; xóa hết chữ thì về tên tài liệu.
- **Phím:** Ctrl+T, Ctrl+W, Ctrl+Tab, Ctrl+Shift+Tab, Ctrl+1…9, `Ctrl+\`, Ctrl+Shift+M, Ctrl+Shift+E, F6, Shift+F6. Đóng tab chứa khung Chính thì hỏi trước.
- Khung viết dùng `DocEditor` với bản mẫu; khung không giữ quyền sửa thì chỉ đọc.

## Miền hỗ trợ

- Trong miền: 1 tới 12 tab; cửa sổ từ 840 tới 1.920 px; tên tab dài cắt giữa, đủ chữ ở chú giải.
- Ngoài miền: lưu Doc thật, một Doc mở ở hai khung (N6, phiếu nối dây); giữ tab giữa hai lần mở app; tách cửa sổ riêng; kéo khung sang tab khác; nhiều hơn 12 tab.

## Tiến độ

- [ ] Mô hình `tabs.ts` và bộ thử Node
- [ ] Dải tab, menu ＋ và ⋯
- [ ] Năm bố cục, khe, Liền khung
- [ ] Đăng ký theo P-B62, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu chạy bằng chuột và chạy lại chỉ bằng bàn phím.
- [ ] Đặt khung Phụ làm chính: khung cũ thành Phụ, không lúc nào có hai khung Chính hay hai khung sửa được.
- [ ] Ba cột ở 1.440 px, thu còn 1.000 px: hai khung và một tab con; rộng lại 1.440 px thì về ba cột đúng thứ tự.
- [ ] Đo hình học: Hai cột 60 : 40, khung chính ≥ 560 px, khung phụ ≥ 320 px; Liền khung cách nhau đúng 1 px; Có khe đúng khe của bản sao.
- [ ] Đổi tên tab thành rỗng rồi Enter: hiện lại «Cầu Bến Gió».
- [ ] Ctrl+W ở tab có khung Chính: có hộp hỏi, Hủy giữ nguyên tab và focus.
- [ ] Ảnh chụp năm bố cục, hai kiểu khoảng cách, chủ đề Sáng và Tối; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Cột công cụ ([P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md)); thanh trạng thái ([P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md)); thanh định dạng ([P-B75](P-B75-thanh-dinh-dang-va-chen-ky-hieu.md)); nội dung từng loại tab; nối Doc thật.

## Bàn giao
