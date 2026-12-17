# P-T20 · Thiết kế trên canvas: Phiên bản và nhánh

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N11 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** linhLan22 (vẽ mẫu); Claude 1 vẽ lại thành bảng T20 trên canvas
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T20`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 256–266 | 256–266 | 411 |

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
4. **[Luồng]** Đổi bản chính của Chương (Bảng riêng, F6): A13 §7 đã có «Đặt làm bản chính» kèm bảng tác động; nối nút ở cột Phiên bản tới hộp đó; **[Đặc tả]** quy tắc chuyển neo khi đổi bản (F5 17/12).
5. **[Sửa nhỏ]** Sơ đồ nhánh và bản đồ phiên bản về mức Dày, 0 đích nhỏ (F4).
6. **[Luồng]** Nhánh đánh số lại; điểm gộp nhánh lệch khi sửa: báo ở cột Phiên bản và cột Kiểm tra, bấm mở sơ đồ nhánh A13 ở điểm gộp (Bảng riêng, F6) (F5 17/12).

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
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao
  - F1, F2, F4, F5 trên canvas chưa cập nhật theo bảng mới; chuyển sang P-T21 (chỉnh hợp). Bàn giao do TL ghi khi đóng 17/12.

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Chưa đo đủ §11.4 trên bảng mới; số đo trước → sau và F4 làm cùng P-T21 khi ghép vào A0.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.
  - Chủ dự án chốt hoàn thành ngày 17/12 lúc 22:34 qua trò chuyện với TL. Ô này để chủ dự án tick.

## Không làm

Lịch sử bản văn và dọn lịch sử (P-A05, P-A08 đã có). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
- **Đóng 17/12 (TL, theo lệnh chủ dự án):** Thiết kế nằm ở bảng `T20-Phien-ban-va-nhanh` trên canvas (bản `1797521026-cef4`), bản sao `docs/thiet-ke/bang/T20-Phien-ban-va-nhanh.dc.html` gộp ở PR TL #356. Độ phủ F5 theo bảng «Đối chiếu 7 phiếu T»: N11, thiếu một phần. Chưa ghép vào A0; chờ chủ dự án duyệt ghép (P-T21).
  - Còn lại: Đổi tên và Lưu trữ phiên bản chưa có lối mở vì chưa có lệnh nền. Phím ← → của dải so sánh chưa vào danh mục phím của T12.
  - PR mẫu #348, #350 đã đóng; thành phần mới đăng ký ở `tra-cuu-thiet-ke.md` §D.
