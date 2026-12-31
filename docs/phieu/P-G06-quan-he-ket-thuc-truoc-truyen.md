# P-G06 · Quan hệ đã kết thúc trước khi truyện bắt đầu (lõi)

- **Tạo lúc** 2026-12-30 00:55 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, sao lưu và nhập gói.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 0:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0020-quan-he.md), MD-49. Theo khuôn «Nền» của [P-K03](P-K03-menh-de-bat-dau-o-nen.md). TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 6, 7, 10. Chủ dự án chốt 30/12 14:09 theo đề xuất. (vợ chồng, sư phụ thứ hai). TL sửa 30/12 theo mô phỏng [#1453](https://github.com/nguyenvanhoang0/Lilikan/pull/1453). TL chốt 30/12 theo mô phỏng vòng 2 [#1469](https://github.com/nguyenvanhoang0/Lilikan/pull/1469). TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md).

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N8), Schema, Hợp đồng · **Mô phỏng** #1469 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M84](P-M84-codec-goi-quan-he.md) đã gộp #1199) ([P-G05](P-G05-quan-he-gia-dinh-theo-moc.md) đã gộp #1354); **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md), [P-E36](P-E36-lenh-tauri-quan-he.md)

## Mục lục đọc

**12 mục · khoảng 4.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G06`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 55–80 | 55–80 | 161 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 113–269 | 113–269 | 598 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 64–268 | 64–268 | 774 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 43–301 | 43–301 | 889 |
| 5 | `docs/phieu/P-K03-menh-de-bat-dau-o-nen.md` | dòng 24–75 | 24–75 | 918 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 69–122 | 69–122 | 233 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 342–483 | 342–483 | 450 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 61–95 | 61–95 | 114 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/direct/coverage.rs` | dòng 19–42 | 19–42 | 120 |
| 10 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 21–66 | 21–66 | 139 |
| 11 | `crates/lilikan-core/src/modules/m07_facts/relations.rs` | dòng 88–112 | 88–112 | 95 |
| 12 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/batch.rs` | dòng 28–62 | 28–62 | 141 |

## Mục tiêu

Vợ trước của Sơn mất mười năm trước Chương 1. Tác giả ghi quan hệ vợ chồng đó là «Trước truyện»: hồ sơ Sơn hiện «vợ (đã kết thúc trước truyện)», vợ sau ghi được, và Hạnh không có hai «thím». Nay «Chưa rõ» vẫn tính là vợ hiện tại, «Luôn có» thì chặn vợ sau.

## Bất biến

1. Quan hệ «Trước truyện» không có hiệu lực ở mọi Chương, mọi cảnh.
2. Không tính vào tối đa của loại, không tính là đang cùng tồn tại. Xét vòng thì chỉ tính với loại **cha mẹ**; loại khác (chỉ huy, sư phụ, nằm trong) nay chỉ xét quan hệ cùng lúc, nên «Trước truyện» không tính.
3. Kho và gói cũ đọc như trước, không khoảng nào đổi nghĩa.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, kể cả khi Truyện chưa có Chương nào | như Mục tiêu |
| 2 | Vợ chồng «Trước truyện», hỏi gia đình và xưng hô, có mốc và không mốc | `former`, không suy tiếp qua cạnh đó |
| 3 | Cha nuôi «Trước truyện» | hiện ở danh sách, không ở cây tại mốc nào |
| 4 | Vừa «Trước truyện» vừa có Chương hay cảnh ở cùng khoảng; hai khoảng của một quan hệ, một «Trước truyện», một từ Chương 40 | `input.invalid`; hợp lệ, chỉ có hiệu lực từ Chương 40 |
| 5 | Đổi «Chưa rõ» thành «Trước truyện» rồi đổi lại; `seen` lệch | theo luật của `replace_spans`; `conflict.stale` ở lệnh |
| 6 | Sao lưu, phục hồi, nhập gói vào kho có và không có quan hệ đó; gói cũ | giữ nguyên; gói cũ đọc được |
| 6b | Lão Lục chỉ huy Hạnh trước truyện, nay Hạnh chỉ huy Lão Lục; con làm cha mẹ của người từng là cha mẹ mình trước truyện | ghi được; báo vòng |
| 6c | «Đang ở» Bến Gió trước truyện | không hiện ở cây nơi chốn, kể cả khi không chọn mốc |
| 6d | Gộp hai hồ sơ, một quan hệ «Trước truyện», một «Chưa rõ» | giữ cả hai (`same_periods` nay chỉ so hai đầu) |
| 7 | Dữ kiện theo mốc (M7) hỏi quan hệ ở Chương 1 | không có hiệu lực, không báo «quá số lượng» |
| 8 | Sơn đang có vợ là Lan, thêm vợ thứ hai cùng khoảng; đệ tử có sư phụ thứ hai | **ghi được**, `overlapping_relations` trả quan hệ đang trùng lúc để màn nhắc; nay trả `max_count_exceeded` (chủ dự án chốt 30/12 14:09: chỉ nhắc, không chặn) |
| 8b | Vợ kế từ Chương 40, vợ trước kết thúc ở Chương 30 | ghi được, không nhắc |
| 8c | Cha ruột thứ ba; nơi chốn nằm trong hai nơi; vật có hai người giữ cùng lúc | vẫn chặn như nay |
| 8d | Đổi biến thể, lấy lại, chuyển loại, gộp hồ sơ thành hai vợ | được, không báo lỗi; M7 vẫn đánh dấu «quá số lượng» để xem lại |
| 9 | Ông nội từng nhận nuôi cháu (Chương 18–25), hỏi ở Chương 30 | vai đã kết thúc nhường cho vai còn hiệu lực: trở lại «ông nội»; chỉ có vai đã kết thúc thì trả vai đó như nay (TL chọn theo duyệt #1354, chủ dự án đổi được) |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` và bộ thử, gồm codec của P-M84; `crates/lilikan-core/src/contracts/rel.rs` và JSON Schema tương ứng (một trường, phiếu cho phép); `docs/phat-trien/sqlite/workspace/m03_rel/` (một migration mới, số kế tiếp); `crates/lilikan-core/src/modules/m07_facts/relations.rs` nếu phép xét khoảng nằm ở đó; `docs/phat-trien/hop-dong/doc/rel.v1.toml`, `gia/rel.v1.json`, `kiem_hop_dong.py`; `crates/lilikan-core/tests/`.

## Hợp đồng

- Trong kho: thêm cột cờ `before_story` ở `rel_spans`, mặc định 0. Khi bằng 1 thì hai đầu là `unknown` và không có Chương, cảnh hay giờ. Không đổi `CHECK` của `start_mode`, `end_mode`, nên không dựng lại bảng.
- Trong mã: một dạng riêng của khoảng, không phải cặp «Chưa rõ, Chưa rõ» kèm cờ dễ quên.
- `rel.v1` trả `before_story`; bên đọc cũ không gặp trường này thì vẫn chạy.
- **Giới hạn chỉ nhắc:** một hàm thuần ở `contracts/rel.rs` trả «chặn» hay «nhắc» theo mã loại (`builtin_code`); chỉ `spouse`, `mentor` là nhắc. `max_count` trong kho giữ nguyên, không migration cho phần này. Nhắc chỉ khi hai khoảng chồng nhau, «Chưa rõ», và biên là cảnh khi Timeline tắt, tính là có thể chồng. «Trước truyện» không bao giờ nhắc.
- **Trả lời nhắc bằng một hàm đọc riêng** `overlapping_relations(vault, wiki, timeline, context, relation)`, xếp biên cảnh bằng `Ranks` như `family::kinship`, trả ID các quan hệ đang trùng lúc; các hàm ghi giữ chữ ký như nay, nên không phải sửa mọi nơi gọi. Lệnh ở [P-E36](P-E36-lenh-tauri-quan-he.md) gọi nó sau các lượt ghi của mình (tạo, sửa khoảng, lấy lại, chuyển loại) và ở `rel_list`.
- `graph.rs`: loại `parent` có lượt xét vòng riêng, tính cả cạnh «Trước truyện» và «Chưa rõ» (ca 6b). Đường chuyển loại đi qua `direct/removal/batch.rs`: áp cùng luật ở đó (ca 6b, 8d). `before_story` trong `rel.v1` không bắt buộc, vắng là `false`.
- Bổ sung bộ thử của P-G05: ca «Yếu» không chặn «yêu» phải chèn «Yếu» **trước** lượt gieo đầu, nay câu kiểm đó không bao giờ đỏ (duyệt #1354).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** năm cụ thể trước truyện (chờ Lịch); quan hệ kết thúc rồi nối lại trước truyện.

## Tiến độ

- [x] Kế hoạch (bỏ, theo `lam-tu-dong.md` mục 4.5)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 4 đỏ trước khi sửa.
- [x] Bộ thử của P-M42, P-M52, P-M53, P-M71, P-M84, P-G05 đạt. Chỉ được đổi kỳ vọng ở các ca đòi `max_count_exceeded` trên «sư phụ của», «vợ chồng» (mười chỗ, kể tên ở Bàn giao): chuyển sang một loại vẫn chặn, hoặc đòi ghi được kèm nhắc.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1499 đã duyệt Đạt.

## Không làm

Ô chọn trên màn ([P-E38](P-E38-noi-man-quan-he.md)).

## Bàn giao

- **Đã đọc 12/12 mục phiếu, 12/12 mục bước, 1/1 mục `ma-rust`.** Đọc thêm: phần còn lại của `m03_rel/direct*`, `ranks/read.rs`, `package/`, `m07_facts/relations.rs` và bộ thử của chúng, vì kiểu `Span` đổi ở đó; mô phỏng #1453, #1469.
- **Đã xong:**
  - `Span` có `period` là `BeforeStory` hoặc `Between`; `Span::from_parts` là chỗ duy nhất ghép từ dạng phẳng và từ chối «vừa Trước truyện vừa có biên». Migration `0007` thêm cột `before_story` kèm `CHECK`.
  - Vòng cha mẹ (`Rules::timeless`): cạnh «Trước truyện» hay có đầu «Chưa rõ» góp đường đi ở mọi lát, không chiếm chỗ; dùng ở cả `graph.rs` và `removal/batch.rs`.
  - `limit_policy` ở `contracts/rel.rs`; `overlapping_relations` ở `direct/overlaps.rs`, P-E36 gọi hàm này.
  - Vai đã kết thúc nhường vai còn hiệu lực (ca 9). Gói cũ thiếu trường thì coi là 0; nhật ký gộp cũ đọc được.
- **Bộ thử:** `tests/direct/before_story.rs` (ca 1, 4, 5, 6b, 6d, 8–8d), `tests/direct/family/before_story.rs` (1–4, 9), `places.rs` (6c), `reader.rs` (hợp đồng), `tests/relation_package.rs` (6), `tests/relations_at.rs` (7, 8d). Bỏ từng luật thì đúng ca của nó đỏ. Ca 8c là hồi quy.
- **Kỳ vọng cũ đã đổi, chỉ đổi loại, giữ câu kiểm:** sang «chỉ huy trực tiếp» ở `limits_target`, `includes_last_chapter`, `restores_only_without_overlap`, `single_chapter_counts…` (ba chỗ), `zero_boundaries…`, `names_incoming_conflict`, `earlier_limit_before_duplicate`; `limits_both_ends…` dùng loại tự đặt không hướng. Ngoài mười chỗ phiếu kể: `limit`, `retry` ở `tests/profile_merge.rs` cũng dựa vào sư phụ bị chặn.
- **Ngoài Phạm vi sửa:** một dòng ở `m07_facts/tests/states/relation_cases.rs`, vì `rel::Span` thêm trường; `app/src/lib/samples/workspace.json` thêm `before_story: 0` ở sáu khoảng, vì dữ liệu mẫu phải đủ cột sau mọi migration.
- **Sửa theo duyệt vòng 1 (301724-24183):**
  - Chặn, dữ liệu mẫu thiếu cột: trước khi sửa, `node --test` hai tệp `workspace-world`, `workspace-round-four` đỏ 10 ca, nay 63/63.
  - Nên sửa, vòng «Chưa rõ» có sẵn chặn mọi lượt chuyển sang cha mẹ: `removal/batch.rs` chỉ báo vòng có đi qua cặp đang chuyển, như `graph::validate`. Bộ thử `an_old_cycle_does_not_block_an_unrelated_conversion`, đỏ `cycle` trên mã cũ. Lấy lại từ Lưu trữ giữ như câu hỏi 2.
- **Bộ kiểm tại máy:** đạt, trừ ba ca `p_c13_…read_only…`, `…denies_effective_index_write…` ở `rebuild_faults.rs`: phiên chạy bằng root nên tệp chỉ đọc vẫn ghi được; chạy bằng tài khoản thường thì đạt.
- **Trùng tệp:** #1473 ở `merge.rs`, #1411 ở `kiem_hop_dong.py`, #1498 và #1411 ở `workspace.json`. Bên gộp sau lấy `main`.
- **Câu hỏi cho TL:**
  1. Cha mẹ **ruột** «Trước truyện» vẫn là cha mẹ ở mọi mốc trong gia đình, theo luật P-G05; M7 thì không tính. Đúng ý không?
  2. Vòng cha mẹ có đầu «Chưa rõ» nay bị chặn. Kho cũ lỡ có vòng đó vẫn mở và đọc được, nhưng lấy lại từ Lưu trữ thì báo vòng. Chấp nhận không?
  3. Bảng loại mẫu trong đặc tả 30/11 §4.3 còn ghi vợ chồng, sư phụ «tối đa 1»; cần thêm «chỉ nhắc».
- **Tiêu hao:** 1 phiên, không có số đo. Ngữ cảnh ước tính đã qua mốc 150k token; làm nốt vì phần còn lại chỉ là bộ kiểm.

**Đóng phiếu (TL, 30/12):** PR #1499 đã gộp vào `main` qua PR ghép #1589. Hai câu của vòng 1 đã chốt 30/12: vợ chồng, sư phụ thứ hai chỉ nhắc, không chặn.
