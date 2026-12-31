# P-M87 · Hồ sơ Wiki đặt được theo Quyển, danh sách tại Quyển đọc cả nguồn của Truyện

- **Tạo lúc** 2026-12-28 09:09 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói của Wiki; xóa, Lưu trữ Quyển; phiếu nối Wiki ở trang Quyển (dự kiến); [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md).
- **Bản sửa của** Không có. Bước 7B của 15 §4 và 17 §2.4 đòi phần này nhưng chưa phiếu nào nhận (báo cáo rà soát #521, PK-08). Ý tưởng đã có ở [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md). Viết theo lệnh chủ dự án 28/12 09:06. Sửa 28/12 (TL) theo mô phỏng #985 và báo cáo 28/12 09:30, chủ dự án đồng ý 28/12 14:00: tách «Lấy bản gói» sang [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md); ca nào chạy qua lệnh Tauri; mã lỗi khi gói trỏ sai Quyển; các biên của `place_profile`. [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 6; [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 4 (TL 29/12).

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #985 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md) đã gộp #953; [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md), [P-M34](P-M34-codec-goi-wiki.md), [P-B42](P-B42-lenh-tauri-wiki.md) đã gộp) ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937); **Mở khóa** phiếu nối Wiki ở trang Quyển (dự kiến)

## Mục lục đọc

**18 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M87`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 72–82 | 72–82 | 286 |
| 2 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 184–189 | 184–189 | 27 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/placement.rs` | dòng 22–160 | 22–160 | 514 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/tests/m17.rs` | dòng 467–601 | 467–601 | 353 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 20–107 | 20–107 | 437 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 61–117 | 61–117 | 243 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 92–134 | 92–134 | 113 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 217–290 | 217–290 | 241 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 391–496 | 391–496 | 421 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 28–169 | 28–169 | 365 |
| 11 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 63–74 | 63–74 | 39 |
| 12 | `crates/lilikan-core/src/modules/m01_idea/package/storage.rs` | dòng 238–258 | 238–258 | 82 |
| 13 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle/purge.rs` | dòng 80–95 | 80–95 | 105 |
| 14 | `src-tauri/src/library.rs` | dòng 68–93 | 68–93 | 64 |
| 15 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 239–279 | 239–279 | 164 |
| 16 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 79–126 | 79–126 | 119 |
| 17 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 296–331 | 296–331 | 99 |
| 18 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 225–253 | 225–253 | 95 |

## Mục tiêu

«Mùa gió chướng» có Quyển 1, Quyển 2, đều chưa có Chương. Tác giả tạo hồ sơ «Chợ Nổi» ngay ở Quyển 2. Danh sách hồ sơ tại Quyển 2 có Chợ Nổi (của Quyển), Hạnh (của Truyện, chưa xếp Quyển) và «Gió chướng» (Dùng chung), mỗi dòng ghi nguồn. Danh sách tại Quyển 1 không có Chợ Nổi. Xóa Quyển 2: Chợ Nổi về Truyện; hoàn tác thì trở lại Quyển 2. Sao lưu rồi phục hồi vẫn ở Quyển 2.

Hiện bảng `wiki_placements` có từ migration đầu nhưng không mã nào ghi, codec Wiki cũng không mang và không báo khi bảng có hàng.

## Bất biến

1. **Quyển chỉ là chỗ xếp.** Hồ sơ vẫn thuộc Truyện: phạm vi sở hữu, ID, tên, loại, liên kết không đổi khi đặt hay dời.
2. **Cùng một Truyện.** Hồ sơ, Quyển và ngữ cảnh chính phải cùng Truyện, Quyển đang dùng. Khác Truyện, Quyển ở Lưu trữ hay đã xóa, hồ sơ Dùng chung: `input.invalid` ở `volume_id`.
3. **Mỗi hồ sơ một chỗ** trong ngữ cảnh chính. Đặt sang Quyển khác là dời.
4. **Xóa, Lưu trữ Quyển trả hồ sơ về Truyện** trong cùng giao dịch. Hoàn tác xóa chỉ trả lại hồ sơ chưa được dời tiếp, như Ý tưởng.
5. **Không mất chỗ khi sao lưu.** Có lệnh ghi thì codec phải mang. Gói cũ không có phần này vẫn đọc được.
6. **Danh sách của cả Truyện không bớt hồ sơ nào** vì hồ sơ đã xếp Quyển.
7. **Đọc được khi Wiki tắt**, như danh sách hiện nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Tạo hồ sơ ở Quyển, gửi lại cùng `op_id`; gửi lại với Quyển khác, hoặc bỏ Quyển | một hồ sơ; `conflict.state` cả hai |
| 3 | Tạo ở Quyển không hợp lệ | `input.invalid`, không có hồ sơ nào được tạo |
| 4 | Dời Quyển 1 sang Quyển 2; gỡ khỏi Quyển; đặt lại đúng chỗ đang ở | đúng chỗ; lần cuối không ghi, không phát sự kiện |
| 5 | Quyển của Truyện khác, Quyển ở Lưu trữ; hồ sơ Dùng chung, kể cả khi gỡ | `input.invalid`, không ghi |
| 6 | Hồ sơ ở Lưu trữ | đặt, gỡ trả `notfound.archived`; chỗ cũ còn, khôi phục thì vẫn ở Quyển |
| 7 | Danh sách tại Quyển 2 khi có hồ sơ ở Quyển 1, ở Quyển 2, chưa xếp, Dùng chung | bỏ hồ sơ ở Quyển 1; ba nhóm còn lại đúng nguồn |
| 8 | 700 hồ sơ lẫn ba nguồn, trang 500 | không sót, không lặp ở ranh giới trang |
| 9 | Lọc theo loại tại Quyển; Wiki tắt; có `volume_id` mà thiếu `scope_id`; Quyển ở Lưu trữ | lọc đúng; vẫn đọc được; `input.invalid` cả hai |
| 10 | Xóa Quyển, dời Chợ Nổi sang Quyển 1, rồi hoàn tác xóa | Chợ Nổi ở lại Quyển 1; hồ sơ khác về Quyển 2 |
| 11 | Lưu trữ Quyển | hồ sơ về Truyện; khôi phục Quyển không tự kéo hồ sơ về, như Ý tưởng |
| 12 | Một bước của lượt xóa Quyển lỗi | mọi chỗ còn nguyên |
| 13 | Hoàn tác gom nhóm khi Quyển mới đã có hồ sơ | Quyển được giữ (`holds_items`) |
| 14 | Gộp hồ sơ ở Quyển 2 vào hồ sơ chưa xếp; hoàn tác gộp | hồ sơ giữ lại không đổi chỗ; hoàn tác thì hồ sơ kia vẫn ở Quyển 2 |
| 15 | Sao lưu, phục hồi; nhập vào kho khác; nhập lại | đúng Quyển; lần hai không báo khác |
| 16 | Hai máy đặt khác Quyển: so trước nhập; giữ bản máy | báo khác; chỗ ở máy không đổi. «Lấy bản gói» thuộc [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md); phiếu đó gộp trước thì ca này kiểm cả vế lấy |
| 17 | Sao chép Truyện | bản sao xếp vào Quyển của bản sao; Truyện gốc không đổi |
| 18 | Gói cũ không có phần chỗ xếp; gói trỏ Quyển không thuộc Truyện | nhập như nay; `io.unreadable`, không ghi dở |
| 19 | Xóa vĩnh viễn hồ sơ đang ở Quyển | không còn hàng nào (hồi quy) |
| 20 | Khôi phục Quyển, xếp Chợ Nổi vào, rồi Hoàn tác lượt khôi phục (`vault_archive` với `undo_of_op_id`) | Chợ Nổi về Truyện |
| 21 | Truyện bật Wiki, Quyển 2 tắt: tạo, đặt vào Quyển 2; gỡ khỏi Quyển 2 | `module.off`, không ghi; gỡ được |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (tệp mới `placement.rs`, `commands.rs`, `profile.rs`, `wiki_reader.rs`, `package/`) và bộ thử; `src-tauri/src/wiki.rs`, `main.rs`, mọi chỗ ở `src-tauri/src/` truyền danh sách điểm nối Quyển, và bộ thử adapter; kiểu và lệnh TS sinh lại; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** một dòng lệnh ở Hợp đồng (phiếu cho phép). Không migration, không sửa N1, N2, giao diện.

## Hợp đồng

- **Đặt chỗ:** `place_profile(vault, op_id, profile_id, volume_id: Option<VolumeId>, now) -> Result<Option<VolumeId>, AppError>`, trả chỗ cũ đọc trong cùng giao dịch; ngữ cảnh chính do lõi tự tìm từ Truyện. `None` là gỡ. ID đã gộp thì đi theo chuyển hướng, như `rename_profile`. Hồ sơ ở Lưu trữ trả `notfound.archived`, khác Ý tưởng (`conflict.state`). Kiểm `wiki.prof` ở Truyện. Có đổi thì gọi `invalidate_volume_undo_placement` và phát `wiki.profile_changed`.
- **Lệnh mới** `wiki_profile_volume_set` (`mutation`): `Req { op_id, profile_id, volume_id | null }`, `Res { previous_volume_id | null }`, để giao diện Hoàn tác bằng cách đặt lại chỗ cũ.
- **Tạo ở Quyển:** `WikiProfileCreateReq` thêm `volume_id` tùy chọn; tạo và đặt trong một giao dịch. Vắng thì như nay. Gửi lại cùng `op_id` mà `volume_id` khác chỗ hồ sơ đang ở (kể cả yêu cầu bỏ trống) thì `conflict.state`, không tự dời.
- **Danh sách:** `WikiProfileListReq` thêm `volume_id` tùy chọn, đi cùng `scope_id` của Truyện; thiếu `scope_id`, Quyển không thuộc Truyện, ở Lưu trữ hay đã xóa thì `input.invalid`. `WikiProfileListItem` thêm `volume_id` (trống khi chưa xếp); nguồn suy từ `volume_id` và `scope_id` đã có của [P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md). Lọc trong câu truy vấn, trước khi cắt trang. `wiki.v1` không đổi.
- **Điểm nối:** `WikiVolumeLifecycle` theo khuôn `IdeaVolumeLifecycle`, `object_kind` là `wiki_profile`, có `holds_items`. Adapter đã có hằng chung `VOLUME_HOOKS` ở `src-tauri/src/library.rs` ([P-A81](P-A81-hoan-tac-khoi-phuc-quyen.md)), dùng cho cả `lib_volume_delete` lẫn `vault_archive`: thêm `WikiVolumeLifecycle` vào đó. [P-A84](P-A84-diem-noi-chung-cua-lenh.md) sẽ chuyển hằng này sang `module_hooks.rs`, bên gộp sau lấy `main`.
- **Quyển tắt Wiki** (09 M2 §2 xét công cụ tại nơi đang làm): đặt hồ sơ vào, hoặc tạo hồ sơ ở, một Quyển tắt `wiki.prof` thì `module.off`; gỡ khỏi Quyển đó thì được; danh sách vẫn đọc được.
- **Codec:** `Details` thêm `placements: [{ context_id, volume_id }]`, `#[serde(default)]`, trống thì không ghi ra, nên gói cũ và gói của kho chưa xếp Quyển giữ nguyên từng byte. Giữ `codec_version` 1. Khi nạp kiểm Quyển và ngữ cảnh thuộc phạm vi sở hữu của hồ sơ như Ý tưởng, nhưng trả `io.unreadable` vì lỗi nằm ở gói (Ý tưởng trả `db.integrity`, không đổi ở phiếu này); không kiểm `context_kind`. So khác và Sao chép đều gồm trường này; đổi ID Quyển, ngữ cảnh theo cách [P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md) đang đổi ID trong bản ghi Wiki.
- Hàng trỏ hồ sơ đã gộp vẫn giữ và vẫn đi theo gói; danh sách không hiện hồ sơ đã gộp như nay.

## Miền hỗ trợ

- Trong miền: 3.000 hồ sơ, 50 Quyển mỗi Truyện; MHT-02, MHT-05, MHT-06.
- Ngoài miền: nhánh phụ; hồ sơ Dùng chung gắn riêng một Quyển; tìm toàn kho lọc theo Quyển.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Đặt chỗ, tạo ở Quyển, danh sách
- [x] Điểm nối Quyển, codec
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt; ca 15–18 đi qua đường sao lưu, nhập thật của N1. Ca 6, 14, 19 có thể xanh ngay.
- [x] Ca 11, 12 chạy cả qua `lib_volume_delete`. Ca 10, 13 chạy ở lõi với **cùng** hằng điểm nối mà adapter dùng, vì chưa có lệnh Tauri cho hoàn tác xóa Quyển và hoàn tác gom nhóm.
- [x] Bộ thử của P-M17, P-M34, P-M79, P-B42, P-B47 đạt; chỉ thêm trường mới ở chỗ so cả kiểu.
- [x] Số câu SQL của danh sách không tăng theo số hồ sơ, số Quyển.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1197 đã duyệt Đạt.

## Không làm

Màn Wiki ở trang Quyển, ô chọn Quyển khi tạo hồ sơ (phiếu nối sau); đặt Ý tưởng theo Quyển qua lệnh Tauri; đổi luật sở hữu của hồ sơ.

## Bàn giao

- **Đã đọc:** 18/18, báo cáo mô phỏng #985. Đọc thêm: `package/copies.rs`, `package/mod.rs` (đang sửa), N1 `import/reconcile.rs`, `apply/modules.rs` (cách đổi ID và so khác), N2 `volume.rs`, `volume_undo.rs`, `empty_items.rs`, `archive_preview.rs` (điểm nối và Quyển trống), codec Ý tưởng ở #1184 (Quyển máy đã xóa).
- **Đã xong:**
  - `m02_wiki/placement.rs`: `place_profile`, `WikiVolumeLifecycle`. `create_profile_in` tạo và đặt trong một giao dịch; `create_profile` giữ chữ ký cũ nên bộ thử cũ chỉ thêm một trường ở `tests/read_model.rs`.
  - Danh sách tại Quyển lọc trong câu truy vấn; dòng có `volume_id`, vắng khi chưa xếp.
  - Gói mang `placements`; lệnh `wiki_profile_volume_set`; `VOLUME_HOOKS` có thêm Wiki.
- **Kiểm:** các lệnh ở `AGENTS.md` đạt tại máy, trừ ba ca `rebuild_faults` về tệp chỉ đọc đỏ khi chạy bằng `root`; cùng tệp thử chạy bằng tài khoản thường thì xanh. API mới chưa có ở mã cũ nên ca đỏ chứng minh bằng 15 đột biến, 14 bị đúng ca của nó bắt. Đột biến còn lại bỏ phép kiểm Quyển khác Truyện lúc nạp: hậu kiểm của codec vẫn trả cùng mã. Ca 6, 14, 19 là hồi quy.
- Ca 10, 13 chạy qua Tauri: `lib_volume_delete_undo`, `lib_chapters_move_undo` nay đã có lệnh.
- **Còn mở:** #1182 cùng sửa `profile.rs`, `wiki_reader.rs`, `mod.rs`: bên gộp sau lấy `main`. Vế «Lấy bản gói» của ca 16 thuộc [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md).
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp, không chặn):

1. Gói xếp hồ sơ vào Quyển đúng Truyện mà máy đã xóa: phiếu không nêu. Đã chọn cho hồ sơ về Truyện, vì trả `io.unreadable` sẽ chặn cả gói. Quyển máy đang Lưu trữ thì giữ hàng, danh sách đọc như chưa xếp cho tới khi khôi phục Quyển.
2. Gửi lại `wiki_profile_volume_set` cùng `op_id` trả `previous_volume_id` là chỗ mới, vì lượt đầu đã đổi. Phiếu nối phải giữ chỗ cũ mà nó đang hiện, hoặc cần biên nhận riêng?
3. Quyển chưa đặt tên và chỉ có hồ sơ hay ý tưởng vẫn bị `lib_volume_create` coi là trống và mở lại (`empty_items.rs`, N2, ngoài phạm vi). Có cần phiếu riêng không?
4. Đặt chỗ không đổi `updated_utc_ms` của hồ sơ, theo Hợp đồng; Ý tưởng thì có đổi.

**Đóng phiếu (TL, 29/12):** PR #1197 đã gộp vào `main` qua PR ghép #1238. TL trả lời: câu 1 giữ; câu 2 màn tự giữ chỗ cũ, ghi ở [P-F41](P-F41-tab-wiki-y-tuong-o-trang-truyen.md); câu 3 làm ở Phần 2 của [P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) ca 6; câu 4 giữ.
