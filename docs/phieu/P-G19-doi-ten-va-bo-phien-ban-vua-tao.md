# P-G19 · Phiên bản đổi tên được, tạo nhầm thì hoàn tác được (lõi và lệnh)

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** Phiên bản.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-104; đặc tả 09 dòng 1251 «Tên phiên bản dùng để đọc và đổi được».

- **Làn** C · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F46](P-F46-cot-phien-ban-luot-hai.md)

## Mục lục đọc

**4 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G19`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/create.rs` | dòng 1–183 | 1–183 | 600 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 1–120 | 1–120 | 464 |
| 3 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 1–75 | 1–75 | 460 |
| 4 | `src-tauri/src/version.rs` | dòng 1–101 | 1–101 | 319 |

## Mục tiêu

Đặt tên «Bản gửi thi» cho v1, sửa «Sửa đoạn kêt» thành «Sửa đoạn kết». Bấm nhầm «Tạo phiên bản…» thì Hoàn tác: v3 biến mất, đang viết lại ở v2. Nay tên chỉ gõ được một lần lúc tạo, v1 không bao giờ có tên, v3 nhầm nằm đó mãi.

## Bất biến

1. Đổi tên không đổi chữ, mốc, bản chính, thứ tự hay giờ của phiên bản.
2. Hoàn tác tạo chỉ chạy khi phiên bản đó **chưa có chữ nào được ghi** và chưa gì khác trỏ tới; trả đúng bản đang viết và cách chọn bản chính trước đó.
3. Số phiên bản đã dùng không được cấp lại cho phiên bản khác khi còn dấu vết ở lần đăng, gói, bản dịch.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Tên trống, toàn khoảng trắng; tên dài quá mức | bỏ tên, về «v1»; `input.invalid` |
| 3 | Đổi tên khi nơi khác vừa đổi | so tên đã thấy, khác thì `conflict.stale`; áp lại cùng tên là thành công |
| 4 | Hoàn tác tạo sau khi đã gõ, đã đặt làm bản chính, đã đăng, đã có bản dịch | `conflict.state`, nêu lý do |
| 5 | Hoàn tác tạo khi Chương đang mở để viết | quyền sửa và con trỏ về bản cũ, không mất chữ đang chờ lưu |
| 6 | Gửi lại cùng `op_id` | một kết quả |
| 7 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | tên đi theo |
| 8 | Kho chỉ đọc | `vault.read_only` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/` và bộ thử; tệp adapter của lệnh `ver_*` ở `src-tauri/src/`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh `ver_rename`, `ver_create_undo`, phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration: `doc_versions.label` đã có.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** kê mọi bảng có thể trỏ một phiên bản và cách ca 4 nhận ra.
- Lưu trữ phiên bản không thuộc bản đầu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** xóa phiên bản đã có chữ.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 5 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút trên màn (P-F46).

## Bàn giao

Điền trước khi mở PR.
