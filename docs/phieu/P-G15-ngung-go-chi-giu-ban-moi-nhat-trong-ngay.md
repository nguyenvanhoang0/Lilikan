# P-G15 · Sao lưu lúc ngừng gõ: trong một ngày chỉ giữ bản mới nhất, bản các ngày trước còn nguyên (lõi)

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Sao lưu.
- **Bản sửa của** Không có. Câu 8 của mô phỏng [#1332](https://github.com/nguyenvanhoang0/Lilikan/pull/1332): mỗi Truyện giữ 5 bản, nên một tối nghỉ tay năm lần là mất hết bản của các ngày trước. TL chọn 30/12, chủ dự án đổi được.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md)

## Mục lục đọc

**4 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G15`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 270–330 | 270–330 | 160 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 585–650 | 585–650 | 246 |
| 3 | `docs/phieu/P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md` | dòng 30–62 | 30–62 | 890 |
| 4 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 26–42 | 26–42 | 571 |

## Mục tiêu

Ba tối liền tác giả viết, mỗi tối nghỉ tay vài lần. Sang tối thứ tư, nơi lưu vẫn có bản của cả ba tối. Theo luật dọn nay thì chỉ còn năm bản của tối thứ ba.

## Bất biến

1. Số bản tối đa như nay; không bao giờ giữ nhiều hơn.
2. Chỉ dọn bớt bản **tự động** trong cùng ngày; bản do tác giả bấm và bản trước khi nâng cấp, phục hồi giữ luật nay.
3. Bản mới công bố xong và kiểm đạt rồi mới dọn bản cũ.
4. Bản mới nhất đọc được không bao giờ bị dọn, kể cả khi đồng hồ máy lùi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | mỗi ngày trước còn ít nhất bản cuối ngày |
| 2 | Cùng ngày: hai bản tự động, một bản bấm tay | bản tự động cũ hơn bị thay; bản bấm tay còn |
| 3 | Viết qua nửa đêm | ngày tính theo lịch máy lúc chụp; hai ngày hai bản |
| 4 | Sáu ngày liền | còn năm bản gần nhất, như nay |
| 5 | Đổi múi giờ, đồng hồ lùi | theo Bất biến 4; không dọn nhầm |
| 6 | Bản cũ trong ngày đang được phục hồi, hay tệp đang bị giữ | để lại, dọn ở lượt sau |
| 7 | Gói Toàn Thư viện | theo luật giữ của P-A92, không đổi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; 17 §7.3 (một câu). Không đổi DDL, không thêm tham số.

## Hợp đồng

- «Tự động» là bản có chính sách `session_end` hoặc tạo bù; phân biệt bằng chính sách đã lưu, không thêm mã.
- Áp cho mọi lượt tự động, gồm cả lượt rời trang viết của P-B61.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** chọn số bản giữ ở Cài đặt.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, dùng đồng hồ giả; ca 1, 2 đỏ trước khi sửa.
- [ ] Bộ thử của P-B61, P-A92 đạt; chỉ đổi kỳ vọng ở ca đếm số bản trong cùng ngày, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi lúc sao lưu ([P-E97](P-E97-tu-sao-luu-khi-ngung-go.md)).

## Bàn giao

Điền trước khi mở PR.
