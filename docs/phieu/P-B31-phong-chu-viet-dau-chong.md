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

## Cách làm (đã chốt)

- **Lấy phông.** Source Serif 4, giấy phép OFL, từ gói npm `@fontsource-variable/source-serif-4` (hai bản `wght` và `wght-italic`), tải tạm ngoài repo (`npm pack`). Chép các tệp `woff2` của ba bộ ký tự `latin`, `latin-ext`, `vietnamese`, kiểu thường và nghiêng, vào `app/src/lib/ui/token/fonts/`, kèm `OFL.txt` và `README.md` ghi phiên bản gói, nguồn và ngày chép.
- **Khai báo.** Tệp mới `app/src/lib/ui/token/fonts.css` có các khối `@font-face` cho `"Source Serif 4"` (đủ dải trọng số của bản biến thiên, `font-display: swap`), mỗi bộ ký tự một khối với `unicode-range` chép đúng từ CSS của gói. `main.ts` nhập `fonts.css` trước `tokens.css`. Giữ nguyên chuỗi `--font-writing`; không đổi dự phòng.
- **Đo ngay trên trang.** Ca Playwright mới `app/tests/vietnamese-glyphs.spec.js` (dùng trang có vùng viết sẵn trong bộ thử hiện có):
  1. Phông `Source Serif 4` được nạp thật: sau `document.fonts.ready`, có `FontFace` họ này ở trạng thái `loaded` cho cả kiểu thường và nghiêng.
  2. Với 16 chữ (ấ ầ ắ ằ ế ề ố ồ và dạng hoa), đặt một `span` dùng `font-family: var(--font-writing)`, đo `getBoundingClientRect().width` của chuỗi dạng NFC và dạng NFD. Hai bề rộng chênh không quá 0,5 px (dấu tách rời làm bề rộng khác đi). Làm thêm trong câu "Tiếng, hầu, nắng, bằng, thấy, nhiều, cố, rồi" ở cả hai dạng.

## Phạm vi sửa

`app/src/lib/ui/token/` (thêm `fonts.css`, `fonts/`; sửa `tokens.css` chỉ khi cần nhập), `app/src/app/main.ts` (một dòng nhập), `app/tests/vietnamese-glyphs.spec.js`, `docs/phieu/P-B02-bo-ui-chung.md` chỉ dòng "Còn mở". Không chạm `src-tauri/`, `crates/`, mã editor, `--font-footer` (Georgia).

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
| 4 | `OFL.txt` có trong `fonts/` | Có; `README.md` ghi phiên bản gói và nguồn |
| 5 | `package.json` và `pnpm-lock.yaml` | Không đổi |
| 6 | **Người kiểm:** trên Windows không cài Source Serif 4, mở Chương có đoạn mẫu "Tiếng, hầu, nắng, bằng, thấy, nhiều, cố, rồi" gõ trực tiếp và dán dạng NFD | Dấu nằm trên chữ ở cả hai đoạn; chụp ảnh đính vào PR (tên tiếng Anh) (chờ người kiểm) |
| 7 | Bốn lệnh kiểm ở `AGENTS.md` | Đạt, CI xanh |

## Không làm

Đổi `--font-footer`; đóng gói phông CJK; đổi dữ liệu hay chuẩn hóa NFC khi dán (N3); phông giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 5/5 mục phiếu và 1/1 mục `ma-ts`. Đọc thêm mục Chữ của bảng HTML và dòng phiên bản trong README thiết kế để dựng Khung tạm, `SO_HUU.toml` để đối chiếu phạm vi, dòng Còn mở P-B02, khung Bàn giao, danh sách duyệt L2, nợ hình, mẫu PR và quyết định liên quan ở PR #135–#136 để tự kiểm và bàn giao.
- **Đã xong** Commit `23f3f90` đóng gói sáu WOFF2 nguyên bản từ Fontsource 5.3.2, kèm OFL. Thư mục `fonts/` có 221.523 byte. Bản build nạp phông từ tài nguyên nội bộ khi chặn kết nối bên ngoài. Bản sao canvas của bảng Chữ là `1796282809-0ee1`.
- **Kiểm** Trên `main` `52bfc2d`, ca nạp đỏ với 0 `FontFace` của họ phông ở trạng thái `loaded`. Ca bề rộng là hồi quy, xanh với chênh tối đa 0 px trên Chromium Linux. Sau sửa, hai kiểu đều nạp, 16 chữ và câu mẫu chênh tối đa 0 px ở cả hai kiểu. Playwright Linux 162/162, kiểm Rust, SQLite, hợp đồng, `tools/check_*.py` và pnpm đạt.
- **Còn mở** Ca 6 và ảnh WebView2 chờ người kiểm. Khi gộp, ghi nợ hình P-B31 cho phần dấu chồng trong vùng viết chưa đối chiếu trên WebView2 và canvas. Ca hiển thị sẽ nối vào N3.
- **Tiêu hao** 1 phiên làm phiếu. Phiên không có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Tự kiểm §4** Đã rà quyết định trên phiếu và PR liên quan. Ca nạp đỏ đúng tại phép kiểm `loaded`; ca bề rộng xanh trên mã cũ như ghi trên. Sửa ở bước chọn phông cho cả cụm dấu. Phần nghiệm thu hành vi còn mở là ca Người kiểm trên WebView2.

**Câu hỏi cho chủ dự án.** Có cập nhật yêu cầu chép nguyên `unicode-range` trong phiếu để cho phép bổ sung dấu tổ hợp tiếng Việt không? Dải gốc khiến cụm NFD rơi sang phông dự phòng và câu mẫu nghiêng lệch 5,8125 px trong vùng viết. CSS giữ dải gốc và chỉ bổ sung các mã dấu tổ hợp tiếng Việt còn thiếu.
