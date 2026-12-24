# P-B64 · Soạn thảo: cột công cụ và bảng Ghi chú

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; mọi màn `place: "tool"` ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), [P-B82](P-B82-cot-phien-ban-va-so-sanh.md)).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 22/12 (TL) theo mô phỏng #573, chủ dự án đồng ý 20:03: chỗ của «Sắp xếp và ẩn», biểu tượng và nhãn ngắn, `order`, số đo, cửa sổ lớn, thanh điều hướng bên phải.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #573 đã duyệt 22/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** phiếu nối cột công cụ vào Soạn thảo thật (dự kiến)

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B64`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/T4-Quy-tac-cot-cong-cu.md` | 2 · Bảy bảng | 15–27 | 689 |
| 3 | `docs/thiet-ke/van-ban/T4-Quy-tac-cot-cong-cu.md` | 5 · Quy tắc chung | 46–52 | 129 |
| 4 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 2 · Kích thước | 21–30 | 130 |
| 5 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 350–356 | 350–356 | 83 |
| 6 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 93–111 | 93–111 | 156 |

## Mục tiêu

Đang viết Chương 12, tác giả bấm Ghi chú trên ray: cột mở ở cạnh phải, vùng viết co lại mà không mất chỗ. Thêm một ghi chú vào đoạn 4, kéo cột rộng 360 px, mở cửa sổ lớn để đọc hết ghi chú, rồi bấm lại nút để đóng cột. Vào «Sắp xếp và ẩn» đưa Phiên bản lên đầu ray.

## Phạm vi sửa

`app/src/lib/features/tool-rail/` (mới), `app/tests/tool-rail.spec.js` (mới), một dòng nợ hình. Thêm hai trường tùy chọn `iconPath?`, `shortKey?` vào `FeatureView` ở `app/src/lib/shell/registry.ts`, không sửa phần khác của vỏ. Không chạm `StudioPage.svelte`. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A0-Trang-tong.dc.html` (ray và cột của Soạn thảo), `T3-Cot-cong-cu.dc.html`, `A24-Lenh-cua-so-phien-ban.dc.html` mục 3 (cửa sổ lớn). A0 khác T3 thì theo A0. Số đo và thứ tự ở T4 §1 đã cũ, không dùng. Tệp A0 rất dài và số dòng hay đổi: tìm theo chữ, không đọc cả tệp. `.tcol{`, `.tray{`, `.rb{` là khung và nút ray; `aria-label="Công cụ viết"` là ray; `class="tph"` là đầu bảng; `const RAY =` là thứ tự và nhãn ngắn; `Thứ tự trên ray` là phần sắp xếp.

## Hợp đồng

- **[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 (#569):** đăng ký bằng `register.sample.ts` ngay từ đầu, Playwright chạy trên tuyến `#/p`; chép `app/src/lib/shell/demo/` làm khuôn. `tool-rail` (`page`) là vùng viết mẫu có ray và cột; `notes` (`tool`) là bảng Ghi chú. Chữ khóa `tool_rail.`.
- **Ray** đọc mọi màn `place: "tool"`. Thứ tự mặc định (A1.2 #95): Tài liệu, Ghi chú, Timeline, Kiểm tra, Ý tưởng, Phiên bản. Bảng chưa có màn thì không có nút, không vẽ nút chết. Không có nút Mệnh đề. `demo-tool` của vỏ chỉ ở danh mục mẫu, không lên ray.
- **`order` của màn `tool`:** 10 Tài liệu, 20 Ghi chú (`notes`), 30 Timeline (`scene-panel`), 40 Kiểm tra, 50 Ý tưởng (`idea-panel`), 60 Phiên bản (`versions`), từ 100 cho màn khác; bằng nhau thì theo `id`.
- **Biểu tượng và nhãn ngắn** lấy từ `iconPath`, `shortKey` của màn; thiếu thì dùng biểu tượng công cụ chung và `titleKey`. Tên đọc và chú giải luôn là tên đầy đủ (`titleKey`).
- **Cột** 240–420 px, mặc định 280, kéo bằng chuột hoặc mũi tên. Cột nằm phía đối diện thanh điều hướng dọc. Mỗi lúc một bảng; bấm lại nút đang mở thì đóng. Ray rộng 64 px (A0). Bề rộng báo cho bố cục là 64 px khi đóng, 64 px cộng bề rộng cột khi mở. Tay kéo là `role="separator"`; cột ở bên trái thì hướng kéo và hướng mũi tên đảo theo.
- **`navSide`:** thành phần nhận thuộc tính này; màn mẫu đọc `?nav=right`. Nối với cài đặt của P-B77 là việc khác.
- **Đầu bảng** chung cho mọi công cụ: tên, ⋯ (có «Mở cửa sổ lớn»), nút đóng. Cửa sổ lớn dùng `Dialog` cỡ `impact` (640 px; A24 vẽ 760 px, ghi vào «Chỗ lệch bản sao»). Đóng thì về bảng với đúng chỗ cuộn, focus về nút đã mở.
- **Sắp xếp và ẩn** là nút cố định ở cuối ray, không ẩn được, mở một lớp nổi trên bảng đang mở (A0 đặt trong bảng «Thêm công cụ»; ghi vào «Chỗ lệch bản sao»). Có ↑ ↓, ẩn, «Đặt lại thứ tự». Thứ tự giữ trong bộ nhớ ở phiếu này.
- **Bảng Ghi chú:** danh sách theo đoạn, thêm, sửa, «Tới chỗ gắn ghi chú»; ghi chú rỗng sau khi bỏ khoảng trắng hai đầu thì không lưu được. «Theo đoạn» là thứ tự đoạn trong Doc mẫu, neo theo `paragraph_id`.

## Miền hỗ trợ

- Trong miền: 0 tới 100 ghi chú; ghi chú dài nhiều đoạn; thanh điều hướng ở trái và ở phải; cửa sổ từ 840 px.
- Ngoài miền: lưu ghi chú và thứ tự ray vào kho; gắn ghi chú vào vùng chọn của Doc thật; kéo thả trên ray; bề rộng tối thiểu của vùng viết và lớp phủ ở cửa sổ hẹp (phiếu nối cột vào Soạn thảo thật).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Mô hình ray, mô hình ghi chú và bộ thử Node
- [x] Ray, cột, đầu bảng, cửa sổ lớn
- [x] Sắp xếp và ẩn; bảng Ghi chú
- [x] Đăng ký theo P-B62, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; mở, kéo, đóng cột thì con trỏ vùng viết không đổi và đoạn có con trỏ vẫn trong khung nhìn.
- [x] Đo hình học: cột mặc định 280 px, kéo không vượt 240–420 px; ray 64 px, nút ray ≥ 40 px. Ở cửa sổ 840 px, đo và ghi vào Bàn giao bề rộng còn lại của vùng viết khi cột 280 và 420 px.
- [x] `?nav=right`: cột sang trái, kéo và mũi tên đúng hướng.
- [x] Màn `tool` mới đăng ký hiện trên ray mà không sửa mã phiếu này.
- [x] Ẩn nút của bảng đang mở: bảng đóng, focus về nút «Sắp xếp và ẩn».
- [x] Mở cửa sổ lớn rồi Esc: về bảng, danh sách ở đúng chỗ cuộn cũ, focus về nút đã mở.
- [x] Ảnh chụp Sáng và Tối; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #607, duyệt Đạt vòng 2, CI xanh, gộp `b53ecd2` 23/12)
- [ ] **Người kiểm:** xem hình trên Windows. (chờ người kiểm)

## Không làm

Bảng Tài liệu, Timeline, Kiểm tra, Ý tưởng, Phiên bản (phiếu riêng); ghim lệnh vào thanh định dạng; nối dữ liệu thật.

## Bàn giao

**Đã đọc** 12/12 mục bước, 6/6 mục phiếu, 1/1 mục `ma-ts`; vòng 2: 6/6 mục `sua-gop-y`. Đọc thêm: A0, A24 mục 3, T4 §4, #573, #570.

**Đã xong:** đủ Hợp đồng, xem ở `#/p/tool-rail`. Phiếu nối dây dùng `ToolRail.svelte`, `reading-place.ts` (giữ dòng có con trỏ khi đổi bề rộng) và `context.ts` (nối bảng với Doc).

**Sửa vòng 1:** Tab ra khỏi «Sắp xếp và ẩn» thì lớp đóng; sửa ghi chú khác thì lưu phần đang sửa; `onback` từ cửa sổ lớn đóng cả hai; chọn cả bản văn vẫn gắn đúng đoạn. Theo A0: nền ray, vạch trên nút cố định, Ctrl+Shift+L thu / giãn cột.

**Kiểm:** kết quả từng lệnh ở bình luận xin duyệt của PR. Ảnh: `app/screenshots/P-B64/`; công cụ khác trong ảnh `arrange` là màn giả.

**Ca đỏ:** vòng 1 có 20 ca, gỡ `reading-place.ts` thì 3 ca giữ chỗ đỏ. Vòng 2 thêm 8 ca, cả 8 đỏ trên `4b9bde2`.

**Vùng viết ở cửa sổ 840 px:** còn 343 px khi cột 280 và 203 px khi cột 420, gồm lề 32 px mỗi bên.

**Chỗ lệch bản sao** (A0, A24):

- «Sắp xếp và ẩn» là lớp nổi, A0 đặt trong bảng «Thêm công cụ»; cửa sổ lớn 640 px, A24 vẽ 760 px (phiếu chốt).
- Tên bảng 15 px chữ giao diện, nhãn ray 12 px; A0 là 22 px chữ viết và 10,5 px. Thang token không có hai cỡ đó.
- Nền ray pha từ token vì chưa có token cho `--bg2`.
- ⋯ không có «Thu gọn bảng» của A24: phiếu chỉ nêu «Mở cửa sổ lớn», và ray, nút × hay Ctrl+Shift+L đã thu cả cột.
- Đầu bảng không có dòng phụ; ghi chú ghi «Đoạn 4», A24 ghi «Chương 12 · đoạn 4».
- Ô ghi chú là vùng chữ nhiều dòng, Ctrl+Enter lưu; A0 là ô một dòng, Enter lưu.
- Không có nút «Xong», huy hiệu số trên ray, dòng «Lưu trên máy này»: phiếu không nêu.

**Còn mở:** thứ tự ray chỉ giữ trong bộ nhớ; xem hình, thử Telex trong ô ghi chú và Ctrl+Shift+L trên Windows. Một dòng ở nợ hình. Mục Nên sửa của vòng 2 (chữ nhãn ray khi rê chuột chỉ đạt 3,93–4,29:1, cần 4,5:1; dùng `--color-text`) để phiếu dọn dẹp.

**Tiêu hao:** 2 phiên; không đo được % hạn mức và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án:** không còn. TL chốt giữ cả ba cách ở vòng 1 (23/12, trên PR).
