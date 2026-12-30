# P-F14 · Cột công cụ nhớ chỗ, không bóp vùng viết; cột Timeline sửa, xóa được cảnh và nói đang xem Chương nào

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, cột Timeline.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 22:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2210-cot-cong-cu.md), HD-59 đến HD-66. HD-58 (phím trên ray) ở [P-F03](P-F03-don-soan-thao-sau-doi-chieu.md). TL sửa 30/12 theo [đối chiếu mục đích 1:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0115-timeline.md), MD-57, MD-59. TL sửa 30/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 7. TL sửa 30/12 theo mô phỏng [#1326](https://github.com/nguyenvanhoang0/Lilikan/pull/1326). Thêm hàng 12 theo [đối chiếu mục đích 10:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1016-bo-cong-cu.md) (TL 30/12).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1326 đã duyệt 30/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B48](P-B48-noi-timeline-canh.md), [P-E19](P-E19-timeline-va-arc-that.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**12 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F14`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 43–167 | 43–167 | 465 |
| 2 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 383–444 | 383–444 | 157 |
| 3 | `app/src/lib/features/scene-forms/ScenePanel.svelte` | dòng 100–240 | 100–240 | 300 |
| 4 | `app/src/lib/features/scene-forms/ChapterScenes.svelte` | dòng 210–285 | 210–285 | 184 |
| 5 | `docs/thiet-ke/van-ban/T4-Quy-tac-cot-cong-cu.md` | dòng 8–46 | 8–46 | 1.164 |
| 6 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 2183–2196 | 2183–2196 | 202 |
| 7 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 250–270 | 250–270 | 264 |
| 8 | `app/src/lib/features/scene-forms/scenes.ts` | dòng 100–155 | 100–155 | 243 |
| 9 | `app/src/lib/features/scene-forms/ChapterScenes.svelte` | dòng 115–180 | 115–180 | 226 |
| 10 | `app/src/lib/features/timeline/SceneDialog.svelte` | dòng 1–46 | 1–46 | 213 |
| 11 | `app/src/lib/features/timeline/LiveTimeline.svelte` | dòng 92–215 | 92–215 | 413 |
| 12 | `app/src/lib/features/scene-forms/SceneLayer.svelte` | dòng 189–312 | 189–312 | 466 |

## Mục tiêu

Mở cột Timeline cạnh Chương 12, kéo rộng, sang Thư viện rồi quay lại: cột còn mở, đúng bề rộng. Bấm ⋯ của một cảnh để đổi tên hay xóa. Bấm ‹ xem Chương 11 thì cột nói rõ đang xem Chương khác và có nút về. Nay cột đóng, về bề rộng cũ, cảnh lỡ tạo không bỏ được, và dễ thêm nhầm cảnh vào Chương khác.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Rời Soạn thảo rồi quay lại: cột đóng, bề rộng và nút đã ẩn trở về mặc định | giữ trong lần mở app, bảng đang mở nhớ theo tab; lưu theo máy ở [P-E68](P-E68-soan-thao-nho-bo-cuc.md) |
| 2 | Cửa sổ 1.100 px, cột 420 px: vùng viết còn 399 px | vùng viết sắp dưới 560 px thì bảng thành lớp phủ, bản văn không xuống dòng lại; Esc đóng, focus về nút trên ray. Ở 1.100 px mở cột mặc định là lớp phủ (còn 539 px) |
| 3 | Cảnh trong cột không có lệnh | ⋯, chuột phải, Shift+F10: Sửa cảnh…, Xóa cảnh… (hộp và lệnh sẵn có của tab Timeline); **chỉ đổi tên thì tóm tắt và loại còn nguyên** (`tl_scene_update` ghi đè cả ba, mà `sceneItems` đang bỏ tóm tắt: làm hàng 11 trước); «Gắn thời gian…» để [P-E40](P-E40-noi-man-lich.md) |
| 4 | Bấm «Cảnh dự kiến» là có ngay «Cảnh dự kiến 1», không đặt tên được | tên mở sẵn để gõ, Enter hay bấm ra ngoài thì lưu, Esc giữ tên tạm; Hoàn tác ở thông báo luôn bỏ cảnh |
| 5 | Cảnh tạo từ vùng chọn luôn ra loại «Hành động» | loại đang chọn nêu ở hộp Sửa (cùng hộp với tab Timeline nên hiện ở cả hai); hộp tạo cảnh có ô loại, mặc định như nay |
| 6 | Xem Chương khác không có dấu gì | dòng «Đang xem cột Chương N · khung viết vẫn ở Chương M.» và nút «Về chương đang viết»; đầu cột có tên Chương, «n cảnh · n đoạn» |
| 7 | Không biết đoạn nào chưa thuộc cảnh | dòng «Chưa gắn cảnh · đoạn 21–24» đúng chỗ, bấm thì tô các đoạn đó, có «Tạo cảnh từ các đoạn này» khi Chương của cột đang ở khung giữ quyền sửa; dải chỉ gồm đoạn trống thì không hiện |
| 8 | «Thử lại» xong mất focus | focus về đầu bảng |
| 9 | Lề tính hai lần, nút rơi xuống hàng hai ở 280 px | một lề 16 px, đầu cột một hàng |
| 10 | Bấm lại cảnh đang tô không bỏ tô | bấm lại thì bỏ tô; thanh «Đang tô đoạn 2–3 · Hiên nhà» kèm «Bỏ tô» nằm trên danh sách |
| 11 | Cảnh dự kiến trong cột chỉ có tên và «Chưa có văn bản» (`scenes.ts` bỏ tóm tắt lõi đã trả) | hiện tóm tắt dưới tên, tối đa ba dòng, bấm thì mở đủ; có tóm tắt thì thôi câu «Chưa có văn bản» |
| 12 | Truyện tắt Timeline mà nút vẫn nằm ở cột công cụ, bấm vào chỉ có câu «đang tắt» | cột chỉ hiện công cụ đang bật ở nơi đang viết (`StudioPage.svelte` nay đưa mọi bảng đã đăng ký); đổi khung sang Truyện khác thì cột theo; bảng đang mở của công cụ vừa tắt thì đóng lại (MD-137) |

## Phạm vi sửa

`app/src/lib/features/tool-rail/`, `app/src/lib/features/scene-forms/`, `app/src/app/` (`StudioPage`, `DocPane`), `features/timeline/SceneDialog.svelte` và phần gửi của `LiveTimeline.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust, trừ khi thiếu lệnh đọc số đoạn: nêu ở PR.

## Hợp đồng

- **Hình của khối:** giữ danh sách gọn như A25 mục 2, không vẽ khối cao theo số đoạn như A0. TL chốt; [P-T25](P-T25-danh-sach-va-trang-doc.md) sửa A0 theo.
- Lớp phủ tính theo bề rộng vùng khung sau khi trừ cột, so với `LARGE_MIN` (`studio-tabs/layout.ts`), không theo bề rộng cửa sổ; tab hai cột vẫn xếp chồng theo luật cũ trước. `StudioPage` bật lớp phủ qua một prop, màn mẫu của P-B64 giữ như nay.
- Chỗ nhớ của hàng 1 là một sổ trong `features/tool-rail/`, theo khuôn `wiki-browse/live.ts`: khóa theo ID tab, bỏ khi đổi kho.
- **Cho phép** `scene-forms` import thẳng `features/timeline/` ở đúng hai hộp và phần gửi (ngoại lệ RG-06, TL 30/12): dời tệp sẽ đụng P-F27, P-E40.
- «n cảnh» đếm cảnh có bản văn trong Chương, không đếm cảnh dự kiến.
- Nên nhận sau khi #1294 (P-F03) gộp.
- Hàng 7 lấy từ vị trí cảnh sẵn có trong kết quả đọc của cột.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. Chương 500 đoạn, 60 cảnh.
- **Ngoài miền:** cảnh «Chưa phân bổ» trong cột ([P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md)); bảng Ghi chú ([P-G01](P-G01-ghi-chu-gan-doan.md)), bảng Tài liệu; kéo đổi thứ tự cảnh trong cột.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười một hàng đạt; hàng 1, 2, 3, 6, 8, 11 có ca đỏ trước khi sửa.
- [ ] Bộ thử của P-B48, P-B64, P-B71 đạt.
- [ ] **Người kiểm:** xem hình trên Windows ở 1.100 và 1.440 px.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi thứ tự công cụ trên ray.

## Bàn giao

**Dừng ở mốc ngữ cảnh, chưa viết mã.** Đã đọc 12/12 và báo cáo mô phỏng #1326. Không ca nào của Bảng ca đã làm; chưa chạy bộ kiểm mã, chưa thử Playwright.

- **Chỗ cắm từng hàng** (tệp, hàm, bẫy): bình luận bàn giao ở #1425. Thứ tự đề xuất: 11 → 3 → 5, 4 → 6, 8, 9, 10 → 7 → 1, 2 → 12.
- **Đọc ngoài mục lục:** `scene-book.svelte.ts`, `passage-editor.ts`, `live.ts`, `CreateSceneDialog`, `StudioPage` (phần khung và ray), `layout.ts`, `scope-features.ts`, `live-scenes.spec.js`, vì mục lục không có nơi giữ trạng thái và chỗ gắn ray.
- **Môi trường:** `tools/setup_env.sh` dừng ở bước tải Chromium (`cdn.playwright.dev` bị chặn 403), nên chưa tạo `app/dist`. Gói cần Chromium bản 1255, máy chỉ có 1243.

**Câu hỏi cho TL**

1. Hàng 12 ẩn nút khi Timeline tắt, nhưng ca P-B48 «with Timeline off the scenes stay, the column is dim» ở `live-scenes.spec.js` bấm chính nút đó, và Nghiệm thu đòi bộ thử P-B48 đạt. Đề xuất: được đổi ca này theo hàng 12.
2. Hàng 12 ẩn theo `tl.lin` của Truyện hay theo `enabled` của `tl_chapter_scenes_get`, vốn tính ở Quyển? Đề xuất: theo Truyện; Quyển tắt thì giữ cột mờ như nay.
3. Nghiệm thu ghi «Mười một hàng», Bảng ca có mười hai. Đề xuất: mười hai.

**Tiêu hao:** 1 phiên, ngữ cảnh khoảng 254k token, gần hết là đọc.
