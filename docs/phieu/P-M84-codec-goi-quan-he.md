# P-M84 · Quan hệ đi qua sao lưu, phục hồi và nhập gói: codec của M3

- **Tạo lúc** 2026-12-26 18:32 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói của Truyện có quan hệ; [P-M85](P-M85-codec-goi-du-kien-theo-moc.md); lệnh Quan hệ 8A-7 (dự kiến); [P-M54](P-M54-thang-cap-bac.md), [P-M55](P-M55-cay-ky-nang.md) (thêm bảng của M3).
- **Bản sửa của** Không có. Hàng 8A-6 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md). Chủ dự án đồng ý viết 26/12 18:24. Hiện chỉ cần một loại quan hệ là sao lưu Truyện báo lỗi thiếu codec `m03_rel`. Sửa 28/12 (TL) theo mô phỏng #946, chủ dự án đồng ý 28/12 07:37: thêm ba migration vào Mục lục, đổi ID khoảng qua P-A75, giới hạn của loại mẫu, điều kiện nhật ký, ca 16.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** — · **Mô phỏng** #946 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md), [P-M52](P-M52-go-quan-he-va-loai-quan-he.md), [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md), [P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md), [P-A54](P-A54-chup-du-so-va-nhom-luu-tru-cua-codec.md), [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md) đã gộp) ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082); **Mở khóa** [P-M85](P-M85-codec-goi-du-kien-theo-moc.md); 8A-7 (Kế hoạch đợt 4)

## Mục lục đọc

**14 mục · khoảng 4.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M84`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 42–240 | 42–240 | 1.097 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 26–262 | 26–262 | 727 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/codec/load.rs` | dòng 1–243 | 1–243 | 775 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/exchange/capture.rs` | dòng 35–75 | 35–75 | 144 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/exchange/wire.rs` | dòng 115–150 | 115–150 | 109 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 303–364 | 303–364 | 263 |
| 7 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 12–75 | 12–75 | 455 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/types.rs` | dòng 49–130 | 49–130 | 262 |
| 9 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/types.rs` | dòng 249–285 | 249–285 | 161 |
| 10 | `src-tauri/src/backup.rs` | dòng 34–62 | 34–62 | 96 |
| 11 | `docs/phat-trien/sqlite/workspace/m03_rel/0002_ho_17_khac.sql` | dòng 1–9 | 1–9 | 78 |
| 12 | `docs/phat-trien/sqlite/workspace/m03_rel/0003_direct_relations.sql` | dòng 1–50 | 1–50 | 292 |
| 13 | `docs/phat-trien/sqlite/workspace/m03_rel/0004_type_changes.sql` | dòng 1–17 | 1–17 | 113 |
| 14 | `crates/lilikan-core/src/modules/m03_rel/direct/merge.rs` | dòng 1–91 | 1–91 | 289 |

## Mục tiêu

«Mùa gió chướng» có Lão Lục là sư phụ của Hạnh từ Chương 2 đến Chương 9, và một loại tự đặt «nợ ơn». Tác giả sao lưu, phục hồi vào kho mới: đủ các loại, quan hệ, chiều, biến thể, ghi chú và khoảng như cũ. Nhập gói vào máy khác hay Sao chép Truyện cũng vậy.

## Bất biến

1. **Chụp đủ hoặc báo lỗi.** `capture` đọc `sqlite_schema` lấy mọi bảng `rel_*`. Bảng codec chưa mang mà có hàng (thang bậc, kỹ năng, mục tiêu, cam kết…): `io.unreadable`, `fields[] = {field: "<bảng>", reason_key: "unsupported_table"}`, như M9. Phép kiểm bảng lạ tính trên cả kho, như M9. `rel_relations.proposition_id` khác trống ở quan hệ **thuộc phạm vi đang chụp**: cùng lỗi, `field = "rel_relations.proposition_id"`, vì chưa có chỗ ghi cột này.
2. **Không phụ thuộc công tắc.** `wiki.rel`, `wiki.prof` tắt thì vẫn chụp, vẫn nạp.
3. **Mục ở Lưu trữ đi theo.** Quan hệ, loại đang Lưu trữ giữ nguyên lượt và nhóm; khôi phục ở kho mới cho cùng kết quả như ở kho cũ. Loại đã xóa kiểu **chuyển loại** mang cả nhật ký `rel_type_changes` của lượt đang giữ nó, để khôi phục trả quan hệ về loại cũ, đúng chiều. Nhật ký của lượt đã khôi phục xong thì không mang: chỉ lấy dòng mà loại cũ còn ở Lưu trữ **và** `objects.archive_op_id` của nó đúng bằng `op_id` của dòng.
4. **Đầu quan hệ ở ngoài gói** hoặc đã xóa vĩnh viễn: quan hệ vẫn đi, đầu đó khai trạng thái ngoài gói như Timeline (`external`). Đầu là hồ sơ Dùng chung đã khai thì hồ sơ có trong gói như nay.
5. **Nhập không kiểm lại luật của loại** (tối đa, không vòng). Hai máy đã sửa khác nhau có thể tạo ra tổ hợp trái luật; dữ liệu của tác giả được giữ, các hàm đọc của M3 vẫn dừng.
6. **Loại mẫu gieo hai lần.** Hai máy cùng tự gieo loại mẫu của một Truyện nên cùng `builtin_code` mà khác ID, và chỉ mục `ux_rel_types_builtin` cấm hai hàng. Loại mới từ gói gặp trường hợp này thì vào kho với **ID của nó**, thành loại thường (`builtin = 0`, `builtin_code` trống); quan hệ trỏ nó không đổi. Lần nhập lại cùng gói coi đó là giống nhau, không báo khác. Hệ quả đã chấp nhận: cây gia đình và cây nơi chốn đọc theo `builtin_code` nên không gom quan hệ của loại này. Chỉ hạ mã ở đường **nhập**; phục hồi vào kho trống mà trùng mã thì là gói hỏng, báo lỗi.
   **Chiều quay lại** (Quyết định TL 30/12 06:00, #1199): «Lấy bản gói» thay một loại tại chỗ thì giữ `builtin`, `builtin_code` của máy; tên, cặp nhãn, nhóm và các cột khác theo gói. Hai bên chỉ khác hai cột này thì coi là giống, không báo khác.
7. **Không import mô-đun khác**, không tự commit, giữ ID và thời điểm trong gói.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: sao lưu phạm vi Truyện, Toàn Thư viện, phục hồi, mở lại | đủ, đọc bằng `list_relations`, `get_relation` như kho cũ |
| 2 | Truyện chỉ có các loại mẫu, chưa có quan hệ | sao lưu công bố, phục hồi đủ loại |
| 3 | Khoảng dạng Chương, cảnh, phút thế giới, chưa rõ, còn tiếp | đúng từng chế độ và thứ tự khoảng |
| 4 | Hai công tắc tắt | như ca 1 |
| 5 | Thái độ hai nửa cạnh đã gỡ cùng lượt | vẫn ở Lưu trữ; khôi phục một lượt về cả hai |
| 6 | Xóa loại kiểu chuyển, có quan hệ bị đảo chiều; phục hồi; khôi phục loại | quan hệ về loại cũ, đúng chiều, đúng biến thể |
| 7 | Hồ sơ đích đã xóa vĩnh viễn; hồ sơ ở ngoài phạm vi | quan hệ vẫn đi, đầu mút có dòng giữ chỗ |
| 8 | Bộ thử chèn một hàng `rel_rank_holdings`; bảng lạ `rel_probe` | sao lưu báo `unsupported_table` đúng tên bảng |
| 9 | Bản ghi thiếu trường, sai chế độ biên, khoảng bắt đầu «còn tiếp» | `io.unreadable` trước khi ghi |
| 10 | Nhập vào kho đã có Truyện, hai bên sửa khác nhau cùng một quan hệ: lấy bản máy; lấy bản gói | giữ nguyên; thay đúng quan hệ đó kèm mọi khoảng |
| 11 | Như ca 10 với một loại quan hệ bị đổi tên | thay tại chỗ, các quan hệ trỏ loại đó còn nguyên |
| 12 | Hai máy cùng gieo loại mẫu, gói có quan hệ «sư phụ của» | như Bất biến 6; nhập lại lần hai không đổi gì |
| 13 | Sao chép Truyện, gồm loại đang Lưu trữ kiểu chuyển | bản sao có ID mới cho loại, quan hệ, khoảng, nhật ký; Truyện gốc không đổi |
| 14 | Gộp hồ sơ làm hai quan hệ trùng, rồi sao lưu, phục hồi, hoàn tác gộp | quan hệ trở về hai hồ sơ như ở kho cũ |
| 15 | Gói cũ không có thư mục `m03_rel` | nhập và phục hồi như nay |
| 16 | Sao chép Truyện có hồ sơ đã gộp, hoàn tác gộp ở bản sao (cần [P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md); chưa gộp thì thử thẳng `remap_merge_part`) | quan hệ về hồ sơ cũ của bản sao; Truyện gốc không đổi |
| 17 | Hai máy tự gieo riêng, gói đi A sang B rồi B sang A; nhập lại cùng gói với «Lấy bản gói» | không mục nào trong 32 loại mẫu bị báo khác; quan hệ cha con ở A vẫn đọc được theo mã `parent`; lần hai không sinh thêm loại, mã không mất |
| 18 | Như ca 17, B đã đổi tên một loại mẫu của A: giữ bản máy, rồi lấy bản gói | chỉ loại đó bị báo khác; tên theo gói, mã của A giữ nguyên |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (tệp mới `package.rs` hoặc thư mục `package/`, khai báo ở `mod.rs`) và bộ thử; `src-tauri/src/backup.rs`: **chỉ** một dòng đăng ký ở `package_codecs()` và ca thử của nó (phiếu cho phép). Không migration, không lệnh mới, không sửa N1: nếu N1 chặn một ca thì dừng, nêu ở Bàn giao.

## Hợp đồng

- `pub struct RelationPackageCodec;` cài `PackageCodec`, `RestoreCodec`, tên `m03_rel`, `codec_version` 1.
- Hai loại bản ghi, đều có `"id"`, đều có dòng trong sổ đối tượng nên nhận quyết định riêng, **không** khai cha:
  - `rel_type`: đủ cột của `rel_types`; `scope_id` là tham chiếu `scope`.
  - `rel_relation`: đủ cột của `rel_relations` trừ `proposition_id`, `proposition_kind`, kèm `spans[]` theo thứ tự ghi và `type_changes[]` (Bất biến 3). Tham chiếu: `context_id` → `context`, `type_id` → `rel_type`, đầu quan hệ → `wiki_profile`, biên → `chapter`, `tl_scene`; trong nhật ký, `op_id` → `archive_op`, hai loại → `rel_type`. `span_id` là khóa toàn kho nên phải đổi khi Sao chép, kể cả khi kho chưa có Truyện gốc: dùng `copy_origin`, `verify_import` ([P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md)), không dò va chạm. Đầu quan hệ khác loại `wiki_profile`: `io.unreadable` (lõi nay không tạo được).
- Cài `remap_merge_part` cho phần nhật ký gộp của M3.
- [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) đã gộp thì cài hai phương thức của nó: tên quan hệ ghép từ hai đầu và loại («Lão Lục · sư phụ của · Hạnh»), và «Lấy bản gói» đúng với những gì `load_import_with_replacements` làm được. Phiếu này gộp trước thì P-A64 cài.
- `reference_targets` trả mảng tĩnh: đầu ngoài gói dùng tên trường khác, theo cách `wire.rs` của M4 làm, để N1 không đòi nó có trong gói.
- **Thứ tự nạp:** mọi loại, rồi quan hệ kèm khoảng, rồi nhật ký. Thay tại chỗ (`load_import_with_replacements`) không xóa hàng `rel_types`, `rel_relations` đang được trỏ tới; chỉ khoảng và nhật ký được xóa rồi chèn lại.
- `verify`, `matches_existing` so cả hàng con. Loại ở Bất biến 6 coi là giống khi mọi cột trừ `builtin`, `builtin_code` bằng nhau (bỏ điều kiện «có loại khác giữ mã đó», Quyết định TL 30/12 06:00).
- Quan hệ có hàng ở hơn một ngữ cảnh: chụp trả `io.unreadable` (nhánh phụ, ngoài miền; lõi nay không tạo được).
- Phiếu nào sau này cho ghi thang bậc, kỹ năng phải thêm bảng đó vào codec **trước khi** có lệnh ghi. [P-M54](P-M54-thang-cap-bac.md) đang có PR: codec gộp sau thì lấy `main`, chưa cần mang bảng mới.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện 3.000 quan hệ, 100 loại.
- Ngoài miền: nhánh phụ; thang bậc, cây kỹ năng, mục tiêu, cam kết; trộn từng khoảng của một quan hệ sửa ở hai máy.

## Tiến độ

- [x] Kế hoạch (bỏ qua theo lam-tu-dong.md mục 4; mẫu JSON hai loại bản ghi, cách làm Bất biến 3 và 6)
- [x] Ca đỏ theo Bảng ca
- [x] Chụp, kiểm, nạp, thay tại chỗ; khoảng ở cảnh nạp sau mọi mô-đun (Quyết định TL ở #1199)
- [x] Đăng ký ở adapter; bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Gộp hồ sơ có quan hệ trùng, có bậc; sao lưu, phục hồi: danh sách cần xem lại giữ đúng loại ([P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md); chưa gộp thì bên gộp sau thêm ca).
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1199 đã duyệt Đạt).
  Đã có ca cho phần quan hệ. Phần bậc chờ [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md), vì đến lúc đó sao lưu mới nhận bảng bậc.
- [x] Mười tám ca của Bảng ca đạt, qua đường sao lưu, dựng kho và nhập thật của N1, không gọi thẳng codec.
- [x] Bộ thử codec của M1, M2, M4, M9, M10 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1199 đã duyệt Đạt.

## Không làm

Lệnh Tauri Quan hệ (8A-7), giao diện (8A-8); dữ kiện theo mốc của quan hệ ([P-M85](P-M85-codec-goi-du-kien-theo-moc.md)); xóa hẳn loại quan hệ.

## Bàn giao

**Gộp sau đợt #1336** (có [P-A87](P-A87-goi-co-y-tuong-gan-vao-canh.md), #1276): nhánh này đã lấy `lam/TL-ghep-dot-20261230-0530` ở `113ff843`.

- **Đã đọc:** 14/14. Đọc thêm vì Điểm nối không đủ: `import/apply.rs`, `apply/modules.rs`, `reconcile.rs`, `rebuild/payload.rs`, `package/objects.rs` (thứ tự lô, ánh xạ ID); codec của M1, M2, M4 (cách dùng `load_links`, `copy_origin`, `remap_merge_part`); `direct/merge.rs` (điều kiện «cần xem lại»).
- **Kết quả:** Truyện có quan hệ sao lưu, phục hồi, nhập sang kho khác, lấy bản gói và Sao chép được, với mọi dạng khoảng.
- **Khoảng ở cảnh:** M4 nạp sau M3, nên M3 để khoảng có biên ở cảnh lại cho `load_links`. Chèn vào giữa thì ghi lại các khoảng của quan hệ đó, để thứ tự đúng như trong gói. Khoảng đang có trong kho giữ nguyên, kể cả khoảng tác giả sửa lúc việc nhập bị ngắt.
- **Sửa sau duyệt vòng 1** (Quyết định TL 30/12 06:00): `supports_incoming` theo chữ ký của P-M88; lấy bản gói giữ mã loại mẫu của máy (Bất biến 6). Ca 17, 18 đỏ trước khi sửa: xem trước báo khác cả 32 loại. Cho phép ghi đè hai cột mã thì ca 18 đỏ.
- **Ca:** `tests/relation_package.rs` 24 ca và một ca adapter. Bốn ca nhập, Sao chép, ngắt rồi chạy tiếp, sửa lúc dừng đỏ trước khi sửa vì «Invalid reference from rel_spans to objects». Hồi quy, xanh trên mã cũ: ca 15, lấy bản gói có khoảng ở cảnh, gói thiếu cảnh, danh sách cần xem lại. Phá thử chín chỗ thì đúng ca tương ứng đỏ.
- **Dựng thẳng trong bộ thử** vì kho chưa có lệnh: xóa vĩnh viễn hồ sơ (ca 7), cấp bậc (ca 8).
- **Kiểm:** bộ kiểm đầy đủ trên Linux đạt; ba ca `p_c13_…read_only…` đỏ khi chạy bằng root, đạt khi chạy bằng người dùng thường. Chưa chạy trên Windows, chờ CI.
- **Tiêu hao:** ba phiên, không đo được hạn mức.

**Còn mở**

- Tên quan hệ khi xem trước chỉ là tên loại («sư phụ của»); TL chấp nhận 30/12.
- Ca gộp hồ sơ **có bậc** chờ [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md).
- Khoảng trỏ cảnh đã **xóa vĩnh viễn**: sao lưu báo `io.unreadable` (thiếu `tl_scene`). Tìm trong mã chưa thấy lệnh nào xóa vĩnh viễn cảnh, nên tác giả chưa gặp. Phiếu thêm lệnh đó cần cho biên khoảng một chỗ ghi đích ngoài gói, như đầu quan hệ.

**Đóng phiếu (TL, 30/12):** PR #1199 đã gộp vào `main` qua PR ghép #1368. TL trả lời: không còn câu nào.
