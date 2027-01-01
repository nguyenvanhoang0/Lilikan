# P-A64 · Xem trước nhập gói: đủ số, tên và mốc sửa cho màn

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** `n1_vault/import`, `vault_import_preview`; màn nhập gói của [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md).
- **Bản sửa của** Không có. Tách từ phiếu nối nhập gói: màn cần tên mục, số mục mới và trùng hệt, mốc sửa, lý do không chép riêng được, lệnh chưa trả. Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật. Sửa 25/12 (TL) theo mô phỏng #808, chủ dự án đồng ý 08:26: viết lại theo đúng cách nhập hiện có: phần nền ghi xong rồi mới liệt kê mục chưa xử lý, chỉ mục mô-đun làm dừng; lấy bản gói tính theo từng mục; cho sửa codec để có tên. Sửa 25/12 (TL), chủ dự án đồng ý 09:36: thêm ca gói có mục ở Lưu trữ. Sửa 25/12 (TL) theo mô phỏng #853, chủ dự án đồng ý 15:37: Arc là mục riêng, cách biết mục nào lấy được bản gói, chờ thêm P-M76. [Quyết định TL 28/12, chủ dự án đồng ý 07:37](https://github.com/nguyenvanhoang0/Lilikan/pull/956#issuecomment-8135174574): đếm mọi bản ghi mô-đun nhận quyết định riêng, gồm loại quan hệ, quan hệ và mệnh đề. Loại chưa cài hai phương thức vẫn liệt kê, để trống tên và không cho lấy bản gói. Kiểm bằng codec giả có loại lạ.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #853 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-M76](P-M76-nhap-goi-lay-ban-goi-timeline.md) #921, [P-A62](P-A62-so-truoc-nhap-biet-doc-giu-ban-may.md) #766, [P-A67](P-A67-nhap-goi-cau-hinh-theo-lua-chon.md) #848, [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md) #881 đã gộp); **Mở khóa** phiếu nối nhập gói (dự kiến)

## Mục lục đọc

**14 mục · khoảng 5.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A64`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 38–185 | 38–185 | 728 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 30–157 | 30–157 | 371 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 229–295 | 229–295 | 207 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 58–82 | 58–82 | 103 |
| 5 | `src-tauri/src/import_export.rs` | dòng 156–244 | 156–244 | 208 |
| 6 | `app/src/lib/features/transfer/transfer.ts` | dòng 1–48 | 1–48 | 276 |
| 7 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 160–202 | 160–202 | 394 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 206–278 | 206–278 | 196 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 468–844 | 468–844 | 1.193 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 789–902 | 789–902 | 318 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 119–251 | 119–251 | 706 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | dòng 36–104 | 36–104 | 230 |
| 13 | `crates/lilikan-core/src/modules/m04_tl/exchange/mod.rs` | dòng 89–112 | 89–112 | 81 |
| 14 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/receipts.rs` | dòng 138–175 | 138–175 | 138 |


## Mục tiêu

Gói «Mua-gio-chuong» có 138 mục: 14 mục kho chưa có, 120 mục giống hệt, 3 mục khác nhau, 1 Chương cùng ID phiên bản mà khác nội dung. `vault_import_preview` trả đúng bốn số đó, và với bốn mục cần chọn thì trả tên («Chương 12 · Cầu Bến Gió», «Ông Sáu»), lần sửa ở kho và trong gói, Truyện nào đang dùng, có chép riêng được không và vì sao. Chọn Giữ cho ba mục khác nhau rồi nhập thì chỉ còn mục trùng ID phiên bản được liệt kê là chưa xử lý; bản ở máy của mục đó giữ nguyên.

## Bất biến

1. **Xem trước và nhập nói như nhau.** Hôm nay nhập có hai cách phản ứng với mục khác nhau: mục **phần nền** (Truyện, Chương, bản thảo…) thì vẫn ghi phần còn lại, xong mới liệt kê ở `unresolved_items`; mục **mô-đun** thì dừng trước khi ghi và chỉ báo một ID đầu tiên. Tập mục cần chọn của xem trước bằng đúng hợp của hai loại đó: chọn Giữ cho mọi mục trong tập thì nhập chạy hết và `unresolved_items` không còn mục nào **trừ** xung đột định danh; bỏ bất kỳ mục nào ra thì nhập dừng ở nó hoặc liệt kê nó. Xung đột định danh (cùng ID phiên bản, khác nội dung) thì chọn cách nào nhập cũng giữ bản máy và liệt kê lại: xem trước đánh `identity_conflict`, để màn báo mà không hỏi.
2. **Mỗi mục đếm một lần.** Đơn vị đếm là mục tác giả nhận ra: Truyện, Quyển, Chương, bản thảo, hồ sơ, ý tưởng, cảnh, Arc. Làn, loại cảnh, thành viên Arc, Arc của gói cũ không có chủ, cấu hình và mọi dòng không có lựa chọn riêng tính vào Truyện (hoặc Quyển) chứa nó. Mục đã xóa vĩnh viễn ở máy không vào số nào và không vào tổng; dòng giữ chỗ ở máy tính là mới. Revision, vị trí, neo, con đi theo cha tính vào mục chứa nó. Mới + giống hệt + khác + xung đột định danh = tổng số mục.
3. **Một Chương khác nhau là một câu hỏi.** Doc chính và bản ghi con của Chương gộp vào Chương; lựa chọn gửi theo ID mà `vault_import` nhận cho Chương đó.
4. **Không đoán.** Không đọc được tên hay mốc sửa thì trả trống, không lấy giờ xuất gói làm giờ sửa.
5. **Lấy được bản gói hay không là chuyện của từng mục.** Chương khác chữ hoặc khác tên thì lấy được; vị trí, nhãn, ngôn ngữ, bản chính giữ như máy này; Doc đã dời chỗ thì không lấy được (đổi theo [P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md)). Mục mô-đun thì theo codec.
6. **Chỉ đọc.** Kho và gói không đổi, kể cả khi kho chỉ đọc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đúng bốn số, bốn mục; chọn Giữ lần lượt thì mỗi lượt nhập còn đúng các mục chưa chọn, chọn đủ thì chỉ còn mục trùng ID phiên bản |
| 2 | Xuất gói rồi nhập lại ngay | mới 0, khác 0 |
| 3 | Kho trống | tất cả là mới |
| 4 | Sửa chữ một Chương ở máy, có và không có mốc phiên (`doc_checkpoint`); chỉ sửa tên Chương | một mục khác, có hai mốc sửa, không mục nào cho Doc, revision hay mốc phiên; `take_incoming_allowed` đúng rồi sai |
| 5 | Sửa tên hồ sơ Dùng chung có hai Truyện dùng | một mục, kèm tên hai Truyện |
| 6 | Sửa một bản ghi con (Phần của cảnh) | một mục ở cảnh, không ở Truyện; sửa tên Arc thì một mục ở Arc, chọn Giữ gửi theo ID của Arc |
| 7 | Chương vào Lưu trữ cùng Quyển | mục có `copy_blocked` kèm loại, ID, tên của Quyển |
| 8 | Mục đã xóa vĩnh viễn ở máy | nhập giữ như hiện nay; không vào bốn số |
| 9 | Gói có phần app chưa hiểu | phần đó nêu ở `unsupported_codecs`, không vào bốn số |
| 10 | Mục có trường xung đột trong `conflicts` | nằm trong mục chứa nó |
| 11 | Chương không tên; bản thảo không tên | tên trống, giao diện tự ghi nhãn |
| 12 | Sau P-A62: Chương khác, cảnh chỉ khác số lần gắn | cảnh vẫn nêu kèm `settled_by_keeping` như P-A62 |
| 13 | Đổi một tính năng của Truyện ở máy | một mục ở Truyện; chọn Giữ thì hết ([P-A67](P-A67-nhap-goi-cau-hinh-theo-lua-chon.md)) |
| 14 | Gói có Arc và cảnh đang ở Lưu trữ: kho chưa có; kho đang dùng cảnh đó ; kho để ở Lưu trữ, gói đang dùng | tính là mới, không hỏi; một mục **cho mỗi** Arc, cảnh, chọn Giữ thì hết; giống hệt, không hỏi, vẫn ở Lưu trữ ([P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md)) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử, được rút hàm phân loại ra khỏi `apply_record` với điều kiện kết quả nhập không đổi; `n1_vault/package/codecs.rs` (hai phương thức mới); codec của M1, M2, M4, M9: **chỉ** cài hai phương thức đó (ngoài làn A, phiếu cho phép); `src-tauri/src/import_export.rs` (chiếu sang Res) và bộ thử; kiểu TS sinh lại. Không đổi phép nhập, không thêm lệnh, không đổi mã lỗi.

## Hợp đồng

- `VaultImportPreviewRes::Ready` thêm: `story_title` (trống khi gói Toàn Thư viện hoặc gói một mục Thư viện), `package_utc_ms`, `new_count`, `same_count`, `items`. Trường cũ giữ nguyên nghĩa.
- `items` là các mục cần chọn, xếp theo thứ tự kể rồi theo loại, tên: `{ id, kind, title, chapter_no, using_stories: [{ id, title }], identity_conflict, local_utc_ms, incoming_utc_ms, copy_blocked, take_incoming_allowed, settled_by_keeping }`. `chapter_no` lấy ở kho. Người làm liệt kê mọi giá trị của `kind` ở Bàn giao, gồm `tl_arc`, để màn có chữ cho từng loại. `copy_blocked` là `null` hoặc `{ parent_kind, parent_id, parent_title, reason_key }` từ `copy_restrictions`; nhiều hạn chế thì lấy cái đầu theo thứ tự hàm đó trả.
- **Mốc sửa:** Chương và bản thảo lấy giờ lưu của bản đang viết. Chỉ khác tên hay vị trí thì trống, vì `chapters` không có giờ sửa.
- `take_incoming_allowed` tính cho **từng mục** từ các dòng khác nhau của nó: `true` chỉ khi chọn «Lấy bản gói» thì không còn dòng nào chưa xử lý, để màn không hiện nút hỏng. Mục mô-đun hỏi codec qua phương thức mới thứ hai, mặc định `false`, theo từng loại bản ghi; với Truyện, một codec có dòng con khác nhau mà chưa hỗ trợ thì cả mục là `false`. Người làm liệt kê loại nào luôn `false` ở Bàn giao. P-M88 cài phương thức này cho codec Wiki và Ý tưởng.
- Tên và mốc sửa của mục mô-đun đi qua một phương thức mới có mặc định của codec, để N1 không đọc bảng của mô-đun. Phiếu này cài cho M1, M2, M4 (ca 1, 5, 6 cần tên hồ sơ, tên cảnh); M10 để trống.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; gói trong trần đọc gói hiện có, tới 500 mục khác nhau.
- Ngoài miền: xem khác nhau từng chữ; kho bị sửa giữa xem trước và nhập (nhập kiểm lại).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Đếm và gộp mục ở lõi
- [x] Tên, mốc sửa, lý do; chiếu ở adapter
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười bốn ca của Bảng ca đạt.
- [x] Ca đối chiếu ở Bất biến 1 chạy trên mọi gói mẫu của bộ thử nhập.
- [x] Bộ thử nhập, phục hồi hiện có đạt, không nới kỳ vọng.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn nhập gói thật (phiếu nối sau phiếu này); cài «Lấy bản gói» cho codec chưa có.

## Bàn giao

- Đã đọc 6/6 mục bước + 14/14 mục phiếu. Đọc thêm mã N1 đối chiếu, khóa biên nhận và hạn chế sao chép, M2 `conflicts.rs`, codec M9, bộ thử nhập N1/M1/M2/M4/M9/M10 và adapter `import_export.rs` để lần theo ID, phạm vi, tên cha và dữ liệu màn nhận.
- **Bất biến** Giữ hết rồi bỏ riêng từng lựa chọn trên các kho tương đương phải cho đúng ID dừng hoặc khóa chưa xử lý. Tách định danh, lỗi trước lựa chọn và cảnh tự giải quyết khi Giữ Chương. Xung đột trường thuộc đúng phạm vi đích và mã. Tên cha lấy từ gói theo codec.
- **Đỏ trước sửa** `cargo test -p lilikan-core --lib -- a64_ preview_counts_and_decisions_agree` có 3 ca đỏ. Kiểm tập quyết định đã gửi phát hiện thiếu lượt bỏ riêng Chương, Wiki báo cả hai hồ sơ thay vì một, tên cha trống thay vì T1. Chạy bộ thử lõi với bộ lọc `preview_archive_directions` cũng thiếu lượt bỏ riêng. Hai lỗi lượt bỏ nằm ở bộ thử.
- **Đã sửa** Gói 138 mục có 14 mới, 120 giống, 3 khác, 1 xung đột định danh. Kiểm riêng Arc, cảnh, các nhóm cha con, Wiki hai Truyện và ánh xạ Thư viện, Giữ tường minh với trường lệch kiểu và đối chứng cùng kiểu, tên và lý do chặn của T1 và Quyển đầu.
- **Loại** `story`, `volume`, `chapter`, `doc`, `asset`, `idea`, `wiki_profile`, `tl_scene`, `tl_arc`, `pub_target` và loại độc lập do sổ gói khai. `take_incoming_allowed` luôn sai với `idea`, `wiki_profile`, `asset`, loại chưa hỗ trợ và xung đột định danh. M10 đi theo cha. M3, M6 chưa gộp.
- **Kiểm** 48/48 ca tập trung. fmt, clippy, cargo test (3.234 đạt, 7 bỏ qua), SQLite, hợp đồng, ba check_*.py, pnpm check, lint và format:check đạt.
- **Còn mở** Phiếu nối màn cần bổ sung tín hiệu cho `VaultImportPreviewRes::Ready` gồm hồ sơ, mã trường, kiểu máy và kiểu gói. Khi lệch kiểu phải chặn gửi toàn gói vì lõi dừng trước cả Giữ. Không thể suy ra từ nút Lấy bị tắt. P-M88 chỉ phụ trách quyền Lấy.
- **Vòng 2** Không đổi mã. Chạy lại một lần job Giao diện (windows-latest, 2/2) trên `ecc808e3`: 744/744 đạt. Ca `progress.spec.js:90` hết giờ chờ ngoài phạm vi.
- **Tiêu hao** Vòng sửa 1 và 2. Không có số đo.
- **Câu hỏi cho chủ dự án** Không còn.

**Đóng phiếu (TL, 29/12):** PR #956 đã gộp vào `main` qua PR ghép #1072. Tín hiệu lệch kiểu ở mục Còn mở chuyển sang [P-E28](P-E28-noi-man-nhap-goi.md).
