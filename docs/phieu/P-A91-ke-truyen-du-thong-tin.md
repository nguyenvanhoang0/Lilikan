# P-A91 · Kệ trả số Quyển, số Chương, lần sửa cuối và sắp theo sửa gần nhất

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md).
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu thiết kế 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1710-thu-vien.md), HD-01, HD-02.

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md)

## Mục lục đọc

**2 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A91`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 45–125 | 45–125 | 312 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 208–318 | 208–318 | 353 |

## Mục tiêu

Kệ có «Mùa gió chướng», 2 Quyển, 16 Chương, vừa sửa Chương 12 sáng nay. `lib_shelf_list` trả đủ ba điều đó trong một lượt đọc, và sắp «Sửa gần nhất» đưa Truyện này lên đầu. Nay `updated_utc_ms` của Truyện chỉ đổi khi sửa tên hay mô tả, không đổi khi viết.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | 2 Quyển, 16 Chương, lần sửa là lúc lưu Chương 12, kèm số và tên Chương đó |
| 2 | Chương, Quyển ở Lưu trữ | không đếm |
| 3 | Vừa sửa một bản thảo thuộc Truyện, không phải Chương | lần sửa theo bản thảo đó, phần Chương để trống |
| 4 | Truyện chưa có Doc nào | 0 Quyển, 0 Chương; lần sửa là `updated_utc_ms` của Truyện |
| 5 | Mở Chương mà không sửa; nhập gói; phục hồi | lần sửa theo mốc của bản đang viết, không theo lúc mở |
| 6 | Sắp «Sửa gần nhất», hai Truyện cùng mốc; phân trang | thứ tự ổn định, không sót, không lặp |
| 7 | 500 Truyện, mỗi Truyện 200 Chương | số câu SQL không tăng theo số Truyện |
| 8 | Không gửi `sort` | thứ tự Kệ như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/story.rs` và bộ thử; mô tả của `lib_shelf_list` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml`; cầu mẫu ở `app/src/lib/bridge/`; tệp sinh (phiếu cho phép). Không migration, không lệnh mới.

## Hợp đồng

- Mỗi Truyện của `LibShelfListRes` kèm `volume_count`, `chapter_count`, `last_edited { utc_ms, chapter }`; `chapter` gồm số và tên, hoặc trống. Để thành trường của một kiểu mới bọc `Story`, không thêm vào `Story` vì nhiều lệnh khác trả kiểu đó.
- `ShelfSort` thêm `edited_utc_ms`, mới nhất trước, cùng mốc thì theo ID.
- Tính trong câu truy vấn, cắt trang sau khi sắp như nay. Thứ tự theo tên tiếng Việt giữ nguyên.

## Miền hỗ trợ

- Trong miền: MHT-01, MHT-02, MHT-05; 500 Truyện.
- **Ngoài miền:** thanh tiến độ của thẻ (chưa chốt tính theo gì); số chữ; lọc theo trạng thái, ngôn ngữ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 3, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
