# P-G66 · Lõi: mất điện lúc thay chỉ mục vẫn tìm đủ chữ; sửa đáp án không đổi thứ tự; hai chỗ còn coi «Hòa», «Hoà» là khác nhau

- **Tạo lúc** 2026-12-31 11:50 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, Mệnh đề, Wiki, Quan hệ.
- **Bản sửa của** Không có. Câu người làm để lại ở [#1595](https://github.com/nguyenvanhoang0/Lilikan/pull/1595) (P-G16, câu 2, 3), [#1576](https://github.com/nguyenvanhoang0/Lilikan/pull/1576) (P-E41, câu 6), [#1607](https://github.com/nguyenvanhoang0/Lilikan/pull/1607) (P-E36, câu 1); TL gom một phiếu để chỉ chạy CI một lần. TL sửa 31/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1230.md). Duyệt [#1607](https://github.com/nguyenvanhoang0/Lilikan/pull/1607) (P-E36). TL sửa 31/12 theo [kiểm định mã nguồn 17:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1748.md). TL sửa 31/12 theo [kiểm định mã nguồn 19:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1948.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N5) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E41](P-E41-lenh-tauri-menh-de.md) đã gộp #1576) ([P-E36](P-E36-lenh-tauri-quan-he.md) đã gộp #1607) ([P-G16](P-G16-tim-ra-ten-chuong-va-hai-cach-dat-dau.md) đã gộp #1595); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G66`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | dòng 1–120 | 1–120 | 412 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 340–430 | 340–430 | 415 |

## Mục tiêu

Nhập một gói có 40 Chương, máy mất điện đúng lúc app vừa thay tệp chỉ mục. Mở lại, tìm một từ chỉ có trong Chương vừa nhập: ra kết quả, hoặc app báo đang dựng lại chỉ mục rồi ra. Không bao giờ báo đã đủ mà thiếu chữ.

## Bất biến

1. Chỉ mục nói «đã đủ» thì mọi Doc hiện hành ở Workspace đều có trong chỉ mục.
2. Sửa chữ một đáp án không đổi thứ tự, không đổi đáp án nào là đáp án cuối.
3. Không đổi chữ nào của tác giả.

## Bảng ca

| # | Tình huống | Ngắt ở đâu | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: sau khi thay, tệp chỉ mục **cũ** quay lại (ổ mất lượt đổi tên) | ngay sau lượt đổi tên | lần mở sau nhận ra chỉ mục cũ hơn Workspace, làm lại đúng phần thiếu. Tệp cũ khác phiên bản bộ phân tích, khác bộ nguồn, hoặc quá 90 ngày sự kiện thì dựng lại từ đầu, không báo đã đủ |
| 2 | Như ca 1 mà tệp chỉ mục không còn; tệp tạm còn lại | trước và sau lượt đổi tên | dựng lại từ đầu; dọn tệp tạm |
| 3 | Không có ngắt nào | — | mở kho không chậm hơn, không dựng lại thừa |
| 4 | Mệnh đề có ba đáp án, sửa chữ đáp án thứ nhất; sửa hai lần; sao lưu rồi phục hồi | — | vẫn đứng thứ nhất |
| 5 | Mệnh đề đã bị xáo thứ tự từ trước | — | giữ thứ tự đang thấy, không tự xếp lại |
| 6 | Tìm «Hòa» khi mệnh đề, hồ sơ Wiki ghi «Hoà» và ngược lại | — | cờ khớp đúng dấu là có, như ở Tìm kiếm |
| 7 | Nhập gói vào kho đã có đối tượng trùng ID nên gói được đổi ID; trong gói có quan hệ bị lượt gộp hồ sơ cất đi | — | quan hệ đó vẫn được nhận ra là do lượt gộp cất; hoàn tác gộp trả lại đúng |
| 8 | Ca đếm số câu SQL của `rel_list`, `rel_removed_list` (`m03_rel/tests/direct/commands.rs`) so 0 với 0: móc đếm gắn ở một kết nối, lệnh đọc ở kết nối khác | — | đếm trên đúng kết nối đang đọc, kiểm số lớn hơn 0; thêm một câu đọc cho mỗi quan hệ thì ca đỏ |
| 9 | `wiki_review_next` hỏi kèm một hồ sơ, Truyện 1.000 Chương, mỗi Chương 3.000 tiếng | — | lọc trước các Chương có chứa một tên của hồ sơ đó rồi mới dò kỹ; dưới 200 ms ở bản phát hành, ghi số đo. Kết quả như cũ. Nay giải nén và dò mọi tên ở mọi Chương |
| 10 | `lib_shelf_list` ở kho 500 Truyện, mỗi Truyện 200 Chương; gọi từ ô chọn Truyện, trang Lưu trữ, màn xuất, nhập gói | — | chỉ trang Kệ mới xin số Quyển, số Chương và lần sửa cuối; nơi khác không phải chờ tính. Một trang ở Kệ dưới 100 ms, «Sửa gần nhất» dưới 200 ms, ghi số đo. Nay khoảng 70 ms và 0,9 giây, tính cho mọi nơi gọi |
| 11 | Số Chương ở Kệ, trang Truyện, Ý tưởng, màn nhập gói | — | cùng một đoạn SQL ở N2; một ca so cả bốn nơi. Nay bốn câu chép nhau |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/`, `crates/lilikan-core/src/foundation/n5_search/`, `crates/lilikan-core/src/modules/m06_prop/` (thứ tự đáp án, `reader.rs`), `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs`, `candidates.rs` (ca 9), `crates/lilikan-core/src/modules/m03_rel/` (phần gói) và bộ thử. `crates/lilikan-core/src/foundation/n2_library/` (`story.rs`, `chapter.rs`), `n1_vault/import/items.rs`, `crates/lilikan-core/src/modules/m01_idea/use_targets.rs` (ca 10, 11); mô tả `lib_shelf_list` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một trường không bắt buộc, phiếu cho phép), `app/src/lib/features/library/` (chỗ gọi), `app/src/lib/bridge/`; tệp sinh. Không migration, không lệnh mới, không đổi hình.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 1: so dấu nguồn của chỉ mục với Workspace, không tin riêng lượt đổi tên; thử bằng cách đặt lại tệp cũ sau khi thay.
- Ca 4, 5: phiên bản mới của đáp án chép `created_utc_ms` của phiên bản liền trước (`revise_answer`), câu đọc giữ nguyên. Không xếp theo phiên bản đầu, vì sẽ xếp lại mệnh đề cũ, trái ca 5.
- Ca 7 chạy trước trên mã nay: đã đúng thì chỉ thêm ca thử.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** ổ đĩa hỏng trả dữ liệu sai; tệp chỉ mục bị sửa tay.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Cho tác giả kéo xếp lại đáp án.

## Bàn giao

Điền trước khi mở PR.
