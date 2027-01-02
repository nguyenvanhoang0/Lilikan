# P-F60 · Dịch cả Truyện: thấy Chương nào đã dịch, cần rà; tra và ghi thuật ngữ ngay chỗ đang dịch

- **Tạo lúc** 2026-12-30 09:37 (UTC+07:00)
- **Ảnh hưởng đến** Trang Truyện, Đối chiếu bản dịch, Thuật ngữ.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 9:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0914-ban-dich.md), MD-129, MD-130. Năm lệnh thuật ngữ có sẵn. TL sửa 30/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1030.md). TL sửa 31/12 theo [đối chiếu giao diện 1:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0112-doi-chieu.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 10:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1021-ban-dich.md), MD-254, MD-258. TL sửa 1/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0230.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md). [đối chiếu mục đích 2/1 13:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1312-ban-dich.md), MD-433. TL sửa 2/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1430.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F59](P-F59-noi-ra-ban-dich.md) ([P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) đã gộp #1294) ([P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) đã gộp #1413) ([P-F76](P-F76-thuat-ngu-danh-sach-va-trang-doc.md) đã gộp #1788); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F60`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/structure/ChapterRows.svelte` | dòng 1–120 | 1–120 | 570 |
| 2 | `docs/thiet-ke/van-ban/A28-Thuat-ngu-ban-dich.md` | dòng 114–130 | 114–130 | 266 |
| 3 | `docs/phieu/P-E12-thuat-ngu-ban-dich.md` | dòng 24–60 | 24–60 | 467 |
| 4 | `docs/hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md` | dòng 204–212 | 204–212 | 309 |

## Mục tiêu

Đổi tên một nhân vật ở bản gốc, chạm 12 trong 40 Chương: trang Truyện có cột «EN» chỉ đúng 12 Chương cần rà, bấm là mở hai khung. Đang dịch tới «mạn đò», bôi chữ, chuột phải: thấy «gunwale» đã dùng ở Chương trước, bấm là chèn; chưa có thì ghi luôn, không rời câu đang dịch.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bật «Bản dịch song song»; Truyện có bản dịch | cột mã ngôn ngữ ở trang Truyện, trang Quyển: «—», «Trống», «Chưa rà», «Đã rà», «Đã rà · đã sửa sau đó» (`translation_changed`), «Cần rà», «Chưa có nguồn» (`unsourced`); đọc bằng một lượt của P-G25 |
| 2 | Nhiều ngôn ngữ | một cột cho mỗi ngôn ngữ đang có, quá hai thì chọn ở ô «Bản dịch» |
| 3 | Lọc «Cần rà», «Chưa dịch» (gồm cả bản còn trống); bấm một ô | đúng Chương; mở hai khung ở bản dịch đó, chưa có thì mở hộp tạo |
| 3b | Bấm ô «Chưa có nguồn» | mở bản dịch một mình, có «Bỏ đánh dấu bản dịch» (`tr_source_clear`) để đưa về bản thảo rồi đánh dấu lại |
| 4 | Công cụ tắt, hay chưa có bản dịch nào | không có cột; công cụ tắt mà có bản dịch thì theo ca F của [P-F58](P-F58-noi-mo-va-tao-ban-dich.md) |
| 5 | Bôi chữ ở **bản gốc**, chuột phải hoặc thanh nổi | đã có thuật ngữ: hiện cách dịch, ghi chú và «Chèn vào bản dịch» tại con trỏ của khung dịch; chưa có: «Thêm vào thuật ngữ…» với ô Gốc điền sẵn; thêm xong thì cách dịch hiện ngay để chèn |
| 6 | Chữ khớp nhiều thuật ngữ; khác hoa thường | liệt kê hết; theo luật khớp của lõi |
| 7 | Không khung dịch nào đang mở; khung dịch chỉ đọc | có Sao chép, không có Chèn |
| 8 | Chèn rồi Ctrl+Z | hoàn tác đúng một bước |
| 8b | Đổi Đích của một thuật ngữ đã duyệt từ «Heart Sword» sang tên khác | thông báo và trang đọc có «Tìm «Heart Sword» trong bản dịch EN», mở Tìm kiếm đã điền tên cũ; không tự thay chữ (cần ca 10b của P-G25) |
| 8c | Đổi tên hồ sơ «Ông Sáu» thành «Ông Tám» rồi bôi «Ông Tám» ở bản gốc | khớp cả thuật ngữ đang gắn với hồ sơ đó dù Gốc còn ghi tên cũ, kèm lời nhắc của [P-K53](P-K53-thuat-ngu-di-cung-ho-so.md) |
| 9 | 1.000 Chương | trang Truyện mở không chậm hơn nay quá 100 ms |

## Phạm vi sửa

`app/src/lib/features/translation/`, `app/src/lib/features/library/`, `app/src/lib/features/structure/` (một cột), chỗ chung của thanh nổi và menu chuột phải ở `app/src/lib/editor/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust. Thêm `app/src/lib/features/translation-terms/`.

## Hợp đồng

- Trang Truyện không import mô-đun bản dịch: cột đăng ký qua sổ màn như các tab.
- Theo câu 44 (đã chốt): dùng hộp Thêm của P-F76, nút chính «Thêm và duyệt»; tên gốc đã có cách dịch được duyệt thì theo ca 6b2 của phiếu đó.
- Chương có hai bản cùng ngôn ngữ: ô hiện trạng thái cần chú ý nhất (thiếu bản nguồn, chưa có nguồn, cần rà, chưa rà, trống, đã rà) kèm «2 bản», bấm thì chọn bản. Có nhãn và bộ lọc «Thiếu bản nguồn».
- **Khớp thuật ngữ ở giao diện** từ `tr_term_list`: cả cụm, bỏ khoảng trắng hai đầu, không phân biệt hoa thường, có phân biệt dấu. Đã duyệt đứng trước; Đề xuất có nhãn và chèn được; Từ chối hiện mờ, không chèn. `lang.term` tắt thì ẩn cả mục.
- Nhiều khung dịch cùng mở: tra và chèn theo khung dịch đang giữ quyền sửa; không khung nào giữ thì lấy khung dịch dùng gần nhất để tra, chỉ có Sao chép.
- Bản dịch chưa rà lần nào: cột ghi «Chưa rà», bản chưa có chữ ghi «Trống» (`has_text` của P-G25). Đầu khung vẫn ghi «Khớp với VI v2» theo chốt 28/12: ở đó tác giả đang nhìn thấy bản dịch, còn ở danh sách thì câu ấy đọc như đã xong.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** tạo bản dịch cho cả Truyện một lượt; tự gợi ý thuật ngữ khi gõ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi bố cục Thuật ngữ (chỉ thêm một dòng ở trang đọc cho ca 8b).

## Bàn giao

Điền trước khi mở PR.
