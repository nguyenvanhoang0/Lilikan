# P-F26 · Timeline: cảnh đã viết nằm dưới Chương của nó, bấm Chương hay cảnh thì mở đúng chỗ

- **Tạo lúc** 2026-12-30 01:55 (UTC+07:00)
- **Ảnh hưởng đến** Timeline của Truyện.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 1:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0115-timeline.md), MD-56 (đỏ), MD-60. TL sửa 30/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 2 đến 4. TL sửa 30/12 theo [đối chiếu giao diện 11:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1111-timeline.md). TL sửa 30/12 theo mô phỏng [#1394](https://github.com/nguyenvanhoang0/Lilikan/pull/1394).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Mô phỏng** #1394 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E65](P-E65-lenh-danh-sach-canh-theo-thu-tu-ke.md) đã gộp #1334); **Mở khóa** [P-F29](P-F29-ho-so-nhac-toi-o-chuong-nao.md), [P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md)

## Mục lục đọc

**9 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F26`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/view.rs` | dòng 60–200 | 60–200 | 532 |
| 2 | `app/src/lib/features/timeline/TimelineTab.svelte` | dòng 330–470 | 330–470 | 269 |
| 3 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 90–200 | 90–200 | 386 |
| 4 | `app/src/lib/features/timeline/book.ts` | dòng 1–120 | 1–120 | 425 |
| 5 | `app/src/lib/bridge/sample-timelines.ts` | dòng 204–271 | 204–271 | 221 |
| 6 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 8–60 | 8–60 | 267 |
| 7 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 236–260 | 236–260 | 91 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/commands/narrative_list.rs` | dòng 26–120 | 26–120 | 422 |
| 9 | `app/src/lib/features/timeline/live.ts` | dòng 40–110 | 40–110 | 239 |

## Mục tiêu

Tác giả đánh dấu 40 cảnh ở 25 Chương rồi mở Timeline: mỗi cảnh nằm dưới Chương của nó, đúng thứ tự đoạn. Bấm một cảnh thì mở Chương và tô đúng đoạn; Quay lại thì về đúng chỗ cuộn. Nay cả 40 cảnh mang nhãn «Dự kiến», dồn xuống cuối Quyển theo thứ tự tạo, và bấm Chương không mở gì.

## Bất biến

1. Cảnh có phần bản văn thì không bao giờ ở nhóm dự kiến, và không biến mất khỏi Timeline, trừ cảnh của Chương đang ở Lưu trữ; lấy Chương lại thì cảnh hiện lại.
2. Một cảnh hiện đúng một lần.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Quyển có hai cảnh dự kiến, ba cảnh đã viết ở hai Chương | hai cảnh ở nhóm dự kiến cuối Quyển; ba cảnh dưới Chương, có số «12.1» |
| 3 | Xóa đoạn của một cảnh (mất neo) | cảnh ở cuối Chương, ghi «Cần gắn lại» |
| 4 | Cảnh dự kiến vừa được gắn bản văn | chuyển từ nhóm dự kiến lên Chương, giữ tên, tóm tắt, Arc |
| 5 | Bấm tên Chương; bấm cảnh đã viết; bấm cảnh dự kiến | mở Chương; mở Chương, tô đoạn; mở hộp Sửa như nay |
| 6 | Mở từ Timeline rồi quay lại | đúng chỗ cuộn, đúng Arc đang chọn |
| 7 | Chương chưa chia cảnh; Truyện chưa có cảnh dự kiến nhưng có cảnh đã viết | Chương trơn; không hiện câu «Timeline này chưa có cảnh.» |
| 8 | 3.000 Chương, 10.000 cảnh | mở và cuộn không giật thấy rõ; ghi số đo |
| 8b | Tắt Timeline của Truyện | mọi cảnh vẫn hiện như trước, chỉ mờ lệnh ghi |
| 8c | Sửa tên một cảnh đã viết | tóm tắt, loại, Arc còn nguyên (`tl_scene_update` ghi đè cả ba trường) |
| 8d | Hộp «Dùng ở…» của Ý tưởng | chọn được cả cảnh đã viết («12.1 · Gặp ông lái đò»), rồi tới cảnh dự kiến |
| 9 | Chỉ bằng bàn phím; kho chỉ đọc | Enter mở; vẫn mở được để đọc |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/view.rs` và bộ thử (một điều kiện lọc); `app/src/lib/features/timeline/`, `app/src/lib/features/ideas/use-targets.ts` (đọc `tl_narrative_list`), `app/src/lib/bridge/` (cầu mẫu cho giống lõi), `app/src/app/` (mở Chương kèm đoạn), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; mô tả `tl_view_get` ở `lenh_nen_v0.toml` (phiếu cho phép); tệp sinh. Không migration, không đổi mã `planned` trong kho. Thêm `app/src/lib/shell/registry.ts`.

## Hợp đồng

- **Hai phần đi cùng một PR:** lõi loại cảnh đã có bản văn khỏi `read_planned` theo đúng điều kiện `read_unwritten` đang dùng cho cột; màn đọc cảnh theo Chương bằng `tl_narrative_list` của [P-E65](P-E65-lenh-danh-sach-canh-theo-thu-tu-ke.md). Chỉ làm phần lõi thì cảnh đã viết biến mất hẳn.
- Cầu mẫu của `tl_chapter_scenes_get` trả cảnh theo thứ tự tạo, không theo đoạn như lõi: sửa cùng lúc (câu 2 của #1334).
- Cầu mẫu nay **giấu** cảnh đã viết nên bộ thử không bắt được lỗi này: sửa cho giống lõi, thêm ca chung cho cả hai.
- ⋯ của cảnh đã viết có Sửa và Xóa như nay. Vị trí đoạn lấy lúc bấm, qua `tl_chapter_scenes_get`.
- Tô đoạn dùng lại cách của cột Timeline; mở Chương qua cổng rời màn như mọi nơi khác.
- Bấm ô ở Bản đồ Chương bằng chuột: tô nền dòng Chương vừa tới, giữ tới lần bấm hay cuộn kế (HD-173).
- Timeline độc lập (không thuộc Truyện) tiếp tục đọc `tl_view_get`: `tl_narrative_list` chỉ nhận Truyện.
- Mở Chương kèm đoạn: thêm một prop tùy chọn ở `FeatureViewProps` (`app/src/lib/shell/registry.ts`).
- Quyết định TL 30/12 (#1424): số cảnh theo luật của P-E65. Chương ngoại truyện ghi «Ngoại truyện 1.1», không trùng «1.1» của Chương 1; Chương không có số thì ghi kèm tên Chương. Áp cho cả hộp «Dùng ở…».
- Quyết định TL 30/12 (#1424): bấm cảnh «Cần gắn lại» thì mở Chương, không tô đoạn nào, kèm câu «Cảnh này chưa gắn với đoạn nào».

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** kéo thả; kiểu xem Ngang; xếp lại cảnh dự kiến ([P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 5 đỏ trước khi sửa, ca 2 ở cả lõi và màn.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1424 đã duyệt Đạt).
- [ ] Bộ thử của P-B70, P-E19, P-M72 đạt; chỉ đổi kỳ vọng ở ca nói cảnh đã viết nằm ở nhóm dự kiến, kể tên ở Bàn giao.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1424 đã duyệt Đạt).
- [ ] **Người kiểm:** đánh dấu cảnh ở ba Chương trên Windows rồi mở Timeline.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1424 đã duyệt Đạt.

## Không làm

Gắn đoạn vào cảnh dự kiến có sẵn (chờ chủ dự án).

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm `m04_tl/reader.rs` (luật xếp cảnh), `scene-forms/` (cách tô đoạn), `App.svelte`, `StudioPage.svelte`, `page-scroll.ts` (đường quay lại), vì phiếu nối vào đó.
- **Đã xong:** cảnh có bản văn nằm dưới Chương với số «12.1», nhóm dự kiến chỉ còn cảnh chưa có bản văn; bấm Chương, cảnh thì mở và tô đúng đoạn. Quay lại bằng «← Timeline» hay phím Lùi đều về đúng chỗ cuộn, Arc đang chọn. Hai Quyết định TL ở #1424 đã làm.
- **Cách làm:** chỗ đang xem ghi vào tham số địa chỉ của Timeline trước khi đi. Cột Cảnh đang đóng thì bấm hay gõ vào bài là bỏ tô, vì nút «Bỏ tô» nằm ở cột.
- **Kiểm:** ca đỏ trên mã cũ ở lõi (5), cầu mẫu (1), màn (14); bộ kiểm đầy đủ ở thân PR. Đo ở bản dev, 3.000 Chương và 10.000 cảnh: mở 3,3–4,0 giây, khung cuộn trung vị 17–22 ms, p95 22–42 ms.
- **Kỳ vọng đã đổi:** `chapter_scenes_follow_paragraphs_across_reopen` (P-M72). `archiving_the_chapter_…` (P-E33, `src-tauri`): cảnh của Chương ở Lưu trữ thôi rơi xuống Chưa phân bổ, theo Bất biến 1. Ca P-E19 «a story without a timeline…» giữ kỳ vọng, chỉ thêm dữ liệu giả cho `tlNarrativeList`.
- **Chỗ lệch bản sao:** A25 không vẽ số cảnh, nhãn «Cần gắn lại», «← Timeline». Nợ hình: [P-F26](../phat-trien/no-hinh/P-F26.md).
- **Còn mở:** ô Người kiểm trên Windows. Dòng Chương ngoại truyện vẫn ghi «Chương 1» tới khi P-F13 gộp; số cảnh đã ghi đúng loại. `read_unwritten` còn lọc lặp điều kiện mới của `read_planned`, để nguyên vì ngoài Phạm vi.
- **Tiêu hao:** một phiên; không đo được % hạn mức.

**Câu hỏi cho TL:** cảnh có bản văn ở Doc không thuộc Chương nào (ví dụ Doc bản dịch) hiện ở nhóm dự kiến theo ca thử của P-E65, trái Bất biến 1. App chưa có đường tạo ra ca này. Đã giữ theo P-E65 để cảnh không biến mất; có cần nhãn riêng không?

**Đóng phiếu (TL, 30/12):** PR #1424 đã gộp vào `main` qua PR ghép #1478. Cảnh có bản văn ở Doc không thuộc Chương nào giữ ở nhóm dự kiến, không cần nhãn riêng. Ba mục Nên sửa sang P-F71.
