# P-F10 · Tab và khung trong Soạn thảo: bố cục nói rõ vì sao không đổi, còn lối về, nhớ Liền khung; Tìm kiếm và Cài đặt mở thành tab

- **Tạo lúc** 2026-12-29 21:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Cài đặt.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 21:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2110-soan-thao-tab.md), HD-47 đến HD-56.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md), [P-B99](P-B99-hai-khung-phu-khi-du-cho.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F10`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/TabStrip.svelte` | dòng 55–130 | 55–130 | 252 |
| 2 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 140–200 | 140–200 | 208 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 463–492 | 463–492 | 149 |
| 4 | `app/src/lib/features/tool-rail/reading-place.ts` | dòng 1–55 | 1–55 | 267 |
| 5 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 50–135 | 50–135 | 198 |
| 6 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 215–330 | 215–330 | 266 |
| 7 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 270–276 | 270–276 | 201 |
| 8 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 2228–2234 | 2228–2234 | 67 |
| 9 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4296–4314 | 4296–4314 | 446 |
| 10 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 108–109 | 108–109 | 241 |

## Mục tiêu

Mỗi hàng dưới đây hết lỗi, kèm một ca đỏ trước khi sửa.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Cửa sổ 1.100 px chọn «Hai cột»: màn không đổi, không nói gì | bố cục vẫn được nhớ; mục chưa đủ chỗ ghi «Cần cửa sổ rộng hơn», đầu menu có một dòng nói đang hiện mấy khung vì sao; nút nêu cả bố cục đã chọn và bố cục đang hiện |
| 2 | Đóng bản chính: ô trống không có nút, đầu trang vẫn «Đang viết» | có «Viết tiếp · <tên>» và «Chọn Chương…» (dùng nút của [P-E84](P-E84-mo-chuong-bat-ky-canh-ban-van.md) nếu đã gộp); đầu trang không ghi «Đang viết» |
| 3 | Đổi bố cục hay kéo khe: khung bên đang ở đầu bài tự cuộn xuống 77 px | đang ở đầu bài thì ở lại đầu bài; chỗ đọc chỉ được ghi sau khi đầu bài hiện xong |
| 4 | Liền khung mất khi mở lại app | lưu bằng `ui.frame_gap` sẵn có; thêm dòng «Khoảng cách giữa các khung» ở Cài đặt › Giao diện |
| 5 | ⇥ và «Tách cửa sổ» luôn mờ, không nói vì sao | ẩn cả hai tới khi có phiếu làm |
| 6 | Kho chỉ đọc: «Sửa ở đây», «Đặt làm chính» mờ không lý do | chú giải nêu lý do |
| 7 | Mười hai tab cùng tên «Tab mới» | «Tab mới», «Tab mới 2», «Tab mới 3»… theo số nhỏ nhất còn trống |
| 8 | Khe kéo, viền ô trống, nút «Mở Chương…» nhạt | `--color-control-line`; viền ô trống 1,5 px |
| 9 | Khung bên lỗi mở, Enter ở «Thử lại» rồi mất focus | focus vào thân khung vừa mở |
| 10 | Chú giải ở dải tab không ghi phím | tab 1 đến 9 có Ctrl+số; nút Bố cục có `Ctrl+\`; tên cho trình đọc màn hình giữ như nay |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/lib/features/tool-rail/reading-place.ts`, `app/src/app/` (`StudioPage`, `DocPane`, `App`), `app/src/lib/features/settings-general/`, `app/src/lib/features/search/`, `settings/` (chỉ cách nhúng), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhớ tab và khung qua lần mở app ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)); tách cửa sổ; khung nhận mở nhanh; kéo khung sang tab khác.

## Phần 2 · Tìm kiếm và Cài đặt mở được thành tab

Theo A1.2 #99. Menu ＋ có nhóm «Trang ứng dụng»: Tìm kiếm, Cài đặt. Đang viết Chương 80, mở Tìm kiếm ở tab cạnh: con trỏ và Hoàn tác của Chương 80 còn nguyên, không qua cổng rời trang.

- Dùng kiểu `embedded` sẵn có của `SearchPage`, `SettingsPage`. Mỗi trang nhiều nhất một tab; mở lần nữa thì tới tab đó.
- Kết quả mở từ tab Tìm kiếm theo luật chọn chỗ ở Phần 2 của [P-E81](P-E81-tro-lai-dung-cho-dang-viet.md); phiếu đó chưa gộp thì mở ở khung Chính của tab viết gần nhất.
- Việc ở Cài đặt cần đóng kho (phục hồi, đổi kho) vẫn qua cổng kết phiên như nay.
- Lối vào ở thanh điều hướng giữ nguyên.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hàng đạt; hàng 1, 2, 3, 4, 7, 9 có ca đỏ trước khi sửa.
- [ ] Phần 2: đi hết bằng chuột và chỉ bằng bàn phím; đổi thiết lập giao diện trong tab thấy ngay ở tab viết.
- [ ] Bộ thử của P-B63, P-B95, P-B99 đạt.
- [ ] **Người kiểm:** xem hình trên Windows ở 1.100 và 1.440 px.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi ngưỡng đủ chỗ của bố cục.

## Bàn giao

Điền trước khi mở PR.
