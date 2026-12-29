# P-M94 · Đưa một ý tưởng vào hồ sơ Wiki, ghi một lần và giữ nguồn

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** màn Ý tưởng, Duyệt nhanh, trang hồ sơ Wiki (đợt 5).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1021](https://github.com/nguyenvanhoang0/Lilikan/pull/1021), vòng 2 [#1034](https://github.com/nguyenvanhoang0/Lilikan/pull/1034); PR #937 đang sửa `wiki_reader.rs`, ai gộp sau lấy `main`; việc báo cho neo khi sửa ý tách ra [P-A80](P-A80-luu-y-tuong-bao-cho-neo.md). Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phiếu lõi của đợt 5, WIKI-05 ([Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)); 09 M2 §2 đã chốt cách giữ nguồn (TL 21/12) và để migration cho phiếu này. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 7.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N10), Schema · **Mô phỏng** #1034 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A80](P-A80-luu-y-tuong-bao-cho-neo.md) #1061, [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md), [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp); **Mở khóa** codec, lệnh và màn «Đưa vào Wiki» (dự kiến)

## Mục lục đọc

**12 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M94`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 741–752 | 741–752 | 569 |
| 2 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 167–182 | 167–182 | 90 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 30–125 | 30–125 | 461 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 40–224 | 40–224 | 701 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 70–108 | 70–108 | 159 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 56–112 | 56–112 | 171 |
| 7 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 171–206 | 171–206 | 205 |
| 8 | `docs/phat-trien/hop-dong/doc/wiki.v1.toml` | dòng 1–52 | 1–52 | 499 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 30–60 | 30–60 | 135 |
| 10 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 204–283 | 204–283 | 363 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/edit.rs` | dòng 16–32 | 16–32 | 52 |
| 12 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 45–62 | 45–62 | 104 |

## Mục tiêu

Ý «Lá thư trong mái chèo» có câu «Ông Sáu giấu thư vì sợ Hạnh bỏ đi». Tác giả chọn câu đó, đưa vào hồ sơ Ông Sáu ở trường «bí mật». Mở ý lại thấy «Đã đưa vào Wiki · Ông Sáu» cho đúng câu ấy. Ý vẫn giữ nội dung, vòng đời và trạng thái dùng.

## Bất biến

1. **Một lượt, một giao dịch.** Hồ sơ (mới hoặc có sẵn), trường, bí danh và bản ghi nguồn cùng ghi hoặc cùng không. Ngắt giữa chừng: không có hồ sơ dở.
2. **Gửi lại không nhân đôi.** Cùng `op_id`, cùng nội dung trả kết quả cũ; khác nội dung `conflict.state`. Tra `operation_id` trước mọi phép kiểm khác; chỉ so phần bản ghi nguồn có lưu: ý, Doc, revision; hồ sơ so sau khi cả hai bên đi theo chuyển hướng gộp; vùng chọn so với lần gắn **đầu tiên** của neo.
3. **Ý tưởng không đổi.** Không ghi bảng của M1, không đổi vòng đời, không đánh dấu đã dùng.
4. **Nguồn bằng neo.** Lấy một phần thì có neo trên bản văn nội dung của ý (chủ `m02_wiki`, vai `idea_source`); lấy cả ý thì neo trống. Sửa ý về sau, neo đi theo hoặc mất; bản ghi nguồn vẫn còn, kèm revision lúc đưa vào.
5. **Trường đang có giá trị khác** (tính theo `attribute_code` của hồ sơ, không theo ID hàng) thì bên gọi phải nói rõ giữ hay thay, kèm giá trị đã xem; khác giá trị hiện nay: `conflict.stale`, không ghi gì. Giá trị mới trùng giá trị hiện nay thì nhận, không ghi trường đó. Trường trỏ nhiều hồ sơ thì được chọn bổ sung.
6. **Phạm vi.** Ý của Truyện vào hồ sơ của Truyện đó hoặc Dùng chung; ý của Thư viện chỉ vào hồ sơ Dùng chung. Hồ sơ Dùng chung chưa có trong Truyện thì thêm quan hệ dùng chung trong cùng giao dịch, như P-M93. Ví dụ ý của «Mùa gió chướng» vào hồ sơ của Truyện khác: `input.invalid`.
7. **Đọc theo ý** trả mọi lượt đã đưa, hồ sơ đi theo chuyển hướng gộp. Hồ sơ đã xóa vĩnh viễn thì lượt đó không còn.
8. **Ngữ cảnh của bản ghi nguồn** là ngữ cảnh gốc của ý (Truyện hoặc Thư viện), cũng là ngữ cảnh của neo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu |
| 2 | Tạo hồ sơ mới từ cả ý: tên, nhãn, tóm tắt | một hồ sơ, một bản ghi nguồn, neo trống |
| 3 | Bộ thử làm hỏng câu ghi cuối cùng | không có hồ sơ, trường, neo hay bản ghi nào |
| 4 | Gửi lại cùng `op_id`; cùng `op_id` khác hồ sơ | kết quả cũ, kể cả khi đích đã gộp hay ý đã sửa giữa hai lượt; `conflict.state` |
| 5 | Trường đang trống; đang có giá trị khác mà không nói giữ hay thay; `set` với ID hàng mới khi hồ sơ đã có hàng cùng `attribute_code` | ghi; `input.invalid` nêu trường, cả hai trường hợp |
| 6 | Chọn thay, giá trị đã xem là cũ; chọn thay một hàng đã bị gỡ | `conflict.stale`, hồ sơ nguyên |
| 7 | Trường trỏ hồ sơ đang có Hạnh, bổ sung Bến Gió; bổ sung cho trường chữ | giữ Hạnh, thêm Bến Gió; `input.invalid` |
| 8 | Hồ sơ đích đã gộp; đang Lưu trữ | ghi vào hồ sơ hiện hành; `notfound.archived` |
| 9 | Vùng chọn, hoặc cả ý, trên revision cũ của ý | `conflict.stale`, không có neo mồ côi |
| 10 | Sửa ý sau khi đưa vào; xóa đúng câu đó | đọc ra vùng mới; đọc ra «mất chỗ», vẫn nêu hồ sơ |
| 11 | Một ý đưa vào hai hồ sơ; một câu đưa hai lần | hai lượt; hai lượt, không chặn |
| 12 | Ý ở Thư viện vào hồ sơ của Truyện; ý của Truyện này vào hồ sơ Truyện khác | `input.invalid` |
| 13 | Gộp hồ sơ đích, hoàn tác gộp | đọc theo chuyển hướng; về như cũ |
| 14 | Wiki tắt: ghi; đọc theo ý | `module.off`; vẫn trả danh sách có ID hồ sơ (tên thì `profile_get` trả `contract.provider_off`) |
| 15 | Kho có dữ liệu cũ ở `wiki_adoptions` | migration giữ nguyên, neo trống |
| 16 | Ý đang Lưu trữ; ý chỉ có tiêu đề mà gửi `part` | `notfound.archived`; `input.invalid` |
| 17 | Hồ sơ mới chưa có mục, ghi trường ở mục có trong danh mục; mục lạ | thêm mục trong cùng lượt; `input.invalid` nêu trường |
| 18 | Hồ sơ có hai hàng cùng `attribute_code`, thay hàng thứ hai | chỉ hàng đó đổi |
| 19 | Lượt ghi 40 trường | một sự kiện `wiki.profile_changed` |
| 20 | Đọc 500 ý lẫn hai phạm vi; có ID không phải ý | `input.invalid`; bỏ qua ID đó |
| 21 | Ý của Truyện vào hồ sơ Dùng chung chưa có trong Truyện | có quan hệ dùng chung, một giao dịch |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m02_wiki/` (một migration mới; [P-K07](P-K07-bai-viet-cua-muc-wiki.md) cũng thêm ở đây, bên gộp sau lấy `main` và đổi sang số kế tiếp), `crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; hợp đồng `wiki.v1`: `contracts/wiki.rs`, `contracts/fixture.rs`, `docs/phat-trien/hop-dong/doc/wiki.v1.toml`, schema và bản giả, chỉ thêm một phương thức (phiếu cho phép), kèm phương thức đó ở các bản `WikiProvider` dựng trong bộ thử M3, M6, M7, M10. Ca 1 và 10 cần cả M1 lẫn M2: đặt ở một tệp mới trong `crates/lilikan-core/tests/`, vì `check_boundaries.py` không cho bộ thử của M2 gọi M1. Không sửa `m01_idea/`, `m02_wiki/package/`; không lệnh Tauri.

## Hợp đồng

- Migration thêm cột `source_anchor_id BLOB REFERENCES text_anchors (anchor_id)` vào `wiki_adoptions`, kèm chỉ mục.
- `adopt_idea(vault, req, now)`: `req { op_id, source, destination, fields, aliases }`.
  - `source { idea_id, doc, part? }`; `doc` là bản văn nội dung của ý và revision đã xem, trống khi ý chỉ có tiêu đề; `part` là vùng chọn. Wiki kiểm ý qua sổ đối tượng (loại `idea`, phạm vi, không ở Lưu trữ), không đọc bảng của M1. Doc có đúng là nội dung của ý hay không do bên gọi chịu: lệnh Tauri lấy Doc từ M1, không nhận từ màn.
  - `destination` là `new { scope_id, title, types, summary? }` hoặc `existing { profile_id }`.
  - `fields: [{ attribute_id, section_code, attribute_code, value, mode }]`, hàng mới do bên gọi cấp ID như `wiki_attribute_set`; `mode` là `set`, `replace { seen }`, `append`. Bỏ trường nào thì không gửi trường đó.
- Các hàm ghi của hồ sơ, trường, bí danh nay mở giao dịch riêng: tách phần làm việc trong giao dịch để dùng chung, hàm công khai giữ nguyên chữ ký và hành vi. Cả lượt chỉ phát một `wiki.profile_changed`.
- **`wiki.v1.idea_adoptions`** `{ idea_ids (1–500) }` → mỗi lượt: `idea_id`, `adoption_id`, `profile_id` hiện hành, `adopted_utc_ms`, `anchor` (`anchor_id`, trạng thái gắn, vùng chữ hiện hành khi đang gắn, để màn tô đúng câu ở Mục tiêu) hoặc trống. Đọc theo lô, mỗi lô một phạm vi, **không** xét công tắc Wiki: đặc tả 09 M2 §2 đòi Wiki tắt vẫn hiện «Đã đưa vào Wiki» không kèm tên. Ghi ngoại lệ này ở `khi_tat` của `wiki.v1.toml`.
- Neo của nguồn cần một điểm nối khi lưu với chủ `m02_wiki`, chung với [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md): phiếu nào gộp trước thì tạo `WikiAnchorSave`, phiếu sau dùng lại. Vai neo khác nhau: `wiki_name` và `idea_source`; mất hay mơ hồ đều gọi `mark_lost`. [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đăng ký nó ở app; phiếu này chỉ dùng trong bộ thử.
- Trùng tên với hồ sơ có sẵn không chặn ở lõi; màn dùng `find_by_name` để gợi ý trước.
- **Sao lưu chưa mang `wiki_adoptions`** ([P-M34](P-M34-codec-goi-wiki.md) để lại), nên phiếu lệnh chờ [P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 40 trường mỗi lượt, 50 lượt mỗi ý.
- **Ngoài miền:** hoàn tác cả lượt đưa vào (09 M2 §2 để sau v0); đưa ảnh; «cờ đã dùng» của 09 M2 §2 (cần định nghĩa trạng thái sử dụng trước); tách một ý thành nhiều hồ sơ trong một lượt.

## Tiến độ

- [x] Kế hoạch: không nộp riêng, viết mã ngay theo lam-tu-dong.md mục 4; chỗ tách giao dịch ghi ở Bàn giao
- [x] Ca đỏ theo Bảng ca
- [x] Migration, ca dùng, phương thức đọc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [x] Bộ thử hồ sơ, trường, bí danh sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1114 đã duyệt Đạt.

## Không làm

Màn «Đưa vào Wiki» (chưa có thiết kế hộp, xem [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)); codec; lệnh Tauri; gợi ý trường từ nội dung ý.

## Bàn giao

- **Đã đọc** 12/12 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust, báo cáo mô phỏng #1034. Đọc thêm: `scope.rs`, `section.rs`, `lifecycle/purge.rs` (tách giao dịch, quan hệ dùng chung, xóa vĩnh viễn), `anchor/scan.rs` và điểm nối của M4 (khuôn `WikiAnchorSave`), `n4_versions/retention.rs` (revision nguồn được giữ theo khóa ngoại, không phải sửa N4).
- **Đã xong** `adopt_idea`, `WikiAnchorSave`, `wiki.v1.idea_adoptions`, migration `0004_neo_y_dua_vao.sql`. Tách `insert_profile`, `write_attribute_in`, `add_alias_in`, `ensure_section`, `ensure_reference` để dùng chung giao dịch; hàm công khai giữ chữ ký và hành vi.
- **Kiểm** `m02_wiki/tests/adoption.rs` (21 ca), `tests/migration.rs` (ca 15), `crates/lilikan-core/tests/idea_adoption.rs` (ca 1, 10 với M1 thật). Hàm đều mới nên ca đỏ được chứng minh bằng 23 bản mã sửa sai có chủ ý, mỗi bản làm đỏ đúng ca của nó. Bộ đầy đủ đạt trên Linux; ba ca `p_c13_…read_only…` đỏ khi chạy bằng root, đạt bằng người dùng thường. Bộ thử migration sẵn có chỉ đổi số mới nhất từ 3 sang 4.
- **Điểm nối** Lỗi của trường nêu `fields.<mã trường>`; lý do `exists` là trường đang có giá trị khác. Màn đọc `anchor.attachment`, `anchor.span` (trống khi `lost`). P-E45 đăng ký `WikiAnchorSave` ở app, tới lúc đó sửa ý thật chưa kéo neo theo. P-M93 dùng lại điểm nối này. P-K07 cũng thêm migration ở `m02_wiki`: bên gộp sau đổi số.
- **Còn mở** Xóa vĩnh viễn hồ sơ thì hàng nguồn mất, neo còn trên ý và không ai đọc; N3 chưa có ca dùng xóa neo.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức.
- **Câu hỏi cho TL** (đã chọn cách hẹp nhất, không chặn)
  1. Vùng chọn rỗng hoặc chỉ có khoảng trắng: trả `input.invalid`, trường `part`.
  2. Truyện tắt Wiki, hồ sơ đích ở Dùng chung đang bật: trả `module.off`, vì 09 M2 §2 xét mức tại ngữ cảnh thực thi và `reference_profile` cũng đòi vậy.
  3. Hàng đang có giá trị chữ rỗng vẫn tính là có giá trị, phải gửi `replace`.
- **Câu hỏi cho chủ dự án** Không có.

**Đóng phiếu (TL, 29/12):** PR #1114 đã gộp vào `main` gộp thẳng, (chủ dự án cho dùng quy tắc tạm Windows 29/12 11:06). TL trả lời: giữ cả ba cách đã chọn (vùng chọn rỗng `input.invalid`; Truyện tắt Wiki thì `module.off`; chữ rỗng vẫn là có giá trị).
