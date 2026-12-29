# P-F10 · Tab và khung trong Soạn thảo: bố cục nói rõ vì sao không đổi, còn lối về, nhớ Liền khung

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Cài đặt.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 21:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2110-soan-thao-tab.md), HD-47 đến HD-56.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1267 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md), [P-B99](P-B99-hai-khung-phu-khi-du-cho.md) đã gộp); **Mở khóa** [P-F19](P-F19-trang-ung-dung-thanh-tab.md)

## Mục lục đọc

**16 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F10`; không mở cả tệp. Đọc đủ 16/16 mục trước khi sửa, ghi "Đã đọc 16/16" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/TabStrip.svelte` | dòng 55–130 | 55–130 | 252 |
| 2 | `app/src/app/StudioPage.svelte` | dòng 463–492 | 463–492 | 149 |
| 3 | `app/src/lib/features/tool-rail/reading-place.ts` | dòng 1–55 | 1–55 | 267 |
| 4 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 50–135 | 50–135 | 198 |
| 5 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 270–276 | 270–276 | 201 |
| 6 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 2228–2234 | 2228–2234 | 67 |
| 7 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4296–4314 | 4296–4314 | 446 |
| 8 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 108–109 | 108–109 | 241 |
| 9 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 125–200 | 125–200 | 281 |
| 10 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 336–460 | 336–460 | 238 |
| 11 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 396–428 | 396–428 | 220 |
| 12 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 538–562 | 538–562 | 151 |
| 13 | `app/src/lib/ui/overlay/MenuButton.svelte` | dòng 50–75 | 50–75 | 48 |
| 14 | `app/src/app/DocPane.svelte` | dòng 176–184 | 176–184 | 50 |
| 15 | `app/src/lib/features/settings-general/AppearanceGroup.svelte` | dòng 157–171 | 157–171 | 23 |
| 16 | `app/src/lib/features/settings-general/live.ts` | dòng 19–47 | 19–47 | 92 |

## Mục tiêu

Mỗi hàng dưới đây hết lỗi, kèm một ca đỏ trước khi sửa.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Cửa sổ 1.100 px chọn «Hai cột»: màn không đổi, không nói gì | bố cục vẫn được nhớ; mục chưa đủ chỗ ghi «Cần cửa sổ rộng hơn» hoặc «cao hơn» theo chiều đang thiếu (hai bố cục xếp chồng cần cao), thiếu cả hai thì «lớn hơn»; mục vẫn chọn được; đầu menu có một dòng nói đang hiện mấy khung vì sao; nút nêu cả bố cục đã chọn và bố cục đang hiện |
| 2 | Đóng bản chính: ô trống không có nút, đầu trang vẫn «Đang viết» | có «Viết tiếp · <tên>» và «Chọn Chương…» (dùng nút của [P-E84](P-E84-mo-chuong-bat-ky-canh-ban-van.md) nếu đã gộp); mở làm **bản chính, gõ được ngay** (`placeDoc`, không qua `requestFrame` vì lối đó ra khung chỉ đọc); đầu trang «Chưa có tài liệu đang mở» chỉ khi không còn bản chính. Kho chỉ đọc: mở để đọc |
| 3 | Đổi bố cục hay kéo khe: khung bên đang ở đầu bài tự cuộn xuống 77 px | đang ở đầu bài thì ở lại đầu bài; chỗ đọc chỉ được ghi sau khi đầu bài hiện xong; khung đang sửa cũng vậy, trừ khi làm con trỏ đang thấy bị khuất |
| 4 | Liền khung mất khi mở lại app | lưu bằng `ui.frame_gap` sẵn có; bật dòng «Khoảng cách giữa các khung» **đã dựng sẵn** ở Cài đặt › Giao diện (`AppearanceGroup`, `live.ts`); kho chỉ đọc thì đổi trong lần mở, không lưu |
| 5 | ⇥ và «Tách cửa sổ» luôn mờ, không nói vì sao | ẩn cả hai tới khi có phiếu làm |
| 6 | Kho chỉ đọc: «Sửa ở đây», «Đặt làm chính» mờ không lý do | chú giải nêu lý do |
| 7 | Mười hai tab cùng tên «Tab mới» | «Tab mới», «Tab mới 2», «Tab mới 3»… cấp lúc mở theo số nhỏ nhất còn trống, giữ suốt đời tab ([P-E68](P-E68-soan-thao-nho-bo-cuc.md) lưu số này) |
| 8 | Khe kéo, viền ô trống, nút «Mở Chương…» nhạt | `--color-control-line`; độ dày giữ nguyên |
| 9 | Khung bên lỗi mở, Enter ở «Thử lại» rồi mất focus | focus vào thân khung vừa mở |
| 10 | Chú giải ở dải tab không ghi phím | tab 1 đến 9 có Ctrl+số; nút Bố cục có `Ctrl+\`; tên cho trình đọc màn hình giữ như nay |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/lib/features/tool-rail/reading-place.ts`, `app/src/app/` (`StudioPage`, `DocPane`, `App`), `app/src/lib/features/settings-general/`, `app/src/lib/ui/overlay/MenuButton.svelte` (chỉ tách chú giải khỏi tên, hàng 10), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhớ tab và khung qua lần mở app ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)); tách cửa sổ; khung nhận mở nhanh; kéo khung sang tab khác; trang ứng dụng mở thành tab ([P-F19](P-F19-trang-ung-dung-thanh-tab.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hàng đạt; hàng 1, 2, 3, 4, 7, 9 có ca đỏ trước khi sửa.
- [x] Bộ thử của P-B63, P-B95, P-B99 đạt.
- [ ] **Người kiểm:** xem hình trên Windows ở 1.100 và 1.440 px.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1284 đã duyệt Đạt.

## Không làm

Đổi ngưỡng đủ chỗ của bố cục.

## Bàn giao

- **Đã đọc** 16/16. Đọc thêm: báo cáo mô phỏng #1267; `command-palette/live.ts` (danh sách Chương khi không còn bản chính), `edit-handover.ts` (đóng khung, xin quyền sửa), `MenuList.svelte` (dòng phụ, tiêu đề nhóm).
- **Đã xong** mười hàng của Bảng ca, ca thử ở `app/tests/studio-tab-states.spec.js`:
  - Hàng 1: lý do thiếu chỗ nằm ở dòng phụ của từng mục; tiêu đề menu nói đang hiện mấy khung; nút nêu cả hai bố cục.
  - Hàng 2: «Chọn Chương…» mở Mở nhanh; #1261 chưa gộp nên chưa dùng nút của phiếu đó. Hai nút chỉ hiện khi không gian không còn bản chính.
  - Hàng 3: chỗ đọc ghi lại mỗi khi chữ trong khung cao lên hay thấp đi.
  - Hàng 4: giá trị nằm ở thiết lập `ui.frame_gap`; `Workspace.frameGap` chỉ còn bản mẫu tự giữ.
  - Hàng 7: số nằm ở `StudioTab.number`, P-E68 cần lưu cùng tab. Tab mở ra đã có tài liệu ở lần đầu vào Soạn thảo không giữ số; thành tab trống thì mới cấp.
- **Kiểm** 14 ca mới: 12 ca đỏ trên mã cũ, hai ca hồi quy (con trỏ gần đáy, Liền khung ở kho chỉ đọc). Bộ kiểm ở `AGENTS.md` xanh; ba ca `p_c13_*` về tệp chỉ đọc chỉ đỏ khi chạy bằng root. Playwright chạy các tệp liên quan, chưa chạy cả bộ.
- **Chỗ lệch bản sao** A0 đếm tab mới đầu tiên là «Tab mới 2»; mã theo phiếu, bắt đầu từ «Tab mới». Nút ⇥ và mục «Tách cửa sổ» có ở bản sao, ẩn theo hàng 5.
- **Còn mở** ô Người kiểm; phần hình ở [nợ hình](../phat-trien/no-hinh/P-F10.md). Kho chỉ đọc: dòng ở Cài đặt vẫn khóa như mọi dòng khác, đổi được ở menu Bố cục.
- **Tiêu hao** một phiên; không đo được hạn mức.
- **Câu hỏi cho TL** #1261 thêm «Chọn Chương khác…» vào cùng ô trống. Khi cả hai đã gộp mà không còn bản chính, ô trống sẽ có hai nút chọn Chương; đề xuất lúc đó chỉ hiện nút của phiếu này, vì nút kia mở khung chỉ đọc.

**Đóng phiếu (TL, 30/12):** PR #1284 đã gộp vào `main` qua PR ghép #1325. TL trả lời: mục còn lại ở [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) ca 10.
