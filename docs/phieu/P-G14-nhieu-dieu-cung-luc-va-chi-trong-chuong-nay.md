# P-G14 · Dữ kiện theo mốc: nhiều điều cùng lúc, và «Chỉ trong Chương này» (lõi)

- **Tạo lúc** 2026-12-30 04:50 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, Wiki.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-84, MD-85 phần 1, MD-89 phần lõi. TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 1, 9, 10. TL sửa 31/12 theo [đối chiếu mục đích 1:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0111-quan-he.md). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). TL sửa 31/12 theo [đối chiếu mục đích 5:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0514-du-kien-theo-moc.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md). Chủ dự án chốt 31/12 08:03, câu 36 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo mô phỏng [#1624](https://github.com/nguyenvanhoang0/Lilikan/pull/1624). Phần 2 (ca 11 đến 16b) tách sang [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md) 31/12. TL sửa 31/12 theo mô phỏng [#1630](https://github.com/nguyenvanhoang0/Lilikan/pull/1630).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema, Hợp đồng · **Mô phỏng** #1630 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M85](P-M85-codec-goi-du-kien-theo-moc.md) đã gộp #1536); **Mở khóa** [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), [P-K02](P-K02-du-kien-theo-doan-van.md)

## Mục lục đọc

**8 mục · khoảng 7.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G14`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | dòng 30–60 | 30–60 | 1.197 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 1–355 | 1–355 | 1.145 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 1–397 | 1–397 | 1.173 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 300–496 | 300–496 | 728 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 205–290 | 205–290 | 303 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/change.rs` | dòng 1–196 | 1–196 | 834 |
| 7 | `crates/lilikan-core/src/contracts/facts.rs` | dòng 100–140 | 100–140 | 162 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 60–495 | 60–495 | 1.570 |

## Mục tiêu

Hạnh gãy tay ở Chương 5, sốt ở Chương 7, hết sốt ở Chương 9. Tra Sức khỏe ở Chương 8 thấy cả hai, ở Chương 10 còn «gãy tay trái». Chương 9 hồi tưởng, ghi Cha Hạnh «còn sống» chỉ trong Chương đó: Chương 10 vẫn «đã chết». Nay ghi điều sau thì mất điều trước, và sửa một Chương hồi tưởng thì các Chương sau đổi theo.

## Bất biến

1. Trường «một giá trị» giữ đúng kết quả như nay.
2. Trường «nhiều điều cùng lúc»: thêm một điều không cắt điều đang có; chồng nhau không phải mâu thuẫn; mỗi điều có đầu, cuối riêng.
3. «Chỉ trong Chương này» không đổi giá trị ở bất kỳ Chương nào khác.
4. Đổi một trường từ nhiều về một khi đang có hai điều chồng nhau: không mất bản ghi nào, chỗ chồng nhau ra Cần đối chiếu.
5. Không giá trị nào bị chép sang bảng khác: giá trị nền vẫn ở Wiki.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Kết thúc «sốt» từ Chương 9 | «gãy tay trái» còn; Chương 9 không còn «sốt» |
| 3 | Thêm hai điều cùng chữ, khoảng chồng nhau | báo đã có, không thêm hàng |
| 4 | «Chỉ trong Chương này» ở giữa một khoảng dài; ở Chương cuối; ở Chương chưa có bản ghi nào | **không** tách khoảng cũ: thêm một bản ghi có đầu và cuối cùng là Chương đó, nghĩa là trọn Chương; Hoàn tác là gỡ một hàng |
| 4b | Ghi như ca 4 ở Chương 9 đang là Chương cuối, rồi viết thêm Chương 10; chen một Chương mới ngay sau Chương 9 | Chương 10, Chương mới vẫn «đã chết» |
| 4c | Trường nhiều điều có một điều «chưa quyết» hay biên chưa rõ | ô hiện các điều chắc chắn, rồi tới điều chưa rõ kèm lý do; không cả ô thành «Chưa xác định» |
| 4d | Chương 9 đã có «sốt» chỉ trong Chương này; ghi «gãy tay» từ Chương 5 | «gãy tay» chạy qua Chương 9, từ Chương 10 vẫn còn; không lấy Chương 9 làm chỗ kết thúc |
| 4e | Như ca 4d mà ghi «gãy tay» từ đúng Chương 9 | thêm hàng mới, «sốt» giữ nguyên ở Chương 9; Chương 10 là «gãy tay» |
| 4f | Hai điều khác nhau cùng «chỉ trong Chương 9» ở trường một giá trị | `conflict.state` |
| 5 | Dời Chương đó đi chỗ khác | theo P-M69, việc nêu đúng khoảng |
| 6 | Trường có giá trị nền ở hồ sơ; Chương 1 đến 11 chưa có bản ghi; bản ghi cuối đã hết ở Chương 20 | đọc ở **mọi** chỗ trống, trước và sau, trả «chưa có bản ghi» **kèm** giá trị nền, để màn hiện chữ nhạt |
| 7 | Trường tạo trước phiếu này; gói cũ | một giá trị, như nay |
| 8 | Gộp hồ sơ có cùng trường nhiều điều | giữ đủ các điều của hai bên |
| 9 | Gửi lại cùng `op_id`; ngắt giữa lượt ghi | một kết quả; hoặc không có gì |
| 10 | Bên đọc cũ của `moc.v1` | không vỡ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm phần gói và gộp hồ sơ, và bộ thử; `crates/lilikan-core/src/modules/m02_wiki/` (cờ của trường: đọc, ghi, sao chép, dấu Dùng chung, gói; `catalog.rs`); `crates/lilikan-core/src/contracts/facts.rs`, `contracts/wiki.rs`, mô tả đọc `moc.v1`, `wiki.v1` ở `docs/phat-trien/hop-dong/doc/`, schema, bản giả (phiếu cho phép); `docs/phat-trien/sqlite/danh_muc_ma.toml` (cờ ở `health`, `belongings` của `[wiki_field_suggestion]`, phiếu cho phép) và `kiem_tra.py` nếu cần; **một** migration ở `docs/phat-trien/sqlite/workspace/m02_wiki/`, số kế tiếp; `docs/phieu/P-M47-trang-thai-theo-moc.md` (một câu ở Bất biến 9); tệp sinh. Không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): nêu dạng trả về của trường nhiều điều trong `moc.v1` và bên đọc nào bị ảnh hưởng.
- **Trọn một Chương** ghi bằng biên đầu và biên cuối cùng một Chương; `CHECK` của bảng đã cho phép nên M7 không cần migration. Ở trường một giá trị, bên đọc cho nó thắng khoảng dài đang phủ. `FactsShift` không được coi dạng này là `empty_range`; codec của P-M85 nhận nguyên hai cột.
- Cờ nằm ở định nghĩa trường của M2, chỉ cho kiểu Chữ; đổi được sau.
- Mọi trường đều ghi được, không xét `time_varying`: mã M7 vốn không kiểm, chỉ câu ở Bất biến 9 của P-M47 nói khác, sửa câu đó.
- Phiếu này thêm **hàm lõi** đổi cờ của trường; lệnh cho tác giả tự đổi do [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) mở.
- `contracts/facts.rs`: `StateAt` ở trường một giá trị giữ đúng dạng cũ; trường nhiều điều trả thêm danh sách điều, mỗi điều có trạng thái riêng. Trường mới không bắt buộc, bên đọc cũ bỏ qua được.
- Năm chỗ của M2 đang kê cứng cột của bảng định nghĩa trường (`package/capture.rs`, `package/load/fields.rs`, `package/records.rs`, `shared_stamp.rs`, `copy/fields.rs`): thêm cột mới ở cả năm, gói cũ thiếu thì là một giá trị.
- **Sức khỏe, Đồ mang theo bật sẵn** «Nhiều điều cùng lúc» ở trường gợi ý của Lilikan, tức với trường tạo từ nay. Trường đã tạo ở Truyện cũ giữ một giá trị, tác giả tự đổi được (ca 7).
- Bậc, kỹ năng «Chỉ trong Chương này» tách sang [P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md), cùng nghĩa và cùng chữ.
- `NewDefinition` và `WikiDefinition` giữ nguyên trường: tạo trường mới mặc định là một giá trị, trừ gợi ý có cờ; đưa cờ ra màn là việc của P-E43. Như vậy không phải chạm bộ thử ngoài `m02_wiki/` và `app/`.
- Schema của `moc.v1`, `wiki.v1` cấm trường lạ: thêm trường thì sửa schema và bản giả cùng lượt. `package/records.rs` cần giá trị mặc định cho gói cũ.
- Thêm cột vào dấu của hồ sơ Dùng chung (`shared_stamp.rs`) làm đổi dấu của hồ sơ có sẵn. Chỉ đưa cờ vào dấu khi cờ **bật**, để hồ sơ cũ giữ dấu cũ và không bị coi là đã đổi; có một ca so dấu trước và sau nâng cấp.
- [P-K20](P-K20-nguon-cua-ho-so.md) (#1584) đang sửa ba trong năm chỗ kê cột: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20 điều cùng lúc, 5.000 dữ kiện.
- **Ngoài miền:** đọc Chương hồi tưởng theo giờ ([P-K01](P-K01-du-kien-theo-moc-the-gioi.md) Phần 2); số lượng của đồ vật.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 6 đỏ trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1651 đã duyệt Đạt).
- [ ] Bộ thử của P-M47, P-M58, P-M63, P-M69, P-K06 đạt, không đổi kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1651 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1651 đã duyệt Đạt.

## Không làm

Lệnh ([P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)), màn ([P-E44](P-E44-noi-wiki-x-timeline.md)).

## Bàn giao

- **Đã đọc** 8/8. Đọc thêm: `history.rs`, `merge.rs`, `relations.rs` của M7 (cùng dựng `View`), `kiem_hop_dong.py` (bản tham chiếu Python của `moc.v1`).
- **Đã xong** cột `many` (migration M2 `0007`), `set_definition_many`; `Facts::record_here` (chỉ trong Chương này), `Facts::read_at` (từng điều và giá trị nền); `record_from`, `record_span` ở trường nhiều điều thì thêm, không cắt. `moc.v1` thêm `items`, `base`; `wiki.v1` thêm `many`; trường một giá trị vẫn đúng bốn khóa cũ.
- **Điểm nối cho P-E43** `record_here(op_id, value, chapter_id, now)`; `set_definition_many(vault, scope, code, many)`; điều đã có trả `conflict.state`, `detail` là ID bản ghi đó. **Cho P-G71** ca 12c đã đạt ở đường đọc: bản ghi trọn Chương mà Chương không còn trong mạch thì bị bỏ qua, nếu không thì trái Bất biến 3.
- **Quyết định khi làm** M7 đọc cờ và giá trị nền qua hai hàm ở `contracts/wiki.rs`, vì `FactsMerge`, `FactsShift` không cầm cổng Wiki và nơi dựng chúng (`src-tauri`) ngoài phạm vi. Khoảng bị bản ghi trọn Chương đè không nằm trong `fact_ids`.
- **Quyết định TL** (bình luận 31/12 18:34): ghi thường bỏ qua bản ghi trọn Chương; hai điều khác nhau cùng Chương trả `conflict.state`. Đã làm, thêm ca 4d, 4e, 4f vào Bảng ca.
- **Bộ thử cũ** đổi cách dựng, không đổi kỳ vọng: `recheck_cases` từng dựng `empty_range` bằng đầu trùng cuối, nay dạng đó là «chỉ trong Chương này» nên dùng Chương đứng trước; `migration.rs` của M2 đếm 7 tệp.
- **Sửa vòng 1** (31/12) `workspace.json` thêm `many: 0` (ngoài Phạm vi sửa: bộ kiểm mẫu P-D08 đòi đủ cột của bảng đã migrate). `update_fact` ở trường nhiều điều từ chối sửa thành trùng một điều đang có, `conflict.state` kèm ID; bản ghi đã trùng sẵn vẫn sửa biên được. `an_edit_cannot_repeat_another_thing` đỏ trên `9ab2938c4`; `things_already_repeated_can_still_be_ended` và đoạn thêm ở `only_here_holds_one_value_per_chapter` là hồi quy.
- **Quyết định TL** (31/12 22:38) giữ điều đầu ở `value`, giữ tên `many`, `nhieu_dieu`; cờ sau khi phục hồi mà trường không có giá trị nền thuộc phiếu mới P-K24, xong trước P-E43.
- **Chạm** #1584 ở `copy/fields.rs`, `package/capture.rs`, `package/records.rs`: bên gộp sau lấy `main`.
- **Kiểm** clippy sạch; `cargo test --workspace` đạt trừ ba ca `rebuild_faults` của N5, chúng đỏ vì máy chạy bằng root (root ghi được tệp chỉ đọc), chạy bằng tài khoản thường thì 8/8.
- **Tiêu hao** một phiên, quá mốc 150k token ngữ cảnh khi đã xong mã, chỉ còn chạy kiểm.

**Đóng phiếu (TL, 1/1):** PR #1651 đã gộp vào `main` qua PR ghép #1735. Một trường giữ được nhiều điều cùng lúc, ghi được «Chỉ trong Chương này». Định nghĩa trường trong gói: P-K24.
