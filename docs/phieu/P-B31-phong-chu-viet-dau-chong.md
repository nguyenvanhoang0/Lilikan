# P-B31 · Chữ Việt có dấu chồng hiện đúng trong vùng viết: đóng gói phông Source Serif 4

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** Codex (@Nam349256)
- **Cần có trước** — · **Mở khóa** — (gỡ câu 4 treo của [P-B02](P-B02-bo-ui-chung.md); P-B25 và bảng ca N3 sau này dựa vào bộ phông này)

## Mục lục đọc

**5 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B31`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/He-thiet-ke.md` | dòng 14–23 | 14–23 | 190 |
| 2 | `app/src/lib/ui/token/tokens.css` | dòng 10–20 | 10–20 | 68 |
| 3 | `app/src/app/main.ts` | toàn tệp | 1–82 | 391 |
| 4 | `docs/phieu/P-B02-bo-ui-chung.md` | dòng 77–77 | 77–77 | 30 |
| 5 | `docs/phieu/P-A04-vong-ghi-ban-van.md` | dòng 29–30 | 29–30 | 43 |

## Mục tiêu

Sau phiếu này, vùng viết hiện đúng chữ Việt có dấu chồng trên máy Windows **không cài sẵn Source Serif 4**: ấ ầ ắ ằ ế ề ố ồ (hoa và thường), dạng NFC lẫn NFD, dấu nằm trên chữ, không tách rời. Kiểm bằng ca Playwright đo bề rộng và ca Người kiểm trên Windows.

**Căn cứ** (ảnh chụp trên máy Windows của chủ dự án, 11/12): trong vùng viết, dấu sắc và huyền trên â, ê, ô, ă tách khỏi chữ (ví dụ "Tiếng" hiện thành "Tiê´ng"); dấu hỏi, ngã, nặng và chữ ơ, ư mang dấu vẫn đúng. `--font-writing` là `"Source Serif 4", Georgia, …` (`tokens.css`), nhưng repo không có tệp phông và không có `@font-face`, nên máy không cài Source Serif 4 rơi sang Georgia. P-B02 (câu hỏi 4) giao việc đóng gói cho "phiếu đóng gói Windows", phiếu này không tồn tại trong repo. Ảnh nghiệm thu của P-B02 chụp trên Linux với phông dự phòng nên không bắt được lỗi.

## Đã chốt (11/12, TL)

- **Khung tạm.** Chế độ khung tạm ([phien-code.md](../quy-trinh/phien-code.md) §1, 11/12): tài khoản nào cũng nhận phiếu này; không cần canvas. Phần hình ghi vào [nợ hình](../phat-trien/Lilikan-No-hinh.md) nếu có.
- **Không phải phiếu Cơ chế.** Phiếu sửa hiển thị, không đổi dữ liệu. Quy tắc giữ nguyên từng byte của P-A04 không đổi; việc có đổi sang NFC khi dán hay không do bất biến N3 chốt sau. Ca NFC/NFD hiển thị của phiếu này sẽ nối vào bảng ca N3.
- **Không thêm phụ thuộc.** Chép tệp phông vào repo, không thêm gói vào `package.json`.
- **Dấu tổ hợp NFD.** Giữ dải Fontsource 5.3.2 và bổ sung đúng các mã dấu tổ hợp tiếng Việt cần cho NFD trong ba bộ ký tự, ở cả kiểu thường và nghiêng. Giữ nguyên WOFF2 và từng byte dữ liệu văn bản theo P-A04. [Quyết định TL sau duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/140#issuecomment-7614709138)
- **Giấy phép trong bản build.** Dùng giấy phép Adobe tag `4.004` và đưa cùng văn bản vào `app/public/THIRD-PARTY-NOTICES.txt` để theo phông vào `app/dist`. Khi bật đóng gói Windows, dùng cùng văn bản trong tài nguyên bộ cài theo đặc tả công nghệ §5. Việc dùng chung fixture mở Chương thuộc phiếu dọn dẹp. [Quyết định TL sau duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/140#issuecomment-7614709138)

## Cách làm (đã chốt)

- **Lấy phông.** Source Serif 4, giấy phép OFL, từ gói npm `@fontsource-variable/source-serif-4` (hai bản `wght` và `wght-italic`), tải tạm ngoài repo (`npm pack`). Chép các tệp `woff2` của ba bộ ký tự `latin`, `latin-ext`, `vietnamese`, kiểu thường và nghiêng, vào `app/src/lib/ui/token/fonts/`, kèm `OFL.txt` và `README.md` ghi phiên bản gói, nguồn và ngày chép.
- **Khai báo.** Tệp mới `app/src/lib/ui/token/fonts.css` có các khối `@font-face` cho `"Source Serif 4"` (đủ dải trọng số của bản biến thiên, `font-display: swap`), mỗi bộ ký tự một khối. `unicode-range` giữ các dải từ CSS của gói và chỉ bổ sung các mã dấu tổ hợp tiếng Việt cần cho NFD theo quyết định TL. `main.ts` nhập `fonts.css` trước `tokens.css`. Giữ nguyên chuỗi `--font-writing`; không đổi dự phòng.
- **Kèm giấy phép.** Lấy `fonts/OFL.txt` từ `LICENSE.md` của Adobe ở tag `4.004`. Đặt bản cùng nội dung ở `app/public/THIRD-PARTY-NOTICES.txt`. Bộ thử dựng bản sản xuất, kiểm đủ sáu WOFF2, kiểm toàn văn thông báo Adobe và OFL trùng giữa bản build và `fonts/OFL.txt`. [Giấy phép gốc](https://github.com/adobe-fonts/source-serif/blob/4.004/LICENSE.md)
- **Đo ngay trên trang.** Ca Playwright mới `app/tests/vietnamese-glyphs.spec.js` (dùng trang có vùng viết sẵn trong bộ thử hiện có):
  1. Phông `Source Serif 4` được nạp thật: sau `document.fonts.ready`, có `FontFace` họ này ở trạng thái `loaded` cho cả kiểu thường và nghiêng.
  2. Với 16 chữ (ấ ầ ắ ằ ế ề ố ồ và dạng hoa), đặt một `span` dùng `font-family: var(--font-writing)`, đo `getBoundingClientRect().width` của chuỗi dạng NFC và dạng NFD. Hai bề rộng chênh không quá 0,5 px (dấu tách rời làm bề rộng khác đi). Làm thêm trong câu "Tiếng, hầu, nắng, bằng, thấy, nhiều, cố, rồi" ở cả hai dạng.

## Phạm vi sửa

`app/src/lib/ui/token/` (thêm `fonts.css`, `fonts/`; sửa `tokens.css` chỉ khi cần nhập), `app/src/app/main.ts` (một dòng nhập), `app/tests/vietnamese-glyphs.spec.js`, `app/public/THIRD-PARTY-NOTICES.txt`, `docs/phieu/P-B02-bo-ui-chung.md` chỉ dòng "Còn mở". Không chạm `src-tauri/`, `crates/`, mã editor, `--font-footer` (Georgia).

## Hợp đồng

Không đổi.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: WebView2 trên Windows 10 và 11, máy không cài Source Serif 4; chữ Việt có dấu ở NFC và NFD, kiểu thường và nghiêng, hoa và thường.
- Ngoài miền: chữ Trung, Nhật, Hàn (dự phòng Noto Serif CJK không đóng gói); phông giao diện (Segoe UI có sẵn trên Windows); `--font-footer`; đổi NFD thành NFC khi dán (N3).

## Tiến độ

- [x] Ca đỏ trước: viết `vietnamese-glyphs.spec.js` và chạy trên `main` hiện tại; ghi kết quả đo của hai ca vào Bàn giao (ca nạp phông đỏ chắc chắn; ca bề rộng ghi đỏ hay xanh trên Chromium Linux)
- [x] Chép phông, `OFL.txt`, `README.md` của thư mục `fonts/`
- [x] Viết `fonts.css`, nhập trong `main.ts`
- [x] Ca đo xanh; ghi kích thước thư mục `fonts/`; ghi Bàn giao, sửa dòng "Còn mở" của P-B02

## Nghiệm thu

| # | Thao tác | Kết quả bắt buộc |
|---|---|---|
| 1 | Ca nạp phông trên `main` trước khi sửa | Đỏ: không có `FontFace` "Source Serif 4" nạp |
| 2 | Cùng ca sau khi sửa, Linux và Windows của CI | Xanh: cả kiểu thường và nghiêng ở trạng thái `loaded` |
| 3 | Ca đo bề rộng NFC và NFD, 16 chữ và câu mẫu | Chênh không quá 0,5 px ở mọi chữ |
| 4 | Dựng bản sản xuất từ `app/` và kiểm giấy phép đi cùng sáu WOFF2 | `dist/THIRD-PARTY-NOTICES.txt` trùng `fonts/OFL.txt` và chứa thông báo Adobe cùng toàn văn OFL từ tag `4.004`; `README.md` ghi phiên bản gói và nguồn phông, nguồn giấy phép |
| 5 | `package.json` và `pnpm-lock.yaml` | Không đổi |
| 6 | **Người kiểm:** trên Windows không cài Source Serif 4, mở Chương có đoạn mẫu "Tiếng, hầu, nắng, bằng, thấy, nhiều, cố, rồi" gõ trực tiếp và dán dạng NFD | Dấu nằm trên chữ ở cả hai đoạn; chụp ảnh đính vào PR (tên tiếng Anh) (chờ người kiểm) |
| 7 | Bốn lệnh kiểm ở `AGENTS.md` | Đạt, CI xanh |

## Không làm

Đổi `--font-footer`; đóng gói phông CJK; đổi dữ liệu hay chuẩn hóa NFC khi dán (N3); phông giao diện.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 5/5 mục phiếu. Đọc thêm đặc tả công nghệ §5 và giấy phép Adobe tag `4.004` để đối chiếu yêu cầu phân phối, cấu hình Vite và `frontendDist` của Tauri để xác định đầu ra, báo cáo duyệt và quyết định TL ở PR #140 để chốt bản sửa.
- **Đã xong** Sáu WOFF2 nguyên bản từ Fontsource 5.3.2 cho vùng viết ngoại tuyến. `fonts/` có 222.084 byte. Commit `03fe119` đưa thông báo Adobe và toàn văn OFL vào `dist/THIRD-PARTY-NOTICES.txt`, trùng từng byte với `fonts/OFL.txt`. Ngoại lệ NFD đã ghi theo quyết định TL. Bản sao canvas của bảng Chữ là `1796282809-0ee1`.
- **Kiểm** `pnpm test vietnamese-glyphs.spec.js --grep 'production build'` đỏ trên `7bf463f` vì thiếu notice dù có đủ sáu WOFF2, rồi xanh sau sửa. Đã đối chiếu hai tệp bằng `cmp` sau `pnpm run build`. Ca nạp đỏ trên `main` gốc `52bfc2d`, ca bề rộng xanh với phông dự phòng trên Chromium Linux. Sau sửa, cả hai kiểu nạp và đều đạt ngưỡng 0,5 px. Playwright Linux 163/163. Kiểm Rust, SQLite, hợp đồng, `tools/check_*.py` và pnpm đạt.
- **Còn mở** Ca 6 và ảnh trên WebView2 chờ người kiểm. Khi gộp, ghi nợ hình đối chiếu dấu chồng trên WebView2 và canvas. Dùng cùng thông báo khi bật bộ cài Windows. Fixture dùng chung thuộc phiếu dọn dẹp, ca hiển thị nối vào N3.
- **Tiêu hao** 2 phiên. Phiên không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Tự kiểm §4** Đã rà quyết định TL trên phiếu và PR. B1 đỏ tại phép đọc tệp notice trong bản sản xuất. Sửa tại bước đưa giấy phép vào tài nguyên phân phối. Ca xác nhận gõ và dán trên WebView2 chờ người kiểm.

**Câu hỏi cho chủ dự án.** —
