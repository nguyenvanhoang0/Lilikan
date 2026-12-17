# P-T15 · Thiết kế trên canvas: Mệnh đề: ghép bảng A8 vào A0

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N5 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 3) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T15`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 184–194 | 184–194 | 370 |

## Mục tiêu

Ghép bảng A8 đã có vào tab Mệnh đề của A0 (đã đổi sang chọn theo hàng ở N7). Không vẽ lại bảng mệnh đề.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bảng mệnh đề: `vb/A8-Menh-de.md`
- Tab Mệnh đề trong A0 sau N7: `vb/F5-Nhom-viec.md` dòng 54–67
- Dropdown có ô lọc và nhóm: `vb/A12-Mau-bo-chon.md` dòng 24–25, 36–64; `app/src/lib/ui/overlay/Dropdown.svelte`
- Chức năng: `09` M6 dòng 987–1014

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Tab Mệnh đề (Một phần; A0 · A8; N7): từ tab mở bảng đầy đủ ở đâu (khung Tài liệu hay trang), lối ra.
2. **[Luồng]** Bảng mệnh đề đầy đủ (Bảng riêng; `vb/A8-Menh-de.md` 22–75, A1.2 hàng 13).
3. **[Luồng]** Mệnh đề tạo, sửa lượt, xóa đáp án (Bảng riêng, F3; A8 §4 dòng 84–121, §5; xóa theo A3 F24).
4. **[Sửa nhỏ]** A8 về ≤ 2.000 ký tự mỗi màn: mô tả niềm tin thu vào chú thích (F4).
5. **[Luồng]** Cảnh báo mệnh đề xung đột ở tab Mệnh đề và cột Kiểm tra, bấm mở đúng hàng ở A8 (Bảng riêng, F6) (F5 17/12).
6. **[Sửa nhỏ]** Câu lọc A12 cho bảng mệnh đề đầy đủ và tab Mệnh đề (A1.2 hàng 16) (F5 17/12).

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
- [x] Vẽ màn và trạng thái
- [x] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [x] Ghi bản cập nhật F1, F2, F4, F5 trong mẫu §15 để TL ghép và hoàn tất Bàn giao.

## Nghiệm thu

- [x] Đạt §11.4 ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).
  - §11.4 mục 4–5 không áp dụng vì dùng lại toàn bộ thành phần và phím hiện có.
  - Mục 1 có dòng cập nhật F5 tại mẫu §15. Mục 3 ghi số đo lát cắt, dự trù tab có cảnh báo 41 điều khiển và đích toàn màn A8 ≤ 2.000 ký tự để đo lúc P-T21 ghép.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Tìm mệnh đề (P-T07). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Tra `tra-cuu-thiet-ke.md` §A, §B1–3, §C1–2, §D và PR #343/#344. Tra bản chữ A8 22–75, 84–142, F5 54–67, A12 24–25/36–74, A1.2 161/164, A1.1 7–41, L3 48–94, A11 78–99, A3 556–583, T4 15–27/46–52, Trang-thai 7–30 và mẫu P-T15 16–68/134–159. Tra 09 987–1014, 16 83–95, 17 83–119/289–298, DDL `m06_prop/0001_khoi_tao.sql` 7–67/88–103, `loi.toml` 19–44 và chữ lỗi hiện hành. Tra A10 khối style/đầu trang/mục 1, A8 HTML 1360–1372/1838–1855, F1–F4/F6 đoạn có Mệnh đề. Dùng F5 N7 và A8 để xác định tab sau N7.
- **Mẫu** [Mệnh đề trong Soạn thảo](../thiet-ke/mau/P-T15/menh-de.html), kèm dòng cập nhật F1/F2/F4/F5 ở §15. Chọn trang A8 trong cùng tab toàn không gian của Truyện, trả focus về đúng nguồn. Kiểm Chromium ở 1440 × 900 và 1100 px, năm chủ đề, Tương phản cao mô phỏng, chuột và bàn phím.
- **Số đo trước → sau** Tab 39/1.070, A8 30/2.359 (bản sao F4 2.335). Lát cắt tab 6/235, A8 4/231, đích bấm nhỏ nhất 26 px. Mở form từ toast 1 → mở form 1. Bảng đầy đủ và cảnh báo từ chưa có lối → 1 từ tab, 3 qua ray. A8 đích ≤ 2.000 ký tự, tab cảnh báo dự trù 41 điều khiển. Đo lại toàn màn khi ghép.
- **Thành phần mới** Không có. Dùng hàng chọn N7, Picker P-B39, câu lọc A12, A8/A11/A3 và dòng Kiểm tra. **Phím mới** Không có, đã đối chiếu §A6.
- **Cần chốt** Hợp đồng ghi, người nói/nhận theo lượt, lịch sử niềm tin M6/M7, cảnh báo/đích, lọc theo mốc và xóa đáp án có tham chiếu.
- **Tiêu hao** % hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không hiển thị trong phiên Codex. 1 phiên.
- **Câu hỏi cho chủ dự án** Khi xóa đáp án cuối hoặc có lượt tham chiếu, chặn hay cho đổi tham chiếu rồi xóa? Khi một cảnh báo có nhiều lượt, lượt nào nhận tiêu điểm đầu tiên? Khi M7 tắt, A8 đọc được phần lịch sử niềm tin nào?
