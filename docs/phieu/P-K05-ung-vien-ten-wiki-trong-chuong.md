# P-K05 · Tìm tên hồ sơ có thể có trong một Chương để tác giả duyệt

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý, Duyệt Wiki sau Chương.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa theo mô phỏng [#1144](https://github.com/nguyenvanhoang0/Lilikan/pull/1144) 29/12. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 7: TL giữ «để sau cả tên trong Chương», không migration. TL sửa theo mô phỏng [#1206](https://github.com/nguyenvanhoang0/Lilikan/pull/1206) 29/12. TL sửa 29/12 23:55 theo [đối chiếu mục đích 23:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2315-ten-trong-ban-van.md), MD-37, MD-38, MD-43, MD-44: tách lý do mơ hồ, chỗ viết thường không hỏi, trạng thái đã duyệt, loại `clear`. TL sửa 30/12 theo mô phỏng [#1280](https://github.com/nguyenvanhoang0/Lilikan/pull/1280), chốt nốt. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 5. TL sửa 31/12 theo [đối chiếu mục đích 0:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0011-ten-trong-ban-van.md).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1280 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) đã gộp #1182) ([P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) đã gộp #1386) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475) ([P-K14](P-K14-codec-dau-goi-y-va-chuong-da-duyet.md) đã gộp #1547); **Mở khóa** [P-E48](P-E48-man-duyet-wiki-sau-chuong.md)

## Mục lục đọc

**12 mục · khoảng 5.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K05`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A7-Duyet-Wiki-sau-chuong.md` | dòng 1–80 | 1–80 | 1.103 |
| 2 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 211–221 | 211–221 | 151 |
| 3 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 128–148 | 128–148 | 116 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 137–178 | 137–178 | 120 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 393–459 | 393–459 | 276 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 79–141 | 79–141 | 295 |
| 7 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–90 | 32–90 | 1.398 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 129–299 | 129–299 | 550 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 439–453 | 439–453 | 88 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 85–142 | 85–142 | 287 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 269–345 | 269–345 | 283 |
| 12 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 450–537 | 450–537 | 310 |

## Mục tiêu

Chương 20 nhắc «Lan» bốn lần, «lan can» một lần, «ông hàng xóm» hai lần. Lõi trả «Lan» với bốn chỗ, đánh dấu «lan can» là khớp mơ hồ, và «ông hàng xóm» vì là bí danh của Ông Tư. Chỗ đã xác nhận hoặc từ chối không trả lại.

## Bất biến

1. Chỉ đọc: tìm không ghi gì.
2. So tên theo tiếng có dấu, không phân biệt hoa thường; khác dấu không khớp. Ví dụ «Lan» không khớp «Làn».
3. Tên dài thắng tên ngắn nằm trong nó: «Ông Sáu Đò» không báo thêm «Ông Sáu».
4. **`ambiguous`** khi: tên có chữ hoa mà bài viết thường («lan can»), **trừ tiếng đầu của tên từ hai tiếng**: «ông Sáu» giữa câu là khớp chắc cho Ông Sáu; tiếng liền sau cũng viết hoa mà không thuộc tên («Lan Anh»); tên một tiếng đứng đầu câu («Lan can đã gỉ»). Tên vốn viết thường («ông hàng xóm») không xét chữ hoa. **Mỗi chỗ kèm lý do:** `sentence_start` (tên một tiếng đầu câu), `lowercase` (bài viết thường), `longer_name` (tiếng liền sau cũng hoa). Nhiều lý do cùng đúng thì xét `lowercase`, rồi `longer_name`, rồi `sentence_start`, trả lý do đầu tiên: «Lan Anh tới lớp.» là `longer_name`. **Đầu câu** là đầu đoạn, hoặc sau «. ! ? …» kể cả khi có dấu đóng ngoặc theo sau; bỏ qua gạch đầu dòng và dấu mở ngoặc.
5. Một tên trỏ hai hồ sơ: trả cả hai, không chọn thay.
6. Chỗ giao với liên kết đã xác nhận thì không trả ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) sẽ từ chối bằng `conflict.state`).
7. **Không giấu điều đã để sau:** `wiki_candidate_list` luôn trả các mục đó ở phần riêng.
8. **Dấu và việc luôn khớp:** sau mỗi lượt ghi, Chương còn dấu để sau thì có việc mở, hết dấu thì việc đóng.
9. **Chỗ `lowercase` không phải việc của tác giả:** trả ở phần riêng, không tính là «chưa quyết định» khi gỡ dấu để sau. Nhân vật tên Mai không làm mọi «ngày mai» thành câu hỏi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; thêm «Lan can đã gỉ.», «Lan Anh», và «gặp ông Sáu ở bến» với hồ sơ Ông Sáu | như Mục tiêu; hai chỗ đầu là `ambiguous`, «ông Sáu» là `exact` |
| 2 | Chạy lại sau khi xác nhận hai chỗ | chỉ trả hai chỗ còn lại |
| 3 | Sửa chữ quanh chỗ đã từ chối, lưu, chạy lại | không hỏi lại |
| 4 | Hai hồ sơ cùng tên «Sáu» | trả cả hai cho mỗi chỗ |
| 5 | Tên ở dạng NFC và NFD | cùng khớp, vùng đúng |
| 6 | Quyết định trên revision cũ | `conflict.stale`, không ghi |
| 7 | Hồ sơ ở Lưu trữ | không trả |
| 8 | Tên một chữ cái | không tìm |
| 9 | Để «Lan» lại sau, chạy lại; sau đó xác nhận một chỗ của Lan | Lan ở phần để sau, một việc ở Cần xử lý; dấu gỡ, việc đóng |
| 10 | Một lượt đủ bốn loại, mục cuối sai | không có hồ sơ mới, liên kết hay dấu nào |
| 11 | Gửi lại cùng `op_id` có hồ sơ mới trỏ ba chỗ | một hồ sơ, ba liên kết |
| 12 | Hồ sơ đang để sau: vào Lưu trữ rồi khôi phục; bị gộp rồi hoàn tác gộp; xóa vĩnh viễn | việc đóng rồi mở lại; việc theo hồ sơ giữ lại, không nhân đôi, hoàn tác thì về như cũ; dấu mất, việc đóng |
| 13 | Để Lan lại sau, rồi từ chối cả bốn chỗ | dấu gỡ, việc đóng |
| 14 | Một lượt vừa xác nhận một chỗ vừa để Lan lại sau | có liên kết, dấu và việc còn |
| 15 | Chương mẫu 540 tiếng ở `writing-checks/sample.ts`, hồ sơ «Hạnh», «Ông Sáu» | «Hạnh» 8 chỗ, trong đó 7 là `sentence_start` (gồm chỗ sau «…tìm.” »); «Ông Sáu» 3 chỗ `exact` |
| 16 | Hồ sơ «Mai»; bài có «Sáng mai», «ngày mai» và một «Mai» giữa câu | một chỗ `exact`; hai chỗ kia ở phần `lowercase`, để sau rồi quyết định chỗ «Mai» thì dấu gỡ |
| 17 | Ghi 14 chỗ cho nhầm Alex, rồi gửi lượt hoàn tác | 14 chỗ về đúng quyết định trước, kể cả chỗ trước đó đã từ chối; Alex đang «để sau» và Chương chưa duyệt thì dấu, việc và trạng thái duyệt cũng về như cũ; hồ sơ mới tạo trong lượt đó vào Lưu trữ |
| 18 | Duyệt Chương 12, sửa Chương 12, hỏi Chương kế | Chương 12 «đã sửa sau khi duyệt», được trả nếu là Chương kế |
| 20 | Chị Năm có hồ sơ từ Chương 10; Chương 3, 5 đã duyệt trước đó cũng nhắc Chị Năm | `wiki_review_next` kèm `profile_id` trả Chương 3, rồi 5; hai Chương đó vẫn là «đã duyệt» với câu hỏi thường (MD-208) |
| 19 | Chương không có tên nào, bấm xong (danh sách rỗng) | Chương đã duyệt, không còn là Chương kế |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; ba lệnh ở `src-tauri/src/wiki.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`. `n2_library/review.rs` (một hàm đồng bộ việc `wiki_candidate`, vì chỉ N2 được ghi hàng đợi), `src-tauri/src/main.rs` (phiếu cho phép). Không migration.

## Hợp đồng

- **Tập tên:** hồ sơ của Truyện và hồ sơ Dùng chung đã có trong Truyện, đúng luật `find_by_name`; chỉ tên `confirmed` và tiêu đề hồ sơ, như `find_by_name`; đọc một lượt.
- `find_candidates(doc, revision)`: theo hồ sơ, mỗi chỗ có vùng, mức chắc (`exact`, `ambiguous`), lý do. Không tự xác nhận.
- `decide_candidates`: `Req` gồm `op_id`, Doc, `expected_rev`, danh sách mục; hồ sơ mới khai một lần, nhiều vùng cùng trỏ tới. ID của từng mục suy bằng UUID v5 từ `op_id` và thứ tự mục; gửi lại giữ nguyên thứ tự. Năm loại quyết định trong **một** giao dịch: xác nhận, từ chối, để sau, tạo hồ sơ mới rồi xác nhận (vùng chữ do tác giả chọn), và `clear` đưa một chỗ về chưa quyết định. Kết quả trả quyết định **trước đó** của từng chỗ kèm `anchor_id`, các dấu «để sau» và hàng `wiki_chapter_reviews` trước lượt đó, để màn hoàn tác cả lượt bằng một lượt nữa. **Lượt hoàn tác** gọi `clear` bằng `anchor_id` (gọi bằng vùng thì `input.invalid`), gửi lại dấu và trạng thái duyệt cũ; lõi trả hai thứ đó về như gửi và **không** tự ghi «đã duyệt». Kết quả lượt đầu trả cả ID hồ sơ vừa tạo; lượt hoàn tác gửi lại danh sách đó thì lõi đưa chúng vào Lưu trữ **trong cùng giao dịch**, trừ hồ sơ đã có thứ khác trỏ tới (trả ở kết quả). Gửi lại sau khi mất phản hồi mà có chỗ sửa tại chỗ thì «trước đó» không đáng tin (Bất biến 9 của P-M93): màn giữ quyết định cũ từ danh sách đã đọc trước khi ghi. Một mục lỗi thì trả lỗi ngay, không đi tiếp, không ghi mục nào. Xác nhận, từ chối đi qua [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md).
- Lệnh `wiki_candidate_list`, `wiki_candidate_decide`, `wiki_review_next`. `wiki_candidate_list` trả thêm trạng thái của Chương từ `wiki_chapter_reviews`: chưa duyệt, đã duyệt lúc nào, đã sửa sau khi duyệt. `wiki_review_next` trả Chương kế tiếp theo thứ tự kể chưa duyệt hoặc đã sửa sau khi duyệt; không tạo việc nào ở Cần xử lý. `Req` mang Chương đang mở: tìm về sau, hết thì vòng về đầu, không còn thì trả trống. `profile_id` không bắt buộc: có thì trả Chương kế còn chỗ **chưa quyết định** của đúng hồ sơ đó, kèm số Chương như vậy. **«Đã duyệt»** nghĩa là tác giả đã ghi một lượt trên revision đó, không phải mọi chỗ đã có quyết định; cột vẫn hiện phần còn sót. Danh sách mục rỗng là hợp lệ: chỉ ghi đã duyệt.
- **«Để sau» áp cho một hồ sơ trong một Chương** (chỉ nhận Doc có vai `main` của Chương, Doc khác `input.invalid`), khóa `cand:<profile_id>` ở `wiki_suggestion_marks`: bảng không giữ neo nên không đánh dấu từng chỗ được. Xác nhận một chỗ của hồ sơ đó thì gỡ dấu ngay. Từ chối không kèm hồ sơ, nên sau mỗi lượt ghi lõi dò lại: hồ sơ đang để sau mà không còn chỗ nào chưa quyết định trong Doc thì gỡ dấu. «Để sau» áp **sau cùng** trong một lượt, không theo thứ tự mục; hai mục để sau của cùng hồ sơ tính là một. Tất cả trong cùng giao dịch; «Mở lại» ở Cần xử lý chỉ dẫn tới Chương.
- Mỗi lượt `decide_candidates` thành công ghi revision vừa duyệt ở `wiki_chapter_reviews`; Doc không phải Chương thì bỏ qua. Hai bảng đi theo gói nhờ [P-K14](P-K14-codec-dau-goi-y-va-chuong-da-duyet.md).
- Việc `wiki_candidate` ở Cần xử lý chỉ tạo khi lượt ghi có mục «Để sau», theo khóa gộp sẵn có trong danh mục; `target` là Chương để [P-E10](P-E10-noi-man-can-xu-ly.md) có nút mở, hồ sơ nằm ở `payload`. Đồng bộ việc chỉ đọc khóa `cand:` có dấu `later`; [P-E48](P-E48-man-duyet-wiki-sau-chuong.md) dùng chung bảng với khóa khác. Việc đã bị bỏ qua mà tác giả bấm «Để sau» lần nữa thì mở lại.
- **Gộp, hoàn tác gộp hồ sơ:** không sửa dấu; lúc đọc đi theo chuyển hướng bằng `resolve_profile_in`, rồi tính lại việc từ tập dấu. Lưu trữ hồ sơ: dấu ở lại, việc đóng; khôi phục thì mở lại. Xóa vĩnh viễn: xóa dấu, đóng việc. Một hàm ở N2 đồng bộ việc từ tập dấu, gọi từ năm chỗ đó và `decide_candidates`.
- Vùng đã từ chối chỉ bỏ qua khi **trùng khít**: từ chối «Lan», sau đó tạo hồ sơ «Lan Anh» thì vẫn được hỏi.
- Tắt Wiki: `module.off`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-12; Chương 20.000 tiếng, 2.000 tên.
- **Ngoài miền:** dấu thanh kiểu cũ và mới («Hoà», «Hòa»): tác giả thêm tên khác (làm được sau [P-G47](P-G47-ten-khac-chi-khac-dau-va-ten-song-qua-tach-doan.md)); chỉ duyệt lại cảnh đã đổi; đoán tên chưa có hồ sơ ([P-E48](P-E48-man-duyet-wiki-sau-chuong.md)); đại từ; AI.

## Tiến độ

- [x] Kế hoạch (bỏ theo lam-tu-dong.md mục 4)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca, đỏ trước khi sửa.
- [x] 20.000 tiếng × 2.000 tên: dưới một giây ở bản phát hành; ghi số đo: 42 ms.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1600 đã duyệt Đạt.

## Không làm

Giao diện ([P-E48](P-E48-man-duyet-wiki-sau-chuong.md)); đề xuất giá trị trường.

## Bàn giao

- **Trạng thái:** xong mã, chờ duyệt ở PR [#1600](https://github.com/nguyenvanhoang0/Lilikan/pull/1600). Đã đọc 12/12.
- **Điểm nối:** `m02_wiki::candidates`: `find_candidates`, `decide_candidates` (nhận `ProfileMergeHook` để biết hồ sơ vừa tạo đã có chỗ dùng chưa), `next_review`. Ba lệnh cùng tên trong Hợp đồng.
- **Ca đỏ:** phần mới không có mã cũ để chạy đỏ, nên mỗi ô được thử đỏ bằng cách làm hỏng mã (bốn lượt); bảng ở thân PR.
- **Kiểm:** đủ bộ xanh, trừ 3 ca `rebuild_faults::p_c13_*` của N5 đỏ vì máy chạy bằng root; chạy bằng tài khoản thường thì đạt.
- **Ngoài mục lục:** `anchor.rs`, `chapter.rs` (`read_chapters`), `lifecycle/purge.rs`, `lifecycle/preview.rs`, `contracts/profile_merge.rs`, để tìm điểm nối.
- **Chạm mã sẵn có của M2:** `find_by_name` và phần dò dùng chung `read_known_names`; `archive_profile` có bản nhận `&Transaction`.
- **Đã chọn cách hẹp:**
  - «Đã sửa sau khi duyệt» so chữ, không so ID mốc: lưu lại đúng chữ cũ vẫn là đã duyệt.
  - `wiki_review_next` xét Chương đang mở sau cùng, nên có thể trả chính nó.
  - Xuống dòng trong đoạn không nối hai tiếng thành một tên.
  - Việc tác giả đã bỏ qua vẫn đóng khi hồ sơ gộp sang hồ sơ khác.
  - Viết lại chữ sát cả hai bên chỗ đã từ chối thì N3 báo mất neo, chỗ đó được hỏi lại (P-M93, bất biến 5).
- **TL đã trả lời 31/12:** lượt không ghi biên nhận thì màn giữ dấu và trạng thái duyệt trước đó từ danh sách đã đọc; đã nêu ở mô tả `wiki_candidate_decide`.
- **Sửa vòng 1:** lấy main; ca 15 đọc `sample_chapter.txt` cạnh bộ thử, không đọc tệp của `app/` nữa, nên không cần sửa `tools/ci_scope.sh`.
- **Câu hỏi cho TL:**
  1. Mốc đã duyệt bị dọn khỏi lịch sử trước khi hoàn tác thì Chương về «chưa duyệt». Được không?
  2. Kỹ năng đã học của hồ sơ vừa tạo không giữ hồ sơ lại khi hoàn tác, vì hợp đồng gộp không đếm nó khi chưa có đích. Có cần tính không?
- **Tiêu hao:** hai phiên; phiên này vượt mốc 150k token trước khi chạy xong bộ kiểm, không đo được số chính xác và % hạn mức.

**Đóng phiếu (TL, 31/12):** PR #1600 đã gộp vào `main` qua PR ghép #1612. TL đã trả lời hai câu ở PR; hai mục Nên sửa sang P-E48.
