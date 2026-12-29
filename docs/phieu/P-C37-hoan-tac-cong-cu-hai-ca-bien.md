# P-C37 · Hoàn tác đổi công cụ: không bị chặn oan, không đè lượt đặt mức ở giữa

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** [P-E04](P-E04-noi-bo-cong-cu.md).
- **Bản sửa của** Không có. TL viết 29/12 theo hai mục Nên sửa của duyệt [#1157](https://github.com/nguyenvanhoang0/Lilikan/pull/1157).

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C25](P-C25-doi-cong-cu-xem-truoc-hoan-tac.md) đã gộp #1185); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C37`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tools.rs` | dòng 225–285 | 225–285 | 220 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tool_history.rs` | dòng 225–280 | 225–280 | 197 |

## Mục tiêu

Quyển bật riêng Quan hệ, rồi bật Hành trình viết; Truyện đổi sang Viết tự do. Hoàn tác Hành trình viết ở Quyển phải được: Wiki đã thiếu từ trước và lượt này không chạm tới nó. Nay lõi trả `conflict.state`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | hoàn tác được, chỉ đổi dòng của Hành trình viết |
| 2 | Hoàn tác làm **thêm** một mô-đun thiếu gốc | vẫn `conflict.state` |
| 3 | Bộ có mục tự chỉnh `wiki.relx`; đặt lại Quan hệ; `cfg_module_set` Quan hệ về Cơ bản; hoàn tác lượt đặt lại | `conflict.state`, mức vừa đặt còn |
| 4 | Như ca 3 nhưng đặt một mô-đun khác | hoàn tác được |
| 5 | Gửi lại lượt hoàn tác đã xong | thành công, không ghi thêm |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` (`tools.rs`, `tool_history.rs`) và bộ thử. Không đổi hợp đồng, không migration.

## Hợp đồng

- Kiểm mô-đun gốc khi hoàn tác: chấp nhận gốc **đã thiếu ở hiện trạng**, không chỉ ở `turn.open_roots`.
- Lượt có `turn.kit`: chủ của các khóa tự chỉnh khác nhau giữa bộ cũ và bộ mới cũng tính là đã chạm.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** chặn Quyển thiếu mô-đun gốc (TL chốt 29/12: không chặn, chỉ nêu).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Năm ca đạt; ca 1, 3 đỏ trước khi sửa. 22 ca của P-C25 giữ nguyên kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
