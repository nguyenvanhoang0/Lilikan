# P-T20 · Thiết kế trên canvas: Phiên bản và nhánh

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N11 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** @nguyenvanhoang0 (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.000 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T20`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.984 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 227–236 | 227–236 | 62 |

## Mục tiêu

Ghép bảng A13 đã có (phiên bản, so sánh, nhánh, luồng mở) vào cột công cụ Phiên bản của A0. Không vẽ lại A13.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Phiên bản và luồng mở: `vb/A13-Phien-ban-va-luong-mo.md`
- Form Lưu phiên bản: `vb/A3-Form-thiet-ke-lai.md` dòng 367–386
- Chức năng: `09` N4 dòng 443–462; lịch sử: `17` dòng 263–281

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Phiên bản, so sánh (Một phần; A13 §2 dòng 29–38, §6–8 dòng 103–138, A1.2 hàng 17).
2. **[Luồng]** Tạo, đổi tên, lưu trữ phiên bản (Bảng riêng, F3; A13 §7, A3 F12 dòng 367–386).
3. **[Luồng]** Truyện có lựa chọn đi cùng nhánh (Bảng riêng; A13 §5 dòng 52–102).
4. **[Đặc tả]** Đổi bản chính của Chương (Chưa có, F6): theo khái niệm Bản chính của A13 §1; một lát cắt menu ⋯ của phiên bản.
5. **[Sửa nhỏ]** Sơ đồ nhánh và bản đồ phiên bản về mức Dày, 0 đích nhỏ (F4).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Sơ đồ nhánh kéo được hai chiều; mỗi chấm ≥ 24 px vùng bấm; rê hiện tên và giờ; chuột phải mở menu của phiên bản.
- So sánh: ghi phím đi qua chỗ khác nhau kế tiếp, trước đó.

## Chỉ số đích

A13 sơ đồ nhánh (F4: 59 điều khiển/màn, 39 nút biểu tượng, 33 đích nhỏ) và bản đồ phiên bản (68, 23 đích nhỏ) về mức Dày trở xuống, 0 đích nhỏ. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - §11.4.1 · Các hàng F1, F2, F4 và F5 nằm trong mục 11 của mẫu để P-T21 ghép vào canvas.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Lịch sử bản văn và dọn lịch sử (P-A05, P-A08 đã có). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Tra cứu §A1–A7, §B1–B3, §C1, §D và PR #309; AGENTS.md 55–59, docs/AGENTS.md, khuôn PR. Bản chữ: A13 9–38, 52–154; A3 367–386 và khuôn F13/F24 theo §A5; A1.1 7–41; A1.2 89–93, 161; A11 78–99; L3 45–96; T4 8–52; Trang-thai 7–30; P10b 57–62; F1 17–36 và lối Phiên bản, F2 16–29, F3 21–35, F4 27–50, F5 52–65, F6 32–40. A10 chỉ style, header, mục 1; HTML A13 chỉ dữ liệu mẫu và khối thao tác 1376–1397, 1434–1454. Đặc tả 09 253–278, 443–462; 16 134–155; 17 §5.1, 263–281, 289–298; danh mục lệnh 56–70, lỗi 18–43 và câu lỗi tương ứng. Mốc sao canvas theo README 24–28.
- **Mẫu** [Phiên bản và nhánh](../thiet-ke/mau/P-T20/phien-ban-va-nhanh.html) · bản sao canvas `1797408574-7b73`. Mục 6 có ba hàng Luồng; mục 11 ghi phần ghép F1/F2/F4/F5.
- **Số đo** 1440 × 900, mức cao nhất trong lát cắt. Bản đồ 68 → 27 điều khiển, 1.691 → 482 ký tự, 23 → 0 đích nhỏ. Sơ đồ 59 → 28, 892 → 805, 33 → 0. Lối thường dùng 1–3 thao tác; đường qua Bảng lệnh 3. Đã thử 1100 px, năm chủ đề, mô phỏng Tương phản cao, chuột phải, bàn phím và hai trục cuộn trên Chromium.
- **Thành phần mới** Mốc đồ thị có vùng bấm 24 px (mẫu 32 × 32), §D PR #312. Tái dùng Button, Dropdown, SelectableList, MenuButton, ContextMenu, Dialog, A3/A11, ray T4 và khung L3.
- **Phím mới** Page Up / Page Down chỉ trong dải khác biệt; đã đối chiếu §A6. Nhường bộ gõ khi ghép.
- **Cần chốt** Hợp đồng Đổi tên, Lưu trữ, Khôi phục và giữ tham chiếu; khả năng hoàn tác khi đổi bản chính. Cờ cấp cảnh và kết thúc còn theo đề xuất A13.
- **Tiêu hao** % hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh: không có số đo trong phiên này; 1 phiên.
- **Câu hỏi cho chủ dự án** Duyệt tab đối chiếu hai khung Phụ và cách dùng tab con khi hẹp? Đổi bản chính có cần Hoàn tác nguyên tử cả điểm Viết tiếp? Khi nào mở lối vào thử tuyến cấp cảnh?
