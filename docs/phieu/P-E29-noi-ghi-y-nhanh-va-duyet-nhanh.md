# P-E29 · Ghi ý nhanh và bảng Ý tưởng cạnh bản văn trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, trang Ý tưởng.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 2. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa tiếp theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 8, 9, 13. [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0930.md), mục 4. TL sửa theo mô phỏng [#1161](https://github.com/nguyenvanhoang0/Lilikan/pull/1161) 29/12. Chủ dự án chốt 29/12 16:04: gắn sẵn vào Chương đang viết. TL sửa theo mô phỏng [#1207](https://github.com/nguyenvanhoang0/Lilikan/pull/1207) 29/12.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1207 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md), [P-B46](P-B46-noi-trang-y-tuong.md) đã gộp) ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp #1042) ([P-B48](P-B48-noi-timeline-canh.md) đã gộp #1137) ([P-E60](P-E60-cong-dong-chung-cho-moi-man.md) đã gộp #1235) ([P-A88](P-A88-loc-y-theo-dich.md) đã gộp #1237); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E29`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 79–95 | 79–95 | 527 |
| 2 | `app/src/lib/features/idea-capture/IdeaPanel.svelte` | dòng 25–52 | 25–52 | 88 |
| 3 | `app/src/lib/features/idea-capture/IdeaQuickSample.svelte` | dòng 20–125 | 20–125 | 393 |
| 4 | `docs/phieu/P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md` | dòng 44–56 | 44–56 | 384 |
| 5 | `app/src/lib/features/idea-capture/QuickIdea.svelte` | dòng 1–67 | 1–67 | 269 |
| 6 | `app/src/lib/features/idea-capture/ideas.ts` | dòng 1–79 | 1–79 | 354 |
| 7 | `app/src/lib/workspace/studio-context.ts` | dòng 1–45 | 1–45 | 340 |
| 8 | `app/src/lib/features/ideas/AttachDialog.svelte` | dòng 17–103 | 17–103 | 370 |
| 9 | `docs/phieu/P-E60-cong-dong-chung-cho-moi-man.md` | dòng 60–90 | 60–90 | 675 |

## Mục tiêu

Đang viết Chương 12, tác giả bấm phím tắt, ghi nhanh «Ông Sáu còn giữ một lá thư nữa», con trỏ về đúng chỗ đang gõ. Cột Ý tưởng cạnh bản văn, đang lọc «Gắn với bản thảo này», có ngay ý đó.

## Phạm vi sửa

`app/src/lib/features/idea-capture/` (ô ghi ý, bảng), `app/src/lib/features/ideas/` (hộp gắn nhận đích chọn sẵn; `?id=` khi P-E61 chưa gộp), `app/src/lib/features/command-palette/` (một dòng ở bảng nối lệnh), `app/src/app/StudioPage.svelte`, `DocPane.svelte` hoặc ngữ cảnh của P-B48 (ô ở con trỏ, phím tắt), chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/idea-capture.spec.js`, `ideas-live.spec.js`. Không sửa lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md); bản mẫu đổi ID có đuôi `-sample`, giữ bộ thử trên dữ liệu mẫu. Giữ cách hiện; các hàm ghi đổi sang chờ lõi trả lời, hộp ở lại khi lỗi. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- **Ghi ý:** `idea_create` xong mới `idea_use_attach`, mỗi lệnh một `op_id` riêng. Ý đã ghi mà gắn lỗi thì nói «Đã ghi ý, chưa gắn được» và chỉ thử lại phần gắn. Hết hạn chờ mà chữ đã sửa: gửi lại **chữ cũ** với `op_id` cũ, xong thì `idea_get` lấy mốc rồi `idea_update` sang chữ mới. Lượt đang gửi giữ đích lúc bấm lưu.
- **Gắn vào Chương đang viết:** ô ghi ý và đầu bảng có dòng «Gắn vào Chương 12» với loại «Tham khảo», **bật sẵn**, bỏ được trước khi lưu (chủ dự án chốt 29/12 16:04, thay luật «ý ghi ở đầu bảng không tự gắn» của P-B69). Bản thảo không thuộc Truyện cũng gắn vào chính bản thảo đó. Bỏ dòng gắn thì ý vẫn thuộc Truyện đang mở (bản thảo độc lập thì thuộc Thư viện), chỉ không có nơi dùng. Chữ nhớ từ Chương 12 mà mở lại ô ở Chương 13 thì gắn vào Chương 13. Khung có focus chỉ đọc: ô neo ở con trỏ khung đang sửa, dòng gắn theo Doc của khung đó.
- **Từ duyệt P-E60, P-A88 (TL 30/12):** Ctrl+N trong Soạn thảo hỏi các màn đang có chữ chưa lưu **trước** khi khép phiên viết (`newDraft`); tác giả chọn ở lại thì focus về đúng ô của khung bên, không về vùng viết. Lọc theo loại dùng ở một Chương thì danh sách thẻ co theo: đúng ý.
- **Đóng ô:** giữ luật của [P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md): bấm ra ngoài thì ô đóng và nhớ chữ, Esc thì bỏ; không hỏi. Lưu lỗi: chữ còn nguyên, có Thử lại. Chữ đang nhớ mà **đổi màn**: giữ trong phiên, mở lại Soạn thảo còn nguyên, cổng trả «xong». Mà **đóng cửa sổ**: lưu thành ý kèm gắn, qua cổng chung của [P-E60](P-E60-cong-dong-chung-cho-moi-man.md).
- **Bảng Ý tưởng** (ý gắn vào cảnh của Chương chưa hiện ở «bản thảo này», ghi Chỗ lệch): bốn phạm vi (bản thảo này, Truyện, Thư viện, tất cả), mặc định bản thảo của khung có focus, lọc bằng `target_id` của [P-A88](P-A88-loc-y-theo-dich.md); đọc theo trang; đổi khung thì đọc lại, kết quả cũ không đè. Tên thẻ dùng `display_title`. Dòng phụ ghi tổng số lượt dùng như trang Ý tưởng, không gọi `idea_use_list` cho từng thẻ; ghi Chỗ lệch.
- Hộp gắn dùng lại hộp chọn đích của [P-E06](P-E06-noi-dung-va-the-y-tuong.md): hộp mẫu cho chọn Truyện, Quyển mà lõi từ chối.
- Phím tắt Ctrl+Shift+I bắt trước trình soạn (đang là In nghiêng); đang ghép chữ thì chốt chữ rồi mới mở ô.
- «Mở ý đầy đủ» mở trang Ý tưởng đúng ý đó (`?id=`, [P-E61](P-E61-duyet-nhanh-that.md); chưa gộp thì phiếu này thêm).
- `idea.quick` tắt: ẩn ô ghi ý và phím tắt, mờ «Gắn vào Chương…» kèm lý do (lõi chặn cả gắn); bảng vẫn xem được.
- **Mở ô bằng chuột:** «Ghi ý nhanh» ở ⋯ tài liệu, và một lệnh ở Bảng lệnh khi [P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp.
- Hộp gắn (`AttachDialog`) thêm tham số tùy chọn «đích chọn sẵn»; không gửi thì như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 1.000 ý.
- **Ngoài miền:** Duyệt nhanh (P-E61); ghi ý khi app thu nhỏ (phím tắt toàn hệ thống).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ghi ý ở ô con trỏ và ở đầu bảng: gắn sẵn vào Chương 12, hiện ngay trong bảng; bỏ dòng gắn thì ý lưu tự do.
- [x] Đi hết Mục tiêu chỉ bằng bàn phím.
- [x] Ghi ý khi lõi lỗi, khi hết hạn chờ rồi sửa chữ: không mất chữ, không tạo hai ý.
- [x] Ghi xong mà gắn lỗi: chỉ thử lại phần gắn.
- [x] Đổi sang khung khác khi bảng đang đọc: hiện ý của Chương mới.
- [x] Chữ đang nhớ, sang Thư viện rồi quay lại: còn nguyên, chưa có ý nào. Đóng cửa sổ khi còn chữ: có một ý, đã gắn. Mở ô bằng chuột.
- [x] `idea.quick` tắt; bản thảo không thuộc Truyện.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1313 đã duyệt Đạt.
- [ ] **Người kiểm:** thử trên Windows với kho thật.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đưa ý vào Wiki ([P-E46](P-E46-dua-y-vao-wiki-tren-man.md)); chép ý sang Truyện khác.

## Bàn giao

- **Đã đọc** 9/9, `ma-ts` 1/1, báo cáo mô phỏng #1207. Đọc thêm `StudioPage`, `ToolRail`, `VaultIdeas`, `VaultUses` (điểm nối của cột và hộp gắn), `uses.rs` (luật gắn của lõi).
- **Đã xong**
  - `capture.svelte.ts`: chữ và lượt ghi sống ngoài màn; ô con trỏ và ô ở cột giữ chữ riêng. Chỉ đăng ký ở cổng lưu khi còn việc.
  - `LiveQuickIdea` (phím tắt, ⋯ tài liệu, Bảng lệnh) neo vào khung đang sửa; `LiveIdeaPanel` theo khung có focus. Ngữ cảnh Soạn thảo thêm `writing`.
  - `AttachDialog` thêm `initial`; trang Ý tưởng nhận `?id=`; `newDraft` hỏi cổng lưu trước khi khép phiên.
- **Ngoài Phạm vi sửa** `App.svelte` (một chỗ ở `newDraft`, Hợp đồng yêu cầu); `sample-commands.ts` (`?ideas=off`, gắn bản thảo độc lập như lõi); `live-scenes.spec.js` (ray có hai công cụ), `draft-move.spec.js` (menu ⋯ thêm một mục).
- **Kiểm** `idea-capture-live.spec.js` 20 ca mới. Phần ghi, cột và lệnh chưa có trên mã cũ nên không chạy đỏ riêng từng ca; ca Ctrl+N đã chạy đỏ trên `App.svelte` cũ (bản thảo mới được tạo khi ý còn đang gửi).
- **Chưa có ca** đổi kho khi còn chữ đang nhớ.
- **Chỗ lệch bản sao**
  - Dòng «Gắn vào …» ở ô ghi ý và đầu cột: bản sao không có, chủ dự án chốt 29/12.
  - Dòng phụ của thẻ ghi tổng số lượt dùng, không ghi loại dùng ở nơi đang viết: `idea_list` chỉ trả tổng.
  - Ý gắn vào cảnh của Chương chưa hiện ở «Gắn với bản thảo này».
  - Bản thảo không thuộc Truyện: bỏ lựa chọn «Trong Truyện này».
- **Còn mở** Ô Người kiểm. Phần hình: [P-E29](../phat-trien/no-hinh/P-E29.md).
- **Tiêu hao** 1 phiên, ngữ cảnh vượt mốc 150k ở lượt kiểm cuối; không có số đo hạn mức.

**Câu hỏi cho TL**

1. Còn chữ đang nhớ mà đổi sang kho khác: đang giữ chữ, bỏ đích cũ; đóng cửa sổ lúc đó thì chữ vào Thư viện của kho mới. Có muốn lưu vào kho cũ trước khi đổi không?
2. Esc ở ô đang báo «chưa gắn được»: ý đã ghi được giữ, thôi thử gắn. Đúng ý không?
3. Lượt ghi hết hạn chờ, rồi mở lại ô ở Chương khác cùng Truyện: ý gắn theo dòng đang hiện; khác Truyện thì giữ đích cũ vì ý đã nằm ở Truyện cũ.

**Đóng phiếu (TL, 30/12):** PR #1313 đã gộp vào `main` qua PR ghép #1368. TL trả lời: (1) giữ, đổi kho giao [P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md); (2), (3) đúng ý. Bốn mục Nên sửa giao [P-F45](P-F45-trang-y-tuong-bao-loi-tai-cho.md).
