# P-C49 · Tìm lượt gửi lại trong sổ sự kiện bằng một hàm có chỉ mục; bộ thử đếm câu lệnh đếm thật

- **Tạo lúc** 2027-01-01 14:32 (UTC+07:00)
- **Ảnh hưởng đến** lõi. Tác giả không thấy khác, trừ kho rất lâu năm thì đổi thiết lập nhanh hơn.
- **Bản sửa của** Không có. [kiểm định mã nguồn 1/1 13:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/1348.md), mục 2; báo cáo duyệt [#1806](https://github.com/nguyenvanhoang0/Lilikan/pull/1806) (P-E62), mục Nên sửa 1. TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md). TL sửa 1/1 theo mô phỏng [#1871](https://github.com/nguyenvanhoang0/Lilikan/pull/1871). TL sửa 1/1 theo mô phỏng [#1881](https://github.com/nguyenvanhoang0/Lilikan/pull/1881). [kiểm định mã nguồn 2/1 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0548.md), mục 3. [kiểm định mã nguồn 2/1 7:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0748.md), mục 2. [kiểm định mã nguồn 2/1 13:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/1348.md), mục 3. TL sửa 2/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1330.md).

- **Làn** C · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1881 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md) đã gộp #1806); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C49`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tool_history.rs` | dòng 80–110 | 80–110 | 127 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 280–305 | 280–305 | 107 |
| 3 | `docs/phat-trien/sqlite/README.md` | dòng 1–48 | 1–48 | 805 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 51–96 | 51–96 | 124 |
| 5 | `crates/lilikan-core/src/foundation/n6_framework/configuration/setting.rs` | dòng 64–78 | 64–78 | 47 |
| 6 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 238–258 | 238–258 | 89 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 107–135 | 107–135 | 75 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/tests/direct/commands.rs` | dòng 24–41 | 24–41 | 33 |

## Mục tiêu

Kho dùng ba năm có 300.000 sự kiện: đổi một thiết lập của Truyện không phải đọc hết sổ sự kiện trong lúc giữ quyền ghi. Nay bảy câu lệnh ở sáu tệp tự tìm `op_id` bên trong `payload`, không có chỉ mục nào giúp.

## Bất biến

1. Gửi lại cùng `op_id` cho cùng kết quả như trước phiếu này, ở mọi lệnh.
2. Kho cũ mở được sau khi nâng cấp, không mất sự kiện nào.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | 300.000 sự kiện, đổi một thiết lập, chưa có lượt cũ | — | dùng chỉ mục (`EXPLAIN QUERY PLAN`), dưới 1 ms; ghi số đo trước và sau |
| 2b | Hai câu ở `archive_commands.rs` (`require_unchanged_restore`) hỏi thứ tự sự kiện của một bản thảo, không phải lượt gửi lại: dời bản thảo sau khi khôi phục rồi hoàn tác | — | vẫn từ chối như nay; giữ cách hỏi, không dùng hàm chung |
| 2d | `m10_tr/term_copy.rs` (`find_run`, từ P-G91): lấy thuật ngữ đọc hết sổ sự kiện một lần, Hoàn tác tới ba lần, trong lúc giữ quyền ghi | — | nhánh tìm theo `op_id` gọi hàm chung; nhánh `undo_of` vào danh sách ngoại lệ |
| 2 | Gửi lại ở năm chỗ còn lại, thêm `m07_facts/neighbours.rs` (`replayed`) `m03_rel/direct/transfer.rs` (`event`) và nhánh tìm theo `op_id` ở `m10_tr/clear.rs` (`undo_of`, ghép tên trường lúc chạy): cùng nội dung, khác nội dung | — | như nay |
| 2c | Ai đó viết thêm câu tìm `op_id` trong `payload` ngoài `core_events.rs` | — | một ca dò mã đỏ; ca đó bắt mọi `json_extract(payload`, kể cả tên trường ghép lúc chạy; hai câu ở ca 2b và `$.undo_of` là ngoại lệ có ghi lý do |
| 3 | Kho cũ nâng cấp, có 300.000 sự kiện | giữa lúc dựng chỉ mục | xong hoặc như chưa làm; ghi thời gian dựng |
| 4 | Sự kiện cũ có `payload` không có `op_id`, hay không đọc được | — | bỏ qua, không lỗi |
| 5 | Bộ thử «số câu lệnh không tăng» của P-E36 và P-E62 | — | đếm trên đúng kết nối đang đọc, khẳng định số đếm lớn hơn 0. Nay đếm ra 0 rồi so 0 với 0 |
| 6 | `rel_rank_holders_get` với 30 người giữ | — | số câu lệnh không tăng theo số người; nay 55 câu cho một người, 345 câu cho 30 |
| 7 | Ca thử `each_new_query_retries_once_and_not_too_soon` (`src-tauri/src/tests/search/faults.rs`) chỉ chừa 1 giây đồng hồ thật, đỏ khi máy Windows chậm (#1819) | — | không phụ thuộc đồng hồ thật: đặt tuổi lần thử bằng giờ của bộ thử, hoặc chừa rộng; lặp 20 lần đều đạt |
| 8 | `prune_core_events` có sẵn nhưng app chưa gọi ở đâu: kho ba năm giữ trọn sổ sự kiện dù khóa `giu_su_kien_nen` ghi 90 ngày | tắt app giữa lúc dọn | dọn theo lô ở nền sau khi mở kho, tối đa một lần mỗi ngày; sự kiện mà bộ thử gửi lại, Hoàn tác hay chỉ mục còn cần thì theo luật sẵn có của hàm; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/core_events.rs` (hàm chung), `n6_framework/configuration/`, `n2_library/archive_commands.rs`, `crates/lilikan-core/src/modules/m02_wiki/` (`summary.rs`, `wiki_reader.rs` cho ca 6), `m01_idea/ideas.rs`, `m03_rel/commands/` (`ranks.rs`, `relations.rs`), `m03_rel/direct/transfer.rs`, `m07_facts/neighbours.rs`, `m10_tr/clear.rs`, `m10_tr/term_copy.rs` và bộ thử; `src-tauri/src/` (chỗ gọi dọn ở nền, ca 8); `src-tauri/src/tests/search/faults.rs` (ca 7); một migration mới ở thư mục N1 của `docs/phat-trien/sqlite/workspace/` (phiếu cho phép), `docs/phat-trien/hop-dong/loi.toml` (câu đầu tệp: `detail` có kiểu ở các lệnh Cấp bậc, Kỹ năng); tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Chỉ mục có điều kiện:** trên (loại sự kiện, `json_extract(payload, '$.op_id')`) với `WHERE json_valid(payload) AND json_extract(payload, '$.op_id') IS NOT NULL`. Chỉ mục trần lỗi `malformed JSON` ngay khi gặp một hàng `payload` hỏng (TL thử trên SQLite 3.53.1), trái ca 4. Câu hỏi của hàm chung lặp đúng điều kiện đó, không thì SQLite không dùng chỉ mục.
- **Một hàm** nhận loại sự kiện và `op_id`, trả số thứ tự, mã đối tượng, `payload`; so đối tượng và chọn `conflict.state` hay `conflict.stale` vẫn là việc của từng nơi gọi. `module.rs` nay không so `payload` khi trùng `op_id`: giữ như vậy.
- `archive_commands.rs`: dòng `restored` thêm `json_valid` cho khớp chỉ mục; dòng `moved` đang bỏ gạch nối thì so thẳng được, vì `append_core_event` chỉ nhận `op_id` có gạch nối. `tool_history.rs` tìm `$.undo_of`: để yên.
- **Ca 5:** `Vault::read_transaction` mở kết nối mới ở mỗi lượt nên bộ thử không đếm được. Tách phần thân của `rel_list` và các lệnh bậc thành hàm nhận giao dịch; bộ thử gắn phép đếm vào chính giao dịch đó. Không đổi `Vault`.
- Phiếu đang mở có dùng `core_events` theo cách cũ thì để yên; bên gộp sau đổi sang hàm chung.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** dọn sự kiện cũ ([P-G70](P-G70-don-lich-su-chay-that.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 5, 6 đỏ trước khi sửa (đếm đúng rồi mới sửa ca 6).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nội dung hay thời hạn giữ của sự kiện.

## Bàn giao

Điền trước khi mở PR.
