# P-G39 · Cảnh chưa ghi giờ: chỉ thành việc khi bật giờ, tính từ lúc bật; phần cũ quét bằng tay (lõi và lệnh)

- **Tạo lúc** 2026-12-30 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Lịch, Cần xử lý, Bộ công cụ.
- **Bản sửa của** Không có. Chủ dự án chốt 30/12 15:41, câu 18 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md): mở mô-đun thì cảnh chưa ghi giờ vẫn vào Cần xử lý, không mở thì không; bật rồi thì chỉ tính cảnh có từ sau khi bật; muốn báo cả phần trước thì tác giả chọn quét. Thay Bất biến 5 của [P-M89](P-M89-gio-cua-canh.md). TL sửa 30/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1630.md). TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md). TL sửa 30/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2030.md). TL sửa 31/12 theo [đối chiếu mục đích 3:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0310-lich.md). Chủ dự án chốt 31/12 08:03, câu 29 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 31/12 theo mô phỏng [#1633](https://github.com/nguyenvanhoang0/Lilikan/pull/1633). TL sửa 31/12 theo mô phỏng [#1645](https://github.com/nguyenvanhoang0/Lilikan/pull/1645). TL sửa 1/1 theo [đối chiếu mục đích 1/1 4:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0417-lich.md). TL sửa 1/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0530.md). [đối chiếu mục đích 2/1 6:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0617-lich.md), câu 64. TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md). Chủ dự án chốt 2/1 10:07 câu 64: cảnh kế lùi về trước thì không nhắc. TL sửa 2/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1030.md).

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N6), Hợp đồng · **Mô phỏng** #1645 đã duyệt 31/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M89](P-M89-gio-cua-canh.md), [P-E39](P-E39-lenh-tauri-lich.md) đã gộp) ([P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md) đã gộp #1411); **Mở khóa** [P-E40](P-E40-noi-man-lich.md)

## Mục lục đọc

**16 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G39`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 42–86 | 42–86 | 1.134 |
| 2 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 371–444 | 371–444 | 300 |
| 3 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 693–873 | 693–873 | 611 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 469–546 | 469–546 | 264 |
| 5 | `src-tauri/src/vault.rs` | dòng 388–404 | 388–404 | 77 |
| 6 | `src-tauri/src/configuration.rs` | dòng 150–220 | 150–220 | 248 |
| 7 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 57–105 | 57–105 | 249 |
| 8 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 313–326 | 313–326 | 34 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tools.rs` | dòng 144–215 | 144–215 | 230 |
| 10 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tool_history.rs` | dòng 55–110 | 55–110 | 238 |
| 11 | `crates/lilikan-core/src/modules/m05_cal/scene_times.rs` | dòng 60–85 | 60–85 | 146 |
| 12 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 290–330 | 290–330 | 142 |
| 13 | `src-tauri/src/calendar.rs` | dòng 110–165 | 110–165 | 102 |
| 14 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tool_history.rs` | dòng 110–200 | 110–200 | 270 |
| 15 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tools.rs` | dòng 215–260 | 215–260 | 185 |
| 16 | `docs/phat-trien/hop-dong/json/timeline.v1.schema.json` | dòng 1–40 | 1–40 | 84 |

## Mục tiêu

Truyện 60 cảnh viết ba năm nay, hôm nay mới bật Thời gian thế giới: Cần xử lý không thêm việc nào. Viết cảnh 61 mà chưa ghi giờ thì có đúng một việc. Muốn điền dần cả phần cũ, bấm «Quét cả phần trước»: 60 cảnh cũ vào danh sách. Đổi ý thì Hoàn tác. Nay gắn giờ một cảnh ở đầu truyện là mọi cảnh sau nó thành việc, còn cảnh mới viết khi chưa gắn giờ nào thì không được nhắc.

## Bất biến

1. **Tắt cả** `tl.world` và `tl.cal`: không việc thiếu giờ nào hiện, không thêm việc mới. Dữ liệu giờ giữ nguyên.
2. **Bật một trong hai:** cảnh đang dùng, đã có bản văn, chưa có giờ đầu và được **viết từ lần bật gần nhất** trở đi (tạo từ vùng chữ, hoặc cảnh dự kiến nay mới gắn bản văn lần đầu) thì là một việc, dù Truyện chưa có cảnh nào ghi giờ. Ngoại lệ: công cụ bật **theo gói** thì mốc là lúc ghi giờ cho cảnh đầu tiên (ca 2).
3. Cảnh đã có bản văn trước lần bật đó không bao giờ tự thành việc, kể cả khi gắn giờ cho cảnh khác, dời Chương, mở lại kho. Chỉ lượt quét của tác giả mới thêm chúng.
4. **Giờ cuối không bao giờ thành việc** (chủ dự án chốt 2/1, câu 64). Cảnh có giờ đầu mà cảnh kế sớm hơn, xa quá quy ước nhảy thời gian ([P-G53](P-G53-khoang-nhay-thoi-gian.md)), chưa có giờ hay chỉ ghi tới ngày: cuối để trống, lý do vẫn ở dòng nhỏ của cảnh («Cảnh sau sớm hơn»). Việc ở Cần xử lý chỉ còn một loại: cảnh chưa có giờ đầu. Việc «thiếu giờ cuối» đã có trong kho thì tự đóng ở lượt xét lại đầu tiên.
5. Việc tác giả đã bỏ qua không mở lại vì bật, tắt hay quét.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Truyện mới, gói thể loại hay cách viết bật sẵn Thời gian thế giới | chưa nhắc gì. Lúc tác giả ghi giờ cho **cảnh đầu tiên** mới đặt mốc, và chỉ tính cảnh viết từ lúc đó |
| 2a | Truyện như ca 2, tác giả tự vào Bộ công cụ tắt rồi bật lại; Truyện mới mà tác giả tự bật | nhắc ngay từ lúc bật |
| 2b | Bấm Thêm Truyện hai lần liền; sao lưu tự động khi Truyện còn trống | vẫn một Truyện trống; không gói Truyện chưa có gì (`has_story_overrides` coi có dòng thiết lập là hết trống) |
| 3 | Đang bật `tl.world`, bật thêm `tl.cal`; tắt một trong hai | mốc giữ nguyên, việc không đổi |
| 4 | Tắt cả hai rồi bật lại | mốc mới; việc của cảnh trước mốc đóng, bỏ kết quả quét cũ |
| 5 | Bật ở Thư viện | chỉ đổi Truyện cũ **chưa có bản chụp mặc định**: mỗi Truyện từ tắt sang bật có mốc của nó, và được xét lại ngay; Truyện khác không đổi |
| 6 | Hoàn tác lượt đổi Bộ công cụ | mốc và việc trở lại như trước lượt đó |
| 7 | Quét; quét lần hai; Hoàn tác | thêm mọi cảnh cũ còn thiếu giờ đầu, trả số việc mới; lần hai là 0; Hoàn tác bỏ đúng các cảnh cũ, việc của cảnh mới còn |
| 7b | Quét, bỏ qua 10 việc và «Đánh dấu xong» 5 việc, tắt, bật, quét lại | 15 việc đó vẫn như tác giả đã để |
| 8 | Chia một đoạn văn cũ thành cảnh sau khi bật | tính là cảnh mới |
| 9 | Khôi phục cảnh đã cất từ trước khi bật; dời Chương; gắn giờ cho cảnh thứ 5 trong 60 cảnh cũ | không thêm việc nào |
| 9b | Cảnh cũ mất chỗ, gắn lại, kể cả sang Chương khác; bỏ gắn rồi gắn lại | không thêm việc nào |
| 10 | Có giờ đầu; cảnh kế sớm hơn; xa quá quy ước; chưa có giờ; là cảnh cuối | không ca nào thành việc; cuối trống, dòng nhỏ nêu đúng lý do |
| 10a | 40 cảnh xen kẽ hai mạch, cảnh nào cũng có giờ đầu; kho cũ đang có 20 việc «thiếu giờ cuối» | 0 việc; 20 việc cũ tự đóng, việc tác giả đã bỏ qua để yên |
| 10b | Giữa hai cảnh có Chương chưa chia cảnh: cảnh ở Chương 1 ngày 5, cảnh kế ở Chương 9 ngày 40 (MD-225) | **không** lấy giờ cuối qua các Chương đó; lý do mới `chapter_between`, «Chương ở giữa chưa có giờ», không thành việc. Nay cảnh đầu «kéo dài 35 ngày» |
| 10b2 | Chương ở giữa chỉ có phần tiếp của cảnh trước sau khi chia Chương ([P-K46](P-K46-canh-keo-sang-chuong-sau.md)) | không coi là chỗ chặn: «Bếp» vẫn lấy giờ của cảnh kế. P-K46 chưa gộp thì bên gộp sau nối |
| 10c | Đang kể ngày 276, chen hai cảnh hồi tưởng 300 năm trước, rồi quay về ngày 277 (MD-325) | cảnh hồi tưởng cuối **không** lấy giờ của cảnh quay về: cuối trống, lý do mới `back_to_present`, không thành việc. Hai cảnh trong cùng đoạn hồi tưởng vẫn lấy giờ của nhau. Nay cảnh đó dài 109.489 ngày |
| 10d | Ngày 276, thoáng thấy ngày 110.000, về ngày 277, hồi tưởng ngày 10, về ngày 278 | cảnh hồi tưởng để trống cuối |
| 11 | Sao lưu rồi phục hồi | mốc và việc như cũ |
| 11b | Phục hồi, nhập gói tạo trước khi có cột này, rồi gắn lại một cảnh cũ | không thêm việc nào |
| 12 | Sao chép Truyện, nhận Truyện từ gói vào kho khác | cảnh đi kèm không tự thành việc; mốc đặt sau lượt nhập |
| 13 | Kho có Truyện đang bật từ trước phiếu này, chưa có mốc | lượt xét lại đầu tiên đặt mốc là lúc đó, việc cũ của kiểu tính trước đây đóng |
| 14 | 3.000 cảnh | số câu SQL không theo số cảnh, trừ việc thật sự đổi |
| 15 | Gửi lại cùng `op_id`; kho chỉ đọc; Timeline tắt | một lượt; từ chối theo luật sẵn có; việc đứng yên như P-M89 |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/`; `crates/lilikan-core/src/foundation/n2_library/review.rs`; `crates/lilikan-core/src/foundation/n6_framework/configuration/` (đặt mốc trong cùng giao dịch đổi công cụ); `crates/lilikan-core/src/foundation/n1_vault/import/` (chỉ khóa `cal.time_review_since`, ca 12); `crates/lilikan-core/src/contracts/timeline.rs`, `contracts/fixture.rs`, mô tả đọc, `json/timeline.v1.schema.json` và bản giả của `timeline.v1` ở `docs/phat-trien/hop-dong/` (một trường tùy chọn, phiếu cho phép); các bộ thử đang dựng thẳng `NarrativeUnit` ở `m03_rel`, `m06_prop`, `m07_facts` và `crates/lilikan-core/tests/` (chỉ thêm trường trống); bộ thử (đổi kỳ vọng ca 1, 7, 8 của P-M89, kể tên ở Bàn giao); `src-tauri/src/`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (một khóa `cal.time_review_since`, phiếu cho phép), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh ở Hợp đồng, phiếu cho phép); tệp sinh. **Một** migration ở `docs/phat-trien/sqlite/workspace/m04_tl/` (số kế tiếp, nay là `0003`); `crates/lilikan-core/src/modules/m04_tl/` chỗ gắn bản văn và phần gói của nó (chỉ cột này).

## Hợp đồng

- Tên của `scene_missing_time` trong `danh_muc_ma.toml` đổi thành «Cảnh chưa có giờ đầu» (phiếu cho phép).
- `cal.time_review_since` ở `scope_settings` của Truyện, kiểu `int`, giờ UTC: lần bật gần nhất. Quét thì ghi 0. So với `first_text_utc_ms`: cột mới ở `tl_scenes`, ghi lúc cảnh có bản văn **lần đầu**, đặt một lần rồi không đổi, đi theo gói. Cảnh cũ đang có bản văn thì migration lấy giờ tạo cảnh; gói thiếu trường này thì lúc nhập dùng đúng luật đó.
- Cảnh trước mốc **không** gửi vào `sync_scene_time_reviews`: hàm đó hiểu «không thiếu gì» là đã đủ giờ và xóa dấu bỏ qua, còn cảnh vắng mặt thì giữ dấu.
- `cal_scene_time_scan` { `op_id`, `context_id` } trả `added`; `cal_scene_time_scan_undo` { `op_id`, `target_op_id` } trả mốc cũ. Số cảnh sẽ thêm đọc được **trước khi** bấm bằng `cal_scene_time_scan_preview` { `context_id` } trả { `untimed_before`, `can_scan` }: trang Cần xử lý không có danh sách cảnh để hỏi lệnh đọc giờ.
- Khóa `check.background` có sẵn trong danh mục («Cách rà khi bật Nâng cao») là chuyện khác, không dùng ở đây.
- Điểm nối đang bỏ qua Truyện chưa có hàng `cal_scene_times` nào (Bất biến 8 của P-M89): bỏ điều kiện đó, thay bằng «cả hai công tắc tắt thì trả về ngay».
- [P-G37](P-G37-can-xu-ly-khong-mo-lai-viec-da-xong.md) cũng sửa `review.rs`: bên gộp sau lấy `main`.
- Ca 10c: so cảnh kế với **cảnh đứng ngay trước chỗ lùi gần nhất** (chưa có giờ thì cảnh có giờ liền trước đó), không so với mốc muộn nhất: một cảnh nhìn trước tương lai không được làm hỏng luật. Ngang, sau, hay **không so được** («ngày 276» với «ngày 276, 8 giờ») đều coi là quay về.
- Ca 10b, 10c đổi Bất biến 3 của P-M89. `chapter_between` là một giá trị mới của `EndReason` ở `scene_times.rs`, cạnh `next_too_far`; không vào `danh_muc_ma.toml`. Chỉ **Chương chưa chia cảnh** mới chặn; cảnh dự kiến chưa có bản văn vẫn bỏ qua như ca 5 của P-M89.
- Phân biệt «bật theo gói» và «tác giả tự bật» bằng chỗ đã ghi thiết lập, không thêm cột; nêu ở kế hoạch.
- `NarrativeUnit` của `timeline.v1` thêm `first_text_utc_ms` tùy chọn: Lịch đọc qua hợp đồng, không đọc bảng của Timeline.
- `scope_settings` thuộc N6. N6 thêm một hàm ghi thiết lập **trong giao dịch đang mở**; Lịch và lượt đổi công cụ cùng gọi hàm đó, không ghi thẳng bảng. Khóa này không tính vào `has_story_overrides` (ca 2b).
- **Ca 5:** lượt đổi công cụ trả danh sách Truyện vừa từ tắt sang bật (chỉ dùng trong lõi và adapter, không vào `CfgToolsChangeRes`); `cfg_tools_change` nay chỉ xét lại khi đích là một Truyện, sửa để xét lại đúng danh sách đó.
- **Ca 6:** `Turn` ở `tool_history.rs` giữ thêm mốc cũ **theo từng Truyện**, vì bật ở Thư viện đổi nhiều Truyện một lượt. Hoàn tác đưa mốc về như cũ, nên việc của cảnh viết giữa hai lượt cũng đóng; bật lại thì tính từ lần bật mới. Lượt quét giữ mốc cũ theo cùng cách; gửi lại `cal_scene_time_scan` cùng `op_id` thì trả `added` cũ.
- `cal.time_review_since` là khóa nội bộ: `cfg_scope_set` vẫn từ chối nó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** quét riêng một Quyển; mốc riêng cho mỗi Quyển.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 9 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-E40](P-E40-noi-man-lich.md)).

## Bàn giao

Điền trước khi mở PR.
