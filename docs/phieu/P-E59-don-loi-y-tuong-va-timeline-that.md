# P-E59 · Dọn lỗi nhỏ ở thẻ ý tưởng, Arc và cảnh trên kho thật

- **Tạo lúc** 2026-12-29 10:20 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Timeline của Truyện.
- **Bản sửa của** Không có. Mục Nên sửa ở lượt duyệt #1041, #1042; chủ dự án đồng ý 29/12 09:48.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E06](P-E06-noi-dung-va-the-y-tuong.md), [P-E19](P-E19-timeline-va-arc-that.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E59`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–73 | 1–73 | 238 |
| 2 | `docs/phieu/P-E19-timeline-va-arc-that.md` | dòng 28–60 | 28–60 | 702 |
| 3 | `docs/phieu/P-E06-noi-dung-va-the-y-tuong.md` | dòng 50–64 | 50–64 | 690 |

## Mục tiêu

Tác giả tạo Arc «Bờ xa», máy chậm nên hộp báo chưa rõ kết quả. Tác giả sửa tên thành «Bờ gần» rồi Lưu: chỉ có một Arc, tên «Bờ gần».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tạo Arc «Bờ xa», hết hạn chờ dù lõi **đã** ghi, đổi tên rồi Lưu | một Arc «Bờ gần» |
| 2 | Đổi tên cảnh, hết hạn chờ dù đã ghi, gõ lại tên cũ rồi Lưu | cảnh mang tên cũ, không đóng hộp mà bỏ qua |
| 3 | Như ca 1 với hộp tạo Timeline | một Timeline, đúng tên mới |
| 4 | Như ca 1 nhưng lõi **chưa** ghi | một Arc, tên mới |
| 5 | Tạo thẻ «Lá thư» ở Thư viện, mất phản hồi, hủy, đổi sang một Truyện, tạo «Lá thư» | hai thẻ ở hai phạm vi, không báo «dữ liệu không khớp» |
| 6 | Bỏ thẻ của Thư viện mà ý của Truyện cũng mang | hộp ghi «{count} ý đang dùng tag này, chưa kể ý ở Truyện đang Lưu trữ.», không ghi «của Thư viện» |
| 7 | Mở nơi dùng trỏ Chương 2.900 của Truyện 3.000 Chương | tới đúng Chương |

## Phạm vi sửa

`app/src/lib/features/timeline/`, `app/src/lib/features/scene-forms/`, `app/src/lib/features/ideas/` và bộ thử của chúng. Không Rust, không lệnh mới.

## Hợp đồng

- **Chưa rõ kết quả thì xử lý xong lượt cũ trước:** gửi lại đúng nội dung cũ với `op_id` cũ, có kết quả rồi mới gửi nội dung mới thành một lượt **sửa** với `op_id` mới. Khi lượt cũ còn treo thì không dùng lối tắt «không đổi gì».
- Khóa chờ của thẻ thêm phạm vi: tạo ở Thư viện và ở Truyện là hai lượt khác nhau.
- Ca 7 chỉ thêm bộ thử, dựng theo ca 60 bản thảo đã có sẵn 3.000 Chương.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; chuột, bàn phím.
- **Ngoài miền:** đếm ý ở Truyện đang Lưu trữ (lõi chưa có đường đọc).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 5, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi bố cục; sửa lõi.

## Bàn giao

Điền trước khi mở PR.
