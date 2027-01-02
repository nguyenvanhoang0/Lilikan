# P-E51 · Mệnh đề: lượt «Nền» trên màn; dời Chương làm đổi ai biết, ai nói dối thì có một việc

- **Tạo lúc** 2026-12-29 03:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Mệnh đề; lệnh Mệnh đề ([P-E41](P-E41-lenh-tauri-menh-de.md)).
- **Bản sửa của** Không có. Gộp P-G12 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Viết theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 7 (TL 29/12): P-K03 chỉ có lõi, chưa phiếu nào nhận lệnh và màn. **Bản đầu**: TL kiểm lại số dòng và tên hàm trước khi chuyển `san_sang`. TL sửa theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 10. TL sửa 30/12 theo [đối chiếu mục đích 3:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0314-menh-de.md), MD-74 chờ chủ dự án: chọn «đã biết từ trước» ngay ở hộp Thêm việc. TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md). TL sửa 1/1 theo mô phỏng [#1890](https://github.com/nguyenvanhoang0/Lilikan/pull/1890). TL sửa 1/1 theo mô phỏng [#1899](https://github.com/nguyenvanhoang0/Lilikan/pull/1899). [đối chiếu mục đích 2/1 7:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0716-menh-de.md), MD-411. TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md).

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1899 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-K03](P-K03-menh-de-bat-dau-o-nen.md) đã gộp #1274) ([P-E41](P-E41-lenh-tauri-menh-de.md) đã gộp #1576) ([P-G62](P-G62-diem-goi-truoc-khi-doi-chuong.md) đã gộp #1649) ([P-E42](P-E42-noi-man-menh-de.md) đã gộp #1878); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E51`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-K03-menh-de-bat-dau-o-nen.md` | dòng 33–76 | 33–76 | 830 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 100–140 | 100–140 | 184 |
| 3 | `docs/phieu/P-M69-doi-moc-anh-huong-du-kien.md` | dòng 53–93 | 53–93 | 862 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 1–353 | 1–353 | 1.103 |
| 5 | `crates/lilikan-core/src/contracts/scene_change.rs` | dòng 17–63 | 17–63 | 331 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/start.rs` | dòng 1–82 | 1–82 | 343 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/commands/closings.rs` | dòng 70–100 | 70–100 | 131 |

## Mục tiêu

Trên kho thật, tác giả thêm lượt «Trước truyện» cho Ông Sáu ở «Lá thư ở đâu?». Cột đầu của bảng ghi «Trước truyện», ô của Ông Sáu là «Biết» dù Chương 1 chưa có lượt nào.

## Phạm vi sửa

`src-tauri/src/` (tệp lệnh Mệnh đề) và kiểu Req, Res của `m06_prop/`; `app/src/lib/features/propositions/`, `app/src/lib/bridge/`, `app/tests/`; tệp sinh bằng `gen_ts.py` và `cargo test`; tệp nợ hình của phiếu. Lệnh `prop_start_set` (hàm có ở P-K03): [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) thêm, chưa gộp thì thêm ở đây; không sửa luật ở lõi; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (lệnh đó, phiếu cho phép). Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Lượt dời nhiều cảnh (`tl_scenes_move` của [P-F82](P-F82-tim-canh-o-timeline.md)) truyền danh sách mọi cảnh trong một lần gọi điểm nối, và cũng chỉ ra một việc; bên gộp sau nối.
- `prop_create`, `prop_turn_create`, `prop_turn_update` nhận chỗ «Nền» theo kiểu của P-K03; `prop_table_get` trả cột Nền. `PropPlace` đã có `before_story`; màn ghép `turn_id` của bảng với danh sách lượt đã tải, không đổi `PropStep`. `prop_start_set` không có `op_id` vì gửi lại cho cùng kết quả: ghi rõ ở mô tả lệnh.
- Bộ chọn cảnh của lượt có mục «Trước truyện» ở đầu danh sách, trên mọi Chương. Bộ chọn chỗ đóng thì không có mục này.
- Ô «Cảnh bắt đầu» của hộp Thêm mệnh đề có lựa chọn «Trước truyện». **Chưa có Chương nào** thì «Trước truyện» chọn sẵn, ở cả hộp tạo lẫn hộp Thêm lượt (MD-411): nay chỗ bắt đầu để trống mà nút Tạo vẫn sáng, lõi từ chối `input.invalid` và không ô nào được đánh dấu. Cầu mẫu từ chối chỗ trống như lõi.
- Lượt Nền chỉ ghi được khi chính mệnh đề bắt đầu ở Nền. Mệnh đề chưa bắt đầu ở đó mà chọn «Trước truyện» thì hỏi «Chuyển điểm bắt đầu về trước truyện?»; đồng ý thì gọi `prop_start_set` rồi ghi lượt.
- Cột Nền đứng đầu bảng, có nhãn chữ; cuộn ngang thì trôi như cột lượt, chỉ cột tên dính.
- Bản sao chưa vẽ mục này: ghi «Chỗ lệch bản sao».
- Dời chỗ bắt đầu rồi ghi việc: thứ tự ghi, thứ tự Hoàn tác và lúc Timeline tắt theo hàng 13b, 13c của [P-F34](P-F34-menh-de-sua-sau-khi-tao.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhiều mốc trước truyện; giờ của Nền.

## Phần 2 · Dời Chương làm đổi ai biết, ai nói dối thì có một việc ở Cần xử lý (lõi) (từ P-G12 cũ)

### Mục tiêu

Lan thấy hung thủ ở Chương 22, nói dối ở Chương 24. Tác giả kéo Chương 24 lên trước Chương 22 để dồn nhịp: Cần xử lý có một dòng «Dời Chương làm đổi 2 mệnh đề», bấm thì mở đúng cột. Nay bảng tự đổi «Nói dối» thành «Nói bừa mà sai», Lan từ «Biết» thành «Tin sai», mà không có gì dẫn tác giả tới xem.

### Bất biến

1. Không chặn lượt dời, không sửa lượt nào.
2. Chỉ xét mệnh đề có lượt ở Chương hay cảnh bị động tới; không có thì không đọc mạch kể.
3. Chỉ báo khi **nhãn đổi**: câu trả lời cuối của một người, hoặc loại lời nói. Đổi thứ tự mà nhãn như cũ thì im.
4. Một lượt dời tối đa **một** việc mỗi Truyện (mỗi nhánh một việc, khi Truyện có nhánh), gộp các mệnh đề. Dời về chỗ cũ thì việc tự đóng; đã bỏ qua thì không mở lại khi lý do như cũ.
5. Cùng giao dịch với lượt dời.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; rồi Hoàn tác lượt dời | một việc; việc đóng |
| 2 | Đảo hai cảnh trong một Chương | như ca 1 |
| 3 | Dời Chương không có lượt nào; dời mà nhãn không đổi | không việc |
| 4 | Dời hai lần liền, lần hai đổi thêm một mệnh đề | một việc, danh sách mới |
| 5 | Tác giả bỏ qua, dời thêm một chỗ mà nhãn như lúc bỏ qua | vẫn bỏ qua |
| 5b | Lan từ «Biết» thành «Tin sai», bỏ qua; dời tiếp thành «Chưa biết» | mở lại: nhãn khác lúc bỏ qua |
| 6 | Mệnh đề đã đóng, ở Lưu trữ; `wiki.prop` tắt | đã đóng vẫn xét; hai ca kia không |
| 7 | Lượt mất cảnh vì Lưu trữ Chương | theo P-M70 như nay, không báo hai lần |
| 8 | 1.000 mệnh đề, 200 bị động tới | số câu SQL không theo số Chương; ghi số đo |

### Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `crates/lilikan-core/src/foundation/n2_library/review.rs`, `review_commands.rs` (hàm mở, đóng, bỏ qua loại việc mới, ghi lý do trong PR); `src-tauri/src/tests/module_hooks.rs`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại việc, phiếu cho phép); `crates/lilikan-core/src/contracts/scene_change.rs` và nơi gọi ở `m04_tl/` (ca 2); `app/src/lib/features/review-queue/` (`kinds.ts`, `live-row.ts`, câu dịch). Không migration.

### Hợp đồng

- Theo khuôn P-M69. Bảng trước khi dời đọc ở điểm gọi của [P-G62](P-G62-diem-goi-truoc-khi-doi-chuong.md); lưu nhãn gốc ở `payload`. **So với nhãn nào:** việc đang mở hay đã bỏ qua thì so với nhãn gốc ở `payload`; việc đã xong thì so với nhãn ngay trước lượt dời mới. Lúc bỏ qua thì lưu thêm bộ nhãn lúc đó (ca 5, 5b). Tác giả thêm, sửa, xóa, lấy lại lượt, sửa đáp án, dời điểm bắt đầu hay cất mệnh đề nào thì mệnh đề đó rời khỏi việc; hết thì việc đóng.
- Loại việc `prop_shift_impact`, khóa chống trùng theo nhánh (`context_id`); `payload` giữ mỗi mệnh đề: mã, lượt đổi đầu tiên, nhãn gốc, **nhãn hiện tại**, nhãn lúc bỏ qua. Lúc tác giả bấm Bỏ qua, N2 chỉ chép «hiện tại» sang «lúc bỏ qua», không gọi M6.
- **Ca 2:** điểm gọi trước khi đổi cảnh (`SceneChangeHook::before`) nay không cho biết cảnh nào sắp đổi, trái Bất biến 2. Thêm tham số `scenes: Option<&[Uuid]>`: `scene.rs` (dời, đảo, cất, lấy lại) biết trước cảnh nên truyền danh sách; tạo cảnh ở `chapter_scenes.rs` và `parts::split` chưa có ID nên truyền `None`, lúc đó chỉ xét sau khi ghi.
- Mở từ Cần xử lý thì tới mệnh đề đầu tiên trong danh sách, cột có nhãn đổi, bằng lối mở `prop_proposition` của [P-E42](P-E42-noi-man-menh-de.md).

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương.
- **Ngoài miền:** xem trước khi đang kéo.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Phần 2
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Đi hết Mục tiêu qua lệnh thật, bằng chuột và chỉ bằng bàn phím; mở lại app vẫn còn.
- [x] Thêm Chương mới lên đầu Truyện: cột «Trước truyện» vẫn đầu bảng.
- [x] Phần 2: Mọi ca của Bảng ca, đỏ trước khi sửa trừ ca 3, 7.
- [x] Phần 2: Bộ thử của P-M69, P-M70 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Luật ở lõi ([P-K03](P-K03-menh-de-bat-dau-o-nen.md)); đóng mệnh đề tại Nền.

## Bàn giao

- **Trạng thái:** đủ hai phần, chờ duyệt. Đã đọc 7/7.
- **Đọc thêm:** `m06_prop/` (`answers`, `closings`, `turn_read`, `turns`, `turn_removal`), `review.rs`, `review_commands.rs`, `m04_tl/scene_change.rs`, vì phiếu sửa đúng chỗ đó.
- **Phần 1:** `prop_start_set`; «Trước truyện» đứng đầu mọi bộ chọn chỗ của lượt và chỗ bắt đầu, không có ở chỗ đóng. Chọn cho câu hỏi bắt đầu muộn hơn thì hỏi rồi dời, ghi. Ghi lỗi thì trả chỗ cũ; Hoàn tác gỡ lượt trước, trả chỗ bắt đầu sau. Timeline tắt mà bắt đầu ở cảnh thì không cho dời (13c).
- **Phần 2:** `m06_prop/shift.rs` tính nhãn, `n2_library/review/prop_shift.rs` giữ việc. Nhãn là chữ ở ô cuối của từng người (kèm đáp án, trừ «Biết») và loại lời nói. `payload` có thêm `order` (thứ tự lượt lúc có nhãn gốc) để tìm đúng cột đầu tiên đổi.
- **Ca đỏ:** 12 trong 13 ca lõi đỏ khi tắt phép so; ca 3 là hồi quy. 11 trong 13 ca màn đỏ trên mã cũ; hồi quy: chỗ đóng, cuộn ngang. Ca chỉ bàn phím thêm sau.
- **Ca 8:** 1.000 mệnh đề, 200 bị động tới: 1.853 câu SQL, khoảng 0,14 giây ở bản dev; thêm 500 Chương vẫn đúng số câu đó.
- **Chỗ lệch bản sao:** bản sao chưa vẽ «Trước truyện», câu hỏi chuyển điểm bắt đầu, hàng việc mới; dùng thành phần sẵn có. Nhãn «Nền» trên màn đổi thành «Trước truyện».
- **Bên gộp sau:** #2012, #2016 cùng sửa hộp Thêm lượt và bảng câu trả lời; `tl_scenes_move` (#2004) truyền danh sách cảnh vào `with_scene_hooks`; P-F34 dùng lại `prop_start_set`.
- **Câu hỏi cho TL** (đã chọn cách hẹp):
  1. Dời Chương chỉ chứa chỗ đóng, không có lượt: Bất biến 2 nói không xét, nhưng lượt có thể ra sau chỗ đóng làm nhãn đổi. Có xét thêm không?
  2. Sửa lượt ngụ ý của mệnh đề khác: chỉ mệnh đề sở hữu lượt rời khỏi việc, mệnh đề đích ở lại. Đúng ý không?
  3. Gộp hồ sơ khi đang có việc: nhãn gốc giữ ID người cũ, nên dời về chỗ cũ không tự đóng việc. Có cần đổi ID theo không?
- **Lỗi có sẵn, không sửa ở đây:** mở hộp Thêm lượt, focus không vào «Loại» (`[role="radio"]` không khớp ô radio thật); #2012 vẫn còn.
- **Bộ kiểm:** đạt, trừ ba ca `p_c13_round_*` về chỉ mục chỉ đọc đỏ vì phiên chạy quyền root; chạy lại bằng người dùng thường thì cả ba xanh.
- **Tiêu hao:** 1 phiên; không đo được hạn mức.
