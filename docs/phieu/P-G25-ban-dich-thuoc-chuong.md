# P-G25 · Bản dịch của một Chương thuộc về Chương đó, và đọc được Chương nào đã dịch, cần rà (lõi)

- **Tạo lúc** 2026-12-30 09:37 (UTC+07:00)
- **Ảnh hưởng đến** Đối chiếu bản dịch, Thư viện, sao lưu.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 9:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0914-ban-dich.md), MD-127, phần lõi của MD-129. Bảng `chapter_docs` có sẵn vai `translation`, chỉ bộ thử ghi. TL sửa 30/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1030.md). TL sửa 30/12 theo mô phỏng [#1454](https://github.com/nguyenvanhoang0/Lilikan/pull/1454). TL chốt 30/12 theo mô phỏng vòng 2 [#1468](https://github.com/nguyenvanhoang0/Lilikan/pull/1468). TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md). TL sửa 30/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2030.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 10:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1021-ban-dich.md), MD-254. TL sửa 31/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2030.md).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N7), Hợp đồng · **Mô phỏng** #1468 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B50](P-B50-noi-doi-chieu-ban-dich.md) đã gộp #1175); **Mở khóa** [P-F58](P-F58-noi-mo-va-tao-ban-dich.md)

## Mục lục đọc

**13 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G25`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 10–45 | 10–45 | 240 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 1–170 | 1–170 | 673 |
| 3 | `docs/phieu/P-B50-noi-doi-chieu-ban-dich.md` | dòng 70–100 | 70–100 | 839 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/draft_placement.rs` | dòng 88–110 | 88–110 | 92 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 208–303 | 208–303 | 451 |
| 6 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 366–418 | 366–418 | 168 |
| 7 | `crates/lilikan-core/src/modules/m10_tr/create.rs` | dòng 92–128 | 92–128 | 152 |
| 8 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 86–190 | 86–190 | 409 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 112–275 | 112–275 | 579 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/update.rs` | dòng 335–407 | 335–407 | 220 |
| 11 | `crates/lilikan-core/src/foundation/n3_editor/rename.rs` | dòng 25–59 | 25–59 | 141 |
| 12 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 108–126 | 108–126 | 128 |
| 13 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 409–470 | 409–470 | 186 |

## Mục tiêu

Dịch xong 40 Chương: danh sách bản thảo của Quyển không có 40 mục trùng tên. Dời Chương 12 sang Quyển 2, lưu trữ Quyển 1: bản tiếng Anh đi theo đúng Chương của nó. Hỏi một lượt là biết Chương nào chưa dịch, đã rà, cần rà. Nay bản dịch là một bản thảo rời, ở lại Quyển cũ, và có thể bị đưa vào mạch truyện thành Chương 2.

## Bất biến

1. Doc chính của Chương không bao giờ là bản dịch; tạo, gắn, bỏ bản dịch không đổi Doc chính, số Chương, thứ tự kể.
2. Bản dịch có vai `translation` ở đúng một Chương. Dời, Lưu trữ, khôi phục, xóa Chương thì nó đi cùng.
3. Không mất bản dịch khi bỏ liên kết: nó về lại bản thảo.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tạo bản dịch của một Chương; đánh dấu một bản thảo có sẵn | vai `translation` ghi **cùng giao dịch** với liên kết nguồn; rời danh sách bản thảo |
| 2 | Bản dịch của một bản thảo rời | vẫn là bản thảo; bản thảo gốc thành Chương thì bản dịch theo vào Chương |
| 3 | Đổi nguồn sang Chương khác khi bản dịch chỉ có một phiên bản; gỡ liên kết | sang Chương mới; về bản thảo ở Quyển của Chương |
| 3b | Đổi nguồn của EN v2 sang Chương 13 khi EN v1 còn dịch từ Chương 12 | từ chối, nêu v1: mọi phiên bản của một bản dịch cùng một Doc gốc |
| 3c | EN v1 và v2 đều đã rà; bỏ đánh dấu; Hoàn tác | về bản thảo; vẫn đã rà cả hai, về lại Chương 12 |
| 3d | EN v1 đã rà, tạo EN v2, gõ một câu | vẫn ở Chương 12, có trong danh sách bản dịch, «chưa rà» |
| 4 | Dời Chương, dời Quyển, Lưu trữ, khôi phục, Hoàn tác, xóa vĩnh viễn, xem trước số lượng | bản dịch đi cùng, đếm đủ |
| 5 | Đưa bản dịch «vào Truyện», gom nháp, dời nhiều bản thảo ([P-A97](P-A97-ban-thao-doi-duoc-va-giu-thu-tu.md)) | không nhận bản dịch, nêu lý do |
| 6 | Hai bản dịch cùng ngôn ngữ của một Chương | được, xếp theo lúc tạo |
| 7 | Ghi lần đăng cho bản tiếng Anh ở nơi đăng tiếng Anh | được; Tiến độ tiếng Việt không đổi |
| 8 | Bản dịch tạo trước phiếu này (chỉ có liên kết nguồn) | lượt đọc vẫn trả đúng, để an toàn khi nhập gói; không migration (app chưa có màn nào tạo bản dịch) |
| 9 | Đọc trạng thái mọi Chương | một lượt trả **mọi ngôn ngữ**: mỗi Chương kèm danh sách bản dịch, trạng thái theo phiên bản đang viết của từng bản (chưa rà, đã rà, cần rà, thiếu bản nguồn); số câu SQL không theo số Chương |
| 9c | Bản dịch vừa tạo, chưa có chữ nào; bản gốc sửa tiếp | mỗi bản dịch kèm cờ `has_text`; bản trống không bao giờ «cần rà» |
| 9b | Bản gốc có v2, sửa ở v2, bản dịch gắn v1 | «cần rà» kèm dấu «nguồn đã có v2»; không tự đổi nguồn. Chưa rà mà nguồn đã đổi cũng là «cần rà» |
| 10 | Tìm kiếm, số tiếng của Chương và Truyện, mục tiêu, xuất Truyện | **độ dài** Chương, Truyện không cộng bản dịch; Sản lượng và mục tiêu viết vẫn tính chữ dịch như nay (TL chọn, chủ dự án đổi được); xuất vẫn chỉ lấy Doc chính |
| 10b | Tìm một câu tiếng Anh có trong bản dịch của Chương 12 | ra kết quả ở Chương 12 kèm «EN»; nay chữ của bản có vai `translation` không tìm ra |
| 10c | Đổi tên bản dịch thành «Windmill Bridge» | giữ tên riêng, không lấy tên Chương thay |
| 11 | Sao lưu, phục hồi, nhập gói cũ và mới, Sao chép Truyện | đủ vai và liên kết |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/`, `crates/lilikan-core/src/foundation/n2_library/`, `n4_versions/` (chỉ điểm nối của ca 3d) và bộ thử; `crates/lilikan-core/src/modules/m09_pub/` chỉ chỗ từ chối ngôn ngữ; codec gói nếu thiếu vai; `src-tauri/src/translation.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh `tr_story_status`, `tr_source_clear`, `tr_source_clear_undo`, phiếu cho phép); tệp sinh. Một migration ở `docs/phat-trien/sqlite/workspace/m10_tr/` (hai cột). Thêm `n5_search/query.rs`, adapter tìm ở `src-tauri/src/search/` (ca 10b); `n2_library/update.rs`, `n3_editor/rename.rs` (ca 10c); `src-tauri/src/library.rs`, `module_hooks.rs` (điểm nối ca 2). Codec Chương đã mang vai, không phải sửa.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): kèm bảng mọi chỗ đọc `chapter_docs` (gần 30 tệp) và chỗ nào nay ngầm coi mỗi Chương một Doc.
- N2 là chủ ghi `chapter_docs`: M10 gọi ca dùng của N2 trong cùng giao dịch.
- `lib_draft_list` chuyển sang hàm đọc dòng đầu theo lô mà P-B50 đã thêm ở N4, bỏ bản chép `first_text` (câu 4 ở [#1175](https://github.com/nguyenvanhoang0/Lilikan/pull/1175)).
- Nhận ba việc còn lại của duyệt #1175: `create.rs` chọn lần gắn đầu theo `rowid`, không theo giờ (đồng hồ lùi là sai); ca «thiếu mốc nguồn thì `source_saved_utc_ms` trống»; ca «gửi lại từ ngữ cảnh khác thì `conflict.state`».
- **Ca 2:** N2 không biết M10. Thêm một điểm nối ở `n2_library/` theo khuôn `NarrativeChangeHook`: bản thảo vừa thành Chương thì báo, M10 đưa các bản dịch của nó vào Chương trong cùng giao dịch; `src-tauri` truyền điểm nối. Giữ chữ ký `lib_draft_to_chapter`, thêm hàm nhận điểm nối cạnh nó, vì bộ thử của M9 gọi hàm cũ.
- **`tr_source_clear`** { `op_id`, `context_id`, `doc_id` }: bỏ đánh dấu **cả tài liệu**, gỡ nguồn của mọi phiên bản và đưa Doc về bản thảo trong một giao dịch. **Một** migration ở `m10_tr/`: thêm `cleared_op_id`, `cleared_utc_ms` (đều để trống được) vào `tr_sources`; gói chỉ ghi khi có. Gửi lại cùng `op_id` thì trả kết quả cũ, khác tài liệu thì `conflict.state`.
- **`tr_source_clear_undo`** { `op_id`, `target_op_id` }: bật lại đúng các lần gắn đã gỡ, nên dấu «đã rà» còn nguyên; Doc về lại Chương. Giữa chừng đã gắn nguồn khác thì `conflict.state`.
- **Tạo phiên bản mới từ một phiên bản dịch** (cột Phiên bản): nguồn đi theo trong cùng giao dịch, trạng thái «chưa rà», qua một điểm nối ở `n4_versions/` cùng khuôn với ca 2.
- **`tr_story_status`** { `context_id`, `story_id` } trả theo thứ tự kể: mỗi Chương kèm danh sách bản dịch { `doc_id`, `language_tag`, `title`, `status` (`unreviewed`, `reviewed`, `needs_review`, `source_missing`, `unsourced`), `has_text`, `source_has_newer_version` }.
- **Ca 10b, 10c:** kết quả tìm thêm `language_tag` không bắt buộc, chỉ có khi khớp ở bản dịch. `doc_place` của Doc vai `translation` trả tên của chính Doc kèm vai; đổi tên thì đổi tên Doc.
- Chương có bản chính trống mà đã có bản dịch thì **không** coi là Chương trống để dùng lại.
- Ca 10: phần Sản lượng, xuất, tiến độ nay đã lọc theo vai, là ca hồi quy; chỉ sửa chỗ thật sự cộng nhầm.
- #1296, #1365, #1401, #1409, #1411, #1423, #1424 chạm cùng tệp: bên gộp sau lấy `main`.
- Danh sách bản dịch lấy theo vai `translation`, không lọc theo nguồn: bản chưa có nguồn vẫn hiện, trạng thái `unsourced`.
- **Gửi lại `tr_source_clear_undo`:** hoàn tác xong thì hai cột `cleared_*` trống lại, không còn dấu để nhận ra lượt gửi lại. Ghi lượt hoàn tác thành một sự kiện ở `core_events` theo khuôn lượt đổi công cụ của N6; nhận lại cùng lệnh thì trả kết quả cũ. Thêm một ca mất phản hồi rồi gửi lại.
- Lượt tạo Chương ghi lại các bản dịch đã đưa vào, để [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) hoàn tác được cả bộ (ca 11c ở đó).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.000 Chương, 20 bản dịch mỗi Chương.
- **Ngoài miền:** xuất cả Truyện theo bản dịch (chờ chủ dự án); bản dịch ở nhánh phụ.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 5, 7 đỏ trước khi sửa.
- [x] Số đo lượt đọc trạng thái ở 1.000 Chương.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

**Trạng thái:** phần lõi và lệnh xong; đã sửa góp ý vòng 1, trừ lỗi Chặn. Lỗi Chặn (nhập lại gói xuất trước lượt đánh dấu, bỏ đánh dấu hay hoàn tác) **chờ [#1652](https://github.com/nguyenvanhoang0/Lilikan/pull/1652)**, nơi đã có phần sửa ở `n1_vault/import/`. Giao diện ở [P-F58](P-F58-noi-mo-va-tao-ban-dich.md). Đã đọc 13/13.

**Đã có**

- N2 `translation_places.rs`: `attach_translation`, `detach_translation`, `chapter_of_doc`, điểm nối `DraftChapterHook`. M10 `placement.rs` quyết đích: bản gốc ở Chương nào thì bản dịch ở đó, kể cả bản dịch của bản dịch.
- N4 `VersionHook`: phiên bản mới mang mốc nguồn mà bản cũ đang đúng với, «chưa rà»; hoàn tác lượt tạo phiên bản vẫn được.
- Ba lệnh `tr_source_clear`, `tr_source_clear_undo`, `tr_story_status`; migration `m10_tr/0003`; gói ghi hai cột chỉ khi có.
- Chỗ cũ của các bản dịch đã theo vào Chương nằm ở `after.translations` của lượt `chapter_from_doc`, cho [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md).
- **Số đo** `tr_story_status`, bản debug, 1.001 Chương, 20.001 bản dịch: 0,82 đến 0,87 giây.

**Cách hiểu đã chọn**

- Doc chính, phần của Chương bị đánh dấu là bản dịch: `input.invalid` ở `translated_doc_id`.
- Nguồn ngoài: không đổi chỗ của Doc, trạng thái `unreviewed`.
- Bản gốc vừa có v2 mà chữ chưa khác: có dấu `source_has_newer_version`, chưa «cần rà».
- Đổi kỳ vọng P-C18 (`counts_only_prose_in_chapter_roles`) và ba ca của P-B50: bản dịch của Chương là kết quả tìm ở Chương, không còn là bản thảo.

**Ngoài Phạm vi sửa:** `n3_editor/language.rs`, một điều kiện, để ca P-G24 gọi bản dịch bằng tên riêng.

**Việc còn, sau khi #1652 vào `main`**

1. Lấy `main`, thêm `m10_tr/tests/reimport.rs` (bản vá ở bình luận của PR): ba ca A, B, C đỏ trên nhánh này, xanh khi ghép thử với #1652.
2. Sửa kỳ vọng của `takes_the_link_and_marks_documents_of_the_same_language` (#1652): mục trong bản xem trước nay là Chương, không phải bản dịch.

**Biết trước, chưa sửa**

- Bản dịch lưu trữ lúc bản gốc còn là bản thảo, bản gốc thành Chương rồi mới khôi phục: nó về bản thảo, không theo vào Chương (bất biến 2). Cần thêm điểm nối ở `vault_restore` và chốt Hoàn tác của lượt khôi phục đó, nên để phiếu sau.
- Nhận gói xuất giữa lúc bỏ đánh dấu và Hoàn tác: bản dịch ở lại Chương, trạng thái `unsourced`.
- Xóa vĩnh viễn (ca 4) chưa có bộ thử vì app chưa có lệnh. Sao chép Truyện qua nhập gói giữ vai và liên kết.

**Câu hỏi cho TL**

1. Lượt Hoàn tác cần một sự kiện ở `core_events` nhưng danh mục chưa có mã riêng. Đang dùng `structure.moved` kèm `undo_of`. Có cần mã riêng không?
2. Bỏ đánh dấu một bản ở Chương mà không có nguồn nào: không có dòng để giữ `cleared_op_id`, nên không hoàn tác được và gửi lại trả `notfound.object`. Chấp nhận không?
3. Khi nhật ký sự kiện đã dọn, gửi lại một lượt Hoàn tác cũ trả `conflict.state`. Chấp nhận không?
4. Gộp #1652 trước phiếu này được không? Không thì phần nhập gói sửa ở đâu?

**Tiêu hao:** hai phiên, vượt mốc 150k token.
