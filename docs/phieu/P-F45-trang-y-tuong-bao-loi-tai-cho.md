# P-F45 · Trang Ý tưởng: lỗi báo ngay tại chỗ, đổi vòng đời lỗi thì trả lại giá trị cũ, thẻ và cột gọn

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 6:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0610-y-tuong.md), HD-130 (đỏ) đến HD-138. HD-139: ba lệnh mức Nâng cao để sau bản đầu. Hàng 10 đến 13 thêm 30/12 theo [đối chiếu 7:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0710-ghi-duyet-y.md). TL sửa 30/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0730.md), mục 12. TL sửa 31/12 theo mô phỏng [#1464](https://github.com/nguyenvanhoang0/Lilikan/pull/1464). TL sửa 31/12 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1730.md). TL sửa 31/12 theo [đối chiếu mục đích 22:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2217-y-tuong.md). TL sửa 31/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0230.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 16:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1611-y-tuong.md), HD-361, HD-363 đến HD-367. TL sửa 31/12 theo mô phỏng [#1629](https://github.com/nguyenvanhoang0/Lilikan/pull/1629). TL sửa 31/12 theo [đối chiếu giao diện 31/12 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1710-ghi-duyet-y.md), HD-368 đến HD-374. TL sửa 1/1 theo [đối chiếu mục đích 31/12 23:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2318-y-tuong.md). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). [đối chiếu giao diện 2/1 0:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0012-y-tuong.md), HD-512. [đối chiếu giao diện 2/1 1:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0112-ghi-duyet-y.md), HD-514, HD-515.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1629 đã duyệt 31/12 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B46](P-B46-noi-trang-y-tuong.md), [P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp) ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) đã gộp #1313); **Mở khóa** —

## Mục lục đọc

**20 mục · khoảng 5.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F45`; không mở cả tệp. Đọc đủ 20/20 mục trước khi sửa, ghi "Đã đọc 20/20" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 95–130 | 95–130 | 208 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 283–372 | 283–372 | 426 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 400–585 | 400–585 | 753 |
| 4 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 610–735 | 610–735 | 449 |
| 5 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 850–890 | 850–890 | 84 |
| 6 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 195–220 | 195–220 | 38 |
| 7 | `app/src/lib/ui/overlay/Dropdown.svelte` | dòng 75–100 | 75–100 | 72 |
| 8 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 160–175 | 160–175 | 279 |
| 9 | `app/src/lib/features/idea-capture/LiveIdeaPanel.svelte` | dòng 190–260 | 190–260 | 253 |
| 10 | `app/src/lib/features/idea-capture/LiveIdeaPanel.svelte` | dòng 360–470 | 360–470 | 369 |
| 11 | `app/src/lib/features/idea-capture/LiveQuickIdea.svelte` | dòng 1–193 | 1–193 | 799 |
| 12 | `app/src/lib/features/ideas/VaultUses.svelte` | dòng 1–120 | 1–120 | 546 |
| 13 | `app/src/lib/features/ideas/VaultUses.svelte` | dòng 225–235 | 225–235 | 23 |
| 14 | `app/src/lib/features/ideas/TagChips.svelte` | dòng 42–99 | 42–99 | 96 |
| 15 | `app/src/lib/features/ideas/idea-editor.svelte.ts` | dòng 95–136 | 95–136 | 204 |
| 16 | `app/src/lib/features/ideas/AttachDialog.svelte` | dòng 60–140 | 60–140 | 309 |
| 17 | `app/src/lib/workspace/idea-capture.svelte.ts` | dòng 270–300 | 270–300 | 124 |
| 18 | `app/src/lib/features/idea-capture/CaptureField.svelte` | dòng 50–75 | 50–75 | 98 |
| 19 | `app/src/lib/features/idea-capture/QuickIdea.svelte` | dòng 50–102 | 50–102 | 180 |
| 20 | `app/src/lib/ui/overlay/StoryDialog.svelte` | dòng 1–150 | 1–150 | 545 |

## Mục tiêu

Ý đang «Giữ», chọn «Để sau» đúng lúc kho bận: ô trở lại «Giữ», ngay dưới ô có «Chưa đổi được vòng đời» và «Thử lại», mọi nút khác vẫn bấm được. Nay ô hiện «Để sau» dù chưa lưu, cả cột khóa, còn câu báo nằm trên đầu danh sách, ngoài khung nhìn.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Đổi vòng đời lỗi: ô giữ giá trị chưa lưu, cả cột khóa | như Mục tiêu; mở ý khác rồi quay lại vẫn đúng; Thử lại dùng cùng `op_id`, qua lớp `PendingOp` chung kèm hạn chờ của [P-F77](P-F77-don-sau-dot-1500.md) hàng 8c (bên gộp sau nối). Lượt đổi sau, hay Lưu trữ, thành công thì bỏ câu lỗi và «Thử lại» cũ, để không ghi đè lựa chọn mới |
| 2 | Lỗi mở ý, lưu trữ, thẻ, vòng đời đều báo ở đầu danh sách, cách khung nhìn tới 1.819 px | lỗi của ý đang mở báo trong cột; lỗi mở một ý báo ở cột, kèm tên ý và Thử lại; đầu danh sách chỉ còn lỗi đọc danh sách |
| 3 | Đổi bộ lọc, gõ tìm: hàng cũ vẫn bấm được, «Đang đọc ý tưởng…» nằm dưới cả danh sách (phần nhảy 66 px đã sửa ở P-E79) | giữ hàng cũ, mờ và không bấm được, `aria-busy`, không chèn dòng; lần đầu thì vẽ hàng chờ |
| 4 | Mỗi thẻ một dòng 44 px «Bỏ tag Nhân vật khỏi ý» | thẻ bo tròn 24 px nằm ngang hàng, chữ «×», nhãn đầy đủ ở `aria-label`; dùng lại khối ở `IdeaDetail.svelte` |
| 5 | Ý không có tên: cùng một câu in hai lần | dòng nhỏ in phần sau dòng đầu; hết chữ thì bỏ dòng nhỏ. Chỉ đổi **chữ**, không đổi hình của hàng. Bảng Ý tưởng cạnh bản văn của P-E29 cũng vậy |
| 6 | Lưu trữ, Hoàn tác, đóng chi tiết của ý đã ra khỏi bộ lọc, Thử lại đọc danh sách: focus về `body` | Lưu trữ xong về hàng kế; hàng không còn thì về ô tìm; bỏ thẻ về tiêu đề «Tag» |
| 7 | Trống lần đầu còn bộ lọc và hai nút «Ghi ý»; lỗi đọc là chữ trần; tắt thì không nói bật ở đâu | theo Tình huống chung của A1.1: một nút, không bộ lọc; dải `ViewStateNotice` kèm «chưa có gì bị đổi»; «Bật lại ở Bộ công cụ». Kho chỉ đọc: một dải ở đầu trang Ý tưởng, «Ghi ý» mờ có lý do, bỏ câu trần trong cột; ở tab của Thư viện thì theo dải sẵn có, không báo hai lần (HD-512) |
| 8 | Hai `textarea` có viền 1,28 đến 1,61 : 1; trong hộp «Ghi ý» trông như ô khóa; «Nơi chứa» dính sát | `--color-paper`, `--color-control-line`, cách `--space-3` |
| 9 | Số đo cột chi tiết (HD-138) | nút «×» 32 px, dòng dưới tên có vòng đời, tiêu đề «Tag» và «Nơi dùng» cùng 13 px. Ô «Vòng đời» và nút «Lưu trữ» để nguyên: [P-E61](P-E61-duyet-nhanh-that.md) thay bằng ba nút của A26 |
| 9b | Ý chưa đặt tên thì ở cột chi tiết không có chỗ đặt | bấm dòng tên để đặt tên ý; trống thì hiện dòng đầu (MD-199) |
| 9c | Hộp «Dùng trong Truyện…», «Gắn nơi dùng»: gõ tìm xong, ↓ và Enter không làm gì (HD-361); «Gắn nơi dùng» mở ra với con trỏ ở ×, Enter là đóng, chưa gắn gì (HD-369) | mở ra: có đích chọn sẵn thì con trỏ ở dòng đó, không thì ở ô tìm. Ở ô tìm, ↓ vào dòng đầu chọn được; Enter chọn dòng đầu, Enter lần nữa là nút chính; đang ghép Telex thì Enter thuộc bộ gõ. Sửa ở `StoryDialog.svelte` và hai `AttachDialog.svelte`; Wiki dùng chung hộp đầu |
| 9d | «Dùng chung trong Truyện»: mỗi Truyện một nút 191 px giống nhau, tên Truyện còn 136 px (HD-363) | «×» với nhãn «Thôi dùng trong Mùa gió chướng» |
| 9e | Cột phải cuộn thì ô «Vòng đời» bị ép còn 24 px (HD-364) | 32 px như mọi ô chọn |
| 9g | «Mùa gió chướng Sao chép từ «Ý chung»» dính một dòng (HD-365) | «Sao chép từ…» là dòng riêng |
| 9h | Ý không tên dài 600 ký tự chiếm chín dòng ở đầu ba hộp (HD-366) | một dòng, cắt bằng «…», đủ chữ ở chú giải |
| 9i | Kho chưa có Truyện: hai nút mờ không lý do (HD-367) | ẩn hai nút |

## Phạm vi sửa

`app/src/lib/features/ideas/`, `app/src/lib/features/idea-capture/` (Phần 2), kể cả `vi.json` của hai thư mục này, `app/src/lib/workspace/idea-capture.svelte.ts` (hàng 14, 15), `app/src/lib/features/search/SearchPage.svelte` (hàng 19), `app/src/lib/ui/overlay/StoryDialog.svelte` (hàng 9c, 9h), `app/src/lib/ui/overlay/Dropdown.svelte` (chỉ khi cần một prop để nơi gọi giữ giá trị), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Hàng 10 đến 16: P-E29 (#1313), P-F11 (#1384) đã sửa điểm nào thì bỏ qua điểm đó, kể ở PR.
- Hàng 1: `Dropdown` gán giá trị mới trước khi báo ra ngoài: thêm một prop để nơi gọi giữ giá trị cũ khi lượt ghi lỗi, mặc định như nay; chạy lại bộ thử của các màn dùng `bind:value`.
- Hàng 7 ghi «Bộ công cụ», tên app đang dùng; A1.1 còn ghi «Công cụ và kiểm tra»: ghi Chỗ lệch.
- `VaultUses.svelte` đã trả giá trị cũ và báo tại chỗ đúng cách: dùng lại.
- Hình của **hàng trong danh sách** chờ P-T25: không đổi ở đây.
- [P-F38](P-F38-viet-tu-y-nay.md) thêm lệnh ở ⋯, [P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md) nối cổng chờ, Phần 2 của [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md) giữ dữ liệu giữa các lần mở: bên gộp sau lấy `main`.
- Hàng 14, 15: `retry()` ở `CaptureField` trả nhãn giữ ở `unlinked`; `#attachAll` thử hết từng mục rồi mới báo phần còn lỗi. [P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md) (đang làm) cũng sửa `idea-capture.svelte.ts`; #1605, #1594, #1593 sửa `VaultIdeas.svelte`: bên gộp sau lấy `main`.
- Hàng 18 đổi ô ở `QuickIdea` sang nhiều dòng: kiểm cả ba nơi dùng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** «Lưu bộ lọc này…», «Chọn nhiều ý…», Ưu tiên (IDEA-09, Nâng cao); gợi ý tên trong ý.

## Phần 2 · Ghi ý và bảng Ý tưởng cạnh bản văn

Cùng thư mục `idea-capture/`, một commit riêng.

| # | Nay | Sau khi sửa |
|---|---|---|
| 10 | Ô ghi ý ở con trỏ: Tab hai lần, hay Shift+Tab, thì con trỏ sang thanh trạng thái hoặc ray, gõ tiếp là mất chữ (HD-140, HD-370) | Tab đi hết các điều khiển trong ô («Gắn vào…», «Thử lại»); ra khỏi điều khiển cuối, hoặc Shift+Tab ở ô chữ, thì đóng ô, giữ chữ, con trỏ về bài |
| 11 | Bảng Ý tưởng cạnh bản văn: «Gắn vào Chương…» của ý đã gắn mở ra hộp có nút mờ (HD-142) | gọi «Gắn nơi dùng…», không chọn sẵn đích đã gắn |
| 12 | Ghi ý ở con trỏ xong chỉ thấy ô biến mất, giống lúc bấm Esc (HD-146) | thông báo «Đã ghi ý vào Mùa gió chướng.» kèm «Xem ý vừa ghi», không lấy focus khỏi bài |
| 13 | Bấm «Thử lại» ở bảng: focus về `body`; khung «Chưa có ý» viền nhạt (HD-143, 144) | về ô ghi ý; `--color-control-line` |
| 14 | Gắn lỗi ở Chương 1, mở Chương 2, bấm Thử lại: thông báo ghi «Đã gắn vào Chương 2» | tên đúng Chương vừa gắn (`onlinked` nhận nhãn giữ ở `unlinked`) |
| 15 | Gắn nhiều ý, một lượt bị từ chối hẳn thì các ý sau cũng không gắn; Esc ở ô trống của cột không bỏ được lượt đang chờ | thử hết, báo phần còn lại; Esc bỏ được ở cả cột |
| 16 | Khóa `idea_capture.live.no_place` thừa; ca «commits a syllable being composed…» vẫn xanh khi tắt nhánh `composing` | bỏ khóa hoặc dùng; ca bắt được lỗi |
| 17 | Thẻ ở cột chỉ hiện tên và một dòng, muốn đọc hết phải rời bài sang trang Ý tưởng (MD-195) | thẻ hiện hai, ba dòng nội dung; bấm thì mở trọn ý **trong cột**, Quay lại về đúng chỗ. ⋯ có «Đã dùng ở Chương này», kèm Hoàn tác. Dòng «ở cảnh …» là một dòng riêng trên dòng trạng thái, tên cảnh cắt một dòng bằng «…», đủ chữ ở chú giải (HD-514) |
| 18 | Dán nhiều dòng vào ô ghi nhanh thì mất xuống dòng (MD-200) | giữ xuống dòng; Shift+Enter xuống dòng, Enter vẫn là lưu; đang ghép Telex thì Enter thuộc bộ gõ |
| 19 | Trang Tìm kiếm: Esc đóng hộp «Ghi ý» thì rời luôn trang, chữ gõ tiếp vào bản thảo (HD-368) | chỉ đóng hộp, con trỏ về chỗ cũ: `searchKeys` bỏ qua phím khi có hộp đang mở. Đây là hàng làm trước |
| 20 | Kho chỉ đọc: Ctrl+Shift+I trong Soạn thảo im lặng, ⋯ mất lệnh «Ghi ý nhanh» (HD-371) | lệnh còn trong ⋯, mờ kèm lý do; phím hiện cùng câu như ở Thư viện. Ý tưởng tắt thì ẩn như nay |
| 21 | Đang ghi ý: ô không có dấu gì, chữ gõ thêm bị bỏ (HD-372) | quá nửa giây thì dòng phụ đổi thành «Đang ghi…», `aria-busy`; chữ gõ thêm còn trong ô sau khi ghi xong |
| 22 | Nháp chưa đặt tên: ô ghi ý ghi «Bản thảo chưa đặt tên», tab ghi dòng đầu (HD-373) | cùng tên với tab, một dòng, cắt bằng «…». Đang ở bản thảo thì cột ghi «Chưa có ý gắn với bản thảo này.» (HD-515) |
| 22b | Truyện chưa đặt tên là dòng trống ở ô «Phạm vi», hộp «Gắn nơi dùng», và ở câu «Ý hiện ở Ý tưởng của .» (MD-307) | «Truyện chưa đặt tên», cùng chữ với hộp «Ghi ý» |
| 23 | «Xem ý của cả Truyện» ở Truyện chưa có ý: «Không có mục khớp bộ lọc.» (HD-374) | «Truyện này chưa có ý nào.» kèm «Xem tất cả»; phạm vi bản thảo độc lập tương tự |

- Hàng 17 dùng `idea_get`, `idea_use_list`, `idea_use_set`, `idea_use_attach`, `idea_use_detach` sẵn có, không lệnh mới. Ý chưa gắn vào Chương này thì gắn rồi đổi loại, Hoàn tác là gỡ; đã gắn thì Hoàn tác trả loại cũ. Bước đổi loại lỗi: «Đã gắn, chưa ghi là đã dùng» kèm Thử lại. Đang ở bản thảo rời thì mục ghi «Đã dùng ở bản thảo này».

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi hàng của hai phần đạt; hàng 1 đến 6, 9b, 9c, 14, 15, 17 đến 20 đỏ trước khi sửa, hàng 1, 2 với lỗi `db.busy` giả ở cầu mẫu.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tìm ý.

## Bàn giao

- **Đã đọc:** 20/20. Đọc thêm: `EditableTitle.svelte` (dùng lại cho hàng 9b), `StudioPage.svelte` chỗ ⋯ và tên tab (hàng 20, 22), `m01_idea/ideas.rs` hàm `display_title` (tên thay cắt ở 80 cụm tự vị).
- **Đã xong:** đủ mọi hàng của hai phần, mỗi phần một commit.
- **Chỗ mới:** `idea-changes.svelte.ts` giữ lượt đổi và lỗi theo ý, theo nhóm điều khiển; `TagChips`, `ChangeProblem`, `ReadProblem`; `ui/overlay/search-pick.ts` giữ phím ở ô tìm cho hai hộp chọn; `IdeaReader` đọc trọn ý trong cột; `Dropdown` có prop `controlled`.
- **Hàng 1, hạn chờ:** lượt đổi đi qua `answered`, «Thử lại» giữ nguyên `op_id`. Chưa qua `PendingOp` vì lớp đó cấp `op_id` mới sau `db.busy`, trái bảng ca; [P-F77](P-F77-don-sau-dot-1500.md) nối sau.
- **Đã có từ phiếu trước:** hàng 12 (thông báo sau khi ghi) có từ P-E29, chỉ đổi câu và thêm «Xem ý vừa ghi».
- **Ngoài Phạm vi sửa:** `StudioPage.svelte` (lệnh mờ trong ⋯, mở cột), `studio-context.ts` (dòng đầu của bản thảo để cùng tên với tab), `search-pick.ts`.
- **Ca đổi kỳ vọng:** nhãn «Thôi dùng trong Mùa gió chướng»; trống lần đầu còn một nút «Ghi ý»; câu chỉ đọc ở đầu trang; câu sau khi ghi ý ở con trỏ.
- **Sửa sau duyệt vòng 1:** ý đã Enter không bị ý kế tiếp thay, kể cả lúc gõ đè bằng bộ gõ; lượt ghi lỗi thì chữ đã gửi trở lại ô, trước phần mới. Tên bị từ chối ở lại ô tên kèm «Thử lại», dù nội dung gõ thêm đã lưu; cột không đổi sang ý khác. Sang Truyện hay kho khác thì cột về danh sách.
- **Lấy main (P-F38):** lỗi «Viết từ ý này» báo dưới nút; không có nơi nhận thì ⋯ cũng không có lệnh.
- **Kiểm:** 33 ca theo Bảng ca đỏ trên mã cũ; vòng 1 thêm 15 ca, 12 đỏ trước khi sửa, 3 là hồi quy. KIEM_MOI
- **Chỗ lệch bản sao:** dùng «Bộ công cụ» như app, A1.1 còn ghi «Công cụ và kiểm tra». Kho chỉ còn ý ở Lưu trữ thì vẫn giữ bộ lọc, để tới được các ý đó. Hộp `idea-capture/AttachDialog.svelte` chỉ có ô chọn, không có ô tìm, nên hàng 9c không có gì để sửa.
- **Còn mở:** ô Người kiểm; phần hình ở [nợ hình](../phat-trien/no-hinh/P-F45.md).
- **Tiêu hao:** 1 phiên; không đọc được % hạn mức.

**Câu hỏi cho TL:** hàng 23, phạm vi «Độc lập» không có ý nào thì cột ghi «Chưa có ý độc lập nào.»; phiếu chỉ nói «tương tự», câu này có được không?
