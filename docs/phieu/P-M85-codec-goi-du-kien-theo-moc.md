# P-M85 · Dữ kiện theo mốc đi qua sao lưu, phục hồi và nhập gói: codec của M7

- **Tạo lúc** 2026-12-26 18:32 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói của Truyện có dữ kiện theo mốc; lệnh và giao diện Wiki × Timeline 9-7 (dự kiến).
- **Bản sửa của** Không có. Hàng 9-6 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), mục PK-04 của báo cáo rà soát (#521). Chủ dự án đồng ý viết 26/12 18:24. Dữ kiện không có dòng trong sổ đối tượng nên hiện nay sao lưu **vẫn báo xong mà không mang dữ kiện nào**. App chưa có lệnh ghi dữ kiện, vì vậy chưa ai mất dữ liệu; phiếu này phải gộp trước lệnh đó. Sửa 28/12 (TL) theo mô phỏng #948, chủ dự án đồng ý 28/12 07:37: cảnh đã xóa hẳn, phạm vi thay chuỗi, `import_child_present`, ca 15, 16. Sửa 28/12 (TL) theo báo cáo 28/12 13:30, chủ dự án đồng ý 28/12 14:00: cách mang biên trỏ cảnh đã xóa vĩnh viễn, tên bảng theo DDL, nhật ký gộp có cả giá trị quan hệ. Sửa 28/12 (TL) theo mô phỏng #1004, chủ dự án đồng ý 28/12 21:11: chỗ kiểm `profile_kind`, dạng của `value`, kho đích có hàng chưa mang được, ID dạng 16 byte trong nhật ký gộp, liên kết tới việc Cần xử lý ở bản sao. Ca nhập gói rồi xét lại nhận từ P-A84 theo mô phỏng [#1105](https://github.com/nguyenvanhoang0/Lilikan/pull/1105). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** — · **Mô phỏng** #1004 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** ; [P-M63](P-M63-giu-ban-ghi-da-go.md), [P-M68](P-M68-quan-he-tai-moc.md), [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md), [P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md) đã gộp ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082) ([P-M84](P-M84-codec-goi-quan-he.md) đã gộp #1199); **Mở khóa** 9-7 (Kế hoạch đợt 4), [P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md), [P-K02](P-K02-du-kien-theo-doan-van.md), [P-K01](P-K01-du-kien-theo-moc-the-gioi.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), [P-K23](P-K23-nguon-cua-du-kien.md)

## Mục lục đọc

**16 mục · khoảng 6.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M85`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 42–295 | 42–295 | 1.437 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 111–217 | 111–217 | 606 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 104–269 | 104–269 | 503 |
| 4 | `crates/lilikan-core/src/modules/m09_pub/codec/load.rs` | dòng 1–243 | 1–243 | 775 |
| 5 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 28–140 | 28–140 | 355 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 207–336 | 207–336 | 328 |
| 7 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 163–466 | 163–466 | 924 |
| 8 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 10–56 | 10–56 | 299 |
| 9 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 89–135 | 89–135 | 315 |
| 10 | `src-tauri/src/backup.rs` | dòng 36–82 | 36–82 | 189 |
| 11 | `docs/phat-trien/sqlite/workspace/m07_moc/0003_giu_ban_ghi_da_go.sql` | dòng 1–5 | 1–5 | 52 |
| 12 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 298–314 | 298–314 | 58 |
| 13 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 399–423 | 399–423 | 111 |
| 14 | `crates/lilikan-core/src/modules/m07_facts/merge.rs` | dòng 1–65 | 1–65 | 207 |
| 15 | `crates/lilikan-core/src/modules/m04_tl/exchange/capture.rs` | dòng 35–65 | 35–65 | 115 |
| 16 | `crates/lilikan-core/src/modules/m04_tl/exchange/mod.rs` | dòng 114–134 | 114–134 | 86 |

## Mục tiêu

Ông Sáu «chèo đò» tới Chương 8, từ Chương 9 «bỏ nghề»; quan hệ sư phụ của ông với Hạnh có giá trị «thân thiết» từ Chương 3. Sao lưu, phục hồi vào kho mới rồi hỏi ở Chương 5, Chương 10: cùng câu trả lời như ở kho cũ, Lịch sử thay đổi cũng vậy.

## Bất biến

1. **Chụp đủ hoặc báo lỗi, không bỏ lặng lẽ.** Bảng `moc_*` codec chưa mang mà có hàng: `io.unreadable`, `reason_key: "unsupported_table"`. Hàng ở chế độ biên M7 chưa đọc được (`anchor`, `world`, `event`) hoặc có `line_id`: `io.unreadable`, `field` là tên cột, `reason_key: "mode_not_supported"`.
2. **Bản ghi đã gỡ đi theo**, giữ giờ gỡ: Lịch sử còn đủ và lấy lại được ở kho mới.
3. **Mang cả bản ghi lỡ mạch.** Biên trỏ Chương, cảnh đang ở Lưu trữ vẫn đi; mở ra vẫn là «Cần đối chiếu» như kho cũ. Cảnh đã xóa vĩnh viễn hoặc ở ngoài gói thì dữ kiện vẫn đi, biên khai `external` theo Hợp đồng.
4. **Hồ sơ hoặc quan hệ đã xóa vĩnh viễn** thì bản ghi theo mốc của nó không mang, ở cả hai bảng; không làm hỏng lượt sao lưu.
5. **Quyết định theo cha.** Bản ghi của hồ sơ đi theo quyết định của hồ sơ, giá trị của quan hệ đi theo quan hệ: giữ bản máy thì giữ cả chuỗi của máy, lấy bản gói thì thay cả chuỗi **trong ngữ cảnh có trong gói**. Không trộn hai chuỗi, vì ghép từng khoảng sẽ tạo mâu thuẫn không ai viết.
6. **Không phụ thuộc công tắc** `wiki.time`, `wiki.prof`, `tl.lin`. Không import mô-đun khác, không tự commit, giữ ID và thời điểm.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: phạm vi Truyện, Toàn Thư viện; mở lại kho | `state_at`, `relations_at`, `history` trả như kho cũ |
| 2 | Biên Chương, cảnh, chưa rõ, còn tiếp, ở cả hai bảng | đúng từng cột |
| 3 | Một bản ghi đã gỡ | còn ở Lịch sử, `restore_fact` chạy được ở kho mới |
| 4 | Ba công tắc tắt | như ca 1 |
| 5 | Biên ở Chương, cảnh đang Lưu trữ | đi đủ; khôi phục Chương ở kho mới thì xếp lại được |
| 6 | Hồ sơ đã xóa vĩnh viễn còn bản ghi | sao lưu xong, bản ghi đó không có trong gói |
| 7 | Bộ thử chèn một hàng `moc_knowledge`; một hàng biên `world`; một hàng có `line_id` | lỗi đúng tên bảng, tên cột |
| 8 | Nhập vào kho đã có Truyện, hai bên khác nhau: giữ hồ sơ của máy; lấy hồ sơ của gói | chuỗi của máy; chuỗi của gói, không còn hàng cũ |
| 9 | Như ca 8 với một quan hệ | chỉ giá trị của quan hệ đó đổi |
| 10 | Chỉ dữ kiện khác nhau, hồ sơ giống nhau | xem trước báo khác ở nhóm con của hồ sơ; không ghi đè khi chưa chọn |
| 11 | Sao chép Truyện | bản sao có ID mới, trỏ hồ sơ, Chương, cảnh, quan hệ của bản sao; bản gốc không đổi |
| 12 | Gộp hồ sơ, sao lưu, phục hồi, hoàn tác gộp | dữ kiện về hồ sơ cũ; giá trị mà [P-M82](P-M82-gop-ho-so-chuyen-gia-tri-quan-he.md) đã chuyển sang quan hệ giữ lại thì về quan hệ cũ |
| 13 | Bản ghi sai: JSON hỏng, `value` là null, chế độ và cột lệch nhau | `io.unreadable` trước khi ghi |
| 14 | Gói cũ không có thư mục `m07_moc` | như nay |
| 15 | Biên ở cảnh đã xóa vĩnh viễn (bộ thử dựng) | sao lưu, phục hồi xong; dữ kiện còn, «Cần đối chiếu» |
| 16 | Sao chép Truyện có hồ sơ đã gộp, hoàn tác gộp ở bản sao (cần [P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md); chưa gộp thì thử thẳng `remap_merge_part`) | dữ kiện, giá trị quan hệ về đúng chỗ cũ của bản sao; Truyện gốc và việc Cần xử lý của nó không đổi. Thử cả biên cảnh và dữ kiện có `evidence_id` |
| 17 | Như ca 8, lấy hồ sơ của gói, nhưng kho đích có một hàng biên `world` hoặc có `line_id` ở đúng cặp đó; ở ngữ cảnh khác | lỗi đúng tên cột, kho không đổi; ngữ cảnh khác thì nhập được, hàng đó còn |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` (tệp mới `package.rs` hoặc thư mục `package/`, khai báo ở `mod.rs`) và bộ thử; `src-tauri/src/backup.rs`: **chỉ** một dòng đăng ký ở `package_codecs()` và ca thử của nó (phiếu cho phép). Không migration, không lệnh mới, không sửa N1.

## Hợp đồng

- `pub struct FactPackageCodec;` tên `m07_moc`, `codec_version` 1.
- Loại `moc_fact_state` (bảng `moc_fact_states`): `id` là `fact_id`, `profile_id`, các cột còn lại trừ `profile_kind`, `line_id` và cột của chế độ chưa mang. Cha `("profile_id", "wiki_profile")`.
- Loại `moc_relation_state` (bảng `moc_relation_states`): `id` là `state_id`, `context_id`, `relation_id`, `value`, hai biên, `evidence_id`. Cha `("relation_id", "rel_relation")`.
- `profile_kind` không ghi vào bản ghi: `capture` kiểm ở kho, khác `wiki_profile` thì `io.unreadable`; bản ghi lạ có khóa đó với giá trị khác thì `validate` cũng từ chối.
- **`value` là chuỗi JSON gốc**, giữ từng ký tự như cột trong kho, vì hoàn tác gộp so nguyên chuỗi. Trường trống, không phải chuỗi, hoặc không đọc được thành JSON: `io.unreadable`. Chuỗi `"null"` là «tác giả chưa quyết» (P-M47 Bất biến 4) nên vẫn mang (Quyết định TL 30/12, #1536).
- `removed_utc_ms` (migration 0003) phải có trong bản ghi của `moc_fact_state`; bảng giá trị quan hệ không có cột này.
- Cài `import_child_present` theo mẫu M9 cho cả hai loại, và `remap_merge_part` của [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) cho phần nhật ký gộp của M7. Mỗi dòng nhật ký là dữ kiện hoặc giá trị quan hệ, không có nhãn (`LogEntry`); ID ở `Boundary`, `evidence`, `line` là **mảng 16 số**, không phải chuỗi UUID, nên đổi qua kiểu Rust, không quét chuỗi. `ids` trả `None` thì giữ ID cũ. Riêng `review_id` luôn bỏ trống ở bản sao: việc Cần xử lý không đi theo gói, giữ lại thì hoàn tác ở bản sao chạm việc của Truyện gốc.
- Hai loại khai cha ở cả `capture_parent` và `import_parent`, để N1 đưa dòng sổ của cha vào gói.
- Tham chiếu: `context_id` → `context`, biên → `chapter`, `tl_scene`, `evidence_id` → `relation_evidence`; trống thì bỏ qua.
- **Biên trỏ cảnh đã xóa vĩnh viễn hoặc ngoài gói:** bản ghi có thêm `start_external` hoặc `end_external` (`outside_package`, `purged_stub`, cùng giá trị với M4). Biên đó **không** khai tham chiếu `tl_scene` mà khai ở `external_objects`, để N1 dựng dòng giữ chỗ trong sổ đối tượng; khóa ngoại của `start_scene_id`, `end_scene_id` đứng nhờ dòng này. `wire.rs` của M4 chỉ nhận `external` cho hồ sơ, nên không chép nguyên phép kiểm của nó. Chương thì luôn phải có trong gói. `start_external`, `end_external` chỉ hợp lệ khi chế độ của biên đó là `scene` và có ID cảnh. Lúc chụp cũng khai ở `external_endpoints` như M4. Sao chép Truyện giữ nguyên ID cảnh ngoài gói.
- **Phạm vi chụp:** bản ghi đi khi cha có trong lựa chọn (`contains_object`), nên hồ sơ Dùng chung được Truyện dùng tới thì dữ kiện trong ngữ cảnh được chọn đi theo. `evidence_id` trỏ bằng chứng ngoài gói thì báo lỗi như nay của `reference_targets`, chưa có dạng `external`.
- `load_import` xóa chuỗi cũ của cha có `takes_incoming` rồi chèn chuỗi của gói, theo từng **cặp** (cha, `context_id`) có trong lô, không lấy mọi ngữ cảnh của gói cho mọi cha. Cha được lấy bản gói mà gói **không có** bản ghi con nào thì N1 không gọi codec, nên chuỗi của máy ở lại; chấp nhận, vì gỡ chỉ đánh dấu nên gói trống nghĩa là bên kia chưa từng ghi. Có ca thử giữ hành vi này. Cặp ở kho đích đang có hàng codec chưa mang được (chế độ chưa đọc, `line_id`) thì dừng trước câu xóa đầu tiên với đúng lỗi của Bất biến 1, không xóa hàng đó.
- `matches_existing` so mọi cột đã mang.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện 20.000 dữ kiện.
- Ngoài miền: ai biết, ai tin sai, manh mối, mốc thử; mốc thế giới và dòng thời gian phụ (chờ 9-4); trộn từng khoảng sửa ở hai máy.

## Tiến độ

- [x] Kế hoạch: viết mã ngay theo `lam-tu-dong.md` §4
- [x] Ca đỏ theo Bảng ca
- [x] Chụp, kiểm, nạp
- [x] Đăng ký ở adapter; bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Nhập gói có dữ kiện ở Chương đang Lưu trữ: hàm xét lại của [P-A84](P-A84-diem-noi-chung-cua-lenh.md) mở đúng một việc, gọi lần hai không ghi.
- [x] Mười bảy ca của Bảng ca đạt, qua đường sao lưu, dựng kho và nhập thật của N1.
- [x] Bộ thử codec của M1, M2, M3, M4, M9, M10 đạt, không sửa kỳ vọng.
- [x] 20.000 dữ kiện: ghi số đo sao lưu, phục hồi ở Bàn giao; số câu SQL lúc chụp không theo số hồ sơ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1536 đã duyệt Đạt.
  Lệnh kiểm tại máy đã đạt, chờ CI.

## Không làm

Lệnh và giao diện 9-7; luật gộp giá trị quan hệ trùng ([P-M82](P-M82-gop-ho-so-chuyen-gia-tri-quan-he.md) đã gộp, phiếu này chỉ mang nhật ký của nó); sao lưu việc Cần xử lý.

## Bàn giao

- **Đã đọc:** 16/16. Đọc thêm: `package/` của M3, M6, `import/apply.rs` của N1, `review.rs` của N2.
- **Đã xong:** `m07_facts/package/`, `merge/remap.rs`, một dòng đăng ký ở `backup.rs`. Bộ thử ở `crates/lilikan-core/tests/fact_package/`, vì kho thử phải ghép M2, M3, M4, M7.
- **Ca đỏ:** codec không chụp gì, như mã cũ, thì 20 ca đỏ; phá riêng từng dòng bảo vệ, dòng nào cũng có ca đỏ (bảng ở thân PR).
- **Sửa vòng 1:** gộp hồ sơ chuyển bản ghi sang cha khác mà giữ ID, nên lấy lại chuỗi của cha cũ vỡ với `db.integrity`. Nay `check_unclaimed` kiểm cả hai bảng trước khi M7 xóa: ID đang ở chuỗi không bị thay thì báo `conflict.state`, `fields` nêu cha trong gói, dạng như M3. Bốn ca `import::refuses_*` đỏ trên mã cũ (`cargo test -p lilikan-core --test fact_package import::`), gồm ca kề: bản đã gỡ, cha mới chưa có ở máy. `taking_both_parents_puts_moved_rows_back` là hồi quy.
- **Khác lời phiếu:** `remap_merge_part` bỏ dòng mà chính bản ghi không được sao chép, như M3, M6. Bảng ngoài miền: lỗi nêu đủ mọi bảng có hàng.
- **Thêm ngoài Bảng ca:** thay chuỗi thì đóng việc Cần xử lý của dữ kiện bị bỏ, theo mẫu M6.
- **Còn mở:** ca 17 và lỗi `conflict.state` trên dừng trước khi M7 xóa, nhưng các lô chạy trước M7 trong cùng lượt nhập thì đã ghi. Xem trước chưa mờ lựa chọn Lấy.
- **Số đo** (trước vòng sửa 1): release, 4 nhân, 20.000 dữ kiện của 200 hồ sơ: sao lưu 467–510 ms, phục hồi 1,05–1,07 s, xem trước 478–492 ms, nhập thay cả 200 chuỗi 2,9 s. Bản sửa thêm một câu tra theo khóa chính cho mỗi bản ghi khi nạp.
- **Kiểm:** fmt, clippy, DDL, hợp đồng, mọi `tools/check_*` và `cargo test` đạt trên `main` có #1473; riêng ba ca `p_c13_round_*` của N5 đỏ vì máy chạy bằng root, chạy lại bằng tài khoản thường thì xanh.
- **Tiêu hao:** hai phiên; không đo được phần trăm hạn mức.

**Câu hỏi cho TL:** ba câu vòng 1 đã có Quyết định TL 30/12. Còn một câu mới, ngoài phạm vi phiếu:

1. Gói có một lượt gộp hồ sơ, nhập lần hai vào cùng kho và giữ bản máy cho mọi mục khác nhau: lượt nhập đã chốt xong nhưng N1 vẫn báo `db.integrity` «Invalid import commit evidence». Bản ghi `wiki_merge` của M2 được ghi nhận `take_incoming` dù kho không đổi. Cũng gặp khi nhập lại sau `conflict.state` ở trên, vì lô M2 đã ghi trước M7. Mã M2, N1 không thuộc phiếu này. Có mở phiếu sửa không?

**Đóng phiếu (TL, 30/12):** PR #1536 đã gộp vào `main` qua PR ghép #1589. Câu của người làm đã có P-G46 nhận.
