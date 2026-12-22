# P-B64 · Soạn thảo: cột công cụ và bảng Ghi chú

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; mọi màn `place: "tool"` ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), [P-B82](P-B82-cot-phien-ban-va-so-sanh.md)).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** phiếu nối cột công cụ vào Soạn thảo thật (dự kiến)

## Mục lục đọc

**7 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B64`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/T4-Quy-tac-cot-cong-cu.md` | 1 · Cấu trúc ray và bảng | 8–14 | 178 |
| 3 | `docs/thiet-ke/van-ban/T4-Quy-tac-cot-cong-cu.md` | 2 · Bảy bảng | 15–27 | 689 |
| 4 | `docs/thiet-ke/van-ban/T4-Quy-tac-cot-cong-cu.md` | 5 · Quy tắc chung | 46–52 | 129 |
| 5 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 2 · Kích thước | 21–30 | 130 |
| 6 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 350–366 | 350–366 | 116 |
| 7 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 93–111 | 93–111 | 156 |

## Mục tiêu

Đang viết Chương 12, tác giả bấm Ghi chú trên ray: cột mở ở cạnh phải, vùng viết co lại mà không mất chỗ. Thêm một ghi chú vào đoạn 4, kéo cột rộng 360 px, mở cửa sổ lớn để đọc hết ghi chú, rồi bấm lại nút để đóng cột. Vào «Sắp xếp và ẩn» đưa Phiên bản lên đầu ray.

## Phạm vi sửa

`app/src/lib/features/tool-rail/` (mới), `app/tests/tool-rail.spec.js` (mới), một dòng nợ hình. Không chạm `StudioPage.svelte`. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A0-Trang-tong.dc.html` (ray và cột của Soạn thảo), `T3-Cot-cong-cu.dc.html`, `A24-Lenh-cua-so-phien-ban.dc.html` mục 3 (cửa sổ lớn). A0 khác T3 thì theo A0.

## Hợp đồng

- **Không chờ [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md):** làm ray, cột trước; thêm `register.sample.ts` khi P-B62 gộp, trước khi mời duyệt. `tool-rail` (`page`) là vùng viết mẫu có ray và cột; `notes` (`tool`) là bảng Ghi chú. Chữ khóa `tool_rail.`.
- **Ray** đọc mọi màn `place: "tool"`. Thứ tự mặc định (A1.2 #95): Tài liệu, Ghi chú, Timeline, Kiểm tra, Ý tưởng, Phiên bản. Bảng chưa có màn thì không có nút, không vẽ nút chết. Không có nút Mệnh đề.
- **Cột** 240–420 px, mặc định 280, kéo bằng chuột hoặc mũi tên. Cột nằm phía đối diện thanh điều hướng dọc. Mỗi lúc một bảng; bấm lại nút đang mở thì đóng.
- **Đầu bảng** chung cho mọi công cụ: tên, ⋯ (có «Mở cửa sổ lớn»), nút đóng. Cửa sổ lớn dùng `Dialog`, đóng thì về bảng với đúng chỗ cuộn.
- **Sắp xếp và ẩn:** ↑ ↓, ẩn, «Đặt lại thứ tự». Thứ tự giữ trong bộ nhớ ở phiếu này.
- **Bảng Ghi chú:** danh sách theo đoạn, thêm, sửa, «Tới chỗ gắn ghi chú»; ghi chú trống không lưu được.

## Miền hỗ trợ

- Trong miền: 0 tới 100 ghi chú; ghi chú dài nhiều đoạn; thanh điều hướng ở trái và ở phải; cửa sổ từ 840 px.
- Ngoài miền: lưu ghi chú và thứ tự ray vào kho; gắn ghi chú vào vùng chọn của Doc thật; kéo thả trên ray.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Ray, cột, đầu bảng, cửa sổ lớn
- [ ] Sắp xếp và ẩn; bảng Ghi chú
- [ ] Đăng ký theo P-B62, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; con trỏ vùng viết giữ nguyên vị trí khi mở, đóng cột.
- [ ] Đo hình học: cột mặc định 280 px, kéo không vượt 240–420 px; nút ray ≥ 40 px.
- [ ] Thanh điều hướng ở phải thì cột sang trái.
- [ ] Màn `tool` mới đăng ký hiện trên ray mà không sửa mã phiếu này.
- [ ] Ẩn nút của bảng đang mở: bảng đóng, focus về nút «Sắp xếp và ẩn».
- [ ] Mở cửa sổ lớn rồi Esc: về bảng, đúng ghi chú đang xem.
- [ ] Ảnh chụp Sáng và Tối; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Bảng Tài liệu, Timeline, Kiểm tra, Ý tưởng, Phiên bản (phiếu riêng); ghim lệnh vào thanh định dạng; nối dữ liệu thật.

## Bàn giao
