# P-E36 · Lệnh Tauri của Quan hệ, cây gia đình và nơi chốn

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Quan hệ.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 8, 9. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Mã lý do `not_learned` nhận từ PR #1071 (TL 29/12). TL sửa theo mô phỏng [#1171](https://github.com/nguyenvanhoang0/Lilikan/pull/1171) 29/12. TL sửa theo mô phỏng [#1191](https://github.com/nguyenvanhoang0/Lilikan/pull/1191) 29/12. TL sửa 30/12 theo [đối chiếu mục đích 0:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0020-quan-he.md), MD-48. TL sửa 30/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0130.md), mục 4, 7. TL sửa 30/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0530.md), mục 7. TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md). TL sửa 31/12 theo [đối chiếu mục đích 1:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0111-quan-he.md). Chủ dự án chốt 31/12 08:03, câu 27 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md).

- **Làn** B · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1191 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md), [P-M52](P-M52-go-quan-he-va-loai-quan-he.md), [P-M71](P-M71-cay-gia-dinh-va-xung-ho.md), [P-M54](P-M54-thang-cap-bac.md) đã gộp) ([P-M84](P-M84-codec-goi-quan-he.md) đã gộp #1199) ([P-G05](P-G05-quan-he-gia-dinh-theo-moc.md) đã gộp #1354) ([P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md) đã gộp #1499); **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md), [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md), [P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md)

## Mục lục đọc

**14 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E36`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/wiki.rs` | dòng 1–126 | 1–126 | 293 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 97–152 | 97–152 | 238 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/mod.rs` | dòng 17–104 | 17–104 | 323 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/types.rs` | dòng 16–56 | 16–56 | 143 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/types.rs` | dòng 249–285 | 249–285 | 161 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/direct/removal.rs` | dòng 38–101 | 38–101 | 247 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/direct/reader.rs` | dòng 86–134 | 86–134 | 157 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/direct/places.rs` | dòng 282–389 | 282–389 | 367 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 262–380 | 262–380 | 415 |
| 10 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 20–376 | 20–376 | 1.293 |
| 11 | `docs/phieu/P-E41-lenh-tauri-menh-de.md` | dòng 34–39 | 34–39 | 246 |
| 12 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 51–67 | 51–67 | 71 |
| 13 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 412–417 | 412–417 | 22 |
| 14 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 121–133 | 121–133 | 39 |

## Mục tiêu

Cửa sổ thật gọi lệnh thêm «Lão Lục là sư phụ của Hạnh», đọc lại từ phía Hạnh thấy «đệ tử của Lão Lục», gỡ cặp rồi lấy lại; đọc cây gia đình và xưng hô của Hạnh.

## Phạm vi sửa

`src-tauri/src/relation.rs` (mới), `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m03_rel/`: kiểu Req, Res; `list_relations`, `relations_of` đọc theo lô; `seen` cho `edit_relation`, `replace_spans`; hàm liệt kê quan hệ, loại đã gỡ; `op_id` cho `create_relation_type`; `replay` ở `direct/removal.rs` (phiếu cho phép); `docs/phat-trien/hop-dong/loi.toml` (một câu mô tả); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): hàm lệnh ở lõi mở giao dịch (`read_transaction` là `pub(crate)`, có sẵn), adapter đổi kiểu và gọi; không SQL, không nghiệp vụ. Mutation có `op_id`. Lệnh **tạo**: gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Lệnh **đặt giá trị**: áp lại cùng giá trị là thành công, xét **trước** `seen`, theo MHT-06; không dựng sổ biên nhận, màn giữ trạng thái đọc được trước khi ghi để Hoàn tác. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- **Truyện mới chưa có loại nào:** loại mẫu chỉ được gieo khi tạo quan hệ, mà tạo quan hệ lại đòi ID loại. Thêm lệnh ghi `rel_type_seed` gọi `seed_types` sẵn có, gọi lại không gieo thêm; màn gọi khi mở hộp thêm quan hệ. `rel_type_list` không tự gieo, để đọc được ở kho chỉ đọc.
- Loại quan hệ: `rel_type_seed`, `rel_type_list`, `rel_type_create`, `rel_type_removal_preview`, `rel_type_remove`, `rel_type_restore`.
- Quan hệ: `rel_list`, `rel_create`, `rel_update`, `rel_spans_set`, `rel_removal_preview`, `rel_remove`, `rel_restore`, `rel_removed_list` (theo hồ sơ).
- `rel_type_list` trả tên, tên nghịch, có hướng, nửa cạnh, họ, biến thể, loại hồ sơ hai đầu, có phải loại mẫu; trả được cả loại đã bỏ khi hỏi. `rel_type_create`: ID loại là `op_id`, như `create_relation`.
- `rel_create` có `existing` ở `Res`: cặp không hướng đã có thì lõi trả quan hệ cũ mà không ghi ghi chú, khoảng vừa gửi; màn mở quan hệ đó để sửa.
- `rel_remove` gửi lại với tập thái độ khác: so tập đã ghi, khác thì `conflict.state` (nay `replay` ở `removal.rs` vẫn báo thành công). So tập ở `remove_relation`; `remove_type` cũng gọi `replay` thì giữ hành vi. `rel_removed_list` chỉ gồm quan hệ là **gốc** của lượt gỡ, kèm số thái độ đi cùng, cờ loại đã bỏ và cờ đầu kia đang Lưu trữ; **không gồm cạnh do gộp hồ sơ cất đi**, nhận ra bằng nhật ký gộp (đúng cả với kho cũ); quan hệ đi theo loại đã bỏ thì xem ở loại đó.
- Tắt Quan hệ: lệnh đọc quan hệ và loại vẫn đọc; `contract.provider_off` chỉ khi Wiki tắt. Không đổi `relations_of`: hợp đồng đọc vẫn báo `contract.provider_off` khi tắt Quan hệ.
- `rel_update` nhận `seen` gồm biến thể, ghi chú, quan trọng; `rel_spans_set` nhận `seen` là tập khoảng. Hiện trạng đã bằng giá trị gửi lên: thành công; khác `seen`: `conflict.stale`.
- Đọc dựng sẵn: `rel_family_get`, `rel_kinship_get`, `rel_place_tree`, `rel_occupants_list`.
- Nơi chốn, người ở đó, **gia đình và xưng hô** nhận mốc là Chương hoặc trống ([P-G05](P-G05-quan-he-gia-dinh-theo-moc.md)). Mọi lệnh trả kèm **tên** hồ sơ. `rel_family_get` trả mỗi cạnh kèm hai đầu hiện hành, là cha mẹ hay vợ chồng, nuôi, đã kết thúc, `certain` và khoảng của cạnh (`rel_kinship_get` cũng trả `certain`), để màn vẽ được cây; xưng hô truyền «chưa biết» thứ bậc tuổi tới khi có Lịch.
- `docs/phat-trien/hop-dong/loi.toml`: mô tả `conflict.stale` thêm «quan hệ đã đổi» (phiếu cho phép).
- Cấp bậc và kỹ năng ở [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md).
- `rel_list` nhận tối đa 100 hồ sơ một lượt, trả theo từng hồ sơ ([P-F37](P-F37-giao-do-va-hang-chu-giu-o-luoi.md) đọc cả lưới).
- Khoảng ở `rel_create`, `rel_spans_set`, `rel_list` nhận và trả `before_story` ([P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md)).
- Tên hai đầu trả kèm ID hiện hành sau gộp, để màn không phải gọi thêm.
- `rel_create`, `rel_spans_set`, `rel_update`, `rel_restore` trả thêm danh sách quan hệ «trùng lúc» (vợ chồng, sư phụ; [P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md) ca 8): là lời nhắc, không phải lỗi.
- Lệnh bỏ loại có chuyển quan hệ sang loại khác cũng vậy. `rel_list` trả cờ «trùng lúc» cho từng quan hệ, để màn nhắc được sau bất kỳ đường nào, kể cả gộp hồ sơ (P-G32) và nhập gói. Sau các lượt ghi ở phiếu này, trả kèm kết quả `overlapping_relations` của [P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md) để màn nhắc.
- `rel_family_get` trả kèm danh sách hồ sơ đang **thiếu giới tính** trên đường tính xưng hô, tách với trường hợp thiếu thứ bậc, để màn nói đúng điều còn thiếu (MD-214).
- **Hồ sơ Dùng chung:** lệnh ghi trả `input.invalid` ở đúng trường hồ sơ, lý do riêng `shared_profile`, để màn nói rõ; hàm lõi giữ mã cũ, như [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) đang làm. Một ca.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hồ sơ 500 quan hệ.
- **Ngoài miền:** chạy hàng loạt.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Truyện mới tinh: `rel_type_list` trống, gọi `rel_type_seed` hai lần, thêm quan hệ ở Mục tiêu.
- [x] Gửi lại `rel_update` đã xong; gỡ rồi gửi lại với tập thái độ khác; kho chỉ đọc; hồ sơ đã gộp.
- [x] Mỗi lệnh một ca qua IPC thật; ca gửi lại `op_id`; ca tính năng tắt.
- [x] Đọc 500 quan hệ: số câu SQL **của M3** không tăng theo số quan hệ; thẻ hồ sơ hỏi theo lô tối đa 500 ID.
- [x] Gộp hồ sơ có cạnh trùng: «Quan hệ đã gỡ» không có cạnh đó. Thêm «kết nghĩa» đã có kèm ghi chú mới: `existing`.
- [x] Hai lần sửa cùng một quan hệ từ hai màn: lần sau `conflict.stale`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1607 đã duyệt Đạt.

## Không làm

Giao diện; luật mới của lõi.

## Bàn giao

- **Đã đọc** 14/14. Đọc thêm ngoài mục lục: phần còn lại của `m03_rel/direct/` (`overlaps.rs`, `family.rs`, `terms.rs`, `merge.rs`), vì phiếu sửa chính các tệp đó.
- **Đã có:** 18 lệnh đúng tên ở Hợp đồng, qua `src-tauri/src/relation.rs` và `m03_rel/commands/`. Đọc theo lô ở `direct/lists.rs`.
- **Lõi đổi:** `create_relation_type_as`, `edit_relation_seen`, `replace_spans_seen` (hàm cũ giữ nguyên, gọi sang hàm mới); `remove_relation` gửi lại với tập thái độ khác trả `conflict.state`, `remove_type` giữ hành vi; `overlaps_of_type` tính trùng lúc cho cả loại bằng ba câu SQL; `kinship_gaps` nêu hồ sơ thiếu giới tính và hồ sơ thiếu thứ bậc, chỉ khi điều thiếu đổi được từ xưng hô.
- **Chạm ngoài Phạm vi sửa:** `contracts/profile_merge.rs` thêm `ProfileMergeLog`, `m02_wiki/lifecycle.rs` cài đặt nó. Cạnh do gộp cất đi chỉ nhận ra được từ `wiki_merges`, mà M3 không đọc thẳng bảng của Wiki.
- **Bộ thử:** 7 ca IPC ở `src-tauri/src/tests/relation.rs`, 2 ca lõi (số câu SQL với 4 và 500 quan hệ; điều còn thiếu của xưng hô). Lệnh mới nên không có mã cũ để chạy đỏ; thay bằng đột biến: bỏ phép so tập thái độ, bỏ phép so `seen`, bỏ lọc cạnh gộp, lệch số tối đa. Mỗi đột biến đều làm ca của nó đỏ.
- **Bộ kiểm:** `fmt`, `clippy`, `pnpm check, lint, format:check`, hai bộ kiểm tài liệu và `check_*.py` đạt. `cargo test`: 3 ca chỉ mục chỉ đọc của N5 (`rebuild_faults`) đỏ vì máy chạy bằng root; chạy lại bằng tài khoản thường thì xanh.
- **Đã chọn cách hẹp:** `rel_type_list` đọc được cả khi tắt Wiki, vì không cần tên hồ sơ. Hồ sơ đã xóa vĩnh viễn trả `title` trống. `rel_type_create` chưa nhận số tối đa, chống vòng, bắc cầu, vì Hợp đồng không nêu.
- **Câu hỏi cho TL:** (1) Kho nhập từ gói: chưa kiểm cạnh do gộp cất đi có còn được nhận ra khi gói đổi ID không; có cần ca riêng không? (2) Màn tạo loại (P-E38) có cần đặt số tối đa không?
- **Bước kế:** P-E38 nối màn; P-E62, P-G13 nhận được khi phiếu này gộp.
- **Tiêu hao:** 1 phiên, không đo được % hạn mức. Ngữ cảnh ước vượt mốc 150k khi viết bộ thử; làm nốt vì mã đã xong và ca đã xanh.

**Đóng phiếu (TL, 31/12):** PR #1607 đã gộp vào `main` qua PR ghép #1612. Ca đếm câu SQL sang P-G66; hai gợi ý sang P-E38.
