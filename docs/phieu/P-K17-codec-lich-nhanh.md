# P-K17 · Sao lưu và Lấy bản gói với 10.000 sự kiện không chậm

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói.
- **Bản sửa của** Không có. TL viết 29/12 theo duyệt [#1198](https://github.com/nguyenvanhoang0/Lilikan/pull/1198), ba mục Nên sửa. Chụp chạy ở **mọi** lượt sao lưu. TL sửa 30/12 theo mô phỏng [#1421](https://github.com/nguyenvanhoang0/Lilikan/pull/1421).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1421 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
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

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2 có số trước và sau, cùng một máy.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1445 đã duyệt Đạt.

## Không làm

Đổi dạng gói.

## Bàn giao

Đã đọc 6/6.

**Kết quả.** Năm câu chạy theo từng mốc hay từng sự kiện nay dùng đủ cột của chỉ mục sẵn có. Không migration, không đổi dạng gói. Chưa ghi số «trước» ở bản release; cột release chỉ có số «sau».

Số giây trên cùng một máy (4 nhân, đám mây), cả lượt chụp gói và cả lượt Lấy:

| Truyện | Chụp trước → sau (debug) | Lấy trước → sau (debug) | Sau, release: chụp, Lấy |
|---|---|---|---|
| 2.000 đủ hai mốc | 1,37 → 0,21 | 3,43 → 0,70 | 0,09, 0,42 |
| 4.000 đủ hai mốc | 5,52 → 0,45 | 13,81 → 1,37 | 0,22, 0,84 |
| 10.000 đủ hai mốc | 35,03 → 1,09–1,24 | 118,83 → 3,38–3,63 | 0,46, 2,22 |
| 10.000 không mốc | 0,70 → 0,67–0,78 | 1,80 → 1,87–2,24 (*) | 0,26, 1,03 |
| 10.000 đủ hai mốc, thêm 3.000 cảnh có giờ | chưa đo → 1,89–2,04 | chưa đo → 4,97–5,44 | 0,86, 3,18 |

(*) Chênh do nhiễu: chạy xen kẽ bốn lượt với các câu Lấy cũ ra 1,81–1,95 so với 1,87–1,95.

Mục tiêu dưới 1 giây khi chụp đạt ở bản release; bản debug trên máy này là 1,1–1,2 giây.

Từng bước, Lấy 10.000 sự kiện đủ hai mốc (debug, cộng dồn):

| Bước | Giây |
|---|---|
| Chỉ tách phép tìm mốc mồ côi | 125,3 |
| Thêm `line_id` vào câu xóa mốc | 97,9 |
| Thêm `confirmed` vào câu tìm chỗ đặt | 51,7 |
| Thêm `confirmed` vào câu xóa chỗ đặt | 3,5 |

Tách câu tìm cặp thứ tự đo riêng với 9.999 cặp: 15,4 → 4,3.

**Bộ thử.** `package/tests.rs`: kế hoạch truy vấn của năm câu, mỗi cặp trả một lần, từng cột ở `COLUMNS`, mốc mồ côi. `tests/calendar_package/large.rs`: Lấy mọi sự kiện thì hai máy ra cùng gói từng byte, Lấy một sự kiện không đụng sự kiện bên cạnh, và bộ đo `#[ignore]` (lệnh ở đầu tệp). Ca 4 nằm trong `origins_follow_story_decision`.

**Kiểm.** Đủ các lệnh ở `AGENTS.md`. Máy làm chạy bằng root nên ba ca chỉ mục chỉ đọc của N5 (`p_c13_round_*`) đỏ; chạy lại bằng người dùng thường thì đạt.

**Khác trước.** Chỗ đặt mã `trial` ở máy không còn bị xóa khi Lấy bản gói. M5 chưa ghi mã này và chụp gói từ chối nó, nên hôm nay không có hàng nào như vậy; phiếu nào bắt đầu ghi `trial` cần xem lại câu xóa.

**Còn mở:** #1411 (P-G07) cũng sửa `load.rs` và `tests/calendar_package.rs` ở đoạn khác; bên gộp sau lấy `main`.

**Câu hỏi cho TL:** không có.

**Đọc ngoài mục lục:** `tests/calendar_package.rs`, `package/storage.rs`, `package.rs`, báo cáo mô phỏng #1421, báo cáo duyệt #1198.

**Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1445 đã gộp vào `main` qua PR ghép #1500. Không còn câu.
