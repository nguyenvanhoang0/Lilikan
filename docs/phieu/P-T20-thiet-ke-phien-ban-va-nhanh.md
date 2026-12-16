# P-T20 · Thiết kế trên canvas: Phiên bản và nhánh

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N11 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** @Nam349256
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 3.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T20`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–178 | 9–178 | 3.301 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 227–236 | 227–236 | 62 |

## Mục tiêu

Ghép bảng A13 (phiên bản, so sánh, nhánh) vào cột công cụ Phiên bản của A0.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Phiên bản và luồng mở: `vb/A13-Phien-ban-va-luong-mo.md`
- Form Lưu phiên bản: `vb/A3-Form-thiet-ke-lai.md` dòng 367–386
- Chức năng: `09` N4 dòng 443–462; lịch sử: `17` dòng 263–281

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Phiên bản, so sánh** (Một phần, A13), A1.2 hàng 17.
2. **Tạo, đổi tên, lưu trữ phiên bản** (F3).
3. **Truyện có lựa chọn** (quyết định 23/11) đi cùng nhánh.
4. **Đổi bản chính của Chương** (Chưa có, F6).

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
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Lịch sử bản văn và dọn lịch sử (P-A05, P-A08 đã có). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước thiết kế, 2/2 mục phiếu. Tra §A1–A7, B1–B3, C1–C2, D và PR #293/#297/#298; 09:443–462, 16:55–95, 17:233–281; A1.1:7–41, A1.2:147–162, A3:367–413,556–583, A11:78–99, A13:9–38,52–156, A10 style:890–914,1001–1035 và 1038–1080; T3:20–36, T4:8–25,35–52; F1:69–84, F2:16–29, F3:21–35 và dòng dữ liệu Phiên bản, F4:15–48, F6:17–26 và dòng Đổi bản chính; P10b:57–62, B4:255–274, V-08/BS-19 (23–24/11); hợp đồng lệnh:53–66, lỗi:15–46, DDL N4:16–25,55–64,89–113,125–190. A13 và T3/T4 đủ cho phạm vi.
- **Mẫu** [Phiên bản và nhánh](../thiet-ke/mau/P-T20/phien-ban-va-nhanh.html), HTML tự chứa, dữ liệu tạm. Phần cập nhật để ghép F1/F2 ở mục 6, F4/F5 ở mục 8. A1.2 hàng 17 ở mục 1.
- **Số đo** Quy đổi như F4: bản đồ 68 điều khiển/1.691 ký tự/23 đích nhỏ → 19/852/0; nhánh 59/892/33 → 26/737/0. Đo trên mẫu 1440 × 900, thử 1.100 px, năm chủ đề và Tương phản cao mô phỏng. Việc thường có đường ≤ 3 lượt.
- **Thành phần mới** Bản đồ phiên bản gọn, bộ duyệt chỗ khác nhau, sơ đồ nhánh hai chiều, xem trước đổi bản chính. Đăng ký #304 trước khi vẽ. Tái dùng các mẫu §A ghi tại mục 7.
- **Phím mới** Page Up và Page Down trong cụm duyệt khác biệt; đã đối chiếu §A6. IME Windows kiểm khi dựng.
- **Cần chốt** Hợp đồng mở mốc, nhãn mốc ổn định, đổi tên/lưu trữ/khôi phục, ghi chú phiên bản, dữ liệu tuyến và điểm nối, xem trước neo.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số hiển thị; 1 phiên.
- **Câu hỏi cho chủ dự án** Chốt biên hoàn tác khi đổi bản chính và quy tắc lưu trữ phiên bản có mốc ghim?
