# P-G79 · Dữ kiện theo mốc: món có sẵn không biến mất, đổi được «Chỉ trong Chương này» sau khi ghi (lõi)

- **Tạo lúc** 2027-01-01 06:40 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, hồ sơ, Wiki × Timeline.
- **Bản sửa của** Không có. MD-334, MD-336 ở [đối chiếu mục đích 1/1 6:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0616-du-kien-theo-moc.md); mục 1 của [kiểm định mã nguồn 1/1 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0548.md). Gom một phiếu vì cùng sửa `m07_facts/` và đều cần trước [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md). TL sửa 31/12 theo mô phỏng [#1793](https://github.com/nguyenvanhoang0/Lilikan/pull/1793). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md). TL sửa 31/12 theo mô phỏng [#1799](https://github.com/nguyenvanhoang0/Lilikan/pull/1799). [kiểm định mã nguồn 2/1 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0548.md), mục 1, 2. TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md). Câu 2 cho TL ở [#2000](https://github.com/nguyenvanhoang0/Lilikan/pull/2000).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, M2), Hợp đồng · **Mô phỏng** #1799 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md) đã gộp #1821); **Mở khóa** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**15 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G79`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 330–498 | 330–498 | 568 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/change.rs` | dòng 1–202 | 1–202 | 901 |
| 3 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 1–47 | 1–47 | 857 |
| 4 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 175–235 | 175–235 | 411 |
| 5 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 340–418 | 340–418 | 347 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 50–95 | 50–95 | 140 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 240–265 | 240–265 | 101 |
| 8 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 160–190 | 160–190 | 94 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 48–108 | 48–108 | 162 |
| 10 | `crates/lilikan-core/src/contracts/facts.rs` | dòng 115–140 | 115–140 | 221 |
| 11 | `docs/phat-trien/hop-dong/doc/wiki.v1.toml` | dòng 1–15 | 1–15 | 163 |
| 12 | `crates/lilikan-core/src/modules/m07_facts/tests/states/many_cases.rs` | dòng 405–425 | 405–425 | 75 |
| 13 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 10–20 | 10–20 | 40 |
| 14 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 5–15 | 5–15 | 40 |
| 15 | `src-tauri/src/module_hooks.rs` | dòng 25–35 | 25–35 | 30 |

## Mục tiêu

Hồ sơ Hạnh ghi «Đồ mang theo: con dao, đèn bão». Ở Chương 3 thêm «lá thư». Viết Chương 20, mở hồ sơ: thấy cả ba món. Nay chỉ còn lá thư. Ghi «còn sống» ở Chương 3 hồi tưởng mà quên «Chỉ trong Chương này», hôm sau mở lại sửa: người đã chết từ Chương 2 vẫn chết ở Chương 4. Nay hộp Sửa không làm được, đi vòng thì Chương 4 thành «chưa có bản ghi».

## Bất biến

1. Trường một giá trị: giá trị chung của hồ sơ chỉ hiện ở chỗ không có bản ghi, như nay.
2. Đổi qua lại «Chỉ trong Chương này» và «còn tiếp diễn» là một giao dịch, một Hoàn tác, trả đúng mọi hàng.
3. Dữ kiện theo mốc không đọc thẳng bảng của Wiki.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu | — | mọi Chương từ 3 trở đi trả «lá thư» **và** giá trị chung «con dao, đèn bão», tách riêng để màn hiện thành dòng khác |
| 2 | Trường nhiều điều, mọi điều đã hết; chỗ trống do gỡ | — | chỉ còn giá trị chung; vẫn trả giá trị chung, vì nó không phải điều đã gỡ |
| 3 | «đã chết» từ Chương 2, «còn sống» từ Chương 3 «còn tiếp diễn»; sửa thành chỉ trong Chương 3 | giữa lượt ghi | với lựa chọn «kéo dài bản ghi trước» (chọn sẵn): Chương 3 «còn sống», từ Chương 4 lại là «đã chết», tới bản ghi kế, không có thì còn tiếp diễn |
| 4 | Ngược lại: chỉ trong Chương 3, đổi thành «còn tiếp diễn» | — | như «Ghi từ Chương này»: bản ghi trước kết thúc ở Chương 3, không có «Cần đối chiếu» |
| 5 | Ca 3, tác giả bỏ chọn «kéo dài» | — | bản ghi trước giữ chỗ kết thúc ở Chương 3; chỗ sau thành trống, xem trước nói rõ |
| 6 | Ca 3, 4 ở trường nhiều điều | — | chỉ đổi chính điều đó |
| 7 | Bậc, kỹ năng ([P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md)) đổi qua lại như ca 3, 4 | — | kiểm và ghi kết quả ở Bàn giao; sai thì nêu, không sửa ở phiếu này |
| 8 | Lưới 100 hồ sơ × 300 Chương | — | giá trị chung và cờ «nhiều điều» đọc theo lô, số câu SQL không theo số ô; ghi số đo |
| 9 | Wiki tắt; gửi lại cùng `op_id` | — | như nay; một kết quả |
| 10 | Gộp hai hồ sơ: «khỏe» từ Chương 1, «gãy tay» từ Chương 3, Chương 3 đã cất; rồi khôi phục Chương 3 | — | từ Chương 4 là «gãy tay», không «Cần đối chiếu»; khôi phục xong vẫn đúng. Lượt gộp nay coi mốc ở Chương đã cất là không có chỗ, trái luật đọc của P-G71 |
| 11 | Trường nhiều điều: «kiếm gỗ» từ Chương 1 tới Chương 3, cất Chương 3, ghi lại «kiếm gỗ» từ Chương 1 | — | từ chối trùng như khi chưa cất: `certain_span` và `certain_units` gom thành một hàm có tính biên đã cất. Biên **đầu** ở Chương đã cất thì vẫn cho ghi lại |
| 11b | Như ca 11 mà biên đầu ở Chương đã cất, ghi lại rồi khôi phục Chương | — | lưới hiện một điều, Lịch sử còn hai dòng, gỡ từng dòng được |
| 12 | Tra ở mức **Chương** là tra tới **hết** Chương: «cụt hai ngón» bắt đầu ở cảnh hai của Chương 12, tra tại Chương 12; tại cảnh một; tại Chương 11 | — | «cụt hai ngón»; «đủ ngón»; «đủ ngón». Nay tại Chương 12 ra «đủ ngón», trong khi bậc và nơi ở theo [P-K45](P-K45-quan-he-hieu-moc-canh.md) đã tính tới hết Chương |
| 12b | Hai dữ kiện một trường bắt đầu ở cảnh một và cảnh hai của Chương 12; pha trước, tại, sau của Chương 12 | — | trước: như hết Chương 11; tại: dữ kiện sau cùng; sau: như đầu Chương 13 |
| 12c | Bản ghi «từ Chương 12, chưa rõ đến đâu», Chương 12 có hai cảnh; tra tại Chương 12, Chương 13 | — | có giá trị kèm dấu «chưa rõ đến đâu»; Chưa xác định. Biên đầu theo **Chương** thì chắc ở mọi đơn vị của Chương đó; biên đầu theo cảnh thì chỉ chắc ở cảnh đó, như Bất biến 3 của P-M47 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/`, `crates/lilikan-core/src/contracts/wiki.rs`, `contracts/facts.rs`, `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` và bộ thử; `docs/phat-trien/hop-dong/doc/moc.v1.toml` và `wiki.v1.toml`, cùng schema, bản giả của cả hai (bản giả có một Chương nhiều cảnh), `docs/phat-trien/hop-dong/kiem_hop_dong.py` (ca 12), `crates/lilikan-core/src/contracts/fixture.rs` (phiếu cho phép); bản `WikiProvider` giả và chỗ dựng `FactsMerge`, `FactsShift` ở bộ thử của mọi phần (chỉ thêm cho dịch được); `src-tauri/src/module_hooks.rs`, `wiki.rs` (truyền cổng Wiki). Không migration, không lệnh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `moc.v1`: ở trường nhiều điều, `base` luôn có khi hồ sơ có ghi, bất kể `status`, **kể cả** khi có cờ `empty_after_remove`. Trường một giá trị giữ nghĩa cũ: có cờ đó thì `base` trống, theo [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md).
- `WikiProvider` thêm hai hàm đọc theo lô: cờ «nhiều điều», và giá trị chung của hồ sơ; đọc được cả khi Wiki tắt, như `idea_adoptions` (thêm vào ngoại lệ ở `wiki.v1.toml`). Không có cách làm mặc định, để bản nào thiếu thì không dịch được. Hai hàm SQL `many_value_codes`, `base_value` ở `contracts/wiki.rs` bỏ đi. Lượt gộp hồ sơ và lượt dời mốc nhận cổng này từ nơi dựng.
- Cỡ lô của hai hàm dùng cận sẵn có của `wiki.v1` (`ID_BATCH_SIZE`, `ATTRIBUTE_CODE_BATCH_SIZE`), kiểm cận ở `contracts/fixture/tests.rs`.
- Ca 8: một hàm đọc theo lô trong `m07_facts/`, để `moc_grid_get` của [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) gọi; `moc.v1` không thêm hàm.
- Chỗ kết thúc do app cắt và do tác giả đặt lưu ra cùng một hàng, không phân biệt được: **không đoán**, hàm nhận lựa chọn `extend_previous` như lượt gỡ.
- **Ca 11, 11b:** hàm chung trả thêm dấu «biên đầu ở Lưu trữ»; chỉ phép chặn trùng bỏ qua bản có dấu đó.
- **Ca 12, 12b:** với Chương c, trước = `first(c) - 1`, trong = `last(c)`, sau = `last(c) + 1`; `View::index` vẫn trả `first(c)` cho đường **ghi**; `relations_at` theo cùng luật. Cách ghi biên không đổi. Đổi kỳ vọng ở bộ thử [P-M47](P-M47-trang-thai-theo-moc.md) và ở `kiem_hop_dong.py` (`moc_state_at`), kể tên ở Bàn giao.
- Ca 3, 4 dùng lại hàm nối bản ghi kề bên của P-G71 (ca 13, 15).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 dữ kiện.
- **Ngoài miền:** hộp Sửa trên màn ([P-E44](P-E44-noi-wiki-x-timeline.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [x] Bộ thử của P-G14, P-G71 đạt; ca nào chờ `base` trống ở trường nhiều điều thì đổi kỳ vọng, kể tên.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đọc theo giờ của thế giới (P-K01).

## Bàn giao

- **Đã đọc:** 15/15. Đọc thêm: phần còn lại của `m07_facts/`, vì hàm ghi, gỡ, gộp cùng đổi; `m03_rel/ranks/holdings.rs`, `skills/learned.rs` cho ca 7.
- **Đã xong:** đủ Bảng ca; bảng ô ↔ bộ thử ở thân PR.
  - Đổi qua lại: `update_fact_with_neighbours` với `FactEdit::extend_previous`. `update_fact` giữ nghĩa cũ.
  - `UpdatePreview` thêm `emptied` (chỗ sẽ trống, ca 5) và `replaced` (bản ghi cùng mốc đầu bị thay, ca 4).
  - `wiki.v1`: `many_value_codes`, `base_values`. Hai hàm SQL cũ đã bỏ; `FactsMerge`, `FactsShift` nhận cổng Wiki.
  - `read_grid` cho P-E43: băng theo cảnh, một trường mỗi lượt, đi chung phép tính với `read_at`. Bên gọi kiểm hồ sơ và cận 100 × 300.
- **Ca 7:** bậc đổi qua lại đúng (`edit_holding`). **Kỹ năng chưa có hàm sửa**, phải xóa rồi ghi lại, thành hai lượt. Không sửa ở đây.
- **Ca 8:** 100 hồ sơ × 300 Chương, 5.000 dữ kiện: 59 ms (bản debug). Trên Wiki và Timeline thật, 1 hồ sơ × 1 Chương và 100 hồ sơ × 3 Chương cùng 37 câu SQL.
- **Đổi kỳ vọng:** chỉ `every_gap_carries_the_value_of_the_profile` (P-G14: trường nhiều điều nay có `base` cả ở chỗ có bản ghi). Bộ thử P-M47 không ca nào phải đổi. Ở `kiem_hop_dong.py` đổi `moc_state_at`.
- **Ngoài Phạm vi sửa:** `docs/phat-trien/sqlite/du_lieu_mau/moc_nhieu_canh.sql` (mới): mẫu cũ chỉ có một đơn vị kể, không dựng được bản giả có Chương nhiều cảnh.
- **Kiểm:** bộ kiểm đầy đủ ở `AGENTS.md` đạt, trừ 3 ca chỉ mục chỉ đọc của N5 (`rebuild_faults`) đỏ vì máy chạy bằng root; chạy lại bằng người dùng thường thì xanh.
- **Tiêu hao:** không đo được % hạn mức; 2 phiên.

**Quyết định TL 2/1, hai câu hỏi vòng đầu** (phiên 2, lấy `main` có ca 12c):

1. Ca 4 khi đã có bản ghi cùng mốc đầu: giữ cách đã làm.
2. Ca 12c đã sửa ở một chỗ, `coverage_at`, nên tra tại mốc, lưới, tìm theo khoảng, Lịch sử, xem trước, chặn ghi trùng và `relations_at` cùng một luật. Ca thử: năm ca cuối `reach_cases.rs`, `relations_at::an_open_end_lasts_through_the_chapter_it_starts_in`, ba ca ở bản giả `moc.v1`. Dấu «chưa rõ đến đâu» đọc ở biên cuối `unknown` của bản ghi trong `fact_history`, như trước phiếu này; `state_at` không thêm trường.
   Ghi tiếp ở giữa Chương đó vẫn theo P-G71 ca 11: điều để ngỏ hết ở đầu chắc chắn kế tiếp.

**Lấy `main` lần hai** (phiên 3): xung đột chỉ ở `tests/facts_contract.rs`, vì P-C52 đã dời khuôn kho mẫu sang `tests/common/contract_sample.rs`. Giữ khuôn chung, Truyện nhiều cảnh nạp thêm ở `facts_contract.rs`; khuôn chung thêm `feature_of`, mở `Dir::workspace`. Không đổi mã sản phẩm.

**Câu hỏi cho TL:** không còn.
