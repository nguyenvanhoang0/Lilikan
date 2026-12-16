# P-T15 · Thiết kế trên canvas: Mệnh đề: ghép bảng A8 vào A0

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N5 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 3) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0 (Codex)
- **Cần có trước** —; **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 3.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T15`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–178 | 9–178 | 3.301 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 165–173 | 165–173 | 50 |

## Mục tiêu

Ghép bảng mệnh đề đầy đủ (A8) vào tab Mệnh đề của cột công cụ A0, kèm tạo, sửa lượt, xóa đáp án.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bảng mệnh đề: `vb/A8-Menh-de.md`
- Tab Mệnh đề trong A0 sau N7: `vb/F5-Nhom-viec.md` dòng 52–65
- Dropdown có ô lọc và nhóm: `vb/A12-Mau-bo-chon.md` dòng 24–25, 36–64; `app/src/lib/ui/overlay/Dropdown.svelte`
- Chức năng: `09` M6 dòng 987–1014

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Tab Mệnh đề** (Một phần, A0 · A8; N7 đã đổi sang chọn theo hàng).
2. **Bảng mệnh đề đầy đủ** (A8), A1.2 hàng 13.
3. **Mệnh đề tạo, sửa lượt, xóa đáp án** (F3).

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
- [x] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Ô 1: nhãn F5 và các cập nhật sơ đồ/số đo nằm trong đặc tả của mẫu để TL đưa vào canvas (§11.1, §8.3).
  - [x] Ô 6 · Mẫu theo khuôn bảng A (§8.5); các màn và trạng thái viết sẵn bằng HTML + CSS, JS mô phỏng thao tác.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Tìm mệnh đề (P-T07). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Đọc `thiet-ke-man.md` §8.5 và đối chiếu khối kiểu trong `<helmet>`, đầu trang và mục 1 của A10. Tra §A–D, A8 22–148, F5 52–65, A12 24–25 và 36–64, 09 987–1014, DDL M6 1–97. A0 214–218 xác nhận lối mở từ cột công cụ và trạng thái Chương trống mà A8/F5 không mô tả đủ. Xem [Đoạn tra bổ sung](../thiet-ke/dac-ta/P-T15-menh-de.md#đoạn-tra-bổ-sung).
- **Mẫu** [Mệnh đề](../thiet-ke/mau/P-T15/menh-de.html), [đặc tả và cập nhật F1/F2/F3/F4/F5](../thiet-ke/dac-ta/P-T15-menh-de.md#thay-đổi-đề-nghị-cho-f1-f2-f3-f4-và-f5). Mẫu có bảy mục theo khuôn bảng A, kèm Đặc tả màn trong mục 7. Nguồn thiết kế ban đầu tại `ed383b7`. Màn đích để P-T21 ghép A0.
- **Số đo** A8 30 điều khiển/2.359 ký tự → 19/500 ở 1440 × 900. Bộ lọc mở có 26 điều khiển/755 ký tự. Bảng đầy đủ 4 → 3 thao tác qua ô Mệnh đề. Chọn cả hàng và ↑↓/Enter, lịch sử ở cột bên. Đích bấm nhỏ nhất 32 px.
- **Thành phần mới** Hàng người và lịch sử theo lượt; xem trước tác động xóa đáp án. Đăng ký và vị trí mẫu ở [PR #297](https://github.com/nguyenvanhoang0/Lilikan/pull/297).
- **Phím mới** Không thêm. Dropdown Người nói/Người nhận/Gắn với lọc và nhóm; ưu tiên phím cho bộ gõ khi ghép.
- **Cần chốt** Nguồn lịch sử và M7, trường ghép mẫu + đối tượng, nghĩa của Nền/Độc giả, hợp đồng sửa/gỡ đáp án. Mẫu dữ liệu tạm đã thử trên Chromium; Telex/VNI trên Windows chờ bản dựng.
- **Tiêu hao** Không có số đo % hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh trong phiên này; 1 phiên.
- **Câu hỏi cho chủ dự án** Đồng ý chặn gỡ đáp án cuối hoặc đang được lượt tham chiếu cho đến khi người dùng đổi đích? Có cần hỗ trợ đổi đích hàng loạt khi dựng không?
