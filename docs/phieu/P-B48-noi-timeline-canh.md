# P-B48 · Nối Timeline: danh sách Timeline và cảnh ở nơi đang viết

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Soạn thảo; phiếu nối tab Timeline và Arc (dự kiến, sau [P-B70](P-B70-tab-timeline-va-cot-arc.md), [P-M49](P-M49-luu-tru-arc.md)).
- **Bản sửa của** Không có. Số phiếu đã giữ chỗ từ kế hoạch đợt 3; phạm vi là phần của [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), tách phần Arc. Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật.

- **Làn** B · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) (khung Soạn thảo), [P-M72](P-M72-canh-cua-chuong-va-canh-tu-vung-chon.md) (lõi), ba tên lệnh trong danh mục (TL, PR danh mục); [P-B43](P-B43-lenh-tauri-timeline.md), [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md), [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md) đã gộp; **Mở khóa** phiếu nối tab Timeline và Arc (dự kiến)

## Mục lục đọc

**8 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B48`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 1–120 | 1–120 | 346 |
| 2 | `src-tauri/src/timeline.rs` | dòng 1–60 | 1–60 | 146 |
| 3 | `app/src/lib/features/scene-forms/ScenePanel.svelte` | dòng 18–72 | 18–72 | 218 |
| 4 | `app/src/lib/features/scene-forms/TimelineList.svelte` | dòng 12–80 | 12–80 | 265 |
| 5 | `app/src/lib/features/scene-forms/SceneFromTextSample.svelte` | dòng 1–140 | 1–140 | 441 |
| 6 | `app/src/lib/features/scene-forms/passage-editor.ts` | dòng 1–96 | 1–96 | 353 |
| 7 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 28–70 | 28–70 | 194 |
| 8 | `docs/phieu/P-B71-canh-o-noi-viet-va-timeline-doc-lap.md` | dòng 40–51 | 40–51 | 590 |

TL thêm mục đọc của P-B95, P-M72 khi hai phiếu gộp.


## Mục tiêu

Trong app thật, tác giả viết Chương 12, mở cột Timeline ở ray công cụ, thấy các cảnh của Chương. Bôi hai đoạn, bấm «Tạo cảnh từ vùng chọn…», Tạo: chữ vừa gõ được lưu trước, cảnh hiện trong cột, bấm vào thì tô đúng hai đoạn. Hoàn tác thì cảnh mất. Ở Thư viện › Timeline thấy Timeline của Truyện và tạo được Timeline độc lập «Lịch sử vùng sông nước».

## Phạm vi sửa

`app/src/lib/features/scene-forms/` (`register.ts` cho `scene-panel`, `timelines`; nguồn thật), khung Soạn thảo của P-B95 (gắn `ToolRail` và thanh nổi), `app/src/lib/bridge/`, `app/tests/`; `crates/lilikan-core/src/modules/m04_tl/commands.rs` và `src-tauri/src/timeline.rs` (ba lệnh mới, chỉ chuyển Req sang ca dùng). Không đổi ca dùng.

## Hợp đồng

- **Ba lệnh mới** (tên theo danh mục TL thêm): `tl_chapter_scenes_get`, `tl_scene_create_from_text`, `tl_timeline_create`. Hai lệnh đầu gọi P-M72, lệnh ba gọi `create_timeline` của lõi. Lệnh khác dùng của P-B43.
- **Ray công cụ thật** chỉ có công cụ ở `register.ts` (`realFeatureViews("tool")`), nay là cột Timeline; không có công cụ nào thì không vẽ ray. Bảng Ghi chú mẫu không vào app thật. `ToolRail` nhận danh sách qua props.
- **Cột** theo Chương của khung đang có focus gần nhất; bản thảo độc lập và Truyện chưa có Chương theo câu của P-B71. ‹ › đổi Chương trong cột, không mở Doc; bấm cảnh của Chương chưa mở thì mở Chương đó rồi tô.
- **Số đoạn** tính từ `first_paragraph`, `last_paragraph` trên editor đang mở; Chương chưa mở thì tính trên nội dung đọc bằng `ed_doc_open` chỉ đọc. Vị trí mất: dòng «Cần gắn lại», không bấm được.
- **Cảnh dự kiến** trong cột là của cả Quyển, xếp cuối dưới một dòng nhỏ «Dự kiến của <Quyển>» («Chưa phân bổ» khi ngoài Quyển). «+ Cảnh dự kiến» gọi `tl_scene_create` vào nhóm đó.
- **Tạo từ vùng chọn:** chốt bộ gõ → `session.flush()` → gửi với `revision_id` vừa lưu. Lưu lỗi thì hộp ở lại, không gọi lệnh. `conflict.stale` thì lưu và gửi lại một lần với cùng `op_id`. Offset đổi từ UTF-16 sang Unicode scalar bằng hàm dùng chung, có ca emoji. Loại cảnh theo luật của P-B71. Khung chỉ đọc thì thanh nổi không hiện lệnh này.
- **Hoàn tác** ở thông báo gọi `tl_scene_archive`. Đọc lại cột sau mỗi lượt ghi và sau mỗi lượt lưu có đổi đoạn, không quá một lượt đọc đang chờ.
- **Danh sách Timeline** gộp `tl_timeline_list` của ngữ cảnh Thư viện và của từng Truyện trên Kệ, đọc tối đa bốn lượt cùng lúc. Số cảnh chưa có trong lệnh: bỏ dòng số, ghi Chỗ lệch. «Mở Timeline» tô dòng như bản mẫu tới khi có tab Timeline. Hoàn tác tạo Timeline: chưa có lệnh, nên thông báo không có nút Hoàn tác.
- Tên Timeline chính lấy tên Truyện qua `t()`.
- `module.off`: cột và danh sách hiện `loi.module.off`; mục Timeline vẫn có trong Thư viện.

## Miền hỗ trợ

- Trong miền: Chương tới 200 cảnh; 500 Truyện; Telex, VNI; cột 240–420 px; MHT-06, MHT-12.
- Ngoài miền: tab Timeline, Arc, giờ của cảnh; gắn cảnh dự kiến có sẵn vào đoạn.

## Tiến độ

- [ ] Ba lệnh và bộ thử adapter
- [ ] Ca đỏ của giao diện trên cầu mẫu
- [ ] Ray, cột, thanh nổi trong Soạn thảo; danh sách ở Thư viện
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; đúng thứ tự lưu rồi mới tạo cảnh.
- [ ] Lưu lỗi khi tạo cảnh: không cảnh nào, hộp còn tên đã gõ.
- [ ] Gửi lại vì hết hạn chờ: một cảnh.
- [ ] Đoạn có emoji, chữ có dấu tổ hợp: tô đúng vùng sau khi mở lại Chương.
- [ ] Chèn đoạn phía trên rồi lưu: số đoạn trong cột đổi theo.
- [ ] Đổi khung focus sang Chương 11 khi cột đang đọc Chương 12: không hiện nhầm cảnh.
- [ ] Mỗi lệnh mới có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [ ] Timeline tắt; kho chỉ đọc; bản thảo độc lập; Truyện chưa có Chương.
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** bôi chữ và tạo cảnh trên app Windows.

## Không làm

Tab Timeline và cột Arc (phiếu nối sau); đổi tên, xóa Timeline; Cần gắn lại từ cột.

## Bàn giao
