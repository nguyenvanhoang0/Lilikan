# P-A38 · Thứ tự revision của Doc giữ nguyên qua sao lưu và phục hồi

- **Tạo lúc** 2026-12-18 22:40 (UTC+07:00)
- **Ảnh hưởng đến** đọc «bản cập nhật chờ đăng» của [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md), so sánh hai mốc (P-A08), mọi chỗ sắp revision sau khi dựng lại hay nhập gói.
- **Bản sửa của** Không có. Tách từ Chặn B5 của PR #332 (P-M24, dừng vá vòng 3) theo quyết định TL 18/12.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A15](P-A15-bo-tep-v2-chup-va-doc.md), [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md), [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md) đã gộp); **Mở khóa** ca B5 của P-M24

## Mục lục đọc

**3 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A38`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 100–200 | 100–200 | 378 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/payload.rs` | dòng 1–257 | 1–257 | 817 |
| 3 | `docs/phieu/P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md` | Bất biến | 26–36 | 369 |

## Mục tiêu

Doc có hai revision liên tiếp r1 rồi r2 (UUID của r2 xếp trước r1). Sao lưu Toàn Thư viện rồi phục hồi: mọi phép đọc sắp revision theo thứ tự ghi trả r1 trước r2, như ở kho gốc. Hiện dựng lại gán rowid theo thứ tự bản ghi trong gói nên thứ tự đảo (B5 của #332).

## Bất biến

1. Thứ tự ghi của revision trong một Doc là dữ liệu của gói, không suy từ UUID hay rowid: gói mang khóa thứ tự (ví dụ số thứ tự ghi hoặc `created_utc_ms` cùng số phá hòa) đủ để dựng lại đúng thứ tự.
2. Dựng lại (P-A17) và nhập (P-A25) ghi revision theo khóa đó, nên rowid và mọi `ORDER BY` hiện có cho cùng thứ tự với kho gốc.
3. Gói cũ thiếu khóa thứ tự: dựng theo thứ tự đọc hiện tại và ghi chẩn đoán, không thất bại.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phục hồi | r1 trước r2 |
| 2 | Ca ở Mục tiêu, nhập gói Truyện vào kho khác | r1 trước r2 |
| 3 | Ba revision cùng `created_utc_ms` | thứ tự như kho gốc |
| 4 | Gói v2 cũ không có khóa thứ tự | đọc được, có chẩn đoán |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/`, `rebuild/`, `import/` và bộ thử; N4 chỉ phần đọc khóa thứ tự nếu cần (ghi lý do).

## Hợp đồng

Không đổi lệnh. Giữ `format_version = 2`; trường mới thêm vào bản ghi revision của phần lõi gói.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Ghi và dùng khóa thứ tự
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bốn ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Ca B5 của PR #332 chạy lại trên mã M9 đã gộp: đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec M9 (P-M36); đổi cách sắp ở các mô-đun.

## Bàn giao
