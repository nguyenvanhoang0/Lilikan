# P-T15 · Thiết kế trên canvas: Mệnh đề: ghép bảng A8 vào A0

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N5 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 3) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.000 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T15`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.984 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 165–173 | 165–173 | 50 |

## Mục tiêu

Ghép bảng A8 đã có vào tab Mệnh đề của A0 (đã đổi sang chọn theo hàng ở N7). Không vẽ lại bảng mệnh đề.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bảng mệnh đề: `vb/A8-Menh-de.md`
- Tab Mệnh đề trong A0 sau N7: `vb/F5-Nhom-viec.md` dòng 52–65
- Dropdown có ô lọc và nhóm: `vb/A12-Mau-bo-chon.md` dòng 24–25, 36–64; `app/src/lib/ui/overlay/Dropdown.svelte`
- Chức năng: `09` M6 dòng 987–1014

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Tab Mệnh đề (Một phần; A0 · A8; N7): từ tab mở bảng đầy đủ ở đâu (khung Tài liệu hay trang), lối ra.
2. **[Luồng]** Bảng mệnh đề đầy đủ (Bảng riêng; `vb/A8-Menh-de.md` 22–75, A1.2 hàng 13).
3. **[Luồng]** Mệnh đề tạo, sửa lượt, xóa đáp án (Bảng riêng, F3; A8 §4 dòng 84–121, §5; xóa theo A3 F24).
4. **[Sửa nhỏ]** A8 về ≤ 2.000 ký tự mỗi màn: mô tả niềm tin thu vào chú thích (F4).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Chọn theo hàng như N7: bấm cả hàng chọn người, cột bên hiện lịch sử; ghi phím ↑↓ và Enter.
- Người nói, Người nhận, Gắn với là dropdown có ô lọc và nhóm (P-B39), không mở cửa sổ giữa màn.

## Chỉ số đích

Bảng A8 (F4: 30 điều khiển/màn, 2.359 ký tự) về ≤ 2.000 ký tự: mô tả niềm tin thu vào chú thích. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.1.

## Hợp đồng

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.2.

## Miền hỗ trợ

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.3 (Trong miền và **Ngoài miền:** ghi ở đó).

## Tiến độ

- [x] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
  - Đăng ký §D không áp dụng: dùng lại chọn hàng N7, chú thích A8, Picker P-B39, form A8/A3, A11 và F24.
- [x] Vẽ màn và trạng thái
- [x] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [x] Cập nhật F1, F2, F4, F5; Bàn giao
  - Các hàng cập nhật ở mục 9 của mẫu để P-T21 ghép vào canvas.

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Ô 4 không áp dụng: tái dùng toàn bộ thành phần, không có hàng đăng ký mới.
  - Ô 5 không áp dụng: không thêm phím.
  - Ô 3: đo lát cắt ở hai bề rộng. Số toàn bảng A8 là dự trù theo F4 và cần đo lại sau khi ghép.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Tìm mệnh đề (P-T07). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Tra `tra-cuu-thiet-ke.md` §A, B2, C1–2, D trên main và PR #303. Tra bản chữ A8 §1–8, A12 24–25/36–74, A3 556–583, A11 78–99, L3 45–94, A1.1 7–41, A1.2 #47/#49–50/#65–66 và hàng ghép 13, F1 38–58/68–85, F2–F4 §2–3, F5 52–65 và 09 M6 987–1014. A0 207–220 để xác nhận nhãn trên ray, nguồn A8/F5 chỉ ghi vị trí và hành vi.
- **Tra tiếp** A10 khuôn §1, đầu trang và CSS dùng chung. A8 HTML 1347–1375, 1611–1854, 2076–2087, 2114–2121, 2173–2192 để kiểm neo, số chữ và lựa chọn. Hai hàng Mệnh đề trong F2/F3 HTML 999/1020, hàng A8 trong F4 HTML 991. P-B39 5–12/24–52, đoạn Dropdown về lọc và Picker về nhóm; DDL M6 3–94, danh mục lỗi và chữ lỗi tương ứng.
- **Mẫu** [Mệnh đề](../thiet-ke/mau/P-T15/menh-de.html), mục 9 có các hàng F1, F2, F4, F5. Nguồn bản sao canvas `1797408574-7b73`.
- **Số đo** A8 30 nút và 2.359 chữ → ngân sách ≤ 30 và dự trù 1.981 khi ráp. Đã đo lát cắt ở 1440 × 900 và 1100 px: chọn người 3 → 4 đích, 205 → 227 ký tự, ≥ 36 px. Picker mở 9 đích, 208 ký tự, ≥ 32 px. Mở bảng qua ray 3 thao tác.
- **Thành phần mới / Phím mới** Không có.
- **Cần chốt** Hợp đồng đọc lịch sử và nhóm/người theo cảnh, lưu lọc theo Truyện, ghi lượt/đáp án, liên kết, tham chiếu và hoàn tác. Xem mục 5.
- **Tiêu hao** % hạn mức 5 giờ không có số liệu trước → sau; 1 phiên; không có số đo đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Có cho gỡ đáp án cuối hoặc đáp án đang được tham chiếu khi có cách xử lý tác động, hay chỉ gỡ đáp án thường chưa được dùng?
