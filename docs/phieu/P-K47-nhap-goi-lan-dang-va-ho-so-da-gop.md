# P-K47 · Nhập gói: lần đăng của Chương hai máy khác chữ, và hồ sơ chọn Giữ không bị gộp

- **Tạo lúc** 2027-01-02 08:39 (UTC+07:00)
- **Ảnh hưởng đến** Nhập gói, Tiến độ đăng, hồ sơ Wiki.
- **Bản sửa của** Không có. [kiểm định mã nguồn 2/1 7:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0748.md), mục 1; câu cho TL ở báo cáo duyệt [#1903](https://github.com/nguyenvanhoang0/Lilikan/pull/1903). TL sửa 2/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0930.md). Hàng 9 từ báo cáo duyệt [#1914](https://github.com/nguyenvanhoang0/Lilikan/pull/1914). TL sửa 2/1 theo mô phỏng [#1976](https://github.com/nguyenvanhoang0/Lilikan/pull/1976), [#1979](https://github.com/nguyenvanhoang0/Lilikan/pull/1979).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1979 đã duyệt 2/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md) ([P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) đã gộp #1903) ([P-A86](P-A86-lay-ban-goi-mang-neo-theo.md) đã gộp #1914); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K47`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 780–860 | 780–860 | 220 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/codec/load.rs` | dòng 1–243 | 1–243 | 775 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 269–411 | 269–411 | 457 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 112–129 | 112–129 | 67 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/package/incoming.rs` | dòng 58–144 | 58–144 | 318 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/placed.rs` | dòng 114–160 | 114–160 | 108 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/package/copies.rs` | dòng 1–165 | 1–165 | 658 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 175–247 | 175–247 | 186 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 292–329 | 292–329 | 143 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 308–384 | 308–384 | 256 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 544–673 | 544–673 | 521 |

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
| 3b | Lần đăng R2 thay cho R1 mà R1 phải bỏ qua (bài của R1 đã xóa hẳn) | — | bỏ cả R1 và mọi lần đăng nối sau nó, kể ở kết quả; không nối R2 thành gốc mới |
| 4 | Lần đăng nhiều Chương, chỉ một Chương khác chữ | — | đủ mọi mốc, đúng thứ tự |
| 5 | Ca hai ở Mục tiêu; nhập lại cùng gói | — | Hạnh giữ như ở máy; hồ sơ mới của gói vào kho, **không** dựng chuyển hướng hay lượt gộp của Hạnh; kết quả kể Hạnh ở `leftover_items`, lý do `conflict.state` như mục khác (câu riêng nêu cả hai tên để phiếu màn sau). Nhập lại: không khóa, không báo hồ sơ mới khác. Hạnh không bị sửa ở máy nhà cũng theo luật này. Trường của hồ sơ thứ ba đã trỏ sang hồ sơ mới thì đi theo lựa chọn của chính hồ sơ thứ ba |
| 6 | Ngược lại: máy nhà đã gộp Hạnh, gói còn Hạnh riêng; Giữ | — | vẫn đã gộp; theo Bất biến 6 của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) |
| 7 | Hai máy khác nhau về việc Hạnh đã gộp hay chưa, chọn Nhận Hạnh | — | Nhận bị khóa, lý do `merge_state`, kho không đổi, như nay (P-M88 ca 8) |
| 8 | Gói cũ; gửi lại cùng `op_id`; Sao chép Truyện | — | như nay |
| 9 | [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md): tác giả gắn lại cảnh giữa hai lô nhập, rồi chạy nốt và xóa chữ đó | — | mã đã đúng, thiếu ca thử: phần cảnh theo lần gắn mới, mở đúng một việc. Bỏ `Rebound::refresh` thì ca phải đỏ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/` (`codec.rs`, `codec/`), `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs`, `crates/lilikan-core/src/modules/m02_wiki/package/`, `crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử, gồm `crates/lilikan-core/tests/`, `crates/lilikan-core/src/modules/m04_tl/tests/exchange/` (ca 9); tệp sinh. Không migration, không lệnh mới, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Nạp mốc bằng **hàm chung của [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md)** (ca 7b, kèm dấu «chỉ để tham chiếu»), không viết hàm thứ hai.
- `reference_revisions` của P-G90 chỉ đọc khóa phẳng: cho nhận đường dẫn mảng `revisions[].revision_id`, cùng quy ước `[]` với `reference_targets`; lượt nhập lại tìm mốc đã nạp bằng `find_references`.
- Nơi đăng mới có bản ghi con phải bỏ: cài `may_skip_child` ở `PubPackageCodec` cho cả lần đăng lẫn dấu «Sẵn sàng», không thì nổ `internal.bug`. Cài `item_title` để kết quả có tên nơi đăng.
- Ca 3b: `m09_pub/codec/load.rs` tự kiểm mốc có trong kho **trước** `ordered()`, bỏ R1 rồi bỏ lan theo `replaces_publication_id`; `n1_vault` không biết về chuỗi này.
- Ca 9 đặt ở `m04_tl/tests/exchange/kept_doc/taken.rs`.
- Ca 5: dựng lại bằng ca đỏ trước; người duyệt #1903 thấy lỗi này có cả khi trả `copies.rs` về luật cũ.
- Kết quả kể ở `leftover_items` của [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md): chỉ thêm bản ghi bỏ qua vì **chưa nạp được hay phải giữ riêng**. `skip_record` nhận thêm dấu «kể ở kết quả»: lượt gộp đã có ở máy, danh mục không đổi, thứ tự đã gỡ cũng gọi hàm đó mà không được kể. Lý do dùng `conflict.state` sẵn có.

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
