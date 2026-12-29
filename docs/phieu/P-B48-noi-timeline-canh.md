# P-B48 · Nối Timeline: cảnh ở nơi đang viết

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-E01](P-E01-danh-sach-timeline-that.md) (danh sách ở Thư viện); phiếu nối tab Timeline và Arc (dự kiến, sau [P-B70](P-B70-tab-timeline-va-cot-arc.md), [P-M49](P-M49-luu-tru-arc.md)).
- **Bản sửa của** Không có. Số phiếu đã giữ chỗ từ kế hoạch đợt 3; phạm vi là phần của [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), tách phần Arc. Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật. Sửa 25/12 (TL) theo mô phỏng #815, chủ dự án đồng ý 08:26: tách danh sách Timeline sang P-E01; kiểu có trạng thái «mất», Chương và editor đến cột qua ngữ cảnh, giữ bản mẫu với ID khác, thêm tệp vào Phạm vi. Sửa 25/12 (TL) theo mô phỏng #889, chủ dự án đồng ý 21:22: thêm mục đọc của P-M72, nguồn tên Quyển, cảnh nhiều phần, lùi biên qua đoạn trống. TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539).

- **Làn** B · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #889 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) (khung Soạn thảo), [P-M72](P-M72-canh-cua-chuong-va-canh-tu-vung-chon.md) (lõi) đã gộp #842; [P-B43](P-B43-lenh-tauri-timeline.md), [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md) đã gộp; **Mở khóa** phiếu nối tab Timeline và Arc (dự kiến)

## Mục lục đọc

**15 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B48`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 1–120 | 1–120 | 341 |
| 2 | `src-tauri/src/timeline.rs` | dòng 1–60 | 1–60 | 142 |
| 3 | `app/src/lib/features/scene-forms/ScenePanel.svelte` | dòng 18–72 | 18–72 | 218 |
| 4 | `app/src/lib/features/scene-forms/SceneFromTextSample.svelte` | dòng 1–140 | 1–140 | 441 |
| 5 | `app/src/lib/features/scene-forms/passage-editor.ts` | dòng 1–96 | 1–96 | 353 |
| 6 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 28–70 | 28–70 | 194 |
| 7 | `docs/phieu/P-B71-canh-o-noi-viet-va-timeline-doc-lap.md` | dòng 40–51 | 40–51 | 590 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 285–375 | 285–375 | 296 |
| 9 | `app/src/lib/features/scene-forms/scenes.ts` | dòng 16–45 | 16–45 | 123 |
| 10 | `app/src/lib/features/scene-forms/ScenePanel.svelte` | dòng 72–170 | 72–170 | 204 |
| 11 | `app/src/lib/shell/registry.ts` | dòng 9–29 | 9–29 | 119 |
| 12 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 21–36 | 21–36 | 66 |
| 13 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 37–215 | 37–215 | 753 |
| 14 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 434–444 | 434–444 | 55 |
| 15 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 312–348 | 312–348 | 115 |

TL thêm mục đọc của P-B95 khi phiếu đó gộp.


## Mục tiêu

Trong app thật, tác giả viết Chương 12, mở cột Timeline ở ray công cụ, thấy các cảnh của Chương. Bôi hai đoạn, bấm «Tạo cảnh từ vùng chọn…», Tạo: chữ vừa gõ được lưu trước, cảnh hiện trong cột, bấm vào thì tô đúng hai đoạn. Hoàn tác thì cảnh mất.

## Phạm vi sửa

`app/src/lib/features/scene-forms/` (`register.ts` cho `scene-panel`; nguồn thật), `features/tool-rail/` (nhận danh sách qua props), khung Soạn thảo của P-B95 (gắn `ToolRail` và thanh nổi), `app/src/lib/text/` (hàm đổi offset), `app/src/lib/bridge/`, `app/tests/`; `crates/lilikan-core/src/modules/m04_tl/commands.rs` (được tách tệp con, tệp đã 630 dòng), `src-tauri/src/timeline.rs`, `src-tauri/src/main.rs`, bộ thử adapter (hai lệnh mới, chỉ chuyển Req sang ca dùng) và kiểu TS sinh lại. `register.ts` ở thư mục này đã có mục `timelines` của P-E01: thêm mục `scene-panel` (`place: "tool"`) vào cùng mảng, giữ mục cũ. Không đổi ca dùng.

## Hợp đồng

- **Hai lệnh mới** (đã có trong danh mục từ 24/12): `tl_chapter_scenes_get`, `tl_scene_create_from_text`, gọi lõi của P-M72. Lệnh khác dùng của P-B43.
- **Chương và editor đến cột** qua một ngữ cảnh Svelte do Soạn thảo cung cấp ở `app/src/lib/workspace/`: Chương của khung có focus gần nhất, editor đọc, hàm lưu. Không thêm trường vào `FeatureViewProps`. Màn không có ngữ cảnh thì ném lỗi rõ tên hàm.
- **Kiểu cảnh** của P-B71 dùng `passage: null` cho cảnh dự kiến, nên thêm trạng thái thứ ba «mất» cho cảnh có phần bản văn mà neo mất. Tên loại cảnh lấy từ `scene_types` của lệnh. Cảnh có nhiều phần trong cùng Chương: mỗi phần một dòng vị trí, phần nào mất neo thì dòng đó báo «Cần gắn lại».
- **Bản mẫu còn giữ** với ID `scene-panel-sample`; ca của P-B71 chỉ đổi đường dẫn. Ca ở `tool-rail.spec.js` đang dựng danh sách màn giả đổi theo props mới.
- **Ray công cụ thật** chỉ có công cụ ở `register.ts` (`realFeatureViews("tool")`), nay là cột Timeline; không có công cụ nào thì không vẽ ray. Bảng Ghi chú mẫu không vào app thật. `ToolRail` nhận danh sách qua props.
- **Cột** theo Chương của khung đang có focus gần nhất; bản thảo độc lập và Truyện chưa có Chương theo câu của P-B71; bản thảo nằm **trong** Truyện hiện «Bản thảo này chưa thuộc Chương nào nên chưa có cảnh.», không có «+ Cảnh dự kiến». Lõi trả `notfound.*` cho Chương của khung (Chương hay Quyển vừa vào Lưu trữ) thì cột ghi «Chương này đang ở Lưu trữ nên không xem được cảnh.», không có nút ghi, không hiện lỗi chung. ‹ › đổi Chương trong cột, không mở Doc; bấm cảnh của Chương chưa mở thì mở Chương đó rồi tô.
- **Số đoạn** tính từ ID đoạn ở `first_paragraph`, `last_paragraph` trên editor đang mở; Chương chưa mở thì tính trên nội dung đọc bằng `ed_doc_open` chỉ đọc. Vị trí mất: dòng «Cần gắn lại», không bấm được.
- **Cảnh dự kiến** trong cột là của cả Quyển, xếp cuối dưới một dòng nhỏ «Dự kiến của <Quyển>» («Chưa phân bổ» khi ngoài Quyển). Tên Quyển lấy từ dữ liệu Truyện mà Soạn thảo đang giữ, vì lệnh không trả. «+ Cảnh dự kiến» gọi `tl_scene_create` vào nhóm đó.
- **Tạo từ vùng chọn:** chốt bộ gõ → tính vùng (ID đoạn và offset của **cả hai** biên; cả hai biên bám đoạn **có chữ** đầu tiên và cuối cùng trong vùng, như `readSelection`; biên cuối ở đầu một đoạn, hoặc chỉ chạm khoảng trắng của đoạn đó, thì lùi về cuối đoạn có chữ ngay trước, qua cả các đoạn trống, để sửa hay xóa đoạn kế không làm cảnh mất chỗ) → `session.flush()` → gửi với `revision_id` vừa lưu. Lượt lưu này mang `manual` như `flush()` hiện nay. Lưu lỗi thì hộp ở lại, không gọi lệnh. `conflict.stale` thì lưu và gửi lại một lần với cùng `op_id`. Offset đổi từ UTF-16 sang Unicode scalar bằng hàm dùng chung, có ca emoji. Loại cảnh theo luật của P-B71. Khung chỉ đọc thì thanh nổi không hiện lệnh này.
- **Hoàn tác** ở thông báo gọi `tl_scene_archive`. Đọc lại cột sau mỗi lượt ghi và sau mỗi lượt lưu có đổi đoạn, không quá một lượt đọc đang chờ.
- Tên Timeline chính lấy tên Truyện qua `t()`.
- Timeline tắt (`enabled = false`): cột vẫn hiện cảnh đã có (`ScenePanel` hiện giấu danh sách ở tình huống `off`, sửa), lệnh ghi mờ, kèm câu `loi.module.off`.

## Miền hỗ trợ

- Trong miền: Chương tới 200 cảnh; Telex, VNI; cột 240–420 px; MHT-06, MHT-12.
- Ngoài miền: tab Timeline, Arc, giờ của cảnh; gắn cảnh dự kiến có sẵn vào đoạn.

## Tiến độ

- [x] Hai lệnh và bộ thử adapter
- [x] Ca đỏ của giao diện trên cầu mẫu
- [x] Ray, cột, thanh nổi trong Soạn thảo
- [x] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [x] Lưu trữ Quyển của Chương đang mở ở khung Phụ: cột đổi sang câu Lưu trữ, không còn nút ghi.
- [x] Ca ở Mục tiêu; đúng thứ tự lưu rồi mới tạo cảnh.
- [x] Lưu lỗi khi tạo cảnh: không cảnh nào, hộp còn tên đã gõ.
- [x] Gửi lại vì hết hạn chờ: một cảnh. `conflict.stale` hai lần liền: hộp ở lại, giữ tên đã gõ, báo lỗi.
- [x] Cảnh mất neo hiện «Cần gắn lại», không hiện «Chưa có văn bản»; loại cảnh tác giả tự đặt hiện đúng tên.
- [x] Đoạn có emoji, chữ có dấu tổ hợp: tô đúng vùng sau khi mở lại Chương.
- [x] Chèn đoạn phía trên rồi lưu: số đoạn trong cột đổi theo.
- [x] Bôi trọn đoạn 2 và 3, biên cuối ở đầu đoạn 4; tạo cảnh, xóa đoạn 4 rồi lưu: cảnh vẫn ở đoạn 2 đến 3. Thử cả khi đoạn 3 trống: cảnh ở đoạn 2.
- [x] Đổi khung focus sang Chương 11 khi cột đang đọc Chương 12: không hiện nhầm cảnh.
- [x] Mỗi lệnh mới có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [x] Timeline tắt; kho chỉ đọc; bản thảo độc lập; Truyện chưa có Chương.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1137 đã duyệt Đạt.
- [ ] **Người kiểm:** bôi chữ và tạo cảnh trên app Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Tab Timeline và cột Arc (phiếu nối sau); danh sách và tạo Timeline ở Thư viện ([P-E01](P-E01-danh-sach-timeline-that.md)); đổi tên, xóa Timeline; Cần gắn lại từ cột.

## Bàn giao

Đã đọc 15/15, thêm các tệp Quyết định TL 29/12 nêu.

**Đã có**
- Hai lệnh, adapter, kiểu TS (phiên 1).
- `workspace/studio-context.ts`: Doc của khung có focus gần nhất, trình soạn, `save()`, `show()`. P-E25, P-E27, P-E29 chỉ thêm một mục `place: "tool"` ở `register.ts` rồi gọi `studioContext()`.
- Ray thật ở `StudioPage`, chỉ có công cụ đã đăng ký. `ChapterScenes.svelte` là cột, `SceneLayer.svelte` là thanh nổi, hộp và phần tô của từng khung; cùng đọc `SceneBook` (nhớ theo Chương).

**Ngoài mục lục, có lý do:** `DocPane`, `StudioPage` (chỗ nối); `studio-tabs` không sửa. Cú bấm vào bài chỉ đọc không đưa focus vào khung, nên `pointerdown` cũng tính là focus gần nhất.

**Chỗ lệch bản sao:** dòng «Dự kiến của …», «Cần gắn lại» không có trong A25, theo phiếu. Ở cửa sổ hẹp, mở cột có thể làm khung thứ hai lùi vào tab con (luật bố cục của P-B63).

**Chạm PR khác:** #1139 ở `StudioPage`; #1081, #1095, #938 ở `bridge/commands.ts`; #1095, #1123, #1125, #938 ở `main.rs`: bên gộp sau lấy main.

**Bộ thử:** 21 ca ở `app/tests/live-scenes.spec.js`; ca Lưu trữ giả lỗi `notfound.archived` của lõi, vì cầu mẫu chưa lưu trữ được Quyển. Ảnh ở `app/tests/screenshots/P-B48/`.

**Câu hỏi cho TL** (không chặn, đã làm theo đề xuất)
1. Ca P-B71 «off hides every Timeline command» trái với phiếu này. Đã sửa kỳ vọng của đúng ca đó: cảnh còn hiện, lệnh ghi mờ.
2. Bản thảo trong Truyện chưa có Chương nào: dùng câu «Truyện chưa có Chương…» kèm nút «+ Cảnh dự kiến».
3. Hết hạn chờ rồi đổi tên và bấm lại: gửi lại lượt cũ trước, xong thì `tl_scene_update` tên mới.
4. Đóng cột thì bỏ tô, vì nút «Bỏ tô» nằm trong cột. Đúng ý không?

**Tiêu hao:** 2 phiên; ngữ cảnh phiên này vượt mốc 150k, không đọc được % hạn mức.

**Đóng phiếu (TL, 29/12):** PR #1137 đã gộp vào `main` qua PR ghép #1185. TL trả lời: đồng ý cả bốn câu (sửa kỳ vọng ca P-B71; câu «Truyện chưa có Chương…»; gửi lại lượt cũ rồi mới đổi tên; đóng cột thì bỏ tô). Ba mục Nên sửa làm ở [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md).
