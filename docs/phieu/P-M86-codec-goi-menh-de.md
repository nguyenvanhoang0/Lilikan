# P-M86 · Mệnh đề đi qua sao lưu, phục hồi và nhập gói: codec của M6

- **Tạo lúc** 2026-12-26 23:16 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu và nhập gói của Truyện có mệnh đề; lệnh Mệnh đề 8C-7 (dự kiến); điểm kết thúc và «Nền» 8C-3b (dự kiến, thêm cột vào codec này).
- **Bản sửa của** Không có. Hàng 8C-6 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md). Viết theo lệnh chủ dự án 26/12 23:13. Hiện chỉ cần một mệnh đề là sao lưu Truyện báo lỗi thiếu codec `m06_prop`. App chưa có lệnh ghi mệnh đề nên chưa ai gặp; phiếu này phải gộp trước lệnh đó. Sửa 28/12 (TL) theo mô phỏng #947 và báo cáo 27/12 08:30, chủ dự án đồng ý 28/12 07:37: đổi ID lượt qua P-A75, đáp án có ở cả hai bên, nguồn giờ, ca 20, 21. TL 29/12: thêm bảng `prop_closings` của [P-M91](P-M91-dong-menh-de-va-goi-y-dong.md) theo báo cáo duyệt PR #1039. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 2, 4, 10. TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539). Ca nhập gói rồi xét lại nhận từ P-A84 theo mô phỏng [#1105](https://github.com/nguyenvanhoang0/Lilikan/pull/1105). [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 4 (TL 29/12).

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** — · **Mô phỏng** #947 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M41](P-M41-menh-de-luot.md), [P-M65](P-M65-gop-ho-so-chuyen-menh-de.md), [P-M70](P-M70-luot-menh-de-mat-canh.md), [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md), [P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md), [P-A54](P-A54-chup-du-so-va-nhom-luu-tru-cua-codec.md), [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md) [P-M91](P-M91-dong-menh-de-va-goi-y-dong.md) đã gộp) ([P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) đã gộp #1082); **Mở khóa** 8C-7 (Kế hoạch đợt 4)

## Mục lục đọc

**20 mục · khoảng 5.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M86`; không mở cả tệp. Đọc đủ 20/20 mục trước khi sửa, ghi "Đã đọc 20/20" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 42–240 | 42–240 | 1.043 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 26–262 | 26–262 | 727 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/codec.rs` | dòng 385–409 | 385–409 | 111 |
| 4 | `crates/lilikan-core/src/modules/m09_pub/codec/load.rs` | dòng 72–243 | 72–243 | 509 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/exchange/capture.rs` | dòng 35–75 | 35–75 | 144 |
| 6 | `crates/lilikan-core/src/modules/m04_tl/exchange/wire.rs` | dòng 115–173 | 115–173 | 163 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 540–555 | 540–555 | 52 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 209–238 | 209–238 | 132 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/merge.rs` | dòng 10–62 | 10–62 | 141 |
| 10 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 6–45 | 6–45 | 213 |
| 11 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 87–97 | 87–97 | 61 |
| 12 | `docs/phat-trien/sqlite/workspace/m06_prop/0002_luot_va_nguoi.sql` | dòng 12–28 | 12–28 | 103 |
| 13 | `docs/phat-trien/sqlite/workspace/m06_prop/0003_luot_mat_canh.sql` | dòng 6–35 | 6–35 | 167 |
| 14 | `docs/phat-trien/sqlite/workspace/m06_prop/0003_luot_mat_canh.sql` | dòng 46–56 | 46–56 | 58 |
| 15 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 347–496 | 347–496 | 589 |
| 16 | `src-tauri/src/backup.rs` | dòng 34–62 | 34–62 | 99 |
| 17 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 208–276 | 208–276 | 200 |
| 18 | `crates/lilikan-core/src/modules/m06_prop/turn_types.rs` | dòng 1–130 | 1–130 | 431 |
| 19 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 100–176 | 100–176 | 226 |
| 20 | `docs/phat-trien/sqlite/workspace/m06_prop/0003_luot_mat_canh.sql` | dòng 78–89 | 78–89 | 74 |

## Mục tiêu

«Mùa gió chướng» có mệnh đề «Ai đốt ghe của ông Sáu?», ba đáp án, trong đó một đáp án lấy từ hồ sơ Lão Lục. Chương 3 Hạnh nói dối ông Sáu, Chương 5 Lão Lục nói một câu ngụ ý đáp án của mệnh đề «Ai giữ chìa khóa kho?». Tác giả sao lưu, phục hồi vào kho mới: đủ câu hỏi, đáp án, người tham gia, lượt và thứ tự như cũ. Nhập gói vào máy khác hay Sao chép Truyện cũng vậy.

## Bất biến

1. **Chụp đủ hoặc báo lỗi.** `capture` đọc `sqlite_schema` lấy mọi bảng `prop_*`. Bảng codec chưa mang mà có hàng (`prop_endpoints`, `prop_turn_templates`, bảng lạ): `io.unreadable`, `fields[] = {field: "<bảng>", reason_key: "unsupported_table"}`, như M9.
2. **Không phụ thuộc công tắc.** `wiki.prop`, `wiki.prof`, `tl.lin` tắt thì vẫn chụp, vẫn nạp.
3. **Lượt giữ câu đã nói.** Mọi phiên bản của đáp án đều đi. Lượt và ngụ ý vẫn trỏ đúng phiên bản đã lưu, không nhảy sang bản mới.
4. **Mệnh đề ở Lưu trữ đi theo**, giữ nguyên lượt Lưu trữ; khôi phục ở kho mới chạy như ở kho cũ.
5. **Lượt mất cảnh đi theo** với `orphan_code`, `hidden`, `orphan_hidden` như đã lưu; codec không tính lại vì không đọc được mạch kể. Việc Cần xử lý không có trong gói, nên codec mở lại việc cho lượt mất cảnh đang hiện, theo đúng quy tắc của `sync_turn_review`. Phục hồi vào kho mới thì việc đã Bỏ qua ở kho cũ mở lại: chấp nhận, vì gói không mang lịch sử Cần xử lý.
6. **Hồ sơ, cảnh ở ngoài gói** hoặc đã xóa vĩnh viễn: mệnh đề vẫn đi, đầu đó khai trạng thái ngoài gói như Timeline (`external`).
7. **Thay một mệnh đề không làm hỏng mệnh đề khác.** Ngụ ý nối hai mệnh đề, nên khi hai bên nhận quyết định khác nhau thì theo mục Hợp đồng; không lượt nào mất ngụ ý mà không báo.
8. **Nhập không kiểm lại luật** (trùng câu hỏi, mỗi cảnh một lượt). Hai máy có thể cùng tạo một câu hỏi với hai ID; cả hai được giữ.
9. **Không import mô-đun khác**, không tự commit, giữ ID và thời điểm trong gói.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: sao lưu phạm vi Truyện, Toàn Thư viện, phục hồi, mở lại | `get_proposition`, `list_turns` trả như kho cũ |
| 2 | Hai mệnh đề có lượt ngụ ý lẫn nhau | phục hồi được, cả hai ngụ ý còn đủ |
| 3 | Đáp án có ba phiên bản, một lượt trỏ phiên bản 1 | đủ ba; lượt vẫn trỏ phiên bản 1 |
| 4 | Người trong lượt là Độc giả; người nghe có và không có phản ứng | đúng từng hàng |
| 5 | Ba công tắc tắt | như ca 1 |
| 6 | Mệnh đề đã đóng; mệnh đề ở Lưu trữ | trạng thái như cũ; khôi phục được ở kho mới |
| 7 | Lượt `chapter_archived` đang hiện, lượt `scene_deleted` tự ẩn, lượt tác giả ẩn | cờ như cũ; chỉ lượt đầu có một việc Cần xử lý ở kho mới |
| 8 | Hồ sơ của người tham gia đã xóa vĩnh viễn; hồ sơ ở ngoài phạm vi | mệnh đề vẫn đi, đầu mút có dòng giữ chỗ |
| 9 | Bộ thử chèn một hàng `prop_endpoints`; một hàng `prop_turn_templates`; bảng lạ `prop_probe` | sao lưu báo `unsupported_table` đúng tên bảng |
| 10 | Bản ghi sai: thiếu trường, lượt trỏ đáp án không có trong mệnh đề, Độc giả kèm hồ sơ, loại lượt lạ | `io.unreadable` trước khi ghi |
| 11 | Nhập vào kho đã có Truyện, hai bên sửa khác nhau cùng một mệnh đề: lấy bản máy; lấy bản gói | giữ nguyên; thay đúng mệnh đề đó kèm đáp án, người, ghim, lượt |
| 12 | Lấy bản gói bỏ mất một lượt mất cảnh đang có việc mở ở máy | việc của lượt đó đóng, không còn việc trỏ lượt không tồn tại |
| 13 | Lấy bản gói của mệnh đề A, giữ bản máy của B; lượt của A ngụ ý một đáp án mà B ở máy không có | `conflict.state` nêu ID của B; không ghi gì |
| 14 | Lấy bản gói của B, giữ A ở máy; lượt của A ngụ ý một đáp án mà B trong gói không có | đáp án đó ở lại B; ngụ ý của A còn nguyên |
| 15 | Nhập lại cùng gói lần hai (trừ ca 14) | không đổi gì, không báo khác |
| 16 | Sao chép Truyện có ngụ ý chéo | bản sao có ID mới cho mệnh đề và lượt; ngụ ý trỏ mệnh đề của bản sao; Truyện gốc không đổi |
| 17 | Gộp hồ sơ chạm người, lượt, đáp án, ghim; sao lưu, phục hồi, hoàn tác gộp | mọi hàng về hồ sơ cũ |
| 18 | Tạo ba lượt với `sort` tự gán, phục hồi, gửi lại lượt thứ hai mà bỏ `sort` | trả ID cũ như ở kho cũ |
| 19 | Gói cũ không có thư mục `m06_prop` | nhập và phục hồi như nay |
| 20 | Lấy bản gói của B, giữ A; A ngụ ý đáp án v1 của B, v1 có ở cả hai bên mà `is_final` khác nhau | nhập được, v1 theo gói; nhập lại không báo khác |
| 21 | Sao chép Truyện có hồ sơ đã gộp, hoàn tác gộp ở bản sao (cần [P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md); chưa gộp thì thử thẳng `remap_merge_part`); có một người chỉ mặt ở lượt, không ở danh sách người tham gia | người, lượt, đáp án, ghim về hồ sơ cũ của bản sao; Truyện gốc không đổi |
| 22 | Mệnh đề đóng tại cảnh 22.4, và một mệnh đề đóng kiểu cũ; phục hồi, nhập gộp, Sao chép cả Truyện | trạng thái đóng, chỗ đóng và tập đáp án lúc đóng như cũ; bản sao trỏ cảnh của bản sao; hoàn tác lần đóng vẫn được |
| 23 | Máy đã đóng, gói đang mở; Lấy bản gói. Rồi ngược lại | mở, không còn hàng `prop_closings`; đóng đúng chỗ, đúng tập đáp án |
| 24 | Hai bên chỉ khác chỗ đóng | báo khác |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (tệp mới `package.rs` hoặc thư mục `package/`, khai báo ở `mod.rs`) và bộ thử; `src-tauri/src/backup.rs`: **chỉ** một dòng đăng ký ở `package_codecs()` và ca thử của nó (phiếu cho phép). Không migration, không lệnh mới, không sửa N1, N2: nếu một ca bị chặn ở đó thì dừng, nêu ở Bàn giao.

## Hợp đồng

- `pub struct PropositionPackageCodec;` cài `PackageCodec`, `RestoreCodec`, tên `m06_prop`, `codec_version` 1.
- **Một loại bản ghi** `prop_proposition`, `id` là `proposition_id`, tự đủ: mọi cột của `prop_propositions` kèm bốn mảng `answers[]` (mọi phiên bản), `participants[]`, `pins[]`, `turns[]`; mỗi lượt kèm `people[]`; và `closing` (hàng `prop_closings`, trống được, gồm cả đóng kiểu cũ `Unplaced`), kèm tham chiếu Chương, cảnh của chỗ đóng. Bản ghi có dòng trong sổ đối tượng nên nhận quyết định riêng, **không** khai cha. Cột chữ cũ `implication` của lượt cũng đi, dù nay không dùng.
- **Thứ tự `turns[]` là thứ tự tạo** (`rowid`), nạp theo đúng thứ tự đó, vì `automatic_sort` suy số từ thứ tự này (ca 18).
- **Tham chiếu:** `owner_scope_id` → `scope`, `context_id` → `context`, `start_chapter_id`, `turns[].chapter_id` → `chapter`, cảnh → `tl_scene`, hồ sơ ở bốn mảng → `wiki_profile`, `turns[].implied_proposition_id` → `prop_proposition`. Trống thì bỏ qua; chỉ **cảnh và hồ sơ** được ở ngoài gói, dùng tên trường khác theo cách `wire.rs` của M4. Chương và mệnh đề được ngụ ý luôn phải có trong gói, vì mục ở Lưu trữ vẫn đi.
- **Khi Sao chép**, `turn_id` là khóa toàn kho nên phải đổi, kể cả khi kho chưa có Truyện gốc: dùng `copy_origin`, `verify_import` ([P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md)) và cách băm của `remap_children` ở M4. Cài `remap_merge_part` cho phần nhật ký gộp của M6. Nhật ký đó (`TurnPerson` ở `m06_prop/merge.rs`) nay chỉ ghi ID lượt, mà ID lượt mới suy từ ID mệnh đề mới, nên tra không ra: **phiếu cho sửa `merge.rs`**, `TurnPerson` ghi thêm ID mệnh đề, trống được ở nhật ký cũ (câu đọc ở đó đã lấy sẵn). Nhật ký cũ thiếu trường này thì bỏ phần M6 khỏi nhật ký của bản sao và ghi Còn mở; hoàn tác ở Truyện gốc không đổi. `answer_id` chỉ có nghĩa trong mệnh đề nên giữ nguyên; nhờ vậy ngụ ý chéo chỉ cần đổi ID mệnh đề.
- **Thứ tự nạp:** mọi mệnh đề và đáp án của cả lô, rồi người và ghim, rồi lượt và người trong lượt. Khóa ngoại của ngụ ý kiểm ngay từng câu lệnh, nên không nạp trọn từng mệnh đề một.
- **Thay tại chỗ** (`load_import_with_replacements`) không xóa hàng `prop_propositions`. Xóa lượt, người, ghim cũ của mệnh đề; thay cả hàng `prop_closings` cùng `status`, `closed_reason`, gói không có `closing` thì xóa hàng ở máy; đáp án cũ có cùng khóa (`answer_id`, `answer_version`) trong gói thì **ghi đè** bằng hàng của gói, không chèn mới; không có trong gói thì xóa, trừ khi còn lượt của mệnh đề **khác** trỏ tới. Đáp án phải ở lại (ca 14) thì mệnh đề khác bản gói; lần nhập sau báo khác là đúng.
- **Ngụ ý tới đáp án không có ở kho đích** sau khi áp quyết định (ca 13): kiểm trước câu ghi đầu tiên, trả `conflict.state` kèm ID mệnh đề đích ở `detail`. Không thêm đáp án vào mệnh đề mà tác giả đã chọn giữ, không bỏ ngụ ý. Tác giả nhập lại và chọn cùng một bên cho hai mệnh đề.
- **Việc Cần xử lý:** sau khi ghi lượt, gọi `sync_turn_review` cho từng lượt mất cảnh; lượt cũ không còn thì đóng việc bằng chính hàm này. `enabled` cần cả `wiki.prop` và `wiki.prof`, đã có trong kho khi codec chạy; `visible` chỉ đúng khi mệnh đề đang dùng, không ở Lưu trữ. Giờ lấy bằng `SystemClock` như `load.rs` của M4.
- `verify`, `matches_existing` so mọi cột, cả bốn mảng và `closing`; `people[]`, `participants[]`, `pins[]` so không kể thứ tự.
- Mệnh đề có hàng ở hơn một ngữ cảnh: chụp trả `io.unreadable` (nhánh phụ, ngoài miền; lõi nay không tạo được).
- [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) đã gộp thì cài hai phương thức của nó: tên lấy từ câu hỏi, và «Lấy bản gói» đúng với những gì `load_import_with_replacements` làm được. Riêng ca 13 phụ thuộc lựa chọn ở hai mục nên xem trước không báo được: lõi báo lúc nhập, màn nêu tên mệnh đề kia.
- `validate` nhận đúng mã của `TurnKind::from_code` và bốn mã mất cảnh ở `turn_read.rs`.
- 8C-3b thêm bảng, cột nào của M6 thì phải thêm vào codec này trong cùng phiếu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện 500 mệnh đề, 5.000 lượt.
- Ngoài miền: nhánh phụ; `prop_endpoints`, mẫu lượt; trộn từng lượt của một mệnh đề sửa ở hai máy.

## Tiến độ

- [x] Kế hoạch (bỏ theo lam-tu-dong.md mục 4; phiếu ghi: phiên đầu chỉ nộp kế hoạch: mẫu JSON, cách làm ca 13, 14, 16)
- [x] Ca đỏ theo Bảng ca
- [x] Chụp, kiểm, nạp, thay tại chỗ
- [x] Đăng ký ở adapter; bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Gộp hồ sơ có mệnh đề; sao lưu, phục hồi: danh sách cần xem lại giữ đúng loại ([P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md); chưa gộp thì bên gộp sau thêm ca).
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1183 đã duyệt Đạt).
- [x] Nhập gói có lượt mất cảnh vào Truyện đã đổi mạch kể: hàm xét lại của [P-A84](P-A84-diem-noi-chung-cua-lenh.md) đưa lượt về đúng chỗ, gọi lần hai không ghi.
- [x] Mọi ca của Bảng ca đạt, qua đường sao lưu, dựng kho và nhập thật của N1, không gọi thẳng codec.
- [x] Bộ thử codec của M1, M2, M4, M9, M10 đạt, không sửa kỳ vọng.
- [x] Số câu SQL lúc chụp không theo số mệnh đề; ghi số đo sao lưu, phục hồi của 500 mệnh đề, 5.000 lượt ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1183 đã duyệt Đạt.

## Không làm

Lệnh Tauri Mệnh đề (8C-7), giao diện (8C-8); `prop_endpoints`; «Nền» ([P-K03](P-K03-menh-de-bat-dau-o-nen.md)); tính lại lượt mất cảnh sau khi nhập vào kho có mạch kể khác (8C-7 gọi `PropositionPlaces::recalculate`); sao lưu lịch sử việc Cần xử lý.

## Bàn giao

- **Trạng thái:** đủ 24 ca, qua đường chụp, dựng kho và nhập thật của N1. Đã đọc 20/20. Bộ thử ở `crates/lilikan-core/tests/proposition_package/` vì kho thử phải ghép M2, M4, M6; ca đăng ký ở `src-tauri/src/backup/tests.rs`.
- **Cách làm:** `package/record.rs` là bản ghi và phép kiểm, `package/storage.rs` đọc và ghi. Cảnh, hồ sơ là đối tượng `{"id"}`, ngoài gói thì `{"outside_id","external"}`. Lượt của bản sao lấy ID bằng `copied_turn`; nạp, hậu kiểm và `remap_log` dùng chung hàm này.
- **Khác lời phiếu:** thêm trường `archived` vào bản ghi, vì lúc nhập N1 ghi lượt Lưu trữ sau codec; trường này chỉ quyết định việc Cần xử lý, không đem so. Các cột `*_kind` không ghi vào gói (luôn là `tl_scene`, `wiki_profile`), giá trị lạ thì chụp báo lỗi.
- **Ca đỏ:** mã cũ đỏ mọi ca vì thiếu codec, nên từng ca 3, 5, 7, 12, 13, 14, 16, 18, 20, 21, 23, 24 được kiểm bằng cách phá đúng dòng liên quan rồi khôi phục.
- **Số đo** (release, 4 nhân, 500 mệnh đề, 5.000 lượt): sao lưu 178–206 ms, phục hồi 622–630 ms; Truyện không có mệnh đề là 38 ms và 292–313 ms. Số câu SQL lúc chụp ở 1 và 41 mệnh đề bằng nhau.
- **Còn mở:**
  - P-K12 chưa gộp: bên gộp sau thêm ca «danh sách cần xem lại».
  - P-A84 chưa gộp: ca xét lại gọi thẳng `PropositionPlaces::recalculate`.
  - Nhật ký gộp ghi trước phiếu này không có ID mệnh đề của lượt, nên bản sao không mang phần M6; hoàn tác ở Truyện gốc không đổi.
  - Ca 13 không ghi hàng nào của M6, nhưng các lô N1 đã chạy trước M6 trong cùng lần nhập thì đã ghi.
- **Câu hỏi cho TL:** Sao chép riêng một mệnh đề mà mệnh đề khác đang ngụ ý thì N1 báo `conflict.state` nêu mệnh đề kia, trừ khi chọn Giữ bản máy cho nó. Đọc mã thì màn xem trước có thể không liệt kê mệnh đề kia (chưa thử). Có cần phiếu N1 không?
- **Tiêu hao:** một phiên; phần bộ thử do một tác tử phụ viết. Ngữ cảnh ước quá mốc 150k do phần đọc lớn; không đo được % hạn mức.

**Đóng phiếu (TL, 29/12):** PR #1183 đã gộp vào `main` qua PR ghép #1238. TL trả lời: có, xem trước nhập phải nêu mệnh đề bị kéo theo; làm ở Phần 2 của [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md) hàng 1.
