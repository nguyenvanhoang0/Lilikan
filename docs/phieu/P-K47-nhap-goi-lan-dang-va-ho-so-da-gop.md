# P-K47 · Nhập gói: lần đăng của Chương hai máy khác chữ, và hồ sơ chọn Giữ không bị gộp

- **Tạo lúc** 2027-01-02 08:39 (UTC+07:00)
- **Ảnh hưởng đến** Nhập gói, Tiến độ đăng, hồ sơ Wiki.
- **Bản sửa của** Không có. [kiểm định mã nguồn 2/1 7:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0748.md), mục 1; câu cho TL ở báo cáo duyệt [#1903](https://github.com/nguyenvanhoang0/Lilikan/pull/1903).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md), [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K47`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m09_pub/codec/load.rs` | dòng 1–190 | 1–190 | 621 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 780–860 | 780–860 | 233 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 200–240 | 200–240 | 166 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 420–470 | 420–470 | 190 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/copies.rs` | dòng 1–120 | 1–120 | 495 |

## Mục tiêu

Sửa Chương 12 ở máy xách tay, ghi lần đăng lên «Trang A», rồi nhập gói ở máy nhà, nơi Chương 12 cũng đã sửa. Nay chữ vào kho rồi app báo không đọc được gói, lần đăng và bản dịch không vào; nhập lại cũng dừng ở đúng chỗ đó.

Máy kia gộp Hạnh vào một hồ sơ mới; máy nhà đã sửa Hạnh và chọn **Giữ**. Nay nhập xong Hạnh vẫn thành «đã gộp».

## Bất biến

1. Lượt nhập không bao giờ dừng giữa chừng vì một lần đăng trỏ tới mốc không có ở máy: hoặc mốc vào lịch sử, hoặc lần đăng được kể ở kết quả.
2. Nạp mốc của lần đăng không đổi chữ đang viết.
3. Hồ sơ chọn Giữ thì giữ cả trạng thái gộp ở máy.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu, chọn Nhận; chọn Giữ | giữa hai lô | lần đăng vào kho, trỏ đúng mốc đã đăng ở máy kia, mốc đó nằm trong lịch sử; chữ đang viết theo lựa chọn; nhập lại thì chạy nốt |
| 2 | Nơi đăng đã có ở máy nhà, Giữ hoặc Nhận; nơi đăng mới tạo ở máy kia | — | cả ba đều xong; Giữ nơi đăng thì các lần đăng mới của gói vẫn theo luật cũ của M9 |
| 3 | Dấu «Sẵn sàng» theo nơi đăng trỏ tới nhãn không được nạp | — | bỏ dấu đó, kể ở kết quả; không dừng |
| 4 | Lần đăng nhiều Chương, chỉ một Chương khác chữ | — | đủ mọi mốc, đúng thứ tự |
| 5 | Ca hai ở Mục tiêu | — | Hạnh giữ như ở máy; hồ sơ mới của gói vào kho, không nhận tên hay liên kết của Hạnh |
| 6 | Ngược lại: máy nhà đã gộp Hạnh, gói còn Hạnh riêng; Giữ; Nhận | — | vẫn đã gộp; theo Bất biến 6 của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) |
| 7 | Nhận Hạnh từ gói | — | như nay: thành đã gộp |
| 8 | Gói cũ; gửi lại cùng `op_id`; Sao chép Truyện | — | như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/codec/`, `crates/lilikan-core/src/modules/m02_wiki/package/`, `crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử, gồm `crates/lilikan-core/tests/`; tệp sinh. Không migration, không lệnh mới, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Nạp mốc bằng **hàm chung của [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md)** (ca 7b, kèm dấu «chỉ để tham chiếu»), không viết hàm thứ hai.
- Ca 5: dựng lại bằng ca đỏ trước; người duyệt #1903 thấy lỗi này có cả khi trả `copies.rs` về luật cũ.
- Kết quả kể ở `leftover_items` của [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md).

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06; hai máy, 3.000 Chương, 5 nơi đăng.
- **Ngoài miền:** trộn hai bản chữ của một Chương; sửa kho đã lỡ nhập dở trước phiếu này.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca, trên hai kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn nhập gói.

## Bàn giao

Điền trước khi mở PR.
