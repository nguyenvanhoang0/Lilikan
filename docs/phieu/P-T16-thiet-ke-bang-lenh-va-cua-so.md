# P-T16 · Thiết kế trên canvas: Bảng lệnh và cửa sổ

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N8 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 3) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** Nam349256 (vẽ mẫu); Claude 1 vẽ lại thành bảng T16 trên canvas
- **Cần có trước** — (F5 ghi «Cần trước: N0 (Ctrl+K)», nhưng Ctrl+K đã chốt 02/12 ở A1.2 #83; bản F5 trên canvas cần bỏ vế này); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.600 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T16`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 195–206 | 195–206 | 593 |

## Mục tiêu

Ghép Bảng lệnh và các dạng cửa sổ đã có của A11 vào A0, và liệt kê các lệnh Bảng lệnh nhận thay menu Thêm (N7). Không vẽ lại A11.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Dạng cửa sổ, Bảng lệnh: `vb/A11-Cac-dang-cua-so.md` dòng 9–22, 78–99
- Form Mở nhanh, Bảng lệnh: `vb/A3-Form-thiet-ke-lai.md` dòng 492–510
- Phím đã có: `vb/L3-Quy-tac-bo-cuc.md` dòng 135–147; `vb/A1-2-Quyet-dinh-va-lo-trinh.md` hàng #83
- Lệnh đã bớt khỏi menu Thêm: `vb/F5-Nhom-viec.md` dòng 54–67
- Quy tắc mở và quay lại: `16` dòng 83–95

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Bảng lệnh (Bảng riêng; A11, A1.2 hàng 15, Ctrl+Shift+P): chỗ mở, tiền tố `>`, `@`, `#`, lối ra về con trỏ. **Chốt 17/12 (chủ dự án):** `#` là **tìm thẻ**; chỗ A11 và A3 F19 đang dùng `#` cho Chương phải đổi theo; nếu cần tiền tố riêng cho Chương thì đề xuất trong mẫu và ghi Cần chốt, không tự dùng lại `#`.
2. **[Đặc tả]** Danh sách lệnh: mọi lệnh có trong menu, gồm lệnh bớt khỏi menu Thêm ở N7 (`vb/F5-Nhom-viec.md` 54–67), mỗi lệnh ghi phím nếu có; một bảng.
3. **[Luồng]** Cửa sổ lớn, tách cửa sổ (Bảng riêng; A11 dòng 78–99): việc nào ở A0 mở bằng dạng nào.
4. **[Luồng]** Thay cửa sổ chọn cũ bằng cửa sổ lớn A11 §5: chọn chủ thể ở A0 và A5, Gắn với ở A8, «Xem tất cả» ở Tài liệu › Wiki (A1.2 hàng 15) (F5 17/12).
5. **[Sửa nhỏ]** Áp A12 vào A0, A5: ma trận Cấu hình, ô màu Chủ đề, nút đoạn có icon, lớp Timeline có mắt (A1.2 hàng 16) (F5 17/12).
6. **[Luồng]** Đặt tên tab: bấm đúp tên tab hoặc ⋯ của tab › Đổi tên (Một phần, F3) (F5 17/12).
7. **[Đặc tả]** Lệnh «Thư viện chức năng» trong danh mục lệnh (nhóm Trợ giúp) và liên kết cuối hộp Công cụ nâng cao (F9 §1) (F5 17/12).
8. **[Sửa nhỏ]** Menu Thêm (78 điều khiển) và ⋯ tài liệu (76) còn Ngợp với cột Tài liệu mở (F4 17/12): dời lệnh ít dùng sang Bảng lệnh (F5 17/12).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Mở là focus ô gõ; ↑↓ chọn, Enter chạy, Esc đóng và trả focus về vùng viết ở đúng con trỏ.
- Kết quả gần đây lên đầu; mỗi hàng hiện phím tắt ở bên phải để người viết học phím.
- Phân biệt rõ Ctrl+P (Mở nhanh) và Ctrl+Shift+P (Bảng lệnh): cùng khung hay hai khung, ghi trong Đặc tả màn.

## Chỉ số đích

Mọi lệnh tới được trong ≤ 2 thao tác từ vùng viết (phím rồi Enter, hoặc phím, gõ, Enter). Bảng lệnh mở ở mức Thoáng. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.1.

## Hợp đồng

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.2.

## Miền hỗ trợ

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.3 (Trong miền và **Ngoài miền:** ghi ở đó).

## Tiến độ

- [x] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [x] Vẽ màn và trạng thái
- [x] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao
  - F1, F2, F4, F5 trên canvas chưa cập nhật theo bảng mới; chuyển sang P-T21 (chỉnh hợp). Bàn giao do TL ghi khi đóng 17/12.

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Chưa đo đủ §11.4 trên bảng mới; số đo trước → sau và F4 làm cùng P-T21 khi ghép vào A0.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.
  - Chủ dự án chốt hoàn thành ngày 17/12 lúc 22:34 qua trò chuyện với TL. Ô này để chủ dự án tick.

## Không làm

Lệnh của mô-đun chưa ghép. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
- **Đóng 17/12 (TL, theo lệnh chủ dự án):** Thiết kế nằm ở bảng `T16-Bang-lenh-va-cua-so` trên canvas (bản `1797521026-cef4`), bản sao `docs/thiet-ke/bang/T16-Bang-lenh-va-cua-so.dc.html` gộp ở PR TL #356. Độ phủ F5 theo bảng «Đối chiếu 7 phiếu T»: N8, đủ 7/7 dòng việc. Chưa ghép vào A0; chờ chủ dự án duyệt ghép (P-T21).
  - Còn lại: Mức ≤ 70 điều khiển của menu Thêm và ⋯ tài liệu là số dự kiến. A11 và A3 F19 còn dùng # cho Chương, sửa khi ghép.
  - PR mẫu #342 đã đóng; thành phần mới đăng ký ở `tra-cuu-thiet-ke.md` §D.
