# P-T08 · Thiết kế trên canvas: Chốt mức mặc định của bản mẫu A0

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N0 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 0) · **Cỡ** S · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** xong · **Nhận** — (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** —; **Mở khóa** [P-T09](P-T09-thiet-ke-xoa-luu-tru-khoi-phuc.md), [P-T10](P-T10-thiet-ke-hop-chon-dich-xem-truoc.md), [P-T13](P-T13-thiet-ke-he-qua-day-chuyen.md), [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md); phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 4.200 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T08`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–204 | 9–204 | 3.991 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 34–40 | 34–40 | 216 |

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

- [ ] Cổng `--gate bat-dau`, đọc mục lục bước `thiet-ke` và phiếu; liệt kê thành phần tái dùng; đăng ký thành phần mới ở tra cứu §D
- [ ] Vẽ màn và trạng thái
- [ ] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [ ] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - Không áp dụng mục 1, 2 của §11.4 (phiếu quyết định, không vẽ màn): thay bằng hàng quyết định ở A1.2 có số đo từng phương án.
  - Không vẽ phương án: chủ dự án chốt thẳng phương án A, Kết hợp (giữ mức như A0 và A10 đang vẽ) ngày 17/12, Claude 1 ghi ở A1.2 #88 và đổi N0 của F5 sang Đã xong (canvas `1797472615-e7f8`, bản sao ở PR TL #325).
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Vẽ lại A0; đổi bộ công cụ (P-T11). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đóng 17/12 (TL):** N0 của F5 đã xong cả hai quyết định: mức mặc định Kết hợp (A1.2 #88) và tên «Theo dõi» cho trường hiện ở khung tài liệu (A1.2 #91, đã đổi chữ ở A9 và A0). Không có mẫu vẽ; PR #306 (mẫu nháp) đã đóng 17/12. Mở khóa P-T09, P-T10, P-T21; P-T13 còn chờ P-T09, P-T14 còn chờ P-T11.
- **Đã đọc** (điền khi làm)
