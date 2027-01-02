# P-G71 · Dữ kiện theo mốc: gỡ, sửa hay cất Chương thì bản ghi kề bên không bị bỏ quên (lõi)

- **Tạo lúc** 2026-12-31 17:05 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, Cần xử lý.
- **Bản sửa của** Không có. Tách 31/12 từ Phần 2 của [P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) theo mô phỏng [#1624](https://github.com/nguyenvanhoang0/Lilikan/pull/1624); MD-232 đến MD-235. TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1730.md). TL sửa 31/12 theo mô phỏng [#1757](https://github.com/nguyenvanhoang0/Lilikan/pull/1757). TL sửa 31/12 theo mô phỏng [#1763](https://github.com/nguyenvanhoang0/Lilikan/pull/1763). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng · **Mô phỏng** #1763 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) đã gộp #1651); **Mở khóa** [P-G79](P-G79-du-kien-gia-tri-chung-va-chi-trong-chuong.md), [P-K01](P-K01-du-kien-theo-moc-the-gioi.md), [P-K02](P-K02-du-kien-theo-doan-van.md), [P-G77](P-G77-cat-chuong-giu-moc-bac-ky-nang-quan-he.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**11 mục · khoảng 6.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G71`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 205–325 | 205–325 | 447 |
| 2 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 1–174 | 1–174 | 813 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 47–270 | 47–270 | 969 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 330–498 | 330–498 | 568 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 205–297 | 205–297 | 254 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 330–593 | 330–593 | 1.021 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/change.rs` | dòng 1–202 | 1–202 | 901 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 22–80 | 22–80 | 195 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 240–335 | 240–335 | 460 |
| 10 | `crates/lilikan-core/src/contracts/facts.rs` | dòng 104–173 | 104–173 | 413 |
| 11 | `crates/lilikan-core/src/modules/m07_facts/package/rows.rs` | dòng 1–60 | 1–60 | 175 |

## Mục tiêu

Hạnh «mất tích» từ Chương 3, chưa rõ tới đâu; ghi «đã về làng» từ Chương 40 thì các Chương ở giữa vẫn là «mất tích», không thành «Chưa xác định». Cất Chương 3 thì các Chương sau vẫn đọc được. Ghi mới thì app tự kết thúc bản ghi trước; gỡ, sửa hay cất một Chương thì không, nên một thao tác nhỏ để lại ô trống, mâu thuẫn giả hoặc «Chưa xác định» trên cả Truyện.

## Bất biến

1. Không bản ghi nào của tác giả bị xóa hẳn: gỡ là đánh dấu, có Hoàn tác.
2. Mỗi lượt sửa bản ghi kề bên là một giao dịch, một Hoàn tác trả đúng mọi hàng.
3. Chưa chắc thì nói chưa chắc, chỉ ở đúng bản ghi bị động tới, không lan sang bản ghi khác.
4. Truyện không có Chương nào ở Lưu trữ thì kết quả đọc như sau P-G14.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 11 | «mất tích» từ Chương 3, chưa rõ đến đâu; ghi «đã về làng» từ Chương 40 | Chương 40 trở đi là «đã về làng»; «mất tích» kết thúc ở **đầu chắc chắn kế tiếp** sau nó, muộn nhất là Chương 40, nên các Chương ở giữa chắc chắn. Kết quả nêu bản ghi vừa được kết thúc |
| 11b | Như ca 11 mà đã có «bị thương» từ Chương 20 đến 30 | «mất tích» kết thúc trước Chương 20; Chương 20 đến 29 vẫn là «bị thương», không có việc cần đối chiếu |
| 11c | Bản ghi có **đầu** chưa rõ | chỉ đặt chỗ kết thúc; các Chương trước vẫn «Chưa xác định» |
| 12 | «khỏe» từ 1, «gãy tay» từ 3; cất Chương 3 | Chương 1, 2 «khỏe», từ Chương 4 «gãy tay»: mốc trỏ Chương ở Lưu trữ mà kho còn giữ chỗ thì tính là Chương kế còn lại, kèm dấu «không chắc» **chỉ ở «gãy tay»**; «khỏe» ở Chương 1, 2 vẫn chắc. Hai việc vẫn vào Cần xử lý |
| 12b | Như ca 12, ghi lại «gãy tay» từ Chương 4 | hết «không chắc» từ Chương 4 |
| 12b2 | Như ca 12, rồi khôi phục Chương 3 | hết «không chắc», hai việc tự đóng: biên không còn ở Lưu trữ |
| 12c | Chương 9 có «còn sống» **chỉ trong Chương này**; cất Chương 9 | Chương 10 không đổi: bản ghi trọn một Chương mà Chương đó ở Lưu trữ thì bỏ qua khi đọc; khôi phục thì có lại |
| 12d | Mốc trỏ **cảnh**: cất cảnh 12.2, hoặc cất Chương 12 | tính là đơn vị kể kế tiếp còn lại, cùng dấu «không chắc» |
| 12e | Cất Chương cuối; cất cả Quyển | không có chỗ chuyển, chỉ trả số bản ghi bị động tới; bản ghi bắt đầu ở Chương cuối đã cất thì không phủ đâu cả, như nay |
| 13 | Đổi «giữ bến» từ Chương 52 thành từ Chương 30, chọn dời kèm | bản ghi trước kết thúc đúng chỗ mới, không có mâu thuẫn; một giao dịch, một Hoàn tác. Không chọn thì như nay |
| 14 | Như ca 13 mà mốc mới vượt qua cả bản ghi trước | xem trước nêu các giá trị sẽ bị chồng; không tự gỡ bản ghi nào |
| 15 | Gỡ «lành» (từ Chương 4) khi «gãy tay» vừa hết ở đó, chọn kéo dài | «gãy tay» chạy tiếp tới bản ghi kế; một Hoàn tác |
| 15b | Gỡ mà không kéo dài | trước chỗ trống còn bản ghi khác đang dùng thì trả «chưa có bản ghi» kèm cờ «trống do gỡ», để màn không hiện giá trị nền ở đó |
| 15c | Gỡ rồi ghi điều khác phủ đúng chỗ đó, rồi gỡ tiếp điều khác | cờ còn; ghi một điều phủ chỗ đó thì cờ hết |
| 15d | Sức khỏe nền là «khỏe»; ghi nhầm «gãy tay» từ Chương 5 rồi **Hoàn tác** | đọc đúng như trước khi ghi, tức «khỏe»; không có cờ «trống do gỡ» |
| 15e | Bản ghi đã gỡ từ trước phiếu này | không rõ gỡ vì đâu: hiện giá trị nền, không có cờ |
| 15f | Sức khỏe nền là «khỏe»; ghi nhầm «gãy tay» từ Chương 5, hôm sau bấm **Gỡ**, không còn bản ghi nào khác | hiện lại «khỏe», không cờ: trước chỗ trống không có bản ghi nào |
| 16 | Chuyển mốc của mọi bản ghi đang trỏ một Chương, **gồm cả mốc trỏ cảnh của Chương đó**, sang Chương khác | cả đầu lẫn cuối, một giao dịch, một Hoàn tác; trả số bản ghi đã chuyển. Không chuyển bản ghi «chỉ trong Chương này» |
| 16b | «gãy tay» từ Chương 12, «bó bột» từ Chương 13; chuyển mốc của Chương 12 sang 13 | «gãy tay» có đầu trùng cuối nên được đánh dấu gỡ trong cùng giao dịch, **không** thành «trọn Chương 13»; Chương 13 là «bó bột»; Hoàn tác trả lại |
| 17 | Gửi lại cùng `op_id`; ngắt giữa lượt ghi; sao lưu, phục hồi, nhập gói | một kết quả; hoặc không có gì; đủ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` và bộ thử, `crates/lilikan-core/tests/fact_package/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện); `crates/lilikan-core/src/modules/m04_tl/reader.rs` và `crates/lilikan-core/src/contracts/timeline.rs` (một hàm đọc, ở Hợp đồng); `crates/lilikan-core/src/contracts/facts.rs`; mô tả đọc `moc.v1`, `timeline.v1` ở `docs/phat-trien/hop-dong/doc/`, schema, bản giả (phiếu cho phép); `docs/phieu/P-M47-trang-thai-theo-moc.md` (Bất biến 2, 7); tệp sinh. **Một** migration ở `docs/phat-trien/sqlite/workspace/m07_moc/` (một cột, ở Hợp đồng) và phần gói. Không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Chương, cảnh ở Lưu trữ (ca 12):** `narrative_units` của `timeline.v1` nay bỏ hẳn các mục này, nên M7 không biết chỗ của chúng. Thêm một hàm đọc riêng trả đơn vị kể **kèm** mục ở Lưu trữ còn giữ chỗ, có cờ (đúng `lifecycle` là `archived`; không gồm mục đã xóa hẳn, đã tách khỏi mạch, cảnh đã cắt); hàm có sẵn cách làm mặc định để các bản giả không phải sửa; `narrative_units` giữ nguyên. M7 không đọc thẳng bảng của N2, M4. Timeline tắt thì theo Chương như `shift.rs` đang làm.
- **«Trống do gỡ» (ca 15b, 15d):** Hoàn tác một lượt ghi cũng đánh dấu gỡ, nên suy từ dấu gỡ là sai. Thêm một cột ghi vì sao gỡ: tác giả gỡ, hay do Hoàn tác, chuyển mốc. Chỉ loại đầu bật cờ, ở chỗ không còn bản ghi nào đang dùng **và** trước đó còn một bản ghi đang dùng của cùng trường (ca 15f). `moc.v1` trả cờ `empty_after_remove`, kèm **bỏ trống** `base` ở chỗ đó (trường một giá trị; trường nhiều điều theo [P-G79](P-G79-du-kien-gia-tri-chung-va-chi-trong-chuong.md)), để bên đọc cũ cũng không hiện giá trị nền; vẫn không trả bản ghi đã gỡ. Chỉ xét bản ghi tác giả gỡ mà phủ **chắc chắn** chỗ đang tra.
- **«Không chắc»** nằm ở từng bản ghi trong căn cứ của kết quả, không phải ở cả ô: `moc.v1` thêm `uncertain_fact_ids` ở `StateAt` (không lặp ở từng mục), là một phần của `fact_ids`. Bản ghi có **đầu** ở Chương đã cất thì mang dấu ở mọi chỗ nó phủ. Bản ghi chỉ có **cuối** ở Chương đã cất thì không mang dấu ở các Chương trước đó, vì ở đó vẫn chắc («khỏe» ở Chương 1, 2).
- Ca 11 đổi Bất biến 7 của P-M47, ca 12 đổi Bất biến 2: ghi câu mới ở phiếu đó, kể ca đổi kỳ vọng ở Bàn giao.
- Ca 13, 15, 16 trả **một kiểu thay đổi mới** mang nhiều nhóm hồ sơ, trường và cờ «hàng này vừa bị gỡ»; `FactChange` nay chỉ mang một hồ sơ, một trường. Hàm đếm trả hai số `movable`, `only_here`, gồm cả mốc trỏ cảnh của Chương, đúng như P-E43 cần.
- Hàm cũ (`update_fact`, `remove_fact`, `undo_record`) giữ chữ ký và nghĩa; phần mới là hàm mới. Nhận lại lượt gửi trùng bằng `core_events` mang `op_id`: tra lại theo mẫu `m01_idea/ideas.rs` (dòng 244), lưu kèm thay đổi đã trả. Sự kiện bị dọn sau 90 ngày thì lượt gửi lại coi là lượt mới: chấp nhận.
- Cột lý do gỡ để trống được, không `CHECK IN`; giữ `codec_version` 1, gói cũ vắng trường thì trống (ca 15e).
- Lệnh ở [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), màn ở [P-E44](P-E44-noi-wiki-x-timeline.md).
- Ca 11 áp cả cho trạng thái của quan hệ (`moc_relation_states`), vì dùng chung một hàm ghi; ca 16 chỉ chuyển dữ kiện của hồ sơ. Ca 11c: đầu chưa rõ thì kết thúc ở đầu chắc chắn sớm nhất, như ca 11b; kết thúc ở đó mà bản ghi không còn phủ Chương nào thì kết thúc ở mốc vừa ghi, các Chương trước vẫn «Chưa xác định» (Quyết định TL 1/1, #1821).
- Ca 11, 15, 16 tìm «bản ghi kế» theo luật của P-G14: bỏ qua bản ghi trọn một Chương.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 dữ kiện.
- **Ngoài miền:** đọc Chương hồi tưởng theo giờ ([P-K01](P-K01-du-kien-theo-moc-the-gioi.md) Phần 2); tự gỡ bản ghi bị chồng.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 11, 12, 13, 15 đỏ trước khi sửa.
- [x] Bộ thử của P-M47, P-M58, P-M63, P-M69, P-K06 đạt, chỉ đổi kỳ vọng ở các ca về biên mất và biên chưa rõ, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1821 đã duyệt Đạt.

## Không làm

Lệnh và giao diện.

## Bàn giao

- **Đã đọc** 11/11 mục. Đọc thêm: `history.rs`, `reader.rs`, `relations.rs`, `merge.rs`, `kiem_hop_dong.py` (cùng dựng mạch kể hay cùng luật phủ).
- **Đã xong** ba lỗi ở Mục tiêu. `timeline.v1` có `unit_places` (kèm mục ở Lưu trữ); `moc.v1` có `uncertain_fact_ids`, `empty_after_remove`; migration `0004` thêm `removed_reason_code` (`author`, `undo`, `move`).
- **Điểm nối cho P-E43** `update_fact_with_neighbours`, `preview_update` (nhận `FactEdit`), `remove_fact_with_neighbours`, `move_chapter_facts`, `count_chapter_facts` (nhận nhiều Chương, để đếm cả Quyển), `undo_facts`; kiểu thay đổi là `FactsChange`. **Cho P-G77** `unit_places`: mục ở Lưu trữ mang `index` của đơn vị còn lại ngay sau nó.
- **Quyết định khi làm** hàng bị gỡ do chuyển mốc giữ biên cũ, để lấy lại riêng nó không thành «trọn Chương». Chuyển qua hẳn chỗ kết thúc (Chương 3 sang 5 khi bản ghi hết ở 4) cũng gỡ và nêu ra, như đầu trùng cuối. Hồ sơ đã gộp đi: bản trùng ẩn không đếm, không chuyển. Gộp hồ sơ vẫn nối chuỗi theo mạch đang dùng như nay.
- **Bộ thử cũ đổi kỳ vọng** `uncertain_split` (ca 11); `undo_returns_to_an_archived_chapter`, `facts_at_archived_places_travel_and_line_up_again` (ca 12). `preserve_uncertain_ends` bỏ hàng cuối chưa rõ, nay là `preserve_lost_ends`. `removed_column_keeps_existing_rows_live` và ba ca so hàng đã gỡ chỉ thêm cột mới.
- **Ngoài Phạm vi sửa** `kiem_hop_dong.py`, `contracts/fixture/tests.rs`, `m04_tl/tests/reader.rs`, `tests/facts_contract.rs` (phương thức và trường mới của hợp đồng); `workspace.json` của app (bộ kiểm mẫu đòi đủ cột); Bất biến 2, 7 của P-M47.
- **Chạm** #1786 ở `shift.rs`, `package/rows.rs`, `danh_muc_ma.toml`: bên gộp sau lấy `main`. Đã lấy `main` có #1787 (1/1); chỉ `types/gen/codes.ts` xung đột, sinh lại bằng `tools/gen_ts.py`, mã của phiếu không đổi.
- **TL đã trả lời** giữ ba tên `moc.fact_changed`, `unit_places`, `removed_reason_code`; ca 13 chỉ dời bản ghi **trước** khi đổi đầu là đủ; mẫu `facts-timeline/sample.ts` để P-E44 thay bằng lõi thật.
- **Kiểm** `cargo fmt`, clippy sạch; `cargo test --workspace` đạt trừ ba ca `rebuild_faults` của N5 vì máy chạy bằng root, bằng tài khoản thường thì 8/8; SQLite 2585, hợp đồng 971, `tools/check_*`, `node --test` 778 đạt (số sau khi lấy `main`). Ca đỏ: trả từng cơ chế về hành vi cũ thì ca 11 đến 11c, 12, 12b, 12d, 12e, 13, 14, 15 đến 15e, 16b, 17 đỏ; 12b2, 12c, 15f, 16 không đỏ riêng. Chuyển mốc 1.000 trong 5.000 dữ kiện: 0,21 giây (bản gỡ lỗi).
- **Sửa vòng 1** (1/1) `mark_conflicts` xét theo khoảng thật sự phủ nên lịch sử và việc «cần đối chiếu» khớp với tra tại mốc khi đầu bị cất; ca 11c theo cách B của TL. Ca mới `a_conflict_stays_marked_after_archiving_a_start`, `an_unknown_start_is_never_cut_to_nothing`, `an_unknown_start_outlasts_an_archived_first_chapter` đều đỏ trên `61afd2dd`.
- **Tiêu hao** một phiên; không có số đo hạn mức.

**Đóng phiếu (TL, 2/1):** PR #1821 đã gộp vào `main` qua PR ghép #1949. Dữ kiện theo mốc: gỡ, sửa hay cất Chương thì bản ghi kề bên không bị bỏ quên.
