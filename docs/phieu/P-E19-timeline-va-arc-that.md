# P-E19 · Timeline của Truyện và Arc trên kho thật

- **Tạo lúc** 2026-12-28 14:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện (một liên kết), Thư viện › Timeline; [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) (tab Timeline trong Soạn thảo, sau này); [P-B48](P-B48-noi-timeline-canh.md) (cùng lệnh Timeline).
- **Bản sửa của** Không có. Phiếu nối của [P-B70](P-B70-tab-timeline-va-cot-arc.md); lõi [P-M49](P-M49-luu-tru-arc.md), danh sách ở [P-E01](P-E01-danh-sach-timeline-that.md). Viết theo lệnh chủ dự án 28/12 14:26. Sửa 28/12 (TL) theo mô phỏng #1001, chủ dự án đồng ý 16:34: `tl_arc_save` trả phần thật sự thêm và gỡ, ID thành viên khi gửi lại, tên trống, PR cùng tệp.

- **Làn** B · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1001 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B70](P-B70-tab-timeline-va-cot-arc.md), [P-B43](P-B43-lenh-tauri-timeline.md), [P-M49](P-M49-luu-tru-arc.md), [P-E01](P-E01-danh-sach-timeline-that.md), [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**20 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E19`; không mở cả tệp. Đọc đủ 20/20 mục trước khi sửa, ghi "Đã đọc 20/20" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/timeline/TimelineTab.svelte` | dòng 30–60 | 30–60 | 114 |
| 2 | `app/src/lib/features/timeline/TimelineTab.svelte` | dòng 68–130 | 68–130 | 319 |
| 3 | `app/src/lib/features/timeline/timeline.ts` | dòng 14–75 | 14–75 | 272 |
| 4 | `app/src/lib/features/timeline/TimelineSample.svelte` | dòng 1–70 | 1–70 | 237 |
| 5 | `app/src/lib/features/timeline/register.sample.ts` | dòng 1–13 | 1–13 | 45 |
| 6 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–73 | 1–73 | 238 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 25–80 | 25–80 | 236 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 58–212 | 58–212 | 589 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 443–494 | 443–494 | 173 |
| 10 | `src-tauri/src/timeline.rs` | dòng 60–105 | 60–105 | 99 |
| 11 | `app/src/lib/features/journey/register.ts` | dòng 1–11 | 1–11 | 30 |
| 12 | `app/src/lib/features/library/StoryPage.svelte` | dòng 370–390 | 370–390 | 34 |
| 13 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 215–228 | 215–228 | 186 |
| 14 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 15 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 74–97 | 74–97 | 127 |
| 16 | `crates/lilikan-core/src/modules/m04_tl/arc.rs` | dòng 368–399 | 368–399 | 197 |
| 17 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 515–565 | 515–565 | 143 |
| 18 | `app/src/lib/features/timeline/ArcDialog.svelte` | dòng 23–120 | 23–120 | 341 |
| 19 | `app/src/lib/features/timeline/timeline.ts` | dòng 187–209 | 187–209 | 87 |
| 20 | `app/src/lib/features/scene-forms/TimelineList.svelte` | dòng 43–81 | 43–81 | 163 |

## Mục tiêu

Trong app thật, tác giả mở «Timeline» từ trang «Mùa gió chướng»: thấy các Chương theo Quyển, cảnh dự kiến và số Chương đúng như trang Truyện. Thêm cảnh «Trả lại lá thư», sửa tên, xóa rồi Hoàn tác. Mở cột Arc, tạo «Chờ con nước lớn» từ Chương 12 tới 14: ba Chương được tô. Sửa Arc, bỏ Chương 13. Đóng mở app: mọi thứ còn nguyên. Ở Thư viện › Timeline, bấm một Timeline độc lập thì mở đúng Timeline đó.

## Phạm vi sửa

`app/src/lib/features/timeline/` (màn thật, `register.ts`, `vi.json`), `app/src/lib/features/scene-forms/` (`Timelines.svelte`: mở Timeline, và lỗi còn lại ở Hợp đồng), `app/src/lib/features/library/StoryPage.svelte`, `app/src/app/App.svelte` (một liên kết), `app/src/lib/i18n/vi.json`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `crates/lilikan-core/src/modules/m04_tl/` (`arc.rs`, `commands.rs`) và bộ thử, `src-tauri/src/timeline.rs`, `main.rs`, bộ thử adapter; kiểu và lệnh TS sinh lại; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** thêm dòng `tl_arc_save` (phiếu cho phép). Không migration.

[P-B48](P-B48-noi-timeline-canh.md) cũng thêm lệnh ở `timeline.rs`; [P-E11](P-E11-gom-chuong-va-nhan-chuong.md), [P-E12](P-E12-thuat-ngu-ban-dich.md) cũng sửa trang Truyện; PR #938, #971 sửa `App.svelte`, `StoryPage.svelte`, #834 sửa `App.svelte`: bên gộp sau lấy `main`.

## Hợp đồng

**Ba lệnh nối thêm**

- `tl_arc_archive`, `tl_arc_restore` (đã có trong danh mục): `Req { op_id, context_id, arc_id }`, gọi `archive_arc`, `restore_arc`, như hai lệnh của cảnh.
- `tl_arc_save` (`mutation`, mới): `Req { op_id, context_id, arc_id | null, title, color | null, add: [TlArcTarget], remove: [TlArcTarget] }`, `Res { arc_id, added: [TlArcTarget], removed: [TlArcTarget] }`, chỉ gồm phần lõi thật sự ghi ở lượt này. Một giao dịch cho cả tên, màu, phần thêm và phần gỡ, vì gọi lệnh lẻ cho dãy 200 Chương sẽ là 201 lượt ghi và có thể dở giữa chừng. Tạo mới thì `op_id` là ID Arc; gửi lại cùng nội dung trả ID cũ, khác tên hoặc màu thì `conflict.state`. Thêm thành viên đã có, gỡ thành viên không có: bỏ qua, không lỗi. Một đích lỗi thì không ghi gì. Dùng lại phép kiểm của `create_arc`, `update_arc`, `add_arc_member`; tối đa 3.000 đích một lượt, tính cả hai danh sách; một đích có ở cả hai thì `input.invalid`. `create_arc` không so nội dung khi trùng `op_id`, nên lệnh này phải tự so. Thành viên **đã có** thì bỏ qua trước khi kiểm đích, kể cả đích đang ở Lưu trữ. Khóa `color` bắt buộc có mặt như `tl_arc_update`. Tên trống: `input.invalid` khi tạo hoặc khi đổi thành trống; Arc cũ vốn trống tên thì vẫn sửa thành viên được.
- **ID thành viên** dẫn xuất từ `op_id` và đích (UUID v5, thư viện đã có), vì `op_id` chỉ đủ cho một hàng. Nhờ vậy gửi lại cùng `op_id` vẫn nhận ra hàng do lượt đầu thêm và trả lại đúng `added`. `removed` của lượt gửi lại có thể trống: giao diện dùng phần gỡ đã gửi mà lần đọc trước lúc lưu có.

**Màn**

- Đăng ký `timeline` ở `register.ts`, `place: "page"`, `needsParams`, `#/p/timeline?story=<ID>` hoặc `?timeline=<ID>`. A25 đặt ở tab Soạn thảo; tab thật chờ [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md), nên phiếu này là trang riêng (ghi Chỗ lệch). Bản mẫu đổi ID thành `timeline-sample`; ca của [P-B70](P-B70-tab-timeline-va-cot-arc.md) chỉ đổi đường dẫn, và tab giữ chỗ ở màn khung mẫu vẫn chạy.
- **Tìm Timeline:** `tl_timeline_all_list` cho biết ngữ cảnh và Timeline của Truyện, hoặc của `?timeline=`. ID lạ thì câu «Không tìm thấy Timeline này.»
- **Truyện chưa có Timeline:** vẫn hiện Chương theo Quyển, dựng từ `lib_story_get` và `lib_chapter_list`. Thêm cảnh dùng `tl_scene_create` (lõi tự tạo Timeline). Tạo Arc thì gọi `tl_timeline_create` trước, tên theo Truyện, giữ `op_id` qua các lần thử lại.
- **Bảng:** `tl_view_get`; số Chương ghép từ `lib_chapter_list` theo `chapter_id`, Chương không khớp thì để trống số. Tên trống ghi nhãn như Thư viện. Không truyền `currentChapterId`.
- **Hàm ghi thành bất đồng bộ.** Hộp ở lại tới khi lõi trả xong; đang gửi thì nút chính mờ; lỗi hiện trong hộp, giữ chữ và lựa chọn. Hết hạn chờ thì gửi lại cùng `op_id`. Màn mẫu dùng chung thành phần, trả lời ngay.
- **Hoàn tác:** thêm cảnh → `tl_scene_archive`; sửa cảnh → `tl_scene_update` với cả ba trường cũ; xóa cảnh → `tl_scene_restore`; tạo Arc → `tl_arc_archive`; sửa Arc → `tl_arc_save` với tên, màu cũ, thêm lại `removed` và gỡ `added` của lần lưu đó, không suy từ lần đọc trước; xóa Arc → `tl_arc_restore`. Lõi từ chối thì báo một câu và đọc lại.
- Đọc lại sau mỗi lượt ghi, giữ vị trí cuộn, Quyển đang lọc, Arc đang chọn và focus.
- **Timeline tắt:** vẫn xem được, lệnh ghi mờ, dải báo của `ViewStateNotice`; không có nút mở công cụ cho tới khi [P-E04](P-E04-noi-bo-cong-cu.md) gộp. Kho chỉ đọc cũng vậy. Đọc trạng thái bằng `scope-features.ts`.
- **Lối vào:** liên kết «Timeline» ở đầu trang Truyện, cạnh Hành trình viết, chỉ hiện khi `tl.lin` bật; và `onopentimeline` ở Thư viện › Timeline. Nút quay lại về đúng nơi đã mở.
- **Sửa lỗi còn lại của [P-E01](P-E01-danh-sach-timeline-that.md):** tạo Timeline xong mà lượt đọc lại lỗi thì hộp đóng, danh sách báo lỗi kèm Thử lại; không mời Tạo lần nữa, và không tự mở Timeline mới khi chưa đọc lại được. Thêm ca thứ tự danh sách khi lẫn Timeline độc lập và của Truyện.

## Thiết kế

`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` mục 1, đã dựng ở [P-B70](P-B70-tab-timeline-va-cot-arc.md). Không vẽ mới, trừ liên kết ở trang Truyện (ghi Chỗ lệch).

## Miền hỗ trợ

- Trong miền: Truyện 3.000 Chương, 1.000 cảnh dự kiến, 100 Arc; cửa sổ từ 1.100 px; Telex, VNI; MHT-02, MHT-05, MHT-06.
- Ngoài miền: nhánh phụ; hai cửa sổ cùng sửa một Arc; lịch và giờ; kiểu xem Ngang, Làn.

## Tiến độ

- [x] Ba lệnh, bộ thử lõi và adapter
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Màn thật, hộp, Hoàn tác
- [x] Lối vào, Truyện chưa có Timeline, lỗi còn lại của P-E01
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, kiểm cả thân yêu cầu gửi đi, tải lại trang giữa các bước.
- [x] Truyện chưa có Timeline: thấy Chương; thêm cảnh trước, tạo Arc trước; hết hạn chờ khi tạo Timeline rồi bấm lại: một Timeline.
- [x] Arc 200 Chương: một lượt gọi. Một đích không hợp lệ: không có Arc nào được tạo, hộp ở lại.
- [x] Tạo Arc 200 Chương hết hạn chờ khi lõi **đã** ghi, gửi lại: một Arc, `added` đủ 200, Hoàn tác đúng. Cùng `op_id` khác tên: `conflict.state`.
- [x] Sửa Arc thêm một Chương đã là thành viên rồi Hoàn tác: Chương đó vẫn là thành viên.
- [x] Arc có thành viên là cảnh đã viết, cảnh ở Timeline khác, Chương ở Lưu trữ: sửa tên không đụng tới chúng.
- [x] Sửa tên cảnh có loại, Arc có màu: loại, màu còn nguyên.
- [x] Xóa Arc, Hoàn tác; Hoàn tác sau khi Arc đã được khôi phục ở nơi khác: báo, đọc lại.
- [x] Số Chương khớp trang Truyện, kể cả Ngoại truyện và Chương không số.
- [x] Timeline độc lập mở từ Thư viện; ID lạ; Timeline tắt; kho chỉ đọc; đọc lỗi rồi Thử lại.
- [x] 3.000 Chương: ghi số đo mở màn; mở cột Arc và gõ ở ô tìm không mất ký tự.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter. Ca của P-B70, P-B71, P-E01, P-M49 đạt; `timeline.spec.js` đổi đường dẫn sang `timeline-sample`, `scene-forms.spec.js` ca mở Timeline nay vào màn thật nên thêm lệnh đọc vào cầu mẫu của ca.
- [x] Enter khi đang ghép Telex không gửi hộp; Esc đóng hộp, focus về nút đã mở.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1041 đã duyệt Đạt, PR ghép #1126 CI xanh.
- [ ] **Người kiểm:** tạo cảnh, tạo và sửa Arc trên app Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Tab trong Soạn thảo; cột cảnh cạnh bản văn ([P-B48](P-B48-noi-timeline-canh.md)); lịch, giờ, dấu Thiếu giờ; thêm cảnh vào Arc từ màn; dời cảnh giữa các nhóm; Arc theo Quyển ở trang Quyển (`tl_arc_list`); đổi tên, xóa Timeline.

## Bàn giao

**Đã đọc 20/20** (phiên đầu; phiên này đọc lại các mục giao diện). Đọc thêm: `scene.rs`, `timeline.rs`, `arc.rs` ở `m04_tl` để cầu mẫu trả đúng như lõi; `sample-commands.ts`, `FeatureFrame.svelte`.

**Đã làm.** Màn thật ở `LiveTimeline.svelte`, phần đọc ở `live.ts`, cầu mẫu ở `sample-timelines.ts`. Hàm ghi chờ lõi, hộp ở lại khi lỗi, gửi lại cùng `op_id`; Hoàn tác bằng lệnh ngược. Lối vào ở trang Truyện và Thư viện › Timeline, có nút Quay lại. Lỗi còn lại của P-E01 đã sửa.

**Ca đỏ.** Trên `Timelines.svelte` cũ, ca «a failed reread after creating…» đỏ vì hộp Tạo còn mở. Các ca của màn mới không có mã cũ để chạy đỏ. Hai ca P-B70 về focus sau khi sửa Arc đã đỏ khi hàm ghi thành bất đồng bộ, nay xanh.

**Bộ kiểm.** Đạt fmt, clippy, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `check_*.py`, ba lệnh `pnpm`, adapter 346, Node 439 (một lượt có một ca đỏ khi máy nặng tải, ba lượt sau đạt; chưa rõ ca nào). Lõi 2.737 đạt, 3 ca `rebuild_faults` đỏ vì chạy bằng root; bằng tài khoản thường đạt 8/8. Playwright 1.507 đạt, 8 ca `scrollbar` đỏ vì config tạm mất đường dẫn Chromium; thêm đường dẫn thì đạt 8/8. Sau khi gộp main (có #971): 457 ca Playwright liên quan đạt, trong đó một ca `structure` đỏ vì Vite chạy từ trước lúc gộp, khởi động lại thì đạt 12/12.

**Số đo** (cầu mẫu, máy đám mây): 3.000 Chương mở màn khoảng 1,4 giây; gõ 17 phím ở ô tìm Arc 0,18 giây, không mất ký tự. Chưa đo trên lõi thật ở Windows.

**Chỗ lệch bản sao**

- Timeline: A25 đặt ở tab Soạn thảo, mã mở thành trang riêng có nút Quay lại, chờ P-B95.
- Timeline tắt: A25 ẩn lệnh và có nút mở công cụ; mã theo phiếu, vẫn hiện bảng, lệnh ghi mờ, không có nút.
- Liên kết Timeline ở trang Truyện không có trong bản sao.

**Đổi ở bộ thử có sẵn**

- `live-timelines.spec.js`: tạo xong thì mở màn Timeline, nên ba ca không còn kiểm dòng được tô ở danh sách.
- `timeline.spec.js`: ca Timeline độc lập mở thẳng `timeline-sample`, không đi qua danh sách.
- Móc thử của cầu mẫu thêm `replace` (thay hẳn kết quả) và `?chapters=<số>`.

**Câu hỏi cho TL**

- `MAX_SAVE_TARGETS` (3.000) là hằng ở `arc.rs`, vì Phạm vi sửa không có `tham_so_mac_dinh.toml`. Có chuyển vào tham số không?
- Dải báo Timeline tắt do màn tự vẽ, vì `ViewStateNotice` ngoài Phạm vi sửa. Có gộp vào đó không?
- Arc vốn trống tên, sửa thành có tên rồi Hoàn tác: lõi từ chối tên trống nên chỉ báo lỗi và đọc lại. Chấp nhận không?

**Còn mở.** Ô Người kiểm; phần hình ở [nợ hình](../phat-trien/no-hinh/P-E19.md).

**Tiêu hao.** Hai phiên; phần trăm hạn mức và ngữ cảnh phiên này không đọc được.

**Đóng phiếu (TL, 29/12):** PR #1041 đã gộp vào `main` qua PR ghép #1126. TL trả lời: `MAX_SAVE_TARGETS` để ở `arc.rs`; dải báo tự vẽ giữ nguyên; Arc vốn trống tên mà Hoàn tác bị từ chối thì báo lỗi và đọc lại là được.
