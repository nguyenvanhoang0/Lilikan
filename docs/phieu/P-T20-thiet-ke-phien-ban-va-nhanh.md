# P-T20 · Thiết kế trên canvas: Phiên bản và nhánh

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N11 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** san_sang · **Nhận** — (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 3.200 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T20`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–173 | 9–173 | 3.106 |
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

- [ ] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [ ] Vẽ màn và trạng thái
- [ ] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Lịch sử bản văn và dọn lịch sử (P-A05, P-A08 đã có). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
