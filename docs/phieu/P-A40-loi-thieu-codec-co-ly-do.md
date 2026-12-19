# P-A40 · Sao lưu thiếu codec báo rõ mô-đun nào

- **Tạo lúc** 2026-12-19 08:20 (UTC+07:00)
- **Ảnh hưởng đến** thẻ sao lưu của [P-B28](P-B28-noi-man-sao-luu-lenh-that.md), lỗi trả qua [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md).
- **Bản sửa của** Không có. Mở 19/12 theo lượt kiểm 07:30 (🟠: thiếu codec chỉ ra `io.unreadable` không lý do; phần này ở N1, ngoài làn P-B24), chủ dự án đồng ý 08:14.

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Thẳng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** P-B28

## Mục lục đọc

**2 mục · khoảng 200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A40`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 285–302 | 285–302 | 55 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/tests/scope_cases.rs` | dòng 1–53 | 1–53 | 143 |

## Mục tiêu

Truyện A có một ý tưởng mà M1 chưa có codec. Sao lưu Truyện A: lỗi vẫn là `io.unreadable` nhưng có `fields[]` gồm `{field: "m01_idea", reason_key: "missing_codec"}`, để P-B28 hiện câu riêng «Chưa sao lưu được dữ liệu Ý tưởng» thay cho câu chung. Hiện chỉ có `detail` chẩn đoán kèm ID đối tượng.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` (chỉ `verify_module_objects`) và bộ thử `package/tests/`.

## Hợp đồng

- `fields[]` một mục cho mỗi `owner_part` thiếu codec (khác nhau, sắp theo tên); `field` là `owner_part`, `reason_key` là `missing_codec`. Giữ `detail` chẩn đoán như cũ.
- Không thêm mã lỗi; `retry` theo `io.unreadable`.

## Miền hỗ trợ

MHT-02.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Trả `fields[]`
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu có đúng một mục `fields[]`.
- [ ] Thiếu codec ở hai mô-đun: hai mục, sắp theo tên.
- [ ] Ca «Missing module exchange record» hiện có vẫn đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Viết codec; khóa chữ và câu giao diện (P-B28).

## Bàn giao
