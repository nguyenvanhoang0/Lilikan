# P-T08 · Thiết kế trên canvas: Chốt mức mặc định của bản mẫu A0

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N0 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 0) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** —; **Mở khóa** [P-T09](P-T09-thiet-ke-xoa-luu-tru-khoi-phuc.md), [P-T10](P-T10-thiet-ke-hop-chon-dich-xem-truoc.md), [P-T13](P-T13-thiet-ke-he-qua-day-chuyen.md), [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md); phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 3.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T08`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–178 | 9–178 | 3.301 |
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
- [x] Vẽ màn và trạng thái
- [x] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [x] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Mục 1, 2. Phiếu quyết định dùng hai hàng đề nghị A1.2 có số đếm, bảng lối hiện/ẩn và các neo cập nhật F1, F2, F4, F5 trong mẫu. Bảng tương tác chỉ mô tả Chủ đề và Đặt lại của mẫu. F5/N0 chờ lời chọn để Claude 1 ghép.
  - Mục 3. Hai phương án dùng dự toán theo F4/N7 và cùng lối bật trong 3 thao tác của P-T11. Đo lại toàn khung khi ghép, xác nhận đích Bảng lệnh cho từng công cụ khả dụng.
  - Mục 4. Đã đối chiếu §D trên `main` và PR #293. Chỉ tái dùng thành phần, không có hàng đăng ký.
  - [x] Mục 6. Mẫu theo khuôn bảng A, có câu ý chính, Chủ đề, Đặt lại, các mục đánh số với câu dẫn nguồn, hộp bản thử và chú thích. Nguyên tắc, Lối vào và số thao tác, Bảng tương tác ở mục 4–6. HTML + CSS dựng sẵn nội dung, JS chỉ đổi `data-chu-de`.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Vẽ lại A0; đổi bộ công cụ (P-T11). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục phiếu. Tra cứu §A1–2, A4, A6–7, B1–2, C1, D theo đoạn liên quan. 09 dòng 69–124, 17 dòng 126–150 và 160–192, A10 dòng 1–63 (HTML dòng 1122), T2 dòng 8–49/57–65, T3 dòng 1–22, T4 dòng 1–16/35–51, A1.1 dòng 7–41, A1.2 #51/#83/#87 và §5, F1 dòng 17–67, F2 dòng 16–29 (HTML dòng 999), F4 dòng 1–37 (HTML dòng 1026), F5/N7 dòng 52–65. PR #292, đặc tả P-T11 §01/02/04a/06/07 theo đoạn. Khuôn trình bày: `thiet-ke-man.md` §8.5 và §11.4 mục 6, A10 HTML `<style>` (dòng 58–63, 888–933, 995–1034), `<header>` và đầu mục 1 (1037–1050).
- **Đoạn A0** Bản chữ 265–271. Bản chép HTML, các đoạn 1965, 2099–2142, 2235–2246, 2393–2408, 2510–2517, 2541–2549, 3153–3231, 3288–3370, 3430–3465, 3665–3732, 3796–3911, 4006–4020, 4194–4207, 4250–4256, 4458–4464, 4490–4499, 4528–4588, 4730–4737. A10/T2–T4 thiếu giá trị khởi tạo, cách tạo Truyện, ray đã đổi ở A0 và đích còn là toast.
- **Mẫu** [Bảng so sánh và các mục chuyển vào A1.2, F1/F2/F4/F5](../thiet-ke/mau/P-T08/muc-mac-dinh-a0.html), theo khuôn A10, nội dung dựa trên bản chép A0 `ed383b7`.
- **Số đo** N7 65 mở Tài liệu / 43 đóng → dự toán 40 (Viết tự do), 42 (Kết hợp) ở 1440 × 900. Bỏ 15/7 ký tự nhãn, tổng ký tự cần đo khi ghép. Bật thêm từ lối cụt → 3 thao tác qua Bảng lệnh và xem trước.
- **Thành phần mới và phím mới** Không. Tái dùng T2/T4, §A2/§A4, A11, A10 và P-T11.
- **Cần chốt** Đích bật thẳng từng mô-đun khi ghép P-T11. Tiêu hao 5 giờ trước → sau không hiển thị, 2 phiên, không có số ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Chọn A Viết tự do (đề nghị) hay B Kết hợp? Quyết định áp cho bản mẫu A0 hay cả lần tạo Truyện đầu của app khi Thư viện chưa có mặc định (§4.1 của 17)?
