# P-W13 · Đưa web lên mạng và quy trình cập nhật

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** trang web Lilikan ([quy tắc web](../web/README.md)).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web. **Bản đầu:** chờ tài khoản Cloudflare và tên miền. TL sửa 29/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 7.

- **Làn** W · **Bước** Web đợt 1 (1c) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-W12](P-W12-ra-hoan-thien.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-W13`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/web/README.md` | dòng 15–25 | 15–25 | 112 |
| 2 | `docs/web/README.md` | dòng 29–33 | 29–33 | 133 |

## Mục tiêu

Gộp một PR vào nhánh chính của kho web thì trang thật đổi theo trong vài phút; hỏng thì quay về bản trước bằng một thao tác.

## Phạm vi sửa

Kho web `lilikan-`. Không sửa kho `Lilikan`. Tài khoản và tên miền do **chủ dự án** giữ.

## Hợp đồng

- Cloudflare Workers dạng tệp tĩnh; mỗi PR có địa chỉ xem thử, không cho máy tìm kiếm lập chỉ mục.
- Khóa triển khai là bí mật của kho, quyền hẹp nhất; không ghi vào mã hay nhật ký.
- Đầu trả lời bảo mật: chính sách nội dung lấy nguyên của P-W01, thêm chặn nhúng khung và HTTPS bắt buộc; kiểm lại trên địa chỉ xem thử.
- Tài liệu một trang: cập nhật chữ, mở bản tải mới, quay về bản trước, đổi tên miền.
- **Đưa lên công khai chỉ khi chủ dự án nói rõ.** Trước đó để ở địa chỉ xem thử.

## Miền hỗ trợ

- Trong miền: một tên miền.
- **Ngoài miền:** máy chủ xử lý động; bản ở nhiều vùng.

## Tiến độ

- [ ] Dàn ý hoặc ca đỏ
- [ ] Phần chính
- [ ] Tự kiểm, Bàn giao ở thân PR

## Nghiệm thu

- [ ] Đưa lên địa chỉ xem thử, rồi thử quay về bản trước.
- [ ] PR từ người ngoài không đọc được khóa triển khai.
- [ ] Đầu trả lời bảo mật đúng, kiểm bằng bộ thử.
- [ ] Bộ kiểm của kho web đạt (`pnpm run check`, `lint`, `build`, `test`) và CI xanh.
- [ ] **Người kiểm:** chủ dự án mở tên miền thật và cho công khai.

## Không làm

Trang bán (WEB-03).

## Bàn giao

Điền trước khi mở PR.
