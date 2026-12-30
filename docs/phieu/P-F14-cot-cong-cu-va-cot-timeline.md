# P-F14 · Cột công cụ nhớ chỗ, không bóp vùng viết; cột Timeline sửa, xóa được cảnh và nói đang xem Chương nào

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, cột Timeline.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 22:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2210-cot-cong-cu.md), HD-59 đến HD-66. HD-58 (phím trên ray) ở [P-F03](P-F03-don-soan-thao-sau-doi-chieu.md). TL sửa 30/12 theo [đối chiếu mục đích 1:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0115-timeline.md), MD-57, MD-59. TL sửa 30/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 7. TL sửa 30/12 theo mô phỏng [#1326](https://github.com/nguyenvanhoang0/Lilikan/pull/1326). Thêm hàng 12 theo [đối chiếu mục đích 10:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1016-bo-cong-cu.md) (TL 30/12).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1326 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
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

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hai hàng đạt (TL sửa số hàng 30/12 trên #1425); hàng 1, 2, 3, 6, 8, 11 có ca đỏ trước khi sửa.
- [ ] Bộ thử của P-B48, P-B64, P-B71 đạt.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1425 đã duyệt Đạt).
- [ ] **Người kiểm:** xem hình trên Windows ở 1.100 và 1.440 px.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1425 đã duyệt Đạt.

## Không làm

Đổi thứ tự công cụ trên ray.

## Bàn giao

Cả mười hai hàng đã làm. Đã đọc 12/12. Ca của từng hàng ở `app/tests/tool-column.spec.js`, số đầu tên ca là số hàng; bảng ca đỏ ở thân PR #1425.

**Điều cần biết khi duyệt**

- Lượt sửa, xóa của tab Timeline tách thành `sceneWriter` ở `LiveTimeline.svelte`, cột dùng chung. Để trong tệp đó, không tách tệp mới, vì mục lục của P-F27 trỏ dòng 90–307 của nó. Số dòng ấy nay đã lệch nội dung: TL cập nhật P-F27.
- Tab Timeline trước đây coi «chỉ đổi loại» là không đổi gì. Đã sửa cùng ô loại.
- Bấm cảnh của Chương đang mở ở tab khác: cột đi theo sang tab đó, nếu không thì mất chỗ bỏ tô.
- Truyện chưa có Timeline thì kho chưa có danh mục loại; hộp tạo cảnh hiện sáu loại có sẵn.
- Ca P-B48 «a planned scene goes under the volume line…» thêm một phím Esc, vì tên nay mở sẵn (hàng 4). Ca «with Timeline off…» giữ nguyên: bản mẫu `?timeline=off` chỉ tắt ở kết quả đọc cảnh, đúng trường hợp Quyển tắt riêng.

**Sửa sau vòng 1.** Ca tái hiện đỏ trước khi sửa, xanh sau khi sửa:

- Ray và cột nằm đè đứng trên vùng viết nhưng dưới thẻ việc nền: `playwright test tool-column.spec.js -g "export card"`, 900 và 1.100 px, cột đóng và mở, 4/4 đỏ.
- `idea-capture-live.spec.js` thôi bấm mở cột lần hai, vì cột nhớ theo tab (hàng 1).
- Ca «5 the Timeline tab…» chập chờn do ca thử, không do menu: Soạn thảo còn lưu rồi mới rời, nút ⋯ cùng tên ở cột cũ bị bấm trúng. Ca nay chờ Soạn thảo rời hẳn.

**Ngoài phạm vi:** `timeline/TimelineTab.svelte` và `timeline/live.ts` (đưa danh mục loại vào hộp, kiểu của phần gửi); `bridge/sample-timelines.ts` (kho mẫu trả danh mục loại như lõi).

**Chỗ lệch bản sao**

- Đầu cột: A0 để tên Chương và số cảnh giữa ‹ ›. Mã để tên, số cảnh, số đoạn ở dòng dưới, vì hàng 9 đòi nút «Cảnh dự kiến» cùng hàng ở 280 px.
- Thanh «Đang tô…» đứng trên danh sách (hàng 10), A0 để dưới.
- Không có nút + giữa hai khối, chú giải màu, chiều cao theo số đoạn (Hợp đồng).

**Câu hỏi cho TL**

1. Bôi chữ rồi bấm Esc không tắt được thanh nổi: ProseMirror đánh dấu mọi phím Esc nên `SelectionLayer` bỏ qua. Lỗi có sẵn, ngoài phạm vi. Mở phiếu riêng?
2. Khi cột nằm đè, Esc trong vùng viết đóng cột kể cả lúc đang bôi chữ. Giữ như vậy không?

**Còn mở:** Người kiểm xem hình trên Windows; nợ hình ở `docs/phat-trien/no-hinh/P-F14.md`.

**Tiêu hao:** 3 phiên. Phiên hai vượt mốc 150k token, làm tiếp vì phần đọc đã xong; không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1425 đã gộp vào `main` qua PR ghép #1543. Ba câu ở Bàn giao đã trả lời ở PR.
