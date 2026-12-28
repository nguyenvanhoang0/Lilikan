# P-E01 · Danh sách Timeline ở Thư viện và tạo Timeline trên kho thật

- **Tạo lúc** 2026-12-25 08:30 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện (nhóm Timeline); [P-B48](P-B48-noi-timeline-canh.md) (cùng thư mục giao diện); phiếu nối tab Timeline và Arc (dự kiến).
- **Bản sửa của** Không có. Tách từ [P-B48](P-B48-noi-timeline-canh.md) theo mô phỏng #815, chủ dự án đồng ý 25/12 08:26: phần Thư viện không phải chờ khung Soạn thảo mới, và cần một lệnh đọc gộp để 500 Truyện không thành khoảng 1.000 lượt gọi. Sửa 25/12 (TL) theo mô phỏng #830, chủ dự án đồng ý 10:18: mỗi phạm vi tự xét Timeline bật hay tắt, bản mẫu giữ trạng thái tắt như cũ, đếm cảnh theo quy tắc rõ, hộp tạo chờ kết quả.

- **Làn** B · **Bước** Đợt 3 (7C) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #830 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Nam349256 (PR #954 gộp `39ccf26c`, 28/12)
- **Cần có trước** — ([P-B43](P-B43-lenh-tauri-timeline.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md) đã gộp); **Mở khóa** phiếu nối tab Timeline và Arc (dự kiến)

## Mục lục đọc

**13 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E01`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/timeline.rs` | dòng 59–150 | 59–150 | 340 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 285–310 | 285–310 | 87 |
| 3 | `src-tauri/src/timeline.rs` | dòng 1–40 | 1–40 | 99 |
| 4 | `app/src/lib/features/scene-forms/TimelineList.svelte` | dòng 1–118 | 1–118 | 402 |
| 5 | `app/src/lib/features/scene-forms/TimelinesSample.svelte` | dòng 1–40 | 1–40 | 141 |
| 6 | `app/src/lib/features/scene-forms/NewTimelineDialog.svelte` | dòng 1–150 | 1–150 | 413 |
| 7 | `app/src/lib/features/scene-forms/scenes.ts` | dòng 16–45 | 16–45 | 124 |
| 8 | `app/src/lib/features/library/library-adapter.ts` | dòng 33–63 | 33–63 | 128 |
| 9 | `app/src/lib/shell/registry.ts` | dòng 1–50 | 1–50 | 257 |
| 10 | `docs/phieu/P-B71-canh-o-noi-viet-va-timeline-doc-lap.md` | dòng 40–51 | 40–51 | 590 |
| 11 | `crates/lilikan-core/src/modules/m04_tl/mod.rs` | dòng 66–121 | 66–121 | 147 |
| 12 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 117–149 | 117–149 | 132 |
| 13 | `app/tests/scene-forms.spec.js` | dòng 366–395 | 366–395 | 99 |


## Mục tiêu

Trong app thật, tác giả mở Thư viện › Timeline: thấy Timeline của «Mùa gió chướng» kèm số cảnh. Bấm «Timeline mới», chọn độc lập, gõ «Lịch sử vùng sông nước», Tạo: dòng mới hiện ngay và được tô. Mở lại app vẫn còn. Chọn một Truyện vừa có Timeline từ nơi khác: danh sách tô dòng có sẵn và nói Truyện đã có Timeline, không báo «Đã tạo».

## Phạm vi sửa

`app/src/lib/features/scene-forms/` (`register.ts` mới cho `timelines`, thành phần nối, hai kiểu ở `scenes.ts` nếu cần), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `crates/lilikan-core/src/modules/m04_tl/` (một ca dùng đọc, hai lệnh ở `commands.rs`) và bộ thử, `src-tauri/src/timeline.rs`, `src-tauri/src/main.rs` và bộ thử adapter, kiểu TS sinh lại; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** thêm dòng lệnh ghi ở Hợp đồng (phiếu cho phép). Không migration.

[P-B48](P-B48-noi-timeline-canh.md) cũng tạo `register.ts` ở thư mục này; bên gộp sau lấy `main`.

## Thiết kế

`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html`, mục 3. Khung tạm: dựng từ bản sao; phần hình đã có ở P-B71, chỗ khác ghi Chỗ lệch.

## Hợp đồng

- **Lệnh đọc mới** `tl_timeline_all_list`, loại `query`, bước 7, mô tả «Mọi Timeline của Thư viện và của các Truyện đang dùng, kèm số cảnh và danh sách Truyện để tạo; Timeline tắt vẫn đọc được, kèm enabled = false (dùng: E01, TL 25/12)».
  - `Res { enabled, library_context_id, timelines, stories }`. `enabled` là trạng thái của `tl.lin` ở **Thư viện**, chỉ dùng cho lựa chọn Độc lập.
  - `timelines: [{ context_id, timeline_id, kind, name, story_id, story_title, scene_count }]`; hai trường Truyện trống khi là Timeline độc lập. `scene_count` đếm mọi cảnh đang dùng, gồm cảnh có `timeline_id` trống của Truyện và cảnh đã viết; bỏ cảnh ở Lưu trữ và cảnh `cut`. Timeline không có cảnh vẫn có dòng, số 0.
  - `stories: [{ story_id, context_id, title }]`: mọi Truyện đang dùng, để hộp tạo chọn được mà không hỏi từng Truyện.
  - Chỉ nhánh chính; bỏ Truyện ở Lưu trữ hoặc vắng mặt. Timeline độc lập trước, rồi theo tên Truyện (`fold_accents` của N5, chữ thường), Truyện trống tên xếp cuối, rồi ID.
  - Đọc trong **một** giao dịch, số câu lệnh SQL không tăng theo số Truyện.
- **Lệnh tạo** `tl_timeline_create` (đã có trong danh mục từ 24/12) gọi `create_timeline`: `Req { op_id, context_id, name }`, `Res { timeline }`. Độc lập thì `context_id` là của Thư viện; `library_context_id` trống thì lựa chọn độc lập mờ, như nút tạo bản thảo ở Thư viện.
- **Truyện đã có Timeline:** `create_timeline` trả dòng cũ và bỏ tên vừa gõ. Giao diện so `timeline_id` trả về với `op_id`: khác thì tô dòng có sẵn và hiện câu «Đã có Timeline» của [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), không báo «Đã tạo».
- **Tên trống:** lõi trả chuỗi rỗng; danh sách và ô Truyện hiện `library.story.untitled`. Cột chủ lấy `story_title` của chính dòng đó, không tra trong `stories`.
- **Hộp tạo chờ kết quả:** `oncreate` đổi sang bất đồng bộ; đang gửi thì nút Tạo mờ, xong mới đóng hộp.
- **Gửi lại vì hết hạn chờ** dùng cùng `op_id` (MHT-06). Tạo xong thì đọc lại danh sách; đóng hộp rồi mở lại là `op_id` mới.
- **Lỗi** khi tạo: hộp ở lại, giữ tên đã gõ. Truyện tắt Timeline riêng thì lõi trả `module.off`, hiện `loi.module.off` trong hộp.
- **Timeline tắt ở Thư viện:** danh sách vẫn hiện, nút tạo vẫn bấm được; trong hộp, lựa chọn «Độc lập» mờ kèm câu `loi.module.off`. Lõi xét từng phạm vi: Truyện có thể bật khi Thư viện tắt. Màn thật nhận việc này qua prop riêng; trạng thái `state=off` của bản mẫu giữ như P-B71 (ẩn mọi nút). Kho chỉ đọc: xem được, nút tạo mờ.
- **«Mở Timeline»** trong app thật chỉ tô dòng (`onopentimeline` trả `false`), tới khi có tab Timeline thật; không dựa vào `findFeatureView`, vì bản dev có tab mẫu trùng ID. Bản mẫu nay mở màn của [P-B70](P-B70-tab-timeline-va-cot-arc.md): không nối app thật sang màn mẫu đó. Chưa có lệnh xóa Timeline, nên thông báo tạo **không** có Hoàn tác (ghi Chỗ lệch).
- **Bản mẫu còn xem được** với ID `timelines-sample`; ca của P-B71 và P-B70 chỉ đổi đường dẫn.
- Màn lấy lệnh qua ngữ cảnh `appCommands()` của [P-B97](P-B97-xuat-markdown-that.md) nếu phiếu đó đã gộp; chưa có thì phiếu này tạo đúng như Hợp đồng ở đó, bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: 500 Truyện, 1.000 Timeline; cửa sổ từ 840 px; Telex, VNI; MHT-02, MHT-05, MHT-06.
- Ngoài miền: đổi tên, xóa Timeline; tab Timeline, Arc; Timeline của nhánh phụ; tìm và lọc trong danh sách.

## Tiến độ

- [x] Ca dùng đọc, hai lệnh và bộ thử adapter
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Nối danh sách và hộp tạo
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; mở lại kho vẫn còn.
- [x] 500 Truyện: một lượt gọi lệnh khi mở màn; số câu lệnh SQL như khi có 5 Truyện (được bật tính năng `trace` của `rusqlite` cho bộ thử để đếm).
- [x] Số cảnh đúng khi có cảnh ở Lưu trữ; Truyện ở Lưu trữ không có trong cả hai danh sách.
- [x] Hết hạn chờ rồi gửi lại: một Timeline. Lưu lỗi: hộp còn tên đã gõ.
- [x] Timeline tắt ở Thư viện mà Truyện bật, và ngược lại; kho chỉ đọc; kho chưa có Truyện; `library_context_id` trống.
- [x] Enter khi đang ghép Telex không gửi hộp.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [x] Các lệnh kiểm ở `AGENTS.md`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py`, `pnpm` (lint, check, build), Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** tạo một Timeline trên app Windows, đóng app rồi mở lại. Cần kho tạo sau khi [P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md) gộp: kho mới hiện nay tắt Timeline và app chưa có chỗ bật. (chờ người kiểm)

## Không làm

Cột cảnh ở Soạn thảo ([P-B48](P-B48-noi-timeline-canh.md)); số cảnh theo Chương; thẻ Timeline ở trang Truyện.

## Bàn giao

- **Đã đọc 12/12 mục bước + 13/13 mục phiếu**, ma-rust và ma-ts mỗi bước 1/1. Đọc thêm A25 §3, phiên bản trong README thiết kế, mẫu nợ hình và phieu-viec.md để đối chiếu và bàn giao. Tra SO_HUU, danh mục, DDL, #830 cho phạm vi và hợp đồng. Xem storage/mod.rs để xác minh giao dịch, scene.rs và thử M3 để dựng Lưu trữ, LibraryGroups.svelte và cầu mẫu để kiểm tab và giữ lệnh.
- **Đã xong** ở 8d6e16e0. Thư viện đọc một lượt, tô dòng sau khi tạo hoặc gặp Timeline có sẵn. Lỗi ghi giữ tên, gửi lại cùng ý định dùng lại mã thao tác. Màn mẫu ở `#/p/timelines-sample`.
- **Kiểm** đạt 5 ca Rust P-E01, 7 ca Playwright mới và các ca hồi quy liên quan. Đã đo SQL ở 5 và 500 Truyện, kiểm 1.000 dòng ở 840 px. Đạt fmt, clippy, hai bộ kiểm đặc tả, mọi check_*.py, Node, pnpm check, lint, format:check và build. Chạy cargo test trực tiếp vì quick_check giới hạn 900 giây. Kết quả toàn bộ và CI xem [PR #954](https://github.com/nguyenvanhoang0/Lilikan/pull/954).
- **Chỗ lệch bản sao** A25 §3 `1798123671-83e7`. Giữ khung P-B71, Truyện dùng dropdown theo quy tắc trên ba mục. Tạo thật thiếu Hoàn tác vì chưa có lệnh xóa. Mở chỉ tô dòng đến khi nối tab thật. [Ảnh Chromium](../../app/tests/screenshots/P-E01) · [Nợ hình](../phat-trien/no-hinh/P-E01.md).
- **Còn mở** Người kiểm Windows sau P-C24, đối chiếu hình và phiếu nối tab Timeline, Arc.
- **Tiêu hao** hạn mức 5 giờ không hiển thị trước → sau, 1 phiên, không có số đo đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án** Khi thiếu ngữ cảnh Thư viện, có cần câu riêng cho Độc lập? Hiện mờ lựa chọn và dùng câu tính năng tắt. Lỗi đọc trong tab dùng Thử lại tại chỗ vì tab không có đích quay lại.

**TL đóng phiếu 28/12.** Vòng 1 chỉ bị trả vì Tauri Windows: hai lượt đầu đỏ `b17`, `b33`; lượt ba trên cùng commit đạt 8/8, chủ dự án đồng ý gộp 09:15. Để phiếu sau:
- Tạo xong mà lượt đọc lại lỗi thì hộp vẫn mời Tạo lần nữa, Hủy thì danh sách cũ (`Timelines.svelte`). Phiếu nối tab Timeline sửa: giữ ID đã trả, chỉ thử đọc lại.
- Ca thử thứ tự danh sách khi lẫn Timeline độc lập và của Truyện.
