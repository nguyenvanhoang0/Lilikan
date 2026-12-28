# Lilikan · Kế hoạch đợt 5 và 6: chia phiếu tạm

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** [15 §4](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) bước 10, 11 (chia thành phiếu); [Kế hoạch đợt 4](Lilikan-Ke-hoach-dot-4-2026-12-20.md) (phần để lại sau đợt 4); [docs/phieu](../phieu/README.md).
- **Bản sửa của** Không có. Viết theo lệnh chủ dự án 28/12 21:28 («kiểm các đợt sau của 5-6, mở hết toàn bộ các phiếu có thể mở»).

**Đợt 5** theo tài liệu gồm bước 10 (khung phụ, tính năng kết hợp), hiệu năng N7 và phát hành beta. **Đợt 6 chưa có trong tài liệu nào**: đây là tên TL đề xuất cho phần đã có đặc tả nhưng chưa xếp vào đợt nào. Chủ dự án chưa duyệt cách chia đợt 6, nên chưa phiếu nào của đợt 6 được viết.

Cỡ và số phiếu là ước lượng. Phiếu viết khi hết chặn, sau khi đọc lại mã lúc đó.

## 1. Đợt 5: đã viết, sẵn sàng

| Phiếu | Nội dung |
|---|---|
| [P-M93](../phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md) | Lõi: xác nhận tên trong bản văn trỏ tới hồ sơ Wiki |
| [P-M94](../phieu/P-M94-dua-y-tuong-vao-wiki.md) | Lõi: đưa một ý tưởng vào hồ sơ Wiki |
| [P-C28](../phieu/P-C28-bo-do-kho-lon.md) | Bộ kho 20 triệu từ và bộ đo |

## 2. Đợt 5: chưa viết được

| Mã tạm | Nội dung | Cỡ | Chờ |
|---|---|---|---|
| 10-1 | Codec gói cho `wiki_text_links`, `wiki_adoptions` | M | P-M93, P-M94 |
| 10-2 | Lệnh Tauri liên kết tên và đưa ý vào Wiki; đăng ký điểm nối khi lưu | M | 10-1 |
| 10-3 | Thiết kế hộp «Đưa vào Wiki» (canvas chưa có) | S | chủ dự án hoặc tài khoản mở được canvas |
| 10-4 | Màn «Đưa vào Wiki» ở Ý tưởng, nối thật | M | 10-2, 10-3, P-E06 |
| 10-5 | Gạch dưới tên và chọn hồ sơ trong vùng viết (A23 mục 1) | M | 10-2, P-B95 |
| 10-6 | Ứng viên tên và Duyệt Wiki sau Chương | M | 10-5 |
| 10-7 | Khung phụ cho Wiki, Ý tưởng, Timeline trong Soạn thảo | M | P-B95, P-B96 |
| 10-8 | Tối ưu theo số đo của P-C28 | tùy số đo | P-C28 |
| PH-1 | Đóng gói cài đặt Windows, thông tin phiên bản (`bundle.active` đang tắt) | M | câu 1, 2 ở mục 4 |
| PH-2 | Nghiệm thu ứng viên beta (PK-09) | M | PH-1, P-C28, mọi màn đợt 3 đã nối |

## 3. Đợt 6 (đề xuất)

| Nhóm | Nội dung | Phiếu ước lượng | Chờ |
|---|---|---|---|
| M5 bước 2 | Nhiều lịch, nơi dùng theo khu vực, sự kiện lặp, thời gian đặc biệt; tuổi và ngày theo lịch | 5–7 | P-M89, P-M90 và lệnh lịch (8B-6) |
| M7 bước 2 | Mốc đang thử và chốt cả nhóm (TM-01, TM-02), nhân vật biết và tiết lộ, xem theo đối tượng (TL-08) | 5–7 | P-M85, 9-7 |
| M6 nâng cao | Mệnh đề lồng, phụ thuộc, lượng từ, Đánh giá (8C-3c); điểm bắt đầu «Nền» | 3–4 | P-M91, P-M86 |
| Bước 11 | Nhánh, vòng lặp, định dạng bổ sung, nền tảng mới, Git hoặc AI | chưa ước lượng | quyết định sản phẩm |

## 4. Chờ chủ dự án chốt

1. Bản đầu có gồm giao diện tiếng Anh, nhập .docx, .md, .txt, tìm trong mọi Truyện hay không.
2. Cách phát hành: bộ cài có ký số hay không, có tự cập nhật hay không.
3. Cách chia đợt 6 ở mục 3 và thứ tự các nhóm.
4. Thế nào là «đáp án mâu thuẫn» trong Mệnh đề (kiểm tra `prop.answer_conflict`).
5. Xóa vĩnh viễn ở Lưu trữ: có trong bản đầu hay không.
