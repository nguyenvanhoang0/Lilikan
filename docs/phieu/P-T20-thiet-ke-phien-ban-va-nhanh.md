# P-T20 · Thiết kế trên canvas: Phiên bản và nhánh

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N11 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** linhLan22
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
- [x] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Ô 1: các hàng cập nhật F1/F2/F4/F5 nằm ở §14 của mẫu để P-T21 ghép theo §8.3.
  - Ô 3: chọn mốc trong cụm đi qua Bản đồ có thể cần 5 thao tác; đây là lối hiếm của màn sâu, chưa có hợp đồng Mở nhanh theo mốc bất kỳ. Đo trên lát cắt; lượt ghép đo lại toàn A13.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Lịch sử bản văn và dọn lịch sử (P-A05, P-A08 đã có). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Tra tra-cuu-thiet-ke §A1–2, A4–7, B1–3, C1, D; A10 HTML (style, đầu trang, mục 1); A1.1 7–41, A1.2 165, A3 367–386, A11 9–22/78–99, A13 29–38/52–156 (HTML 1383–1401/1428–1445), T3 §1–2, T4 §4, L3 45–94/135–147, A19 142/164/183, Trạng thái 1–34. F1 17–83, F2 16–29, F3 hàng Phiên bản, F4 15–43, F6 hàng Đổi bản chính; 09 260–286/443–462, 16 55–95, 17 201–281/289–298/303–328; lệnh nền 44–65, lỗi 18–41, DDL N3 95–117 và N4 16–50/50–99. A0 chỉ dò dòng 7/9/42/193 để đối chiếu nhãn Viết tiếp và Tạo phiên bản chưa rõ ở bảng rời.
- **Mẫu** [Phiên bản và nhánh](../thiet-ke/mau/P-T20/phien-ban-va-nhanh.html), gồm năm hàng Luồng, hai lát cắt sửa nhỏ A13 và các hàng F1/F2/F4/F5 để ghép.
- **Số đo trước → sau** (điều khiển/ký tự/đích nhỏ lịch sử → lát cắt): bản đồ 68/1.706/23 → 6/183/0; sơ đồ 59/882/33 → 6/123/0. F4 17/12 là 68 và 58 điều khiển quy đổi, 0 đích nhỏ sau N12. Luồng thường ≤ 3, Tạo 3 → 3 và bỏ 1 ngõ cụt. Chromium 1440 × 900/1100 px, năm chủ đề và Tương phản cao mô phỏng. IME kiểm sự kiện tổ hợp mô phỏng.
- **Thành phần mới** Mốc 32 px và Dải chuyển chỗ khác nhau, [đăng ký §D](https://github.com/nguyenvanhoang0/Lilikan/pull/350).
- **Phím mới** ←/→ trong dải so sánh, đã đối chiếu §A6 và nhường IME.
- **Cần chốt** Đổi tên/Lưu trữ, tùy chọn F12, xem trước/hoàn tác đổi chính, hợp đồng điểm gộp và khả dụng của tuyến (§13 của mẫu).
- **Tiêu hao** Hạn mức 5 giờ trước → sau: công cụ không hiển thị. 1 phiên; ngữ cảnh cao nhất không có số đo.
- **Câu hỏi cho chủ dự án** Duyệt ←/→ cục bộ và ẩn Truyện có lựa chọn khi chỉ có mô phỏng? Ai cung cấp trạng thái lệch và định danh điểm gộp cho hai cột?
