# P-K17 · Sao lưu và Lấy bản gói với 10.000 sự kiện không chậm

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói.
- **Bản sửa của** Không có. TL viết 29/12 theo duyệt [#1198](https://github.com/nguyenvanhoang0/Lilikan/pull/1198), ba mục Nên sửa. Chụp chạy ở **mọi** lượt sao lưu. TL sửa 30/12 theo mô phỏng [#1421](https://github.com/nguyenvanhoang0/Lilikan/pull/1421).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1421 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-M99](P-M99-codec-goi-lich.md) đã gộp #1198); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K17`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M99-codec-goi-lich.md` | dòng 30–80 | 30–80 | 1.001 |
| 2 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 1–120 | 1–120 | 846 |
| 3 | `docs/phat-trien/sqlite/workspace/m05_cal/0001_khoi_tao.sql` | dòng 153–290 | 153–290 | 836 |
| 4 | `crates/lilikan-core/src/modules/m05_cal/package/capture.rs` | dòng 79–90 | 79–90 | 38 |
| 5 | `crates/lilikan-core/src/modules/m05_cal/package/load.rs` | dòng 366–392 | 366–392 | 101 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/package/load.rs` | dòng 500–528 | 500–528 | 100 |

## Mục tiêu

Truyện có 10.000 sự kiện đều có đầu và cuối: chụp gói dưới 1 giây trên máy đo (nay 10 giây), Lấy bản gói cả 10.000 dưới 6 giây (nay 39 giây).

## Bất biến

1. Gói ra giống từng byte trước và sau; kết quả nhập giống nhau.
2. Không migration; dùng chỉ mục sẵn có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Chụp 2.000, 4.000, 10.000 sự kiện có đủ hai mốc | tăng gần tuyến tính; 10.000 dưới 1 giây |
| 2 | Lấy bản gói 10.000 sự kiện | dưới 6 giây |
| 3 | 10.000 sự kiện không có mốc | không chậm hơn nay |
| 4 | Gói đã bỏ mốc gốc, chọn Lấy Truyện | mốc gốc ở máy bị bỏ (nhánh này chưa có ca) |
| 5 | Mốc mồ côi, cặp thứ tự ở cả hai phía | như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/package/` và bộ thử, `crates/lilikan-core/tests/calendar_package*`.

## Hợp đồng

- `capture.rs`: tách phép tìm mốc mồ côi thành hai `NOT EXISTS`, một cho `start_point_id`, một cho `end_point_id` (người duyệt đã thử: 10,0 xuống 0,9 giây).
- `load.rs`: thêm `line_id` vào câu xóa mốc, `placement_code='confirmed'` vào **cả** câu tìm lẫn câu xóa chỗ đặt (câu xóa thiếu điều kiện này vẫn quét cả ngữ cảnh cho từng sự kiện), tách câu tìm cặp thứ tự theo từng phía, không trả trùng khi hai phía là một. Chưa ai thử: đo từng bước, nêu số ở Bàn giao.
- Ca từ chối dữ liệu lạ lặp qua cả `COLUMNS`.
- CI kiểm **kế hoạch truy vấn** của năm câu (dùng đúng chỉ mục), không kiểm số giây; số giây đo trước, sau trên cùng máy, ghi ở Bàn giao. Ca lặp `COLUMNS` đặt trong bộ thử của chính `package/`, vì hằng đó là riêng.

## Miền hỗ trợ

- Trong miền: MHT-02; 10.000 sự kiện, 3.000 cảnh.
- **Ngoài miền:** codec khác.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 có số trước và sau, cùng một máy.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi dạng gói.

## Bàn giao

Điền trước khi mở PR.
