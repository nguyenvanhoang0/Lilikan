# P-T11 · Thiết kế trên canvas: Ghép A10: Bộ công cụ, Công cụ và kiểm tra

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N3 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12 (rút mục đọc 16:20); quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 2) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho_duyet · **Nhận** linhLan22 (tài khoản nào cũng vẽ mẫu; Claude 1 tổng hợp ở P-T21)
- **Cần có trước** —; **Mở khóa** [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md), [P-T17](P-T17-thiet-ke-timeline-va-thoi-gian.md), [P-T18](P-T18-thiet-ke-cac-trang-con-trong.md), [P-T19](P-T19-thiet-ke-trang-mo-dun-chua-co-bang.md); phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**2 mục · khoảng 3.500 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T11`. Chỉ hai mục bắt đọc: quy tắc chung và đoạn F5 của nhóm. Mọi thứ khác đọc khi tới bước cần, theo mục «Tra khi cần».

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | dòng 9–178 | 9–178 | 3.301 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 103–121 | 103–121 | 169 |

## Mục tiêu

Một trang «Công cụ và kiểm tra» của Truyện và Quyển thay ba lối vào đang ra toast (lối cụt lớn nhất ở F1), và A0 ẩn lối vào của mô-đun đang tắt.

## Tra khi cần

Đọc đúng đoạn khi tới bước dùng, không đọc trước (`vb/` = `docs/thiet-ke/van-ban/`; `16`, `09`, `17` = đặc tả hiện hành, xem [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B). Thành phần dùng chung (nút, trường, dropdown, hộp, toast…) tra ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §A. Bảng ghi không kèm dòng thì tra mục con ở §C rồi đọc đúng mục đó.

- Bộ công cụ: `vb/A10-Bo-cong-cu.md`; quy tắc: `vb/T2-Quy-tac-bo-cong-cu.md`; cột công cụ: `vb/T4-Quy-tac-cot-cong-cu.md`
- Ma trận mô-đun, tổ hợp, đổi mức an toàn: `17` dòng 160–218
- Danh mục mô-đun, tính năng kết hợp: `09` dòng 69–124
- Công cụ nâng cao trong A0: `vb/A0-Trang-tong.md` dòng 265–271
- Công tắc có mô tả: `vb/A12-Mau-bo-chon.md` dòng 34–35; Xem trước tác động: `vb/A11-Cac-dang-cua-so.md` dòng 78–90
- Lối cụt hiện tại: `vb/F1-So-do-dieu-huong.md` dòng 68 trở đi

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Công cụ và kiểm tra của Quyển** (Toast): trang hoặc hộp theo A10; ba nơi đang trỏ tới (Công cụ nâng cao, gắn cảnh, mô-đun chưa bật) mở đúng chỗ.
2. **Bộ công cụ của Quyển**, **Timeline Ngang, Làn (Nâng cao)**, **Đổi mức Wiki × Timeline của Truyện**: đang 4–5 thao tác qua Cài đặt và chỉ áp cho Truyện tạo sau; cho Truyện đang viết đổi được.
3. **Tinh chỉnh bộ công cụ**, **Ẩn hiện nút cột theo bộ công cụ**, **Bộ công cụ của tôi** (A10, F3).
4. **Công cụ nâng cao**, **Gắn đầu, cuối cảnh vào đoạn** (Một phần).
5. **Hộp Bộ công cụ ở trang Truyện** chỉ hiện cách viết và gói đang bật; **hộp Công cụ nâng cao** mỗi thẻ một dòng mô tả (F4).
6. **A0 đọc bộ công cụ của Truyện**, ẩn lối vào khi mô-đun tắt (Chưa có).
7. **Đổi mức Cơ bản, Nâng cao an toàn** (Chưa có, F6): xem trước cái gì ẩn đi, dữ liệu giữ nguyên.

**Định dạng:** mẫu trình bày theo khuôn bảng A ([thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8.5): một trang tài liệu có đầu trang (câu ý chính, Chủ đề, Đặt lại), các mục «N · Tên» với câu dẫn nguồn và bản thử trong hộp, mục Nguyên tắc, Lối vào và số thao tác. Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Bật, tắt mô-đun là công tắc; đổi mức có dữ liệu bị ẩn thì hiện Xem trước tác động, không hỏi khi hoàn tác được.
- Mỗi mô-đun một dòng: tên, một dòng mô tả, công tắc; mô tả dài vào chú thích khi rê hoặc focus.

## Chỉ số đích

Bật Timeline Nâng cao cho Truyện đang viết: từ 5 xuống ≤ 3 thao tác. Trang A10 (F4: 2,8 màn, 76 điều khiển, 5.779 ký tự) về mỗi màn cuộn ở mức Thoáng. Hộp Công cụ nâng cao: ≤ 4 cỡ chữ (đã gom ở N12), ≤ 1.200 ký tự. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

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
- [x] Cập nhật F1, F2, F4, F5 trong bản đối chiếu để ghép; Bàn giao

## Nghiệm thu

- [x] Đạt các ô chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §11.4.
  - [x] Ô 6 · Khuôn bảng A (§8.5), gồm cách viết HTML/CSS và logic mô phỏng theo mục 8.
  - Canvas gốc không áp dụng cho dạng nộp HTML tĩnh. F1, F2, F4, F5 có hàng cập nhật trong bản đối chiếu; P-T21 ghép sau khi mẫu được duyệt.
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Nội dung từng mô-đun (Wiki P-T14, Timeline P-T17). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** 3/3 mục bước `thiet-ke`, 2/2 mục P-T11. Lượt sửa đọc góp ý ở PR #292, `thiet-ke-man.md` §8.5/§11.4 và khuôn A10 HTML trong `<helmet>` (style, các đoạn dùng lại), `<header>`, mục 1 (dòng 1038–1080). Tra `tra-cuu-thiet-ke.md` 9–205, 227–233 và PR đang mở; `van-ban/` A10 10–63, T2 8–50/57–89, T4 8–52, A11 9–22/78–99, A12 14–25/34–35, A1.1 7–41/87–114, A1.2 §4 hàng 8/19 và 170–204, He-thiet-ke 10–36, Trang-thai 7–34, B2 1–13/30–40, B3 1–17/25–37, A5 100–110, B4 255–275, F1 17–89, F2 16–32, F3 21–35, F4 15–49, F5 8–65, F6 17–26. `bang/` A10 1122, F2 999, F3 1020, F4 991/1026, F6 985/1020 cho dữ liệu động. A0 bản chữ 265–271, HTML 2049–2056/3435–3466/4184–4194/4598–4610 vì bảng rời thiếu thẻ, toast và logic chip. 09 69–124/824–840; 16 138–153/170–182; 17 160–218/303–320; README thiết kế 7–36. Đối chiếu danh mục mã, lỗi, lệnh nền, hợp đồng Timeline và DDL N2/N6/M4 theo §9 đặc tả.
- **Mẫu** Ba bảng theo khuôn A: [Công cụ và kiểm tra](../thiet-ke/mau/P-T11/cong-cu-va-kiem-tra.html), [Đổi mức và xem trước tác động](../thiet-ke/mau/P-T11/doi-muc-va-xem-truoc.html), [Công cụ theo phạm vi](../thiet-ke/mau/P-T11/cong-cu-theo-pham-vi.html). Đặc tả chín phần nằm dưới bản thử; [Gắn cảnh và đổi mức](../thiet-ke/dac-ta/P-T11-cong-cu-va-kiem-tra.md) giữ phần phức tạp. Canvas chép `1797408574-7b73`. [Đối chiếu F1–F6/A1.2](../thiet-ke/dac-ta/P-T11-doi-chieu-canvas.md).
- **Trước → sau** Ba lối cụt → 0; bật Timeline Nâng cao 5 → 3 thao tác ở Truyện đang viết. A10 29/2.229 → 28/691 điều khiển/ký tự ở danh sách gói, 25/828 ở Tinh chỉnh. Công cụ nâng cao 94/2.686 → 15/731, 3 cỡ chữ. Ca danh sách dài 24/1.174 → 24/1.094 ở khung cuộn 500 Chương. Đã đo lại bản thử ở 1440 × 900 và 1100 px.
- **Thành phần mới** Hàng mô-đun theo phạm vi, lối mở cấu hình tại đúng mục, Bộ công cụ của tôi, điểm đặt đầu/cuối cảnh, xem trước đổi mức. Đăng ký trước khi vẽ ở [PR #293](https://github.com/nguyenvanhoang0/Lilikan/pull/293); hàng «đã vẽ» và vị trí mẫu ở cùng PR. **Phím mới** Không.
- **Cần chốt** Nguồn gói/override, dữ liệu tác động, rà nền, hợp đồng bộ lưu và ghi/hoàn tác neo. **Câu hỏi cho chủ dự án** Vị trí mời chọn bộ sau tạo Truyện, vòng đời bộ lưu, chọn phần cảnh và chỗ xem Có mặt/Được nhắc khi M7 tắt ở mục cuối bản đối chiếu.
- **Tiêu hao** Hạn mức 5 giờ — → —, không có số đo trong phiên. 2 phiên (vẽ và sửa); đỉnh ngữ cảnh không có số đo.
