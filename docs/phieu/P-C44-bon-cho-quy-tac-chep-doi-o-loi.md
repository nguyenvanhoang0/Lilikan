# P-C44 · Lõi: tiến độ theo đúng tài liệu, ba cảnh cuối không tải cả Truyện, một hàm đếm tiếng; Sản lượng của Truyện có cả chữ đã gõ ở nháp

- **Tạo lúc** 2026-12-31 11:15 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết, danh sách Timeline.
- **Bản sửa của** Không có. Gộp P-G58 vào phiếu này 31/12 22:10 để làm trong một PR (chủ dự án 31/12 22:03). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [kiểm định mã nguồn 31/12 9:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0948.md), mục 1 đến 4. TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo [kiểm định mã nguồn 17:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1748.md). TL sửa 31/12 theo mô phỏng [#1665](https://github.com/nguyenvanhoang0/Lilikan/pull/1665). TL sửa 1/1 theo mô phỏng [#1701](https://github.com/nguyenvanhoang0/Lilikan/pull/1701). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2230.md). TL sửa 1/1 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0030.md).

- **Làn** C · **Bước** Đợt 3 (dọn mã) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N3, M8), Hợp đồng · **Mô phỏng** #1701 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-F05](P-F05-menu-tai-lieu-du-lenh.md)

## Mục lục đọc

**9 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C44`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 250–310 | 250–310 | 293 |
| 2 | `crates/lilikan-core/src/common/language.rs` | dòng 1–60 | 1–60 | 324 |
| 3 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 20–60 | 20–60 | 161 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 40–75 | 40–75 | 243 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/word_count.rs` | dòng 1–27 | 1–27 | 111 |
| 6 | `crates/lilikan-core/src/common/words.rs` | dòng 1–68 | 1–68 | 271 |
| 7 | `app/src/lib/features/scene-forms/last-scenes.ts` | dòng 1–20 | 1–20 | 111 |
| 8 | `crates/lilikan-core/src/modules/m10_tr/terms.rs` | dòng 235–245 | 235–245 | 32 |
| 9 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 224–466 | 224–466 | 911 |

## Mục tiêu

Chương xong nháp ở tuần 1. Tuần 2 đổi ngôn ngữ Chương sang tiếng Anh rồi xác nhận lại: tuần 1 vẫn được tính, tuần 2 không được cộng nhầm. Đi ↑ ↓ qua danh sách Timeline của Truyện 3.000 Chương: cửa sổ không khựng.

## Bất biến

1. Đổi ngôn ngữ của tài liệu không tạo lượt xong nháp mới. Rút lại thật, và bản dịch, vẫn tính theo [P-M50](P-M50-ky-xong-nhap-theo-lan-dau.md).
2. Số tiếng ở Soạn thảo, ở lượt nhập tệp và ở Lưu trữ ra từ cùng một hàm.
3. Đổi cách đọc, không đổi kết quả ở các trường hợp khác.

## Bảng ca

| # | Phần | Tình huống | Được |
|---|---|---|---|
| 1 | Mục tiêu | Ca ở Mục tiêu; đổi «vi» sang «vi-VN» rồi xác nhận lại | tuần 1 còn 1, tuần 2 là 0 |
| 2 | Mục tiêu | Bản gốc xong nháp tuần 1, bản dịch xong nháp tuần 2 | mỗi tuần 1, như ca 5 của P-M50; ca thử `m50_languages_can_count_in_separate_weeks` giữ nguyên |
| 3 | Mục tiêu | Rút lại rồi xác nhận lại, không đổi ngôn ngữ | như nay |
| 4 | Timeline | Chọn lần lượt 20 Timeline của Truyện 3.000 Chương, 10.000 cảnh | mỗi lượt dưới 50 ms ở lõi; không tải danh sách mọi cảnh |
| 5 | Timeline | Ba cảnh cuối khi có cảnh Lưu trữ, cảnh chưa gắn; Truyện chưa viết cảnh nào | đúng như trang đọc nay hiện; lấy ba cảnh dự kiến cuối |
| 6 | Đếm tiếng | Mọi ca mẫu chạy trên hai hàm cũ và hàm mới | bằng nhau; chỉ còn một hàm ở `common/`, một tệp ca mẫu |
| 7 | Quan hệ | Bảy câu SQL gọi `read_span` | dùng chung một hằng danh sách cột đặt cạnh `read_span`; câu `SELECT s.*` ở `merge/survey.rs` giữ nguyên; bộ thử Quan hệ như cũ |
| 8 | Chữ của đoạn | Đọc chữ một đoạn: `paragraph_text` (`n3_editor/anchor.rs`), `relocate_caret` (`resume.rs`), `collect_paragraphs` (`m02_wiki/candidates.rs`) | N3 mở một hàm đọc các đoạn kèm chữ, ba nơi gọi hàm đó; vị trí ký tự như cũ |
| 9 | Ngôn ngữ | `terms.rs` tự cắt mã ngôn ngữ bằng `base_language` | dùng hàm chung ở `common/language.rs`; «vi-VN», « vi » cho cùng kết quả như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/`, `crates/lilikan-core/src/common/`, `crates/lilikan-core/src/foundation/n3_editor/` (`word_count.rs`, `anchor.rs`, `resume.rs`, `mod.rs`), `crates/lilikan-core/src/modules/m02_wiki/candidates.rs`, `crates/lilikan-core/src/foundation/n1_vault/manuscript/` (`words.rs`, nơi gọi ở `split.rs`), `crates/lilikan-core/src/modules/m03_rel/direct/`, `crates/lilikan-core/src/modules/m04_tl/`, `crates/lilikan-core/src/modules/m10_tr/terms.rs` (bỏ `base_language`) và bộ thử; `src-tauri/src/timeline.rs`, `main.rs`; `tools/ci_scope.sh` (một dòng nếu Rust đọc tệp ca mẫu ở `app/`); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh đọc, phiếu cho phép); `app/src/lib/features/scene-forms/Timelines.svelte`, `app/src/lib/bridge/`, `app/tests/`; tệp sinh. Không migration. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Mỗi phần một commit.
- Phần 1: nối theo `(context_id, chapter_id, doc_id)` của mốc; không viết phép so ngôn ngữ thứ ba.
- Phần 2: lệnh mới `tl_last_scenes` { `context_id`, `story_id`, `limit` } trả { `scenes`: [{ `scene_id`, `title`, `number` }] }; `limit` từ 1 đến 20, ngoài khoảng thì `input.invalid`; ngữ cảnh không thuộc Truyện thì `notfound.object`; chạy ngoài luồng cửa sổ như [P-G49](P-G49-lenh-cham-kho-khong-dung-luong-cua-so.md).
- Phần 3: hàng 8p của [P-F77](P-F77-don-sau-dot-1500.md) và ca mẫu của [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md) chạm cùng tệp ca mẫu: bên gộp sau lấy `main`.
- Timeline độc lập ngoài miền của phần 2: vẫn đọc như nay.
- Hàm đếm chung luôn chuẩn hóa NFC trước, như bản của N3. `paragraph_text` ở `m01_idea/ideas.rs` để nguyên.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-06.
- **Ngoài miền:** đổi quy tắc đếm tiếng; đổi cách tính kỳ của mục tiêu.

## Phần 2 · Đưa nháp vào Truyện thì Sản lượng của Truyện có cả chữ đã gõ ở nháp (từ P-G58 cũ)

### Mục tiêu

Viết ba tối ở nháp rời, được 2.010 tiếng, rồi tạo Truyện và đưa nháp vào Quyển 1. Sản lượng của Truyện ghi 2.010, bằng Quyển 1. Nay Truyện ghi 0, Quyển ghi 2.010.

### Bất biến

1. Tổng của «Tất cả» không đổi vì lượt đưa vào; không chữ nào, phút nào đếm hai lần.
2. Số của một Truyện không bao giờ nhỏ hơn số của một Quyển trong nó. App chưa có lượt dời bài giữa hai Truyện; phiếu nào thêm lượt đó thì tự lo luật này.
3. Hàng phiên vẫn ghi nơi viết **lúc đó**.
4. Không ghi lại nhật ký đã có.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | Truyện 2.010, Quyển 2.010, «Bản thảo độc lập» 0, «Tất cả» 2.010 |
| 2 | Đưa vào rồi viết tiếp 500 tiếng | Truyện 2.510 |
| 3 | Hoàn tác lượt đưa vào | về như trước |
| 4 | Danh sách Phiên của Truyện | có phiên ở nháp, ghi «lúc còn là bản thảo độc lập» |
| 5 | Nháp thành Chương; Chương vào Lưu trữ; xóa vĩnh viễn | theo Truyện; vẫn tính; theo luật sẵn có |
| 6 | Mục tiêu viết của Truyện | như nay, không tính ngược |
| 7 | Sao lưu, phục hồi có nhật ký | số như cũ |
| 8 | Phút của ba tối đó, còn chi tiết từng quãng | sang Truyện cùng số tiếng, trừ ở «Bản thảo độc lập» đúng bằng số đó. Nay tiếng sang mà phút ở lại thì Truyện ghi 2.010 tiếng, 0 phút |
| 8b | Như vậy nhưng ngày đó đã quá hạn giữ chi tiết, và ngày đó Truyện **không** có phút riêng | tiếng vẫn sang; phút của ngày đó ở Truyện để trống, không ghi 0, và **không** làm trống tổng của cả khoảng |
| 8d | Ngày quá hạn chi tiết, viết 2 giờ ở Chương 3 và 30 phút ở nháp | Truyện ghi 2 giờ, kèm dấu «chưa gồm phút lúc còn là bản thảo»; tổng cộng phần đã có, cùng dấu đó |
| 8c | Phiên chỉ viết ở nháp độc lập, Truyện chưa có ngày nào | vẫn có trong danh sách Phiên của Truyện |
| 9 | Nhật ký ba năm | số câu SQL không theo số phiên; ghi số đo |

### Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/` và bộ thử; mô tả lệnh đọc Sản lượng và Phiên ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) (một dòng); `app/src/lib/features/journey/` (một câu ở ca 4, ô phút trống và dấu ở ca 8b, 8d), `app/tests/`; tệp sinh. Không migration.

### Hợp đồng

- Nhận ra bài gõ lúc còn là nháp độc lập mà nay thuộc Truyện bằng ID của Doc, đọc theo đúng cách `output.rs` đang đọc bảng của N2 (N2 chưa có hàm trả mọi bài của một Truyện); không thêm hàm ở N2.
- Tiếng và danh sách phiên quy theo `doc_id`. Phút theo `act_spans`, vì hai bảng tổng ngày không có `doc_id`: quãng đã dọn thì không tính ngược, không đổi schema.
- Ca 8c: nhánh Truyện ở `sessions.rs` đang lọc trước bằng `act_daily_totals`, bỏ sót phiên này; đi thẳng theo `doc_id` như nhánh Quyển.
- P-A52 dòng 70 chỉ nêu nửa sau của 09 dòng 1153: thêm một dòng trỏ sang phiếu này.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** dời giữa hai Truyện.

## Tiến độ

- [x] Ca đỏ của phần 1, số đo của phần 2
- [x] Sáu phần
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ghi số đo trước và sau của ca 4.
- [x] Phần 2: Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [x] Phần 2: Bộ thử của P-M95, P-G20 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi quy tắc đếm tiếng.

## Bàn giao

- **Đã đọc 9/9.** Đọc thêm: `m08_journey/sessions.rs` (ca 4, 8c sửa ở đó); `session_recorder/storage.rs` (cách N6 ghi, dọn phút); `m04_tl/reader.rs` (luật thứ tự kể); `n2_library/draft_placement.rs` (nháp luôn có chỗ khi vào Truyện).
- **Đã xong:** sáu phần và Phần 2. `tl_last_scenes` trả đúng phần cuối của `tl_narrative_list`; `checked` so hai lệnh ở mọi bước của bộ thử dãy kể. Một bộ đếm tiếng ở `common/words.rs`, ca mẫu đọc thẳng tệp của app.
- **Số đo** (bản phát hành, 4 nhân dùng chung):
  - Ca 4, 3.000 Chương, 10.000 cảnh: trước khoảng 500 ms; nay lượt giữa 24–46 ms, lượt chậm nhất thường 28–48 ms, một lần 62 ms khi chỉ Chương đầu có cảnh. Phần lớn là `read_chapters` của N2 tính số Chương (khoảng 20 ms).
  - Ca 9, ba năm viết ở nháp, Truyện 3.000 bài: một tuần 16 ms, một năm 327 ms, danh sách phiên 9 ms; 9 và 3 câu SQL, không theo số phiên.
- **Chỗ lệch phiếu:**
  - `sessions.rs` vẫn lọc trước bằng `act_daily_totals`, nhưng theo ID bài: ca 8c đủ phiên, và Truyện chưa viết gì không phải dò cả nhật ký.
  - Phiên vừa viết ở Truyện vừa ở nháp đã hết chi tiết: hàng phiên chỉ ghi phút của Truyện, không có dấu; dấu chỉ ở Sản lượng như ca 8d.
  - Xác nhận lại bằng **Doc khác** cùng ngôn ngữ nay là lượt xong nháp mới, do nối theo Doc.
- **Câu hỏi cho TL:** phiếu ghi hai bảng tổng ngày không có `doc_id`, nhưng hàng của bản thảo độc lập giữ ID bài ở `scope_id` (`Scope::totals_key`), cả ở `act_session_day_scope_totals`. Phút vì thế tính được đúng kể cả khi đã dọn chi tiết, và ca 8b, 8d không cần để trống. Tôi làm đúng Bảng ca. Đề xuất: bỏ điều kiện so quãng ở `DraftTime::follows_doc`, chỉ để trống với phiên cũ chưa tách phạm vi.
- **Lấy `main` 2/1** (đợt #1949): `m04_tl/reader.rs` ghép với lượt đọc Lưu trữ của #1821. `graph.rs` ngắn đi nên sửa số dòng ở [P-K45](P-K45-quan-he-hieu-moc-canh.md).
- **Chạm PR đang mở, bên gộp sau lấy `main`:** #1876 đổi danh sách Phiên sang bộ lọc của lõi: giữ dòng «Lúc còn là bản thảo độc lập», bỏ phép lọc ở `journey.ts`. #1797 (`words.rs`, `split.rs`), #1714 (`goal_progress.rs`).
- **Phần hình:** hai câu chữ mới, ghi ở [nợ hình](../phat-trien/no-hinh/P-C44.md).
- **Tiêu hao:** một phiên; không đo được % hạn mức.
