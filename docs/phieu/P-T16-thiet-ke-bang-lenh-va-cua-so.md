# P-T16 · Thiết kế trên canvas: Bảng lệnh và cửa sổ

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N8 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 3) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** san_sang · **Nhận** — (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** — (F5 ghi «Cần trước: N0 (Ctrl+K)», nhưng Ctrl+K đã chốt 02/12 ở A1.2 #83; bản F5 trên canvas cần bỏ vế này); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 3.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T16`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–178 | 9–178 | 3.301 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 174–181 | 174–181 | 49 |

## Mục tiêu

Ghép Bảng lệnh (Ctrl+Shift+P) và các dạng cửa sổ của A11 vào A0; Bảng lệnh nhận các lệnh đã bớt khỏi menu Thêm ở N7.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Dạng cửa sổ, Bảng lệnh: `vb/A11-Cac-dang-cua-so.md` dòng 9–22, 78–99
- Form Mở nhanh, Bảng lệnh: `vb/A3-Form-thiet-ke-lai.md` dòng 492–510
- Phím đã có: `vb/L3-Quy-tac-bo-cuc.md` dòng 135–147; `vb/A1-2-Quyet-dinh-va-lo-trinh.md` hàng #83
- Lệnh đã bớt khỏi menu Thêm: `vb/F5-Nhom-viec.md` dòng 52–65
- Quy tắc mở và quay lại: `16` dòng 83–95

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Bảng lệnh** (A11): tiền tố `>` lệnh, `@` hồ sơ, `#` Chương; phím Ctrl+Shift+P (A1.2 #83); A1.2 hàng 15.
2. **Danh sách lệnh**: mọi lệnh có trong menu, gồm các lệnh bị bớt khỏi menu Thêm ở N7 (Tập trung, Hai trang giấy đã bỏ…); mỗi lệnh ghi phím nếu có.
3. **Cửa sổ lớn, tách cửa sổ** (A11).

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

- [ ] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [ ] Vẽ màn và trạng thái
- [ ] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Lệnh của mô-đun chưa ghép. Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
