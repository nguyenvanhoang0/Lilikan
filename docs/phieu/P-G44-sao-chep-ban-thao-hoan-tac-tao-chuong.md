# P-G44 · Sao chép bản thảo sang nơi khác; hoàn tác «Tạo Chương từ bản thảo»

- **Tạo lúc** 2026-12-30 22:20 (UTC+07:00)
- **Ảnh hưởng đến** bản thảo ở Thư viện, Truyện, Quyển; [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md), [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md).
- **Bản sửa của** Không có. [đối chiếu mục đích 30/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2121-cau-truc.md), MD-193: đặc tả 09 (LIB-07) xếp Sao chép vào Cơ bản, hộp Dời còn chỉ sang lệnh này, nhưng lõi chưa có. Phần hoàn tác theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md), mục 3. TL sửa 31/12 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2230.md). TL sửa 31/12 theo mô phỏng [#1666](https://github.com/nguyenvanhoang0/Lilikan/pull/1666). TL sửa 31/12 theo mô phỏng [#1682](https://github.com/nguyenvanhoang0/Lilikan/pull/1682). TL sửa 31/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2030.md). TL sửa 1/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1430.md).

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0, N2), Hợp đồng · **Mô phỏng** #1682 đã duyệt 31/12 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A97](P-A97-ban-thao-doi-duoc-va-giu-thu-tu.md) đã gộp #1353); **Mở khóa** [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md)

## Mục lục đọc

**8 mục · khoảng 4.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G44`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 186–309 | 186–309 | 427 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/draft_placement.rs` | dòng 1–110 | 1–110 | 388 |
| 3 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 100–135 | 100–135 | 214 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 228–242 | 228–242 | 497 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/draft_moves.rs` | dòng 93–306 | 93–306 | 864 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/draft_order.rs` | dòng 1–246 | 1–246 | 1.008 |
| 7 | `src-tauri/src/module_hooks.rs` | dòng 1–72 | 1–72 | 272 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 235–325 | 235–325 | 432 |

## Mục tiêu

Viết một ngoại truyện trong «Mùa gió chướng», nay muốn tách thành Truyện riêng mà bản gốc còn nguyên: sao bản thảo sang Truyện mới, chữ nghiêng và dấu cảnh còn đủ. Lỡ bấm «Tạo Chương từ bản thảo» thì Hoàn tác, bản thảo về đúng chỗ cũ trong danh sách. Nay việc đầu phải chép tay rồi mất định dạng, việc sau không có đường về.

## Bất biến

1. Bản gốc không đổi một byte nào khi được sao chép.
2. Bản sao là một tài liệu mới, ID mới, lịch sử riêng; sửa bên nào chỉ đổi bên đó.
3. Hoàn tác «Tạo Chương» không bao giờ làm mất chữ: không về được thì từ chối, giữ nguyên Chương.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Sao một bản thảo sang Truyện khác, sang Quyển, về Thư viện, hay ngay tại chỗ | bản thảo mới; ở Truyện, Quyển thì đầu «Thứ tự của tôi», ở Thư viện thì đứng đầu nhờ «Sửa gần nhất»; cùng tên thêm « (bản sao)» (màn truyền tên, lõi không giữ chữ tiếng Việt), chữ của phiên bản **đang viết**, đủ định dạng và dấu cảnh |
| 1b | Sao nháp tiếng Anh sang Truyện tiếng Việt | bản sao giữ ngôn ngữ của **bản gốc**, không theo nơi nhận; nay để trống thì lõi lấy của nơi nhận, và không tạo được bản dịch tiếng Việt |
| 2 | Bản gốc có ba phiên bản, 40 mốc | bản sao chỉ có một phiên bản, một mốc đầu «Sao chép từ …» |
| 3 | Bản gốc có liên kết tên, cảnh, ý, ghi chú | sang **cùng** Truyện hay Truyện khác đều không mang theo; kết quả trả số mục không đi cùng để màn nói rõ |
| 5 | Sao Doc chính của một Chương | được, thành bản thảo; Chương không đổi |
| 6 | Bản gốc ở Lưu trữ; nơi nhận ở Lưu trữ; là bản dịch | `conflict.state` hoặc `input.invalid`, nêu lý do |
| 7 | Gửi lại cùng `op_id`; cùng `op_id` khác nơi nhận | một bản sao; `conflict.state` |
| 8 | Hoàn tác sao chép | bản sao còn **y như lúc tạo** thì bỏ hẳn: một mốc, đúng tên, đúng chỗ, không gì trỏ tới. Đã gõ, đổi tên, đổi ngôn ngữ, dời, gắn ý hay ghi chú thì từ chối kèm lý do, bản sao còn nguyên |
| 9 | Hoàn tác «Tạo Chương từ bản thảo» ngay | Chương mất, bản thảo về đúng Quyển, đúng khóa thứ tự, đúng tên cũ; các Chương sau về số cũ |
| 9b | Tạo Chương, xếp lại các bản thảo còn lại (cấp lại khóa), rồi hoàn tác; khóa cũ đã có bản khác giữ | về đúng chỗ so với các bản kề; trùng khóa thì đứng ngay trước, như `undo_move_chapters` |
| 9c | Quyển cũ đã xóa hay ở Lưu trữ | từ chối, lý do `volume_gone` |
| 10 | Đã viết thêm chữ ở Chương đó rồi hoàn tác | vẫn được: chữ theo Doc về bản thảo |
| 11 | Chương đã có lần đăng, có phiên bản làm bản chính khác, có tài liệu phụ, đã bị dời, đổi tên, chia, lưu trữ | từ chối bằng `conflict.state` kèm lý do; không đổi gì |
| 11b | Tạo Chương rồi đánh dấu «Xong nháp», hoặc ghi chú vào Chương, rồi Hoàn tác | từ chối như ca 11, lý do `stage_set`, `has_notes`; tác giả **tự** đổi loại Chương sau đó: lý do `kind_set`. Loại do app tự đặt lúc tạo ([P-F13](P-F13-ngoai-truyen-so-rieng.md) ca 6b) thì không chặn. Nhãn «Dự kiến» và nhãn đã rút lại thì không chặn, cùng luật với `empty_last_chapter` |
| 11c | Bản thảo có bản tiếng Anh, tạo Chương thì bản tiếng Anh theo vào ([P-G25](P-G25-ban-dich-thuoc-chuong.md)), Hoàn tác ngay | cả hai về bản thảo. Chỉ bản dịch thêm **sau** đó mới bị từ chối bằng `extra_docs`. Phiếu kia chưa gộp thì để bên gộp sau nối |
| 12 | Có cảnh Timeline, liên kết, việc cần xử lý trỏ tới Chương hay Doc | gắn theo Doc thì đi theo Doc; gắn theo **Chương** thì từ chối như ca 11 |
| 13 | Ngắt giữa chừng; kho chỉ đọc | như chưa làm; `vault.read_only` |
| 14 | Sao lưu, phục hồi, nhập gói sau mỗi ca | khớp, kể cả dấu nguồn |
| 15 | Sao sang Truyện mới, xuất gói riêng Truyện đó, nhập ở kho trống | nhập được; dấu nguồn còn tên, không có chỗ mở |
| 16 | Dọn lịch sử bản gốc sau khi sao | mốc của bản gốc dọn như thường, không bị bản sao giữ lại |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `n3_editor/` và `n4_versions/` (chỉ chỗ tạo tài liệu và mốc đầu từ chữ có sẵn) và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/` (`package/`, `import/`, `rebuild/`: chỉ thêm bảng `doc_origins`); `src-tauri/src/library.rs`, `module_hooks.rs`, `main.rs`; phần trả lời điểm nối ở `m01_idea`, `m02_wiki`, `m03_rel`, `m04_tl`, `m06_prop`, `m07_facts`, `m09_pub`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (bốn lệnh ở Hợp đồng, phiếu cho phép); một migration nền; `docs/phat-trien/sqlite/so_chu_so_huu.toml`; `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` (một câu); tệp sinh. Không giao diện.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4), kèm bảng mọi bảng đang giữ `chapter_id` và cách xử ở ca 11, 12.
- `lib_draft_copy` { `op_id`, `doc_id`, `title`?, nơi nhận { `story_id`?, `volume_id`? } } (trống cả hai là Thư viện; có Quyển mà thiếu Truyện thì `input.invalid`) trả tài liệu mới và số mục không đi cùng { `wiki_links`, `scenes`, `ideas`, `notes` }; `lib_draft_copy_undo` { `op_id`, `target_op_id` }; `lib_draft_to_chapter_undo` { `op_id`, `target_op_id` }; `lib_doc_origin_get` { `doc_id` } trả tài liệu gốc, mốc và giờ sao.
- **Dấu nguồn chỉ là thông tin,** ở bảng mới `doc_origins` do N2 giữ: ID tài liệu và mốc gốc, tên tài liệu, tên Truyện (trống khi gốc ở Thư viện), giờ sao; **không** đặt khóa ngoại tới tài liệu hay mốc gốc. Gốc không có trong kho thì vẫn hiện tên, không có chỗ mở.
- `draft_order.rs` nay bỏ qua lượt tạo Chương khi cấp lại khóa vì lượt đó chưa hoàn tác được: tính cả khóa `before` của `chapter_from_doc`, sửa chú thích ở đó.
- Câu «Hoàn tác sao xem trước…» ở đặc tả 09, bảng lệnh Bản thảo, sửa theo ca 8, giữ số dòng.
- Mỗi đoạn của bản sao nhận ID đoạn **mới**: ID đoạn trùng nhau giữa hai tài liệu làm phần gắn lại theo đoạn dán ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md)) đoán sai.
- `structure_ops.op_kind` có `CHECK IN`: dựng lại bảng, bỏ `CHECK` thay vì thêm mã. [P-A99](P-A99-chia-chuong-loi.md) cũng làm việc này: phiếu gộp trước làm, phiếu sau bỏ.
- Hoàn tác «Tạo Chương» đọc `before` đã ghi ở lượt `chapter_from_doc`, báo mạch kể đổi qua điểm nối sẵn có. Kèm điểm nối bản dịch của [P-G25](P-G25-ban-dich-thuoc-chuong.md) nếu phiếu đó đã gộp.
- Màn: [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md), cả sao chép lẫn nút Hoàn tác của «Đã tạo Chương».
- **Ranh giới:** N2 không đọc bảng của mô-đun. Thêm một điểm nối ở `module_hooks.rs` hỏi từng mô-đun «bao nhiêu mục trỏ tới tài liệu này, tới Chương này»; ca 3, 8, 11, 12 đều dùng nó. Mô-đun tắt vẫn trả lời.
- Ca 8 «bỏ hẳn» là chuyển đối tượng sang `purged_stub` như lượt gỡ Chương đang làm, không xóa hàng: `structure_op_items` có khóa ngoại tới `objects`, và gửi lại cùng `op_id` còn nhận ra.
- Lý do từ chối: `archived`, `translation`, `edited`, `renamed`, `moved`, `referenced` (gồm ý và ghi chú gắn vào), `published`, `stage_set`, `has_notes`, `other_main`, `extra_docs`, `split`, `volume_gone`. Bản sao đứng đầu bằng `DraftOrder::insert`, chỗ nhận chưa có bản nào đang dùng thì chèn đầu dãy; `place_draft` đặt ở cuối nên không dùng. ID mới cấp cho mọi nút có `attrs.id`, cả tiêu đề.
- Mốc đầu của bản sao không mang nhãn: màn ghi «Sao chép từ …» từ `doc_origins`. `notes` là ghi chú của tài liệu (`doc_notes`). Bản dịch do P-G25 lo, điểm nối ở đây không hỏi `m10_tr`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06; bản thảo 50.000 tiếng.
- **Ngoài miền:** ảnh trong bản văn (khi có thì dùng chung tệp trong kho); «Liên kết trích dẫn»; sao nhiều bản thảo một lượt; mang theo liên kết Wiki, cảnh.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Sao chép: ca 1 đến 8
- [x] Hoàn tác «Tạo Chương»: ca 9 đến 12
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; mỗi mệnh đề «không đổi» có một ca so trước và sau.
- [x] Bộ thử của P-A97, P-A52 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đưa một Chương đã đăng về bản thảo.

## Bàn giao

**Trạng thái:** vòng 1 Đạt; đã lấy `main` và làm bốn điều của Quyết định TL 1/1 22:37, xin duyệt vòng 2. Màn ở [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md). Đã đọc 8/8, hai báo cáo mô phỏng.

**Vòng 2**

1. Migration `0023` chỉ còn bảng `doc_origins`; `CHECK` của `structure_ops` do `0021` của P-A99 bỏ.
2. `lib_doc_origin_get`: bài gốc là tài liệu của Chương ở Lưu trữ thì không có chỗ mở. Ca `case_05_an_archived_source_cannot_be_opened` đỏ trên mã cũ ở đúng bước cất Chương; kèm ca kề bên: tự cất, cất theo Quyển, theo Truyện, lấy lại.
3. Lý do `split` nay thử qua `lib_chapter_split` thật (`case_11_12_*`); thêm `case_11_allows_a_chapter_whose_split_was_undone`: hoàn tác lượt chia rồi thì Chương về bản thảo được, đủ chữ.
4. TL đã nhận mã `doc_copy` và cách hiểu `other_main`, không đổi mã.

**Đã có**

- Sao chép: `n2_library/draft_copy.rs`, chữ và ID đoạn mới ở `n3_editor/copy.rs`. Dấu nguồn ở bảng `doc_origins`, đi theo gói.
- Hoàn tác «Tạo Chương»: `n2_library/draft_to_chapter_undo.rs`. Lượt tạo nay ghi mỗi bản dịch một mục `structure_op_items` thay cho `after.translations` của [P-G25](P-G25-ban-dich-thuoc-chuong.md), để khóa cũ của nó được cấp lại cùng chỗ chứa; cũng ghi bản chính và loại Chương lúc tạo.
- Điểm nối `DraftReferenceHook`, danh sách `DRAFT_REFERENCES` ở `module_hooks.rs`, bảy mô-đun trả lời.
- Chương đã bỏ giữ hàng dưới dấu `purged_stub`, ra khỏi Quyển, và gói mang dấu đó, như phiên bản đã bỏ. Xóa hẳn hàng thì gói của máy khác có mục gắn vào Chương ấy làm hỏng cả lượt nhập.

**Ngoài Phạm vi sửa**

- `contracts/doc_references.rs`: `holds_chapter`, đọc khóa ngoại để mô-đun không phải kê từng bảng.
- `n1_vault/import/`, `package/snapshot.rs`, `rebuild/payload.rs`: ghi, nhận và phục hồi dấu Chương đã bỏ (ca 14).
- `m10_tr/tests/places.rs`: một câu SQL, theo chỗ ghi mới của bản dịch. `story_archive/queries.rs`: khai lệnh đọc mới.

**Cách hiểu đã chọn**

- `other_main` chỉ khi tác giả tự chọn bản chính khác. Bản chính tự theo chữ mới viết thì vẫn hoàn tác được (ca 10).
- Hoàn tác sao: ý đã gỡ, điều đã bỏ qua ở cột Kiểm tra, bản dịch lấy bản sao làm nguồn đều tính là `referenced`.
- Truyện đang ở Lưu trữ: hoàn tác «Tạo Chương» trả `notfound.archived` như các lệnh khác.

**Chờ bên gộp sau:** #1931 (P-G90) cũng chạm chỗ của bản dịch khi tạo Chương.

**Câu hỏi cho TL:** không còn.

**Tiêu hao:** hai phiên.
