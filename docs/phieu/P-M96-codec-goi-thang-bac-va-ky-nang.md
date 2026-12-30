# P-M96 · Gói sao lưu mang thang cấp bậc và cây kỹ năng

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói; [P-E36](P-E36-lenh-tauri-quan-he.md).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 6. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Tên hàm đổi ID con sửa 29/12 theo mô phỏng [#1075](https://github.com/nguyenvanhoang0/Lilikan/pull/1075). TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 10. TL sửa theo mô phỏng [#1162](https://github.com/nguyenvanhoang0/Lilikan/pull/1162) 29/12. [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1130.md), mục 6. TL sửa theo mô phỏng [#1192](https://github.com/nguyenvanhoang0/Lilikan/pull/1192) 29/12.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N10) · **Mô phỏng** #1192 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M55](P-M55-cay-ky-nang.md) đã gộp #1071) ([P-M84](P-M84-codec-goi-quan-he.md) đã gộp #1199); **Mở khóa** [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md)

## Mục lục đọc

**12 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M96`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m03_rel/0005_rank_holdings.sql` | dòng 1–32 | 1–32 | 184 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 104–126 | 104–126 | 135 |
| 3 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 153–182 | 153–182 | 161 |
| 4 | `docs/phat-trien/sqlite/workspace/m03_rel/0006_skill_learned.sql` | dòng 1–42 | 1–42 | 213 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 119–249 | 119–249 | 389 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/ranks/holdings.rs` | dòng 206–215 | 206–215 | 37 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/skills/learned.rs` | dòng 240–248 | 240–248 | 25 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 283–301 | 283–301 | 62 |
| 9 | `docs/phieu/P-M84-codec-goi-quan-he.md` | dòng 31–87 | 31–87 | 1.436 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 210–230 | 210–230 | 72 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1291–1299 | 1291–1299 | 51 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 162–201 | 162–201 | 263 |

## Mục tiêu

Truyện có hệ «Cảnh giới tu luyện», Hạnh giữ Trúc Cơ từ Chương 5, và cây «Kiếm thuật». Sao lưu rồi phục hồi: tra bậc và kỹ năng tại Chương 7 ra như cũ. Nay [P-M84](P-M84-codec-goi-quan-he.md) từ chối sao lưu Truyện này.

## Bất biến

1. Phục hồi vào kho trống rồi chụp lại ra gói giống từng byte phần `m03_rel`.
2. «Lấy bản gói» cho một hệ thay các bậc của hệ đó; bậc, kỹ năng ở kho còn được dùng mà gói không có thì **ở lại**, như ca 13, 14 của [P-M86](P-M86-codec-goi-menh-de.md).
3. Sao chép cả Truyện cấp ID mới cho **hệ, cây, lần giữ (`holding_id`), lần học (`learn_id`)**, đều là khóa toàn kho; mọi tham chiếu trong bản sao trỏ vào bản sao. **Mã bậc, mã kỹ năng giữ nguyên:** chỉ có nghĩa trong một hệ, như `answer_id` ở P-M86.
4. **«Lấy» một người là lấy trọn danh sách của người đó,** kể cả khi gói không còn hàng nào: gỡ bậc, gỡ kỹ năng là **xóa hẳn** hàng, nên không mang danh sách trống thì hàng cũ của máy ở lại mà không ai báo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Nhập lại cùng gói | không nhân đôi, không đổi, trừ sau ca 3 (bậc ở lại nên hệ khác gói, báo khác là đúng) |
| 3 | Lấy bản gói khi kho có bậc, kỹ năng đang dùng mà gói đã bỏ | bậc, kỹ năng đó ở lại, không mất lần giữ |
| 4 | Sao chép cả Truyện vào kho đang có, và vào kho **chưa** có Truyện gốc rồi nhập Truyện gốc | hai bản độc lập: sửa bậc bản sao không đổi bản gốc |
| 5 | Người giữ là hồ sơ đã gộp | ID hiện hành sau phục hồi như trước |
| 6 | Hệ, cây đang Lưu trữ | phục hồi vẫn ở Lưu trữ |
| 7 | Tắt `wiki.stat` rồi sao lưu | vẫn mang đủ |
| 8 | Lấy bản gói cho Hạnh, giữ hệ ở kho; lần giữ trong gói trỏ bậc kho không có | `conflict.state` nêu hệ, không hàng nào của `m03_rel` đổi |
| 9 | Như ca trên với cây kỹ năng, gồm kỹ năng làm điều kiện | như trên, nêu cây |
| 10 | Hạnh học, mất rồi học lại Kiếm khí | ba hàng, đúng thứ tự, đúng `lost` |
| 11 | Lấy Hạnh, gói không còn bậc hay kỹ năng nào của Hạnh; chiều ngược: máy trống, gói có hàng | hàng của máy bị gỡ; chiều ngược vẫn hỏi, không tự nhận |
| 12 | Gộp hồ sơ có bậc và kỹ năng, phục hồi rồi hoàn tác gộp; Gộp A vào B, B vào C, Sao chép Truyện rồi hoàn tác hai lần ở bản sao | hoàn tác được cả hai |
| 13 | Người giữ đã xóa vĩnh viễn; hồ sơ của kỹ năng ở ngoài gói; bậc có bậc cha | sao lưu được; phục hồi đúng |
| 14 | «Tạo bản sao» riêng Hạnh trong cùng Truyện | bản sao có bậc, kỹ năng như Hạnh, cùng hệ cũ; Hạnh không đổi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (codec) và bộ thử; bộ thử sao lưu ở adapter (codec đã đăng ký từ P-M84). Không migration, không lệnh mới.

## Hợp đồng

- Cài `PackageCodec`, `RestoreCodec` theo khuôn [P-M84](P-M84-codec-goi-quan-he.md), đổi ID lồng trong bản ghi khi Sao chép cả Truyện ngay trong `load_import`, so lại ở `verify_import`; `copy_origin` ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md)) chỉ dùng cho hệ và cây, vì N1 không ghi nguồn cho bản ghi con, và hai phương thức xem trước của [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md).
- Hai loại đối tượng mới: `rel_rank_system` (kèm các bậc), `rel_skill_tree` (kèm kỹ năng, điều kiện). Lần giữ và lần học theo quyết định của **người giữ**: một bản ghi con `rel_holder` cho mỗi hồ sơ **do Truyện sở hữu** (kể cả đang Lưu trữ, đã gộp; bỏ hồ sơ Dùng chung), cha `("holder_id", "wiki_profile")` khai ở cả `capture_parent` và `import_parent`, `supports_incoming` nhận loại này; ID **trong gói** là ID người giữ, chứa cả hai danh sách, **kể cả khi trống**, chụp ở Truyện có ít nhất một hệ hoặc cây. Thứ tự nạp: hệ và bậc (bậc cha trước), cây và kỹ năng, điều kiện, rồi lần giữ, lần học.
- Bảng lần học là bảng ở `0006_skill_learned.sql`: khóa `learn_id`, cột `lost`, một kỹ năng nhiều hàng theo mốc. Mang đủ `context_names`, `parent_rank_id`, `name_pattern`, `sub_spec` của hệ và bậc; lần giữ ở mốc thế giới mang nguyên như P-M84.
- **Nhận ra bản sao:** N1 cấp cho bản ghi con một ID khác ID mới của người giữ, nên hai ID khác nhau nghĩa là đang Sao chép. `validate` chạy sau khi đổi ID, không so hai ID này.
- **ID mới của lần giữ** băm từ ID cũ và ID **mới của hệ** (lần học: của cây). Hệ không đổi, tức Sao chép riêng một người, thì băm với ID mới của người giữ.
- `remap_merge_part` của M3 đổi `holdings`, `learned` trong nhật ký gộp bằng **đúng công thức đó**: ID lồng nên hàm `ids` không biết. Băm theo người giữ trước thì hỏng khi gộp hai lần.
- Hồ sơ của kỹ năng ở ngoài gói: khai như đầu quan hệ ở P-M84. Người giữ đã xóa vĩnh viễn: không mang lần giữ, không làm hỏng lượt sao lưu.
- Bỏ chỗ từ chối của [P-M84](P-M84-codec-goi-quan-he.md) cho bảy bảng này; `rel_rank_links`, `rel_goals`, `rel_commitments`, `rel_adjacency`, `rel_inference_marks` có hàng thì vẫn từ chối (đổi ca 8 của P-M84 sang `rel_goals`); gói cũ không có hai loại này vẫn nhập được.
- **«Không ghi gì» ở ca 8, 9** là không ghi hàng nào của `m03_rel`; phần nền đã vào thì nhập lại được. Kho không đổi gì thì chờ [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md), bên gộp sau nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 20 hệ, 300 kỹ năng, 5.000 lần giữ.
- **Ngoài miền:** gói từ bản app mới hơn.

## Tiến độ

- [x] Kế hoạch: không nộp, viết mã ngay theo `lam-tu-dong.md` mục 4
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử chung của codec (chụp, phục hồi, nhập, Sao chép Truyện) đạt; kho mẫu đợt 4 đi trọn vòng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1399 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1399 đã duyệt Đạt.

## Không làm

Lệnh Tauri; giao diện.

## Bàn giao

- **Đã đọc** 12/12. Đọc thêm vì Điểm nối không đủ: `package/` của M3 (chính chỗ sửa), `package/codecs.rs`, `import/apply/modules.rs`, `import/reconcile/children.rs`, `unfinished.rs` (quyết định của bản ghi con), báo cáo mô phỏng #1192.
- **Đã xong:** Truyện có hệ cấp bậc, cây kỹ năng sao lưu, phục hồi, nhập, lấy bản gói và Sao chép được. Mã mới ở `package/progress.rs`, `package/progress_wire.rs`; `remap_log` tính lại ID lồng bằng cùng hàm `copied_row`.
- **Lần giữ, lần học ở cảnh** nạp ở `load_links` như khoảng của quan hệ, vì M4 nạp sau M3. Đích vẫn kiểm ngay ở lô M3 nên ca 8, 9 dừng trước khi chốt hàng nào.
- **Điểm nối cho [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md):** lỗi ca 8, 9 là `conflict.state`, `fields[0] = {field: "rel_rank_system:<id>" hoặc "rel_skill_tree:<id>", reason_key: "missing_record"}`.
- **Ca:** `tests/relation_package/progress.rs` 15 ca và một ca adapter. Trên mã cũ cả 15 đỏ vì `unsupported_table`. Phá thử bảy chỗ thì đúng ca tương ứng đỏ (bảng ở thân PR). Ca 8 của P-M84 chuyển sang `rel_goals`.
- **Kiểm** trên Linux: fmt, clippy, các bộ kiểm Python đạt; `cargo test` chỉ đỏ ba ca `p_c13_…` về chỉ mục chỉ đọc vì chạy bằng root, đạt khi chạy bằng người dùng thường. Đo 20 hệ, 300 kỹ năng, 5.000 lần giữ (bản debug): chụp 0,2 giây, phục hồi 0,7 giây, Sao chép 0,7 giây. Chưa chạy trên Windows, chờ CI.
- **Tiêu hao:** một phiên, không đo được hạn mức.

**Còn mở**

- «Kho mẫu đợt 4» chưa có trong repo (như P-M99 đã ghi) nên ô Nghiệm thu đó để trống.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất)

1. Bậc ở lại máy (ca 3) trùng số thứ tự với bậc của gói thì hai bậc bị so là ngang nhau. Đã chọn: bậc ở lại xuống cuối thang, tác giả tự xếp lại.
2. Kỹ năng còn là điều kiện của kỹ năng ở lại cũng tính là «còn được dùng», như `remove_skill`.
3. Từ lúc sao lưu, máy đã gộp Hạnh sang người khác, rồi «Lấy» Hạnh từ gói cũ: lần giữ mang ID đó đang ở người kia. Đã chọn `conflict.state`, không đổi hàng nào của M3. Lấy cả hai người cũng bị Wiki từ chối vì hồ sơ đã gộp khác.
4. Kỹ năng gắn thẳng hồ sơ Thư viện (M3 cho phép, không cần tham chiếu Dùng chung): sao lưu riêng Truyện khai hồ sơ đó ở ngoài gói, không từ chối như đầu quan hệ.

**Đóng phiếu (TL, 30/12):** PR #1399 đã gộp vào `main` qua PR ghép #1446. Câu «kho mẫu đợt 4»: coi là đạt bằng các bộ thử codec sẵn có.
