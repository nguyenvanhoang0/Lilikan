# P-F99 · Bấm cảnh, tên hay ý đã gắn vào chữ: mở đúng bản đang viết, không mở bản chính

- **Tạo lúc** 2027-01-01 08:55 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Wiki, Ý tưởng, Cần xử lý.
- **Bản sửa của** Không có. MD-344 ở [đối chiếu mục đích 1/1 8:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0817-phien-ban.md). Ca 12c của [P-F46](P-F46-cot-phien-ban-luot-hai.md) chỉ nói tới mở cả Chương từ mục lục, trang Truyện, Mở nhanh: giữ nguyên. TL sửa 1/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0930.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F29](P-F29-ho-so-nhac-toi-o-chuong-nao.md), [P-F67](P-F67-can-xu-ly-mo-dung-cho.md) ([P-F46](P-F46-cot-phien-ban-luot-hai.md) đã gộp #1678); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F99`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 543–593 | 543–593 | 233 |
| 2 | `app/src/lib/features/ideas/VaultUses.svelte` | dòng 140–175 | 140–175 | 137 |
| 3 | `docs/phieu/P-F46-cot-phien-ban-luot-hai.md` | dòng 40–75 | 40–75 | 858 |

## Mục tiêu

Bản chính là v1 đã gửi biên tập, tuần này viết lại ở v2. Tạo cảnh từ một đoạn mới của v2, sang Timeline bấm cảnh đó: mở v2, tới đúng đoạn, tô đúng chỗ. Nay ra v1 chỉ đọc, không có cảnh, phải bấm «Mở v2».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, Chương ngắn và Chương dài | như Mục tiêu |
| 2 | Tên đã nối ở hồ sơ («Chỗ nhắc»); nguồn trích; việc ở Cần xử lý có chỗ trong bài | như ca 1 |
| 2b | Nơi dùng của ý: ý gắn cả Chương, bản thảo; ý gắn cảnh | mở bản đang viết ở điểm Viết tiếp; tới cảnh đó. Ý không có đoạn riêng trong bài |
| 3 | Bản đang viết là bản chính | như nay |
| 4 | Chỗ gắn đã mất trong bản đang viết | mở bản đang viết ở đầu bài, kèm câu báo như nay; không lặng lẽ mở bản chính |
| 5 | Mở cả Chương từ mục lục, trang Truyện, Mở nhanh | như ca 12c của P-F46 |
| 6 | Kết quả Tìm kiếm | theo [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md), không đổi ở phiếu này |
| 7 | Chương đang mở sẵn ở một khung | tới khung đó, đúng đoạn |
| 8 | Lùi sau khi mở | về đúng màn và chỗ vừa đứng |

## Phạm vi sửa

`app/src/app/` (đường mở tài liệu), `app/src/lib/features/timeline/`, `ideas/`, `wiki-browse/`, `wiki-usage/`, `review-queue/` (chỉ lời gọi mở), `app/src/lib/i18n/vi.json`, `app/tests/`. Không Rust.

## Hợp đồng

- Dùng đường mở tới đúng vùng chữ của P-F29, không viết lối thứ hai. Một đường mở chung nhận «chỗ gắn» và tự chọn bản đang viết; không để từng màn tự ghép địa chỉ `#/studio/…`. Tìm hết lời gọi, kể ở Bàn giao lối nào đổi, lối nào giữ.
- Bản đang viết lấy theo đúng cách P-F46 xác định chỗ Viết tiếp của Chương đó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** bản dịch; mốc cũ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa, mỗi lối một ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách chọn bản chính.

## Bàn giao

Điền trước khi mở PR.
