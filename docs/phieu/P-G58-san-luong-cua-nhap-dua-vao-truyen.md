# P-G58 · Đưa nháp vào Truyện thì Sản lượng của Truyện có cả chữ đã gõ ở nháp

- **Tạo lúc** 2026-12-31 08:50 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 8:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0813-muc-tieu-hanh-trinh.md), MD-248. Đặc tả 09 dòng 315, 1153. TL sửa 31/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0930.md).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G20](P-G20-phien-dang-viet-va-phien-gan-nhat.md) đã gộp #1474); **Mở khóa** —

## Mục lục đọc

**1 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G58`; không mở cả tệp. Đọc đủ 1/1 mục trước khi sửa, ghi "Đã đọc 1/1" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 225–420 | 225–420 | 768 |

## Mục tiêu

Viết ba tối ở nháp rời, được 2.010 tiếng, rồi tạo Truyện và đưa nháp vào Quyển 1. Sản lượng của Truyện ghi 2.010, bằng Quyển 1. Nay Truyện ghi 0, Quyển ghi 2.010.

## Bất biến

1. Tổng của «Tất cả» không đổi vì lượt đưa vào; không chữ nào đếm hai lần.
2. Số của một Truyện không bao giờ nhỏ hơn số của một Quyển trong nó. App chưa có lượt dời bài giữa hai Truyện; phiếu nào thêm lượt đó thì tự lo luật này.
3. Hàng phiên vẫn ghi nơi viết **lúc đó**.
4. Không ghi lại nhật ký đã có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | Truyện 2.010, Quyển 2.010, «Bản thảo độc lập» 0, «Tất cả» 2.010 |
| 2 | Đưa vào rồi viết tiếp 500 tiếng | Truyện 2.510 |
| 3 | Hoàn tác lượt đưa vào | về như trước |
| 4 | Danh sách Phiên của Truyện | có phiên ở nháp, ghi «lúc còn là bản thảo độc lập» |
| 5 | Nháp thành Chương; Chương vào Lưu trữ; xóa vĩnh viễn | theo Truyện; vẫn tính; theo luật sẵn có |
| 7 | Mục tiêu viết của Truyện | như nay, không tính ngược |
| 8 | Sao lưu, phục hồi có nhật ký | số như cũ |
| 9 | Nhật ký ba năm | số câu SQL không theo số phiên; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` và bộ thử; mô tả lệnh đọc Sản lượng và Phiên ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); `app/src/lib/features/journey/` (một câu ở ca 4), `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- Nhận ra bài gõ lúc còn là nháp độc lập mà nay thuộc Truyện bằng ID của Doc, đọc theo đúng cách `output.rs` đang đọc bảng của N2 (N2 chưa có hàm trả mọi bài của một Truyện); không thêm hàm ở N2.
- P-A52 dòng 70 chỉ nêu nửa sau của 09 dòng 1153: thêm một dòng trỏ sang phiếu này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** dời giữa hai Truyện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Bộ thử của P-M95, P-G20 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tính mục tiêu.

## Bàn giao

Điền trước khi mở PR.
