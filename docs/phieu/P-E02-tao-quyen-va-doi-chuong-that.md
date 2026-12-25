# P-E02 · Tạo Quyển và dời Chương trên kho thật

- **Tạo lúc** 2026-12-25 09:40 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện và trang Quyển của app thật; phiếu nối Gom vào Quyển và nhãn Chương (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md). App thật hiện không tạo được Quyển, không dời được Chương, trang Quyển không thêm được Chương. Chủ dự án đồng ý 25/12 09:36. Sửa 25/12 (TL) theo mô phỏng #846, chủ dự án đồng ý 15:37: thêm ba tệp vào Phạm vi sửa, định nghĩa Quyển trống, không xóa Quyển khi hết hạn chờ.

- **Làn** B · **Bước** Đợt 3 (bước 4) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #846 đã duyệt 25/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) đã gộp #717, bốn lệnh ở Hợp đồng đã có); **Mở khóa** nối Gom vào Quyển và nhãn Chương (dự kiến; chờ thêm [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md), [P-A69](P-A69-doc-nhan-moi-chuong-mot-luot.md))

## Mục lục đọc

**16 mục · khoảng 5.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E02`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/structure/VolumeStructure.svelte` | dòng 39–150 | 39–150 | 361 |
| 2 | `app/src/lib/features/structure/ChapterRows.svelte` | dòng 17–200 | 17–200 | 720 |
| 3 | `app/src/lib/features/structure/MoveDialog.svelte` | dòng 25–145 | 25–145 | 438 |
| 4 | `app/src/lib/features/structure/renumber.ts` | dòng 30–157 | 30–157 | 575 |
| 5 | `app/src/lib/features/structure/structure.ts` | dòng 1–77 | 1–77 | 376 |
| 6 | `app/src/lib/features/library/VolumePage.svelte` | dòng 27–115 | 27–115 | 345 |
| 7 | `app/src/lib/features/library/StoryPage.svelte` | dòng 63–190 | 63–190 | 527 |
| 8 | `app/src/lib/features/library/ChapterList.svelte` | dòng 1–52 | 1–52 | 190 |
| 9 | `app/src/lib/features/library/library-adapter.ts` | dòng 62–135 | 62–135 | 361 |
| 10 | `app/src/app/App.svelte` | dòng 930–965 | 930–965 | 111 |
| 11 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 296–345 | 296–345 | 158 |
| 12 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 84–142 | 84–142 | 190 |
| 13 | `app/src/lib/features/structure/MoveSteps.svelte` | dòng 73–145 | 73–145 | 229 |
| 14 | `app/src/lib/features/structure/volume-options.ts` | dòng 1–42 | 1–42 | 148 |
| 15 | `crates/lilikan-core/src/foundation/n2_library/empty_items.rs` | dòng 52–67 | 52–67 | 99 |
| 16 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 224–280 | 224–280 | 184 |


## Mục tiêu

Trong app thật, «Mùa gió chướng» có ba Chương ngoài Quyển. Tác giả bấm «Quyển mới», đặt tên «Mùa nước nổi», rồi ở Chương 3 chọn ⋯ › «Dời…», chọn Quyển 1: bước xem trước ghi số đổi, bấm Dời Chương thì Chương nằm trong Quyển 1, thông báo có Hoàn tác. Mở trang Quyển 1, bấm «Chương mới» để viết tiếp, kéo dòng để đổi thứ tự kể. Đóng mở app: mọi thứ ở đúng chỗ.

## Phạm vi sửa

`app/src/lib/features/structure/` (danh sách nhúng được, menu tùy chọn, `vi.json`), `app/src/lib/features/library/` (`VolumePage.svelte`, `StoryPage.svelte`, `library-adapter.ts`), `app/src/app/App.svelte` (ghép hai thư mục), `app/src/lib/i18n/vi.json`, `app/src/lib/bridge/commands.ts` và `sample-commands.ts`, `app/tests/`. Không đổi Rust.

## Hợp đồng

- **Ghép ở `App.svelte`.** `library/` không import `structure/` (RG-06). `VolumePage` và `StoryPage` nhận snippet danh sách Chương từ `App.svelte`; không truyền thì vẽ `ChapterList` như nay. Phần đầu trang thật (bìa, tên, bản thảo) giữ nguyên, không dùng đầu trang của `VolumeStructure`: rút phần danh sách, hai hộp và thông báo ra một thành phần nhúng, màn mẫu dùng lại thành phần đó.
- **Dòng Chương** nhận Chương chưa có Doc (`doc_id` trống được, như lõi trả). Giữ mọi việc của `ChapterList`: liên kết mở Chương, bút và F2 đổi tên. `ChapterRows` nhận snippet cho tên Chương; bấm liên kết, bút hay ô tên không thành kéo.
- **Menu ⋯** trong app thật có Mở, Dời…, Lên, Xuống. «Mở ở khung Phụ» và nút nhãn **không hiện** khi màn không truyền hàm; cột số chữ không hiện khi `word_count` trống (0 mới là «chưa viết»). Dòng «Giữ · Chương đã đăng…» ở xem trước cũng không hiện vì chưa đọc mốc.
- **Trang Quyển:** đủ bốn việc, kéo thả, và nút **«Chương mới»** (`lib_chapter_create` với Quyển đó, rồi mở Studio, như trang Truyện).
- **Trang Truyện:** khối Chương ngoài Quyển dùng danh sách mới, menu chỉ có Mở, Dời…; danh sách trong từng Quyển để như nay. Nút **«Quyển mới»** ở đầu khối Quyển.
- **Quyển mới:** `lib_volume_create`. Tạo xong ô tên của Quyển vào chế độ sửa. Quyển đang thu gọn thì mở ra trước, ở cả kiểu Cột và Lưới. `reused = true` thì mở ô tên của Quyển trống có sẵn, câu «Đang có Quyển trống», không có Hoàn tác. Hoàn tác là `lib_volume_delete`, chỉ khi đọc lại thấy Quyển chưa có Chương, chưa có bản thảo; đã có thì báo «Quyển đã có nội dung» và không xóa.
- **«+ Quyển mới…» trong hộp Dời** chỉ hiện khi Truyện chưa có Quyển trống: không tên, không bìa, không Chương, không bản thảo. Với Quyển có vẻ trống theo ba điều đầu, gọi `lib_draft_list` của riêng Quyển đó để biết điều cuối. Bấm Dời: tạo Quyển, rồi dời, hai `op_id` khác nhau. **Lỗi có `retry` hoặc hết hạn chờ:** chưa biết lõi đã ghi chưa nên **không xóa** Quyển; hộp giữ Quyển vừa tạo và cả hai `op_id` để bấm lại. Lỗi chắc chắn chưa ghi (`input.*`, `notfound.*`, `conflict.*`) thì xóa Quyển vừa tạo và hiện lỗi trong hộp; xóa cũng lỗi thì nói rõ Quyển trống còn lại.
- **Đọc:** một lượt `lib_chapter_list` phạm vi `story` cho cả hai trang; số Chương hiện theo `chapter_no` của lõi, `renumber.ts` chỉ tính trước cho xem trước. Đếm Chương theo Quyển bằng một lượt duyệt, không lọc lại danh sách cho từng Quyển.
- **Bản xem trước cũ:** ngay trước khi ghi, đọc lại danh sách. Khác Quyển hay thứ tự so với bản tác giả đang xem thì trả `stale`, không ghi, hộp hiện «Xem trước lại».
- **Hoàn tác dời:** một lượt `lib_chapter_move` về Quyển cũ, trước đúng Chương từng đứng sau nó. Chỉ chạy khi Chương vẫn ở chỗ vừa dời tới, tức cùng Quyển và cùng Chương đứng ngay sau (cả khi là cuối Truyện), và Chương làm mốc còn đó; không thì báo «Vị trí kể đã đổi, không hoàn tác được».
- **Sau khi ghi** đọc lại tại chỗ, không về màn đang tải: giữ vị trí cuộn, focus theo Chương như P-B79.
- **Gửi lại vì hết hạn chờ** dùng cùng `op_id` (MHT-06). Lỗi của lệnh ghi hiện trong hộp bằng `ErrorState`, hộp ở lại, nút bấm lại được.
- **Kho chỉ đọc:** «Quyển mới», «Chương mới», Dời, Lên, Xuống mờ; kéo không chạy.
- **Bản mẫu** `#/p/structure-volume`, `#/p/structure-story` và ca của P-B79 giữ nguyên.

## Miền hỗ trợ

- Trong miền: Truyện 3.000 Chương, 100 Quyển; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- **Ngoài miền:** nhánh phụ; Quyển chỉ còn mục ở Lưu trữ (màn thấy trống, lõi thì không, nên «Quyển mới» có thể tạo thêm Quyển); Truyện có loại Chương khác mặc định (app chưa có chỗ tạo; gặp thì Dời, Lên, Xuống mờ, vì lệnh chưa trả cách đánh số của loại).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [ ] Tạo Quyển, Chương mới ở trang Quyển
- [ ] Danh sách nhúng, dời, thứ tự kể, Hoàn tác
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, kiểm cả thân yêu cầu gửi đi, tải lại trang giữa các bước.
- [ ] Dời Chương ở đầu, giữa, cuối; sang Quyển khác, ra ngoài Quyển, vào Quyển trống: số trên màn khớp `chapter_no` đọc lại; Hoàn tác trả đúng thứ tự ban đầu của cả Truyện.
- [ ] Hộp đang mở, nơi khác dời một Chương: không ghi, hiện «Xem trước lại».
- [ ] Dời rồi dời tiếp Chương đó, bấm Hoàn tác của lượt đầu: không ghi, có câu báo.
- [ ] «+ Quyển mới…» mà lệnh dời lỗi: không còn Quyển trống thừa. Hết hạn chờ khi lõi **đã** dời xong: Chương vẫn trong Quyển mới, bấm lại không tạo Quyển thứ hai.
- [ ] Bấm «Quyển mới» hai lần liền: một Quyển.
- [ ] Đổi tên bằng bút và F2, mở Chương bằng liên kết vẫn như trước; bôi chữ trong ô tên không thành kéo.
- [ ] 3.000 Chương: mở hộp Dời dưới 200 ms trên máy phát triển, ghi số đo ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** tạo Quyển, dời và kéo Chương trên Windows.

## Không làm

Gom nhiều Chương, nhãn Chương (chờ [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md), [P-A69](P-A69-doc-nhan-moi-chuong-mot-luot.md)); xóa, lưu trữ Quyển và Chương ([P-B80](P-B80-luu-tru-xoa-khoi-phuc.md)); dời sang Truyện khác; mở ở khung Phụ ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md)).

## Bàn giao
