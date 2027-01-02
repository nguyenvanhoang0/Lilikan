# P-G35 · Nhập bản thảo: xem trước và ghi các Chương vào Truyện (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:30 (UTC+07:00)
- **Ảnh hưởng đến** Nhập bản thảo, Thư viện, Tìm kiếm, Sản lượng.
- **Bản sửa của** Không có. KHO-07; đặc tả 02/12 §6; thiết kế F8 mục 6; [đối chiếu mục đích 30/12 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md), MD-148. Chủ dự án chốt 30/12 14:09 theo đề xuất: bản đầu có, bản nhỏ nhất. TL sửa 30/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1430.md). TL sửa 31/12 theo mô phỏng [#1542](https://github.com/nguyenvanhoang0/Lilikan/pull/1542). TL sửa 31/12 theo câu hỏi của người làm P-G34 (#1461). TL sửa 31/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0330.md). TL sửa 31/12 theo [kiểm định mã 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0548.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 13:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1318-nhap-xuat.md), MD-270, MD-271. TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md). Chủ dự án chốt 31/12 16:06 (câu 43). TL sửa 31/12 theo mô phỏng [#1622](https://github.com/nguyenvanhoang0/Lilikan/pull/1622). TL sửa 31/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1630.md). TL sửa 1/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0430.md). TL sửa 1/1 theo [kiểm định mã nguồn 1/1 7:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0748.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N9), Hợp đồng · **Mô phỏng** #1622 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-G34](P-G34-doc-tep-word-va-tach-chuong.md) đã gộp #1461); **Mở khóa** [P-F66](P-F66-hop-nhap-ban-thao-tu-tep.md)

## Mục lục đọc

**8 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G35`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/jobs.rs` | dòng 1–140 | 1–140 | 521 |
| 2 | `src-tauri/src/import_export.rs` | dòng 160–355 | 160–355 | 635 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 616–684 | 616–684 | 290 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 113–240 | 113–240 | 517 |
| 5 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 39–53 | 39–53 | 1.373 |
| 6 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 185–200 | 185–200 | 87 |
| 7 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 16–75 | 16–75 | 343 |
| 8 | `src-tauri/src/state.rs` | dòng 176–325 | 176–325 | 600 |

## Mục tiêu

Chọn tệp Word 60 Chương, xem trước, bấm Nhập: vài giây sau Truyện «Mùa gió chướng» có đủ 60 Chương theo thứ tự, mở Chương nào cũng viết tiếp được, tìm được chữ bên trong. Sản lượng hôm nay không nhảy lên 180.000 tiếng.

## Bất biến

1. **Trọn hoặc không.** Ngắt lúc nào rồi mở lại: hoặc chưa có gì, hoặc đủ mọi Chương đã chọn.
2. Tệp rời luôn là nội dung **mới**: không sửa, không đè Chương nào đang có.
3. Xem trước không ghi gì. Từ lúc xem trước tới lúc nhập mà tệp đã đổi: `conflict.stale`, xem lại.
4. Chữ nhập vào không tính là chữ viết trong ngày: không vào Sản lượng, mục tiêu, phiên viết.
5. Thứ tự và số Chương như trong bản xem trước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, vào Truyện mới | như Mục tiêu; Truyện lấy tên tệp nếu không gõ tên |
| 2 | Vào Truyện có sẵn, **thành một Quyển mới** (mặc định) | Quyển ở cuối; bỏ cả lượt bằng Lưu trữ Quyển đó |
| 3 | Vào Truyện có sẵn, nối vào cuối ngoài Quyển; vào cuối một Quyển đang có | đúng chỗ; số các Chương sau nó tính lại |
| 4 | Tệp có ba Quyển; đích là Truyện mới hay «Quyển mới» | mỗi đề mục cấp 1 một Quyển, đúng thứ tự; tùy chọn bỏ qua cấp Quyển |
| 4b | Tệp có Quyển; đích là một Quyển đang có, hay cuối Truyện ngoài Quyển | bỏ cấp Quyển của tệp, nói ra ở bản xem trước |
| 4c | «Phần đầu» | thành bản thảo của Truyện; tác giả đổi được thành Chương |
| 4d | «Bỏ lượt nhập này», ngay sau khi nhập hoặc sau khi mở lại kho | đúng các Chương, Quyển, bản thảo của lượt vào Lưu trữ trong một lượt; đã sửa chữ hay thêm Chương vào đó thì `conflict.state` |
| 5 | Ở bản xem trước: đổi tên, bỏ một Chương, gộp một Chương vào Chương trước, đổi loại (không số thành Chương thường và ngược lại) | nhập đúng như đã chỉnh |
| 5b | Nhiều tệp, tệp không có dòng `#` hay «Chương N» | tên Chương đề sẵn từ tên tệp, bỏ phần đuôi và «Chương N» ở đầu; số đứng một mình chỉ bỏ khi liền sau là dấu ngăn (- . _ :). «12 - Bến sớm.docx», «03. Bến sớm.docx» thành «Bến sớm»; «3 ngày mưa.docx» giữ nguyên; chỉ còn số thì để chưa tên |
| 5c | Tệp Word chừa một dòng trống sau mỗi đoạn | tùy chọn «Bỏ dòng trống giữa các đoạn», chọn sẵn khi quá nửa số chỗ giữa hai đoạn là dòng trống. Hai dòng trống liền nhau thì còn một; dấu ngăn cảnh giữ nguyên |
| 6 | Trùng tên với Chương đang có | vẫn thêm mới, bản xem trước đánh dấu |
| 7 | «Ngoại truyện» khi [P-F13](P-F13-ngoai-truyen-so-rieng.md) đã gộp; chưa gộp | đúng loại; là Chương thường, có kể ra |
| 7b | «Mở đầu» rồi Chương 1 đến 60 (từ P-G67) | «Mở đầu» không lấy số; Chương 1 vẫn là Chương 1 |
| 7c | Tệp mở đầu bằng «Chương 1-2» rồi «Chương 3» đến 60; «Chương 2» rồi «Chương 5-6»; «Chương 5-6» rồi «Chương 6» | khoảng số 1–60; báo nhảy; báo trùng. Nay `numbers.rs` chỉ dùng số gộp để nối khi trước đó đã có số |
| 7d | Nhập lại tệp do Lilikan xuất (`001-`, `NT-`, `KS-`, `LT-`) | một hàm đọc dấu đặt cạnh `ChapterLabel::prefix`, `is_exported` và `file_group` cùng gọi; một ca đặt tên bằng hàm thật rồi đọc lại đủ bốn loại |
| 8 | Hủy giữa chừng; hết chỗ đĩa; tệp nguồn bị xóa lúc đang nhập | kho như trước, báo đúng lý do |
| 9 | Gửi lại cùng `op_id` | một lượt |
| 10 | Kho chỉ đọc; Truyện ở Lưu trữ | từ chối theo luật sẵn có |
| 11 | Nhập xong, tìm một câu ở Chương 40; sao lưu rồi phục hồi | ra; đủ |
| 12 | 3.000 Chương | ghi dưới 5 giây ở bản phát hành; ghi số đo thời gian giữ khóa ghi. Chương đang mở ở khung khác vẫn gõ được, lượt lưu chờ rồi xong |
| 13 | Ngôn ngữ | theo ngôn ngữ mặc định của Truyện; Truyện mới thì theo lựa chọn ở hộp |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (hàm điều phối), `n1_vault/` (ghi `import_receipts`; `manuscript/` cho ca 5b, 5c và bộ thử `words.rs`), `n4_versions/` (mốc đầu), `n3_editor/` (chỉ thêm đường tạo hàng loạt Chương kèm nội dung đầu, một chủ ghi) và bộ thử; `src-tauri/src/import_export.rs`, `jobs.rs`, `main.rs`, `state.rs` (hộp chọn nhiều tệp `.docx`, `.md`, `.txt`); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh `vault_file_import_preview`, `vault_file_import`, `vault_file_import_discard`, phiếu cho phép; sửa câu «v0 chưa nhận» ở `vault_import`); `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` (một dòng ở §6); tệp sinh. `tools/ci_scope.sh` (đúng một dòng, ở Hợp đồng). Không migration: `import_receipts` đã có `docx`, `md`, `txt`.

## Hợp đồng

- **Dòng trống (ca 5c):** cả hai lệnh nhận `drop_blank_paragraphs`; bản xem trước trả thêm `has_blank_paragraphs` và `suggest_drop_blank`, tính chung cho mọi tệp của lượt; biên nhận ghi lựa chọn đã dùng. Ca: đổi ô rồi Nhập, Chương trong kho giống bản xem trước.
- `vault_file_import_preview`: nhận đường dẫn và cách tách; bỏ trống đường dẫn thì mở hộp của hệ điều hành để chọn **một hay nhiều** tệp ở cả ba định dạng `.docx`, `.md`, `.txt`; trả đường dẫn, dấu băm, các cách tách kèm số Chương, danh sách Quyển và Chương (tên, loại, số tiếng, tối đa 300 ký tự đầu), và báo cáo những gì không giữ được. Không trả toàn văn.
- `vault_file_import`: nhận `op_id`, đường dẫn, dấu băm, cách tách, danh sách chỉnh, đích; chạy thành việc nền như `vault_export`, theo dõi bằng `vault_job_status`, biên nhận có ID Truyện, Quyển, Chương đầu tiên.
- Đọc và nén nội dung **ngoài** giao dịch; ghi trong **một** giao dịch. Khung khác tự lưu đúng lúc đó thì chờ rồi lưu được, không mất chữ, không báo lỗi. Hủy được trong lúc đọc, nén và giữa các Chương trong vòng ghi, trước khi giao dịch xong.
- Nguồn gốc ghi ở `import_receipts`; loại giao dịch là `import`, đã có trong danh mục.
- Mỗi Chương có một mốc đầu «Nhập từ Mua gio chuong.docx», không bị dọn: revision `save_kind = 'import'`, `is_content_write` bằng 1 (Chương nhập là Chương đã có chữ, P-F29 dựa vào đó), nhãn ghi ở `doc_versions.label` của v1. Không dùng `doc_checkpoints` (bị dọn) hay thêm mã mới vào `doc_pins`.
- `vault_file_import_preview` khai `mutation` như `vault_import_preview`, vì mở hộp chọn tệp. `import_receipts.result` là JSON { `story_id`, `volume_ids`, `chapter_ids`, `draft_ids`, `initial_revision_ids`, `drop_blank_paragraphs` }: `vault_file_import_discard` so với kho bằng danh sách này.
- `n1_vault` không gọi ngược lên N2, N3.
- `vault_file_import_discard` đọc danh sách của lượt từ biên nhận, đi qua đường Lưu trữ sẵn có; không xóa gì.
- Sửa dòng «Nhập tệp .docx, .md · đề xuất» ở đặc tả 02/12 §6 theo ba phiếu nhập tệp, bỏ chữ «đề xuất».
- Bộ thử đếm tiếng ở `manuscript/words.rs` đọc thẳng `app/src/lib/editor/word-count-cases.json` và kiểm `rule_version`, thay cho bảy ca chép tay. Phiếu cho phép thêm **đúng một dòng** tệp này vào danh sách ở `tools/ci_scope.sh`.
- Từ [P-G67](P-G67-tach-chuong-hieu-nhieu-kieu-trinh-bay.md): mỗi Chương ở kết quả xem trước có số gốc trong tệp, kèm chỗ trùng, chỗ nhảy; cách tách nhận thêm «Dòng bắt đầu bằng…» với chữ do tác giả gõ. Chương có cờ không số (Mở đầu, Vĩ thanh…) ghi bằng một loại Chương, thêm ở lần dùng đầu như P-F13 làm với `side`: mã `unnumbered`, tên «Không số» (hiện qua khóa dịch), `counts_in_order = 1`, `numbering = none`, `builtin = 1`. Có tính vào thứ tự kể để cảnh, mốc ở «Mở đầu» đứng đúng chỗ; Quyển đếm lại từ 1 thì khoảng số trả theo từng Quyển. P-G67 chưa gộp thì để bên gộp sau nối.
- Đích là Truyện mới: lệnh nhập nhận số của Chương đầu tiên, ghi vào thiết lập của [P-G69](P-G69-hop-cai-dat-cua-truyen.md). P-G69 chưa gộp thì để bên gộp sau nối.
- Nhãn «Nhập từ <tên tệp>» ở `doc_versions.label` tối đa 200 ký tự (`TITLE_LIMIT`), không ký tự điều khiển: cắt ở ranh giới ký tự, bỏ ký tự lạ, không để cả lượt nhập lỗi vì tên tệp dài.
- Khung khác chờ khóa ghi tối đa 5 giây (`busy_timeout`): ca 12 vượt mức này thì nêu ở PR. `run_job` chỉ kiểm cờ hủy giữa các lô, nên vòng ghi tự kiểm cờ và trả `op.cancelled` để quay lui.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** thay nội dung Chương đang có; nhập vào giữa Truyện.

## Tiến độ

- [x] Đọc tệp: ca 5b, 5c (phần đọc), 7c, 7d; bộ đếm tiếng đọc tệp ca mẫu của editor
- [x] Lõi: xem trước, ghi vào kho, bỏ lượt nhập
- [x] Ca kho chỉ đọc, hết đĩa, khung khác chờ khóa, tìm và sao lưu
- [x] Ba lệnh, hộp chọn nhiều tệp, hợp đồng, dòng ở đặc tả 02/12 §6
- [x] Bộ kiểm đầy đủ, Bàn giao
- [x] Sửa vòng 1
- [x] Lấy `main`, nối P-G74 và P-G69

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 8 ngắt ở trước, giữa và sau lượt ghi.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1797 đã duyệt Đạt.

## Không làm

Giao diện ([P-F66](P-F66-hop-nhap-ban-thao-tu-tep.md)).

## Bàn giao

Đã đọc 8/8. Lõi ở `n2_library/file_import/`, ba lệnh ở `src-tauri/src/import_export.rs`. Bảng ca → bộ thử ở thân PR.

**Điểm nối cho P-F66**

- `vault_file_import_preview`: `paths: null` thì mở hộp chọn, trả `ready` hoặc `cancelled`. Đổi cách tách, đổi đích thì gọi lại với `files[].path`.
- `vault_file_import`: gửi lại `files`, `split`, `drop_blank_paragraphs` của bản xem trước. Lỗi của lượt (`conflict.stale`, `vault.read_only`, `io.*`) đến qua `vault_job_status`, không phải từ lệnh.
- `item_count` đếm cả bản thảo. Biên nhận chỉ có Chương đầu; «Mở Chương cuối» lấy từ `lib_chapter_list`.
- `quote_style` là `curly`, `straight` hoặc `null`, cùng mã với `ed.quote_style`.
- Đích `new_story` nhận `first_chapter_no` (0 đến 99.999) và `quote_style`, ghi cùng giao dịch nhập; `null` thì theo mặc định.

**Cách làm cần người duyệt để ý**

- Bỏ lượt nhập: mỗi Quyển, mỗi Chương và bản thảo ngoài Quyển là một mục Lưu trữ, cùng một giao dịch. Truyện mới thì còn lại Truyện trống, vì chưa có đường lưu trữ Truyện.
- «Phần đầu» của một Quyển thành bản thảo trong Quyển đó; ngoài Quyển thì ở cấp Truyện.
- Gộp Chương giữ dòng tên bị gộp thành đoạn chữ.

**Ngoài Phạm vi sửa**

- `n6_framework/configuration/` tách `set_scope_setting` chạy trong giao dịch của bên gọi, để ghi ngôn ngữ của Truyện mới qua đúng chủ.
- Hai chỗ gọi `setup_desktop` chỉ dựng trên Windows, thêm một dòng cho hộp chọn mới: `window_recovery/windows/environment.rs`, `tests/reopen/fixture.rs`.

**Để bên gộp sau nối:** P-F13 (ngoại truyện đang là Chương thường).

**Sửa vòng 1** (báo cáo 1/1 19:05). Bốn ca mới đỏ trên `9460546c` (`cargo test -p lilikan-core --lib -- file_import manuscript`), xanh sau khi sửa.

- Bất biến: bỏ lượt nhập không xóa gì. `delete_volume` nhận cách xử lý Quyển trống; lượt này chọn Lưu trữ, `lib_volume_delete` vẫn xóa hẳn. Ca: `archives_the_volumes_without_chapters` (Quyển trống ở đầu, giữa, cuối; gửi lại; khôi phục), `archives_a_volume_the_author_emptied`.
- Bản thảo đang mở để viết: xét trước khi cất mục nào (`refuses_to_discard_a_draft_being_written`).
- `import_receipts` do N1 ghi, đọc ở `manuscript/receipt.rs`.
- Tệp tên «Mở đầu», «00 - Vĩ thanh» là Chương không số; tệp Lilikan xuất có số (`001-`) giữ số (`files_named_as_unnumbered_chapters_take_no_number`).

**Lấy `main` lần ba** (Quyết định TL 1/1 20:16 UTC, mục Nên sửa của vòng 2)

- Nhập vào một Quyển đang có, kể cả Quyển trống, theo luật của [P-G74](P-G74-chuong-dau-cua-quyen-trong.md) ca 9. `key_at_volume_end` tách ra `gap_at_volume_end` để cả lượt cùng chia một khoảng. Ca: `a_file_imported_into_an_empty_volume_follows_the_volume_order` (15 ca chung của P-G74), `imports_into_an_empty_volume_before_a_written_one`. Cả hai đỏ khi trả `chapter_keys` về luật cũ.
- Số đầu và kiểu ngoặc của Truyện mới ([P-G69](P-G69-hop-cai-dat-cua-truyen.md) ca 7b). Ca: `a_new_story_takes_the_first_number_and_the_quote_style`; qua IPC `a_new_story_starts_at_the_number_of_the_file`.
- `Pickers` theo bản của `main`, thêm `manuscripts`.

**Câu hỏi cho TL:** Quyển **mới** của lượt nhập vẫn đứng cuối mạch kể, sau cả Chương ngoài Quyển, như đã duyệt. Tạo tay một Quyển rồi thêm Chương thì Chương đứng trước các Chương ngoài Quyển ở cuối. Có cần hai đường như nhau không? Đang giữ như đã duyệt.

**Tiêu hao:** sáu phiên; phần trăm hạn mức không đo được.

**Đóng phiếu (TL, 2/1):** PR #1797 đã gộp vào `main` qua PR ghép #1974. Lõi và lệnh nhập bản thảo từ Word, Markdown, chữ thường. Màn ở P-F66.
