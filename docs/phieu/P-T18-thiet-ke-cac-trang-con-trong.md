# P-T18 · Thiết kế trên canvas: Các trang còn trống: Cần xử lý, Ý tưởng, Tiến độ

- **Tạo lúc** 2026-12-16 16:10 (UTC+07:00)
- **Ảnh hưởng đến** Bảng canvas gốc của nhóm N10 của [F5](../thiet-ke/van-ban/F5-Nhom-viec.md) và các bảng nguồn ghi ở Mục lục đọc; F1, F2, F4, F5 (số đo); [docs/thiet-ke](../thiet-ke/README.md) và `app/src/lib/i18n/vi.json` (TL chép sau khi chốt).
- **Bản sửa của** Không có. Tách từ F5 theo yêu cầu chủ dự án 16/12; quy chuẩn chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md).

- **Làn** TL · **Bước** Thiết kế F5 (Lô 4) · **Cỡ** L · **Hạng** TL · **Dấu** UI/UX (thiết kế trên canvas) · **Trạng thái** cho · **Nhận** Claude 1 (tài khoản mở được canvas gốc)
- **Cần có trước** [P-T11](P-T11-thiet-ke-ghep-a10-bo-cong-cu.md); **Mở khóa** phiếu dựng làn B (TL viết sau khi bảng chốt)

## Mục lục đọc

**4 mục · khoảng 2.400 chữ.** In bằng `python3 tools/check_phieu_doc.py --print P-T18`. Mục 1 là quy chuẩn chung: đọc một lần mỗi phiên, kèm các mục ở §1 của nó. Bảng nguồn còn lại mở trên canvas.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/thiet-ke-man.md` | toàn tệp | 1–112 | 1.756 |
| 2 | `docs/thiet-ke/van-ban/F5-Nhom-viec.md` | dòng 201–215 | 201–215 | 223 |
| 3 | `docs/thiet-ke/van-ban/M03-Y-tuong.md` | toàn tệp | 1–49 | 299 |
| 4 | `docs/thiet-ke/van-ban/M03b-Duyet-nhanh.md` | toàn tệp | 1–24 | 139 |

## Mục tiêu

Bốn trang cùng một khuôn danh sách có lọc của Thư viện: Cần xử lý, Ý tưởng, Duyệt nhanh Ý tưởng, Tiến độ và lần đăng. Ý tưởng, Duyệt nhanh mất bảng nguồn nên vẽ lại.

## Việc cần vẽ

Nhãn trong ngoặc là mức ở F5: Chưa có (thiết kế mới), Toast (nút có, hộp chưa có), Bảng riêng (ghép vào A0), Một phần, Sửa đường, Sửa lại.

1. **Khuôn trang danh sách có lọc** dùng chung (lấy từ Thư viện B1); bốn trang thay nội dung.
2. **Cần xử lý** (Toast): trang đầy đủ; **nhận mục từ Kiểm tra và Wiki × Timeline** (Chưa có).
3. **Ý tưởng** (Chưa có): tag, vòng đời, đích dùng, ưu tiên, hàng đợi (IDEA-03…09); **Duyệt nhanh Ý tưởng** (Chưa có).
4. **Ghi ý nhanh cạnh con trỏ** (Toast).
5. **Tiến độ và lần đăng** (Toast): kho Chương sẵn sàng, nhiều đích, lịch đăng, gỡ và đăng lại (TD-02, TD-03); **Ghi lần đăng** (Toast).
6. **Tìm toàn kho**: đã xong; ghép lượt rà chiều 15/12 của B5 còn lại.

Mỗi màn có mục **Đặc tả màn** trên bảng theo [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §8: lối vào và lối ra kèm số thao tác, bố cục, thành phần tái dùng, Bảng tương tác (chuột, rê, phím, phản hồi, hoàn tác), Phím mới, trạng thái, chỉ số trước → sau, bảng đối chiếu dữ liệu.

## Điểm tương tác phải chốt

- Ghi ý nhanh: phím mở ô nổi cạnh con trỏ, Enter lưu, Esc bỏ; không rời vùng viết, không toast khi lưu (chỉ đổi số đếm). Phím mới ghi vào bảng Phím mới.
- Duyệt nhanh: một mục mỗi lần, phím cho Giữ, Bỏ, Để sau; ghi rõ phím và nút tương ứng.
- Mỗi mục Cần xử lý có một việc làm tiếp mở đúng chỗ (không chỉ chữ báo).

## Chỉ số đích

Ghi ý nhanh: 1 phím + gõ + Enter. Mở Cần xử lý ≤ 2 thao tác từ thanh điều hướng. Mỗi trang ở mức Thoáng với 100 mục. Các ngưỡng chung ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md) §3.

## Phạm vi sửa

Canvas gốc: bảng của nhóm và A0, A1.2 (hàng quyết định mới), F1, F2, F4, F5. Không chạm mã. Chép về `docs/thiet-ke/`, `vi.json` và viết phiếu dựng là việc của TL.

## Hợp đồng

Không đổi lệnh, mã lỗi hay schema. Dữ liệu chưa có ghi dòng **Cần chốt** trong bảng đối chiếu (§7 quy chuẩn), không tự đặt mã, tên lệnh hay số.

## Miền hỗ trợ

- Trong miền: Windows 10 và 11, khung 1440 × 900 và 1100 px, năm chủ đề và Tương phản cao, chuột và bàn phím, bộ gõ Telex, VNI.
- **Ngoài miền:** cảm ứng, trình đọc màn hình ngoài thuộc tính ARIA ghi trong đặc tả, hệ điều hành khác, ngôn ngữ giao diện ngoài tiếng Việt.

## Tiến độ

- [ ] Đọc quy chuẩn và bảng nguồn; liệt kê thành phần tái dùng
- [ ] Vẽ màn và trạng thái
- [ ] Đặc tả màn, Bảng tương tác, số đo trước → sau
- [ ] Cập nhật F1, F2, F4, F5; Bàn giao

## Nghiệm thu

- [ ] Mọi việc ở «Việc cần vẽ» có màn trên canvas hoặc dòng ghi lý do không vẽ; F5 đổi nhãn tương ứng.
- [ ] Mỗi màn có Đặc tả màn đủ chín phần (§8), Bảng tương tác không để trống cột nào.
- [ ] Chỉ số đích đạt, hoặc ghi lý do từng chỗ vượt; không còn lối vào cụt trong phạm vi nhóm.
- [ ] Phím mới không trùng bảng phím đã có (L3 §10, He-thiet-ke, A1.2 #11, #17, #83).
- [ ] **Người kiểm:** chủ dự án xem canvas và nói đạt hoặc ghi chỗ sửa; AI ghi lại lời chốt, không tự quyết.

## Không làm

Trang mô-đun Ý tưởng cạnh bản văn (P-T19). Mã giao diện và nối lệnh (phiếu làn B sau).

## Bàn giao

- **Đã đọc** (điền khi làm)
