# P-A85 · Cần xử lý ẩn tên của việc loại lạ; bản mới nhất không lùi về chữ cũ

- **Tạo lúc** 2026-12-29 08:15 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý; nhãn tiến độ và ngày sửa của Chương.
- **Bản sửa của** Không có. Hai mục Nên sửa còn lại của duyệt PR #915 và #865, TL đối chiếu mã trên `main` 29/12; chủ dự án đồng ý 29/12 08:09. TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 3.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md), [P-A69](P-A69-doc-nhan-moi-chuong-mot-luot.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A85`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 118–205 | 118–205 | 316 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/tests/review_commands.rs` | dòng 285–335 | 285–335 | 131 |
| 3 | `crates/lilikan-core/src/foundation/n4_versions/latest.rs` | dòng 1–61 | 1–61 | 281 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/retention.rs` | dòng 55–150 | 55–150 | 268 |

## Mục tiêu

Chương 12 lưu lần cuối với 2.400 tiếng. Sau khi lượt dọn lịch sử chạy, ngày sửa và số tiếng của Chương vẫn theo đúng chữ đang có, không lùi về một bản cũ 1.900 tiếng.

## Bất biến

1. «Lần ghi gần nhất» của một bản luôn có cùng nội dung với đầu của bản đó.
2. Việc có mã loại mà bản app này không biết thì tên đích để trống ở **mọi** đường đọc (Bất biến 5 của P-A72).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Lưu tay A, tự lưu B, khôi phục B (không đổi gì), đặt v1 làm bản chính, tạo v2 và viết ở v2, rồi dọn lịch sử | lần ghi gần nhất của v1 có nội dung B |
| 2 | Như ca 1, chưa dọn | như nay |
| 3 | Bản chưa từng có lần ghi nào (Chương trắng, v2 mới tạo) | như nay |
| 4 | Việc loại lạ trỏ một cảnh, một Truyện, một hồ sơ; đọc danh sách | tên đích trống ở cả ba |
| 5 | Việc loại đã biết | tên như nay |
| 6 | Như ca 1 nhưng A cũng là tự lưu, lượt dọn bỏ cả A lẫn B | trả đầu của v1, có nội dung B; ngày sửa và số tiếng còn |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/latest.rs` (và `retention.rs` nếu cần), `n2_library/review_commands.rs`, bộ thử của hai phần. Không migration, không đổi lệnh.

## Hợp đồng

- Không còn lần ghi nào cùng nội dung với đầu thì trả **chính đầu đó**, không trả lần ghi cũ khác nội dung. Không còn lần ghi nào cả: đầu có `save_kind = 'restore'` thì trả đầu; bản trắng và bản mới tạo thì như nay.
- Loại đã biết đọc từ mục `[review_item]` của `danh_muc_ma.toml` bằng `include_str!`, như `m01_idea/mod.rs` đang làm; chưa có mã sinh cho loại việc, không chép tay danh sách thứ hai.
- `prune_history` hiện chưa có chỗ gọi trong app: phiếu này không nối nó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện 3.000 Chương.
- **Ngoài miền:** đổi luật giữ lịch sử.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 4 đỏ trước khi sửa.
- [ ] Số câu SQL của `latest_main_writes` và của danh sách Cần xử lý không tăng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; nối lượt dọn lịch sử.

## Bàn giao

Điền trước khi mở PR.
