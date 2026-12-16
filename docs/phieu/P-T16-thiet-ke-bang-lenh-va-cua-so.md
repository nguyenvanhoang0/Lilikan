# P-T16 · Thiết kế trên canvas: Bảng lệnh và cửa sổ

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N8 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 3) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0 (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** — (F5 ghi «Cần trước: N0 (Ctrl+K)», nhưng Ctrl+K đã chốt 02/12 ở A1.2 #83; bản F5 trên canvas cần bỏ vế này); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.000 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T16`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.984 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 174–181 | 174–181 | 49 |

## Mục tiêu

Ghép Bảng lệnh và các dạng cửa sổ đã có của A11 vào A0, và liệt kê các lệnh Bảng lệnh nhận thay menu Thêm (N7). Không vẽ lại A11.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Dạng cửa sổ, Bảng lệnh: `vb/A11-Cac-dang-cua-so.md` dòng 9–22, 78–99
- Form Mở nhanh, Bảng lệnh: `vb/A3-Form-thiet-ke-lai.md` dòng 492–510
- Phím đã có: `vb/L3-Quy-tac-bo-cuc.md` dòng 135–147; `vb/A1-2-Quyet-dinh-va-lo-trinh.md` hàng #83
- Lệnh đã bớt khỏi menu Thêm: `vb/F5-Nhom-viec.md` dòng 52–65
- Quy tắc mở và quay lại: `16` dòng 83–95

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Bảng lệnh (Bảng riêng; A11, A1.2 hàng 15, Ctrl+Shift+P): chỗ mở, tiền tố `>`, `@`, `#`, lối ra về con trỏ.
2. **[Đặc tả]** Danh sách lệnh: mọi lệnh có trong menu, gồm lệnh bớt khỏi menu Thêm ở N7 (`vb/F5-Nhom-viec.md` 52–65), mỗi lệnh ghi phím nếu có; một bảng.
3. **[Luồng]** Cửa sổ lớn, tách cửa sổ (Bảng riêng; A11 dòng 78–99): việc nào ở A0 mở bằng dạng nào.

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
- [x] Cập nhật F1, F2, F4, F5; Bàn giao
  - Các hàng cập nhật ở mục 11 của mẫu, chờ P-T21 ghép vào canvas.

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Ô 1: hai lát cắt [Luồng] và một bảng [Đặc tả]. Mục 11 ghi nhãn đề xuất cho F5 khi ghép.
  - Ô 3: số đo của lát cắt đã kiểm. Mật độ cả A0 sau ghép ghi ngân sách và điểm cần đo lại. Màn viết nền giữ mức Dày (43 điều khiển theo N7). Tìm có nhập là 2 lần kích hoạt, 3 bước nếu tính cả gõ.
  - Ô 4 không áp dụng: chỉ dùng lại thành phần §A và các dạng cửa sổ đã có, nên mẫu này không có hàng mới ở §D.
  - Ô 5 không áp dụng cho phím mới: không thêm phím. Phím dùng lại đã đối chiếu §A6 và nhường Telex/VNI khi ghép chữ.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Lệnh của mô-đun chưa ghép. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước, 2/2 mục phiếu. Tra thêm `tra-cuu-thiet-ke.md` 9–133, 173–206, 228–233 và PR §D #303. Trong `van-ban/`: A11 9–22, 65–111, A3 492–510, L3 45–94, 135–147, A1.2 88–96, 154–162, A1.1 7–41, A19 14–25, 46–53, 150–180, A8 68–85, 121–130, A5 112–121, T1 16–29, T2 8–50, Trang-thai 32–63, B5 79–108, F1 17–67, F2 16–29, F4 15–48, F5 52–65. Đặc tả 16 83–95, 09 55–57, 373–379, 560–570, `loi.toml` 18–46, `lenh_nen_v0.toml` 22–27, 41–65. `bang/`: A10 phần style, header, mục 1; A11 lát cắt Bảng lệnh 938–945, 1015–1017, 1037, 1124–1130; F2 dòng 999 và F4 dòng 1026 chỉ hàng liên quan.
- **A0** Bản chữ 265–271 cho hộp Công cụ nâng cao. A0 HTML chỉ đoạn neo 1368–1382, 1664–1693, 1709–1716, 3160–3241, 3576–3587, 3658–3674, 3698–3724; đối chiếu thay đổi menu N7 ở `efb8080`. Bảng rời chưa thể hiện danh mục menu sau N7 và vị trí nút ở hàng tab.
- **Mẫu** [Luồng Bảng lệnh và cửa sổ](../thiet-ke/mau/P-T16/luong-bang-lenh-va-cua-so.html), mẫu song song sau #305. Mục 11 có hàng chờ ghép F1/F2/F4/F5.
- **Số đo trước → sau** ⋯ đóng +0, mở 0 → 2 mục, 0 → 37 ký tự. Bảng lệnh chưa có ở A0 → dự kiến 5 điều khiển / 133 ký tự ở ví dụ bốn lệnh; 2 lần kích hoạt hoặc 3 bước có gõ. Tách chưa có lối → 2 bước, ghép 1. Chromium kiểm lát cắt ở 1440/1100/1099 px, đích nhỏ nhất 32 px. Chưa đo cửa sổ đầy đủ sau ghép.
- **Thành phần mới** Không có. **Phím mới** Không có.
- **Cần chốt** Nguồn danh mục lệnh/phím và Gần đây, trường lọc và lỗi tách/ghép, khôi phục khung đọc qua cửa sổ theo bảng dữ liệu.
- **Tiêu hao** —% → —% hạn mức 5 giờ (phiên Codex này không báo tỷ lệ); 1 phiên. Ngữ cảnh cao nhất không có số đo.
- **Câu hỏi cho chủ dự án** Giữ # thẻ ở Mở nhanh và # Chương ở Bảng lệnh hay thống nhất? Có tính lượt gõ vào đích hai thao tác? Chốt phạm vi tách khung Phụ chỉ đọc và cách đóng khi tab gốc đã đóng?
