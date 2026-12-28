# P-E19 · Timeline của Truyện và Arc trên kho thật

- **Tạo lúc** 2026-12-28 14:31 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện (một liên kết), Thư viện › Timeline; [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) (tab Timeline trong Soạn thảo, sau này); [P-B48](P-B48-noi-timeline-canh.md) (cùng lệnh Timeline).
- **Bản sửa của** Không có. Phiếu nối của [P-B70](P-B70-tab-timeline-va-cot-arc.md); lõi [P-M49](P-M49-luu-tru-arc.md), danh sách ở [P-E01](P-E01-danh-sach-timeline-that.md). Viết theo lệnh chủ dự án 28/12 14:26. Sửa 28/12 (TL) theo mô phỏng #1001, chủ dự án đồng ý 16:34: `tl_arc_save` trả phần thật sự thêm và gỡ, ID thành viên khi gửi lại, tên trống, PR cùng tệp.

- **Làn** B · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1001 đã duyệt 28/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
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
- [ ] Ca đỏ của giao diện trên cầu mẫu
- [ ] Màn thật, hộp, Hoàn tác
- [ ] Lối vào, Truyện chưa có Timeline, lỗi còn lại của P-E01
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, kiểm cả thân yêu cầu gửi đi, tải lại trang giữa các bước.
- [ ] Truyện chưa có Timeline: thấy Chương; thêm cảnh trước, tạo Arc trước; hết hạn chờ khi tạo Timeline rồi bấm lại: một Timeline.
- [ ] Arc 200 Chương: một lượt gọi. Một đích không hợp lệ: không có Arc nào được tạo, hộp ở lại.
- [ ] Tạo Arc 200 Chương hết hạn chờ khi lõi **đã** ghi, gửi lại: một Arc, `added` đủ 200, Hoàn tác đúng. Cùng `op_id` khác tên: `conflict.state`.
- [ ] Sửa Arc thêm một Chương đã là thành viên rồi Hoàn tác: Chương đó vẫn là thành viên.
- [ ] Arc có thành viên là cảnh đã viết, cảnh ở Timeline khác, Chương ở Lưu trữ: sửa tên không đụng tới chúng.
- [ ] Sửa tên cảnh có loại, Arc có màu: loại, màu còn nguyên.
- [ ] Xóa Arc, Hoàn tác; Hoàn tác sau khi Arc đã được khôi phục ở nơi khác: báo, đọc lại.
- [ ] Số Chương khớp trang Truyện, kể cả Ngoại truyện và Chương không số.
- [ ] Timeline độc lập mở từ Thư viện; ID lạ; Timeline tắt; kho chỉ đọc; đọc lỗi rồi Thử lại.
- [ ] 3.000 Chương: ghi số đo mở màn; mở cột Arc và gõ ở ô tìm không mất ký tự.
- [ ] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter. Ca của P-B70, P-B71, P-E01, P-M49 đạt; `timeline.spec.js` đổi đường dẫn sang `timeline-sample`, `scene-forms.spec.js` ca mở Timeline nay vào màn thật nên thêm lệnh đọc vào cầu mẫu của ca.
- [ ] Enter khi đang ghép Telex không gửi hộp; Esc đóng hộp, focus về nút đã mở.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** tạo cảnh, tạo và sửa Arc trên app Windows.

## Không làm

Tab trong Soạn thảo; cột cảnh cạnh bản văn ([P-B48](P-B48-noi-timeline-canh.md)); lịch, giờ, dấu Thiếu giờ; thêm cảnh vào Arc từ màn; dời cảnh giữa các nhóm; Arc theo Quyển ở trang Quyển (`tl_arc_list`); đổi tên, xóa Timeline.

## Bàn giao

**Dừng giữa chừng 28/12** vì chạm mốc cứng về ngữ cảnh (khoảng 200k token, phần lớn do đọc). Xong mục đầu của Tiến độ; **chưa có mã giao diện nào**. Đã đọc 20/20.

**Bộ kiểm.** Đạt fmt, clippy, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `check_*.py`, ba lệnh `pnpm`, Node 439/439, adapter 346/346. Lõi đỏ 3 ca `rebuild_faults` vì phiên chạy bằng root (root bỏ qua quyền tệp); chạy bằng tài khoản thường thì đạt. Chưa chạy Playwright vì chưa đổi màn nào.

**Đã làm.** `save_arc` (lõi) và ba lệnh `tl_arc_save`, `tl_arc_archive`, `tl_arc_restore`, kiểu TS sinh lại, một dòng ở danh mục lệnh. Bộ thử: `m04_tl/tests/arc_save.rs` (6 ca), `src-tauri/src/tests/timeline.rs` (một ca trọn vòng, ba ca lỗi). Ba lệnh đều mới nên không có mã cũ để chạy ca đỏ.

**Chốt khi viết lõi**

- Lượt gửi lại của một lần **sửa** trả lại đủ `added`, `removed` trống; giao diện dùng phần gỡ đã gửi, như Hợp đồng.
- Arc đã vào Lưu trữ mà gửi lại lượt tạo: `notfound.archived`.
- Trường báo lỗi: quá 3.000 đích là `add`, một đích ở cả hai danh sách là `remove`, tên trống là `title`.

**Bước kế, theo thứ tự**

1. `commands.ts`: thêm `tlViewGet`, `tlSceneCreate`, `tlSceneUpdate`, `tlSceneArchive`, `tlSceneRestore`, `tlArcSave`, `tlArcArchive`, `tlArcRestore` vào `WritingCommands` và `TAURI_COMMANDS`; cầu mẫu ở `sample-commands.ts`, giữ trong `sessionStorage` cạnh `timelines()`.
2. Đổi bản mẫu sang `timeline-sample` và đường dẫn ở `timeline.spec.js`; `register.ts` mới (`place: "page"`, `needsParams`).
3. `TimelineTab`, `SceneDialog`, `ArcDialog`: hàm ghi trả Promise, hộp ở lại tới khi có kết quả.
4. Màn thật, Hoàn tác, lối vào ở trang Truyện (cạnh `journeyHref`), `Timelines.svelte`.

**Lưu ý cho phiên sau.** Mục 8, 9, 16, 17 của Mục lục (mã Rust) đã lệch dòng và phần đó đã xong, không cần đọc lại. `TimelineTab` hiện che cả bảng khi `off`; phiếu đòi vẫn xem được, chỉ mờ lệnh ghi. `ViewStateNotice` chưa có câu cho `off`. Trên máy đám mây, `setup_env.sh` lỗi ở bước tải Chromium: chạy Playwright bằng config tạm có `executablePath: /opt/pw-browsers/chromium`.

**Câu hỏi cho TL**

- Số 3.000 là hằng `MAX_SAVE_TARGETS` ở `arc.rs`, vì phiếu chốt số nhưng Phạm vi sửa không có `tham_so_mac_dinh.toml`. Có cần chuyển vào tham số không?
- `ViewStateNotice` nằm ngoài Phạm vi sửa: câu cho `off` thêm ở đó, hay màn Timeline tự vẽ dải?

**Tiêu hao.** Một phiên, ngữ cảnh cao nhất khoảng 220k token; phần trăm hạn mức không đọc được.
