# P-G31 · Lưu trữ cả một Truyện và lấy lại nguyên vẹn (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Lưu trữ, Tìm kiếm, Cần xử lý, Viết tiếp.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 13:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1311-luu-tru-xoa.md), MD-155. Thiết kế đã có «Lưu trữ Truyện» (A21, A20); P-A74 để ở Không làm, từ đó chưa phiếu nào nhận. TL sửa 30/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1430.md). TL sửa 30/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1630.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 14:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1414-luu-tru-xoa.md), MD-274, MD-275. TL sửa 31/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1530.md). TL sửa 31/12 theo [kiểm định mã nguồn 19:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1948.md). TL sửa 31/12 theo mô phỏng [#1685](https://github.com/nguyenvanhoang0/Lilikan/pull/1685). TL sửa 31/12 theo mô phỏng [#1694](https://github.com/nguyenvanhoang0/Lilikan/pull/1694).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N2), Hợp đồng · **Mô phỏng** #1694 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md) đã gộp) ([P-G30](P-G30-luu-tru-doc-duoc-va-du-loai.md) đã gộp #1511); **Mở khóa** «Lưu trữ Truyện» ở [P-E82](P-E82-sap-lai-trang-truyen.md), [P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md)

## Mục lục đọc

**12 mục · khoảng 7.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G31`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 1–391 | 1–391 | 1.505 |
| 2 | `docs/phieu/P-A74-lenh-luu-tru-va-khoi-phuc.md` | dòng 30–115 | 30–115 | 1.459 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 1–347 | 1–347 | 1.844 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 31–195 | 31–195 | 674 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/archive_doc.rs` | dòng 69–146 | 69–146 | 260 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/archive_preview.rs` | dòng 45–109 | 45–109 | 258 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 521–544 | 521–544 | 72 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 753–774 | 753–774 | 92 |
| 9 | `crates/lilikan-core/src/modules/m01_idea/copy.rs` | dòng 49–121 | 49–121 | 224 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/copy.rs` | dòng 81–130 | 81–130 | 192 |
| 11 | `src-tauri/src/library.rs` | dòng 593–653 | 593–653 | 168 |
| 12 | `crates/lilikan-core/src/foundation/n3_editor/relocation.rs` | dòng 1–40 | 1–40 | 211 |

## Mục tiêu

Tạo một Truyện để thử rồi bỏ, hay có năm truyện bỏ dở: đưa khỏi Kệ được, và ngày nào muốn viết tiếp thì lấy lại đúng như lúc cất. Nay lõi trả `input.invalid`, Truyện nằm trên Kệ mãi.

## Bất biến

1. Không xóa gì. Khôi phục trả đúng trạng thái lúc cất, kể cả mục **đã** ở Lưu trữ từ trước: chúng vẫn ở Lưu trữ.
2. Truyện đã cất không hiện ở Kệ, Tìm kiếm, Mở nhanh, Cần xử lý, Viết tiếp, danh sách chọn Truyện; Sản lượng và Hành trình viết vẫn giữ số đã viết.
3. Một lượt cất, một lượt khôi phục; ngắt giữa chừng thì hoặc như trước, hoặc đã xong.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Cất Truyện có Quyển, Chương, bản thảo, ý, hồ sơ, Timeline, mệnh đề; khôi phục | đủ như cũ, cùng thứ tự; Hoàn tác ngay cũng vậy |
| 2 | Truyện có ba Chương đã ở Lưu trữ từ trước | khôi phục Truyện xong ba Chương đó vẫn ở Lưu trữ |
| 3 | Khôi phục riêng một Chương khi Truyện còn ở Lưu trữ | từ chối, nêu Truyện |
| 4 | Doc của Truyện đang mở để sửa, còn chữ chưa lưu | từ chối theo luật quyền sửa sẵn có, nêu Doc |
| 5 | Hồ sơ Dùng chung được Truyện nhận | hồ sơ gốc không đổi |
| 6 | Điểm Viết tiếp, mục tiêu viết, bố cục Soạn thảo trỏ vào Truyện | Viết tiếp sang điểm kế; mục tiêu của Truyện tạm không tính; lõi trả `notfound.archived` cho khung cũ, app đóng khung đó như Chương đã mất ([P-E68](P-E68-soan-thao-nho-bo-cuc.md) ca 2) |
| 7 | Tạo Truyện mới cùng tên | được |
| 8 | Sao lưu và phục hồi **cả kho** khi Truyện đang ở Lưu trữ; xuất gói riêng Truyện đó | đi theo, vẫn ở Lưu trữ; từ chối như nay |
| 9 | Gửi lại cùng `op_id`; kho chỉ đọc | một kết quả; từ chối theo luật sẵn có |
| 10 | Truyện 3.000 Chương | dưới 1 giây ở bản phát hành |
| 11 | Mở một Chương của Truyện đang ở Lưu trữ để chép một đoạn | đọc được, chỉ đọc, bằng `vault_archive_doc_get` của P-G30, không phải khôi phục Truyện |
| 12 | Chương đã cất riêng từ trước, Truyện của nó nay cũng ở Lưu trữ | vẫn có trong danh sách Lưu trữ, kèm dấu «Truyện đang ở Lưu trữ»; khôi phục riêng thì theo ca 3 |
| 11b | Truyện 3.000 Chương đã cất: mở danh sách, đọc Chương 1.500 | `vault_archive_list` nhận `story_id` của Truyện đã cất, trả Quyển, Chương, bản thảo theo thứ tự kể, rồi **hồ sơ và ý** của Truyện, có phân trang; hồ sơ, ý đọc được ở chế độ chỉ xem và sao chép sang Truyện khác được, trừ mục đã **cất riêng từ trước**: chỉ xem, sao chép trả `conflict.state`. `idea_copy` nay chưa chặn ca này, sửa cho giống `wiki_profile_copy` |
| 14 | Hai cảnh cùng tên đã cất, ở Quyển 1 và Quyển 3 | mỗi hàng cảnh trả tóm tắt, Quyển hoặc Chương cũ, và Chương đó có đang ở Lưu trữ không; cảnh ở Timeline độc lập thì trả tên Timeline |
| 14b | Khôi phục cảnh khi Chương của nó còn ở Lưu trữ | được, kết quả nêu Chương đang ở Lưu trữ |
| 13 | Khôi phục Truyện khi đã có Truyện khác cùng tên | khôi phục được, vì app cho hai Truyện cùng tên |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/`, `n2_library/`, `n3_editor/` (ca 4, 6), `n5_search/`, `n6_framework/` (chỉ chỗ lọc) và bộ thử; chỗ lọc Truyện ở các mô-đun khi ca 1 hoặc 6 cần, gồm `m08_journey/` (mục tiêu viết); `m04_tl/` (ca 14, 14b), `m02_wiki/`, `m01_idea/` (ca 11b); mô tả `tl_scene_restore`, `wiki_profile_get`, `wiki_profile_copy`, `idea_get`, `idea_copy`; `src-tauri/src/`; mô tả `vault_archive`, `vault_archive_preview`, `vault_restore`, `vault_archive_list` (thêm `story_id?`), `vault_archive_doc_get` ở `lenh_nen_v0.toml` (phiếu cho phép); tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- Mở rộng đúng các lệnh Lưu trữ đã có thêm loại `story`. Bản xem trước trả số Quyển, Chương, bản thảo, ý, hồ sơ.
- Cất Truyện là đổi trạng thái của **Truyện**, nơi đọc lọc theo đó; không đi đổi trạng thái từng mục, để giữ Bất biến 1. Chỗ nào nay chỉ xét trạng thái của chính mục thì kê ở thân PR.
- A20 bảng «Khôi phục về đâu», dòng Truyện, ghi trùng tên thì «giữ trong Lưu trữ»: ca 13 thắng, ghi Chỗ lệch.
- Ca 11b, 14, 14b làm sau cùng, một commit riêng: cất và khôi phục Truyện phải xanh trước.
- Trường mới (được đổi kiểu trả về, mọi trường đều **không bắt buộc** ở cả kiểu TS như `first_line`, vì phiếu không sửa `app/`): `VaultArchivePreviewRes` thêm biến thể Truyện; `vault_archive_list` nhận `story_id`, có nó thì xếp theo thứ tự kể và con trỏ trang theo thứ tự đó; gửi cả `story_id` lẫn `scope_id` thì `input.invalid`; mỗi hàng thêm `story_archived`, hàng cảnh thêm `summary`, `volume`, `chapter`, `chapter_archived`, `timeline`; `tl_scene_restore` trả `archived_chapter`.
- Ca 4: quyền sửa nay kiểm một tài liệu; cất Truyện thì kiểm **mọi** tài liệu của Truyện, còn khung nào giữ quyền sửa là từ chối `conflict.edit_rights`, không tự xả khóa. Ca 14: cảnh không có cột Chương, đi qua `tl_scene_parts` rồi `text_anchors`. Mục tiêu viết nằm ở kho nhật ký: đọc danh sách Truyện đã cất ở Workspace trước rồi lọc.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05.
- **Ngoài miền:** xóa vĩnh viễn; sửa Truyện khi đang ở Lưu trữ.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; có một ca quét mọi lệnh `query` nhận Truyện hoặc trả danh sách Truyện.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1769 đã duyệt Đạt.

## Không làm

Giao diện: mục ở ⋯ của Truyện do [P-E82](P-E82-sap-lai-trang-truyen.md) thêm.

## Bàn giao

- **Đã đọc 12/12.** Đọc thêm: `n2_library/storage.rs`, `n6_framework/configuration/scope.rs` (chỗ chặn phạm vi), `m08_journey/goal_list.rs`, `m04_tl/review_places.rs`, `src-tauri/src/tests/module_hooks.rs` (dựng ca).
- **Đã xong:** cất, khôi phục, hoàn tác cả Truyện; chỉ một hàng `objects` đổi trạng thái. Ca quét gọi mọi lệnh `query` trong danh mục ở ba thời điểm; lệnh đọc mới chưa khai thì ca đỏ. Ca 11b, 14, 14b ở commit riêng.
- **Kiểm:** kết quả ở thân PR. Ca 10 đo trên bản gỡ lỗi: cất khoảng 30 ms, mở trang danh sách khoảng 0,3 giây.
- **Chỗ lệch:**
  - A20 ghi trùng tên thì giữ trong Lưu trữ; làm theo ca 13.
  - Hàng cảnh chỉ có `volume` khi Quyển còn dùng. Có Quyển ở Lưu trữ thì màn hiện nay sẽ hỏi «khôi phục Quyển trước», sai với cảnh.
  - `jour_goal_list` với `include_archived` vẫn trả mục tiêu của Truyện đã cất, vì phiếu mục tiêu có ca cho phép quản nó; danh sách thường và ghim thì bỏ.
  - Hai ca cũ đổi theo phiếu: `wrong_targets_keep_the_codes_of_the_archive_command`, `an_archived_story_has_no_row_yet`.
- **Còn mở:** giao diện ở P-E82, P-F65.
- **Lỗi có sẵn, ngoài phạm vi:** `tl_scene_archive` với cảnh ở Timeline độc lập trả `input.invalid`, vì điểm nối của `m07_facts` coi Thư viện là Truyện (`readable_story`). Bộ thử ca 14 gọi thẳng lõi để tránh.
- **Tiêu hao:** một phiên; không đo được % hạn mức.

- **Sửa vòng 1** (Quyết định TL 1/1 08:40, câu 1): lõi từ chối vì khung chính còn giữ Doc của Truyện thì adapter trả quyền rồi cất lại một lần. Không trả quyền khi lượt lưu cuối của Doc đó lỗi hoặc chưa trả kết quả, nên vẫn `conflict.edit_rights`; đây là phần còn lại của ca 4. Cất lỗi sau khi trả thì khung nhận lại quyền. Năm ca: hai ca TL nêu, ba ca kề bên.
- **P-E82 cần biết:** adapter không thấy chữ chưa gửi đi. Màn phải chờ lưu xong rồi mới gọi `vault_archive`, như khi rời Soạn thảo.
- **Giới hạn:** lượt lưu lỗi rồi tác giả chọn bỏ chữ thì Truyện vẫn chưa cất được tới khi Doc đó lưu được, hoặc khung chính mở Doc ở Truyện khác, vì adapter không biết chữ đã bỏ.

Câu 2, 3 TL đã chốt: giữ như PR.

**Đóng phiếu (TL, 1/1):** PR #1769 đã gộp vào `main` qua PR ghép #1840. Lưu trữ cả một Truyện rồi lấy lại nguyên vẹn. Có ca quét mọi lệnh đọc: lệnh đọc mới phải khai vào đó.
