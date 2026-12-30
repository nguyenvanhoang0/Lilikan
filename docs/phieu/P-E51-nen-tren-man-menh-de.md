# P-E51 · Ghi và xem lượt «Nền» trên màn Mệnh đề

- **Tạo lúc** 2026-12-29 03:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Mệnh đề; lệnh Mệnh đề ([P-E41](P-E41-lenh-tauri-menh-de.md)).
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 7 (TL 29/12): P-K03 chỉ có lõi, chưa phiếu nào nhận lệnh và màn. **Bản đầu**: TL kiểm lại số dòng và tên hàm trước khi chuyển `san_sang`. TL sửa theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 10. TL sửa 30/12 theo [đối chiếu mục đích 3:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0314-menh-de.md), MD-74 chờ chủ dự án: chọn «đã biết từ trước» ngay ở hộp Thêm việc.

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E42](P-E42-noi-man-menh-de.md) ([P-K03](P-K03-menh-de-bat-dau-o-nen.md) đã gộp #1274); **Mở khóa** —

## Mục lục đọc

**1 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E51`; không mở cả tệp. Đọc đủ 1/1 mục trước khi sửa, ghi "Đã đọc 1/1" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-K03-menh-de-bat-dau-o-nen.md` | dòng 25–64 | 25–64 | 611 |

## Mục tiêu

Trên kho thật, tác giả thêm lượt «Trước truyện» cho Ông Sáu ở «Lá thư ở đâu?». Cột đầu của bảng ghi «Trước truyện», ô của Ông Sáu là «Biết» dù Chương 1 chưa có lượt nào.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh Mệnh đề) và kiểu Req, Res của `m06_prop/`; `app/src/lib/features/propositions/`, `app/src/lib/bridge/`, `app/tests/`; tệp sinh bằng `gen_ts.py` và `cargo test`; tệp nợ hình của phiếu. Thêm đúng một lệnh `prop_start_set` (hàm có ở P-K03) vào `lenh_nen_v0.toml`; không sửa luật ở lõi.

## Hợp đồng

- `prop_create`, `prop_turn_create`, `prop_turn_update` nhận chỗ «Nền» theo kiểu của P-K03; `prop_table_get` trả cột Nền.
- Bộ chọn cảnh của lượt có mục «Trước truyện» ở đầu danh sách, trên mọi Chương. Bộ chọn chỗ đóng thì không có mục này.
- Ô «Cảnh bắt đầu» của hộp Thêm mệnh đề có lựa chọn «Trước truyện».
- Lượt Nền chỉ ghi được khi chính mệnh đề bắt đầu ở Nền. Mệnh đề chưa bắt đầu ở đó mà chọn «Trước truyện» thì hỏi «Chuyển điểm bắt đầu về trước truyện?»; đồng ý thì gọi `prop_start_set` rồi ghi lượt.
- Cột Nền đứng đầu bảng, có nhãn chữ; cuộn ngang thì trôi như cột lượt, chỉ cột tên dính.
- Bản sao chưa vẽ mục này: ghi «Chỗ lệch bản sao».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhiều mốc trước truyện; giờ của Nền.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu qua lệnh thật, bằng chuột và chỉ bằng bàn phím; mở lại app vẫn còn.
- [ ] Thêm Chương mới lên đầu Truyện: cột «Trước truyện» vẫn đầu bảng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Luật ở lõi ([P-K03](P-K03-menh-de-bat-dau-o-nen.md)); đóng mệnh đề tại Nền.

## Bàn giao

Điền trước khi mở PR.
