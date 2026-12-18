# P-T19 · Thiết kế trên canvas: Trang của mô-đun chưa có bảng

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N15 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** M · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** nguyenvanhoang0 (mẫu HTML tĩnh); Claude 1 chỉnh hợp ở P-T21
- **Cần có trước** [P-T11](P-T11-thiet-ke-ghep-a10-bo-cong-cu.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T19`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 245–255 | 245–255 | 430 |

## Mục tiêu

Ba mô-đun chưa có màn trong A0. Hai mô-đun là luồng trên khung đa năng: Ý tưởng cạnh bản văn (khung Tài liệu, cột công cụ), Đối chiếu bản dịch (khung Phụ, tab đối chiếu). Vẽ mới chỉ trang Hành trình viết.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bảng T đã chốt (18/12, bản sao PR #356): `vb/T11-Cong-cu-theo-pham-vi.md`: bảng T11 đã chốt: lối vào mô-đun và cột công cụ theo đó
- Bản cũ đã gỡ: `vb/M03-Y-tuong.md`, `vb/M07-Ngon-ngu-doi-chieu.md`, `vb/M08-Hanh-trinh-viet.md`
- Chưa đo khác 0: `vb/Trang-thai.md` dòng 53–56
- Form Bản dịch mới, Mục tiêu viết: `vb/A3-Form-thiet-ke-lai.md` dòng 331–349, 584–597
- Bố cục hai khung: `vb/L3-Quy-tac-bo-cuc.md` dòng 81–94
- Chức năng: `16` dòng 183–213; `09` M8 dòng 1079–1176, M10 dòng 1212–1321; danh mục chức năng: `vb/F9-Thu-vien-chuc-nang.md`

## Việc cần vẽ

Mỗi việc mang một nhãn theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §2.1: **[Luồng]** đã có thiết kế, chỉ thiết kế đường vào và chỗ hiện trong A0 (một hàng ở mục «Luồng ghép vào A0», lát cắt cho phần A0 thêm), **không vẽ lại**; **[Sửa nhỏ]** sửa trên bảng đã có; **[Vẽ mới]** chưa có thiết kế nào đảm nhiệm; **[Đặc tả]** quy tắc, không cần màn. Trong ngoặc: nhãn F5 và thiết kế đã có.

1. **[Luồng]** Ý tưởng cạnh bản văn (Chưa có; L3 §4 khung Tài liệu, T3 cột công cụ): mở Ý tưởng cạnh bản văn, ghi chỗ và số thao tác; dữ liệu và thẻ ý tưởng lấy từ trang Ý tưởng của P-T18.
2. **[Luồng]** Đối chiếu bản dịch (Chưa có; L3 §4 khung Phụ, §6 tab đối chiếu «VI v1 + EN v1 + Wiki thuật ngữ», A13 §4 cập nhật bản dịch dòng 45–51): mở bản dịch cạnh bản gốc.
3. **[Đặc tả]** Phần mới của đối chiếu: đánh dấu bản dịch, đối chiếu theo cảnh (cuộn đồng bộ), gói ngữ cảnh (NDO-03, 05, 07); lát cắt trên khung Phụ.
4. **[Vẽ mới]** Hành trình viết: phiên, cột mốc, tổng hợp tiến độ, sản lượng (Chưa có, HTV-01, 03, 04, LIB-09); xuất phát từ `vb/M08-Hanh-trinh-viet.md`; «Chưa đo» khác 0 (Trang-thai §6).
5. **[Luồng]** Mục tiêu viết của Chương (Toast; A3 F25 dòng 584–597).

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Đối chiếu bản dịch dùng bố cục hai khung của L3 §7; ghi cuộn đồng bộ và phím chuyển khung (F6, Shift+F6).
- Mỗi trang ẩn khi mô-đun tắt (P-T11).

## Chỉ số đích

Mỗi trang ở mức Thoáng; mở từ vùng viết ≤ 2 thao tác khi mô-đun bật. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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
  - Hàng cập nhật F1, F2, F4, F5 nằm trong mẫu, ghép ở P-T21. Bàn giao đầy đủ của người làm ở nhánh mẫu; TL ghi đoạn đóng 18/12.

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Người làm đã tự đo theo §3 (ghi ở Bàn giao trên nhánh mẫu); đo lại khi ghép vào A0 ở P-T21.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.
  - Chủ dự án chốt hoàn thành ngày 18/12 lúc 09:33 và chọn đóng PR mẫu như Lô 2. Ô này để chủ dự án tick.

## Không làm

Số liệu thật của Hành trình viết (dữ liệu theo 09). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
- **Đóng 18/12 (TL, theo lệnh chủ dự án):** mẫu ở nhánh `lam/P-T19-trang-mo-dun`, tệp `docs/thiet-ke/mau/P-T19/trang-mo-dun.html (kèm docs/thiet-ke/dac-ta/P-T19-doi-chieu-ban-dich.md)`; PR #370, #371 đã đóng, mẫu chưa vào main. Claude 1 dùng mẫu này khi chỉnh hợp và ghép A0 ở P-T21. Thành phần mới đăng ký ở `tra-cuu-thiet-ke.md` §D, trỏ nhánh mẫu.
  - Còn lại (Cần chốt và câu hỏi của người làm): Đọc lịch sử theo Quyển, mở đúng revision từ phiên, đọc tiến độ, giữ snapshot gói, hợp đồng Hoàn tác. Câu hỏi: F25 lưu theo Chương hay Truyện; F10 mở từ bản gốc có lấy mốc đang chọn; ray Ý tưởng chỉ hiện sau ghim theo T11.
