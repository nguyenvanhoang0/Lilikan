# P-T08 · Thiết kế trên canvas: Chốt mức mặc định của bản mẫu A0

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N0 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 0) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** —; **Mở khóa** [P-T09](P-T09-thiet-ke-xoa-luu-tru-khoi-phuc.md), [P-T10](P-T10-thiet-ke-hop-chon-dich-xem-truoc.md), [P-T13](P-T13-thiet-ke-he-qua-day-chuyen.md), [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md); phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.100 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T08`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.984 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 33–38 | 33–38 | 138 |

## Mục tiêu

Chốt câu hỏi còn treo duy nhất của N0: bản mẫu A0 mở ra ở mức nào (Cơ bản hay Nâng cao, từng mô-đun) khi người viết tạo Truyện mới. Các nhóm N1, N2, N4, N8, N14 dựa vào câu trả lời để biết lối vào nào hiện sẵn.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Ma trận mô-đun và mức: `17` dòng 160–192
- Danh mục mô-đun: `09` dòng 69–124
- Bộ công cụ: `vb/A10-Bo-cong-cu.md` toàn tệp (khi vẽ phương án)
- Số đo màn Soạn thảo: `vb/F4-Mat-do-man-hinh.md` dòng 15–26

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. Liệt kê mức mặc định hiện đang vẽ của từng mô-đun và từng cột công cụ trong A0, mỗi dòng một mô-đun.
2. Vẽ hai đến ba phương án trên A1.2 thành hàng quyết định mới, mỗi phương án ghi số điều khiển của màn Soạn thảo khi mở lần đầu (đo như F4) và những lối vào bị ẩn.
3. Chủ dự án chọn; Claude 1 ghi lời chốt vào A1.2 và gỡ N0 khỏi F5. Không vẽ màn mới.

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Đây là việc quyết định, không có Bảng tương tác. Mỗi phương án chỉ cần ghi: lối vào nào hiện, lối vào nào ẩn, và người viết bật thêm bằng mấy thao tác.

## Chỉ số đích

Phương án được chọn: màn Soạn thảo lần đầu không vượt mức Dày của F4; mọi công cụ đang ẩn bật được trong ≤ 3 thao tác. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.1.

## Hợp đồng

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.2.

## Miền hỗ trợ

Theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.3 (Trong miền và **Ngoài miền:** ghi ở đó).

## Tiến độ

- [x] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [x] Vẽ lát cắt hai phương án và tình huống bật thêm
- [x] Ghi lối hiện/ẩn, đường bật và số đo trước → sau
- [x] Ghi nội dung cập nhật F1, F2, F4, F5 để Claude 1 đưa vào canvas sau khi chốt và hoàn thành Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Mục 1, 2: Phiếu quyết định mức. Mẫu có hai hàng đề xuất cho A1.2, lát cắt và lối hiện/ẩn/bật. Claude 1 cập nhật F5 khi chủ dự án chọn.
  - Mục 4, 5: Dùng thành phần và phím đã có. §D trên `main` và PR #303 đã được đối chiếu.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Vẽ lại A0; đổi bộ công cụ (P-T11). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke` và 2/2 mục phiếu. Tra: tra-cứu §A1–A4, A6–A7, B1–B2, C1, D. Đặc tả 09 dòng 69–124, 17 dòng 124–192, 16 dòng 55–82 và 133–154. Bản chữ A1.1 7–41, A1.2 91–97, 146–165, 170–203, A10 10–63, A11 74–99, T3 7–42, T4 8–52, Hệ thiết kế 8–16, F1 17–67, F2 5–29, F4 5–48, F5 52–65. HTML A10 style, header, mục 1 và dữ liệu cách viết dòng 1122. F2 dòng 999 và F4 dòng 1026 lấy các hàng Soạn thảo liên quan.
- **A0 đã tra** Bản chữ 241–271 cho lát cắt N7. HTML 2052, 2099–2148, 2400–2401, 2502, 2513–2514, 2543, 2559, 3150–3177, 3204–3252, 3296–3316, 3354–3465, 3655–3670, 3731, 3798–3809, 3841, 4529–4536, 4580–4588 và 4606. T3/T4 và A10 thiếu mặc định thực tế, điều kiện hiện ray, nhóm Tài liệu và lối ra toast của mẫu A0.
- **Mẫu** [Mức công cụ khi tạo Truyện](../thiet-ke/mau/P-T08/mac-dinh-a0.html), đối chiếu bản chép ở `6d25f0b`. Mục 3 là hai hàng đề xuất cho A1.2. Mục 6 ghi nội dung chuyển sang F1, F2, F4, F5.
- **Số đo trước → sau** 1440 × 900, cột Tài liệu mở: mốc N7 **65 → 64** (Kết hợp) hoặc **61** (Viết tự do), đều Dày. Tham chiếu ký tự F4 trước N7: 1.275 → khoảng 1.268 hoặc 1.252. Đường bật thêm từ lối cụt → 3 thao tác theo F2.
- **Đã kiểm mẫu** Chromium ở 1440 × 900 và 1100 px, năm chủ đề, mô phỏng Tương phản cao, đích bấm, lọc lệnh, Áp/Hủy/Hoàn tác và Đặt lại.
- **Thành phần mới** Không có. Tái dùng ray T3/T4, cột Tài liệu, bộ chọn A12, Bảng lệnh và xem trước A11, Công cụ và kiểm tra A10.
- **Phím mới** Không có. Dùng Ctrl+Shift+P và Ctrl+Shift+L của §A6.
- **Cần chốt** Mức mặc định và điều kiện mở thẳng xem trước A10 theo Truyện, mô-đun và mức. Đo lại A0 sau ghép trên Chương đầu tiên và Chương 12.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất: phiên Codex không cung cấp số. 1 phiên.
- **Câu hỏi cho chủ dự án** Chọn A · Kết hợp (giữ lối Wiki, Quan hệ, Timeline) hay B · Viết tự do (chỉ bật thêm Ý tưởng)?
