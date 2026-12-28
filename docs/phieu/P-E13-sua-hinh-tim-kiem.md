# P-E13 · Sửa hình màn Tìm kiếm: chỗ khớp thấy rõ, focus, ô «Trong», dải mật độ

- **Tạo lúc** 2026-12-28 13:37 (UTC+07:00)
- **Ảnh hưởng đến** màn Tìm kiếm thật và bản mẫu.
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 13:32; tách từ kết quả [P-T22](P-T22-duyet-no-hinh-lo-1.md) (#976).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-B29](P-B29-noi-man-tim-lenh-that.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E13`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | dòng 71–81 | 71–81 | 716 |
| 2 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | dòng 41–86 | 41–86 | 920 |
| 3 | `app/src/lib/features/search/Highlight.svelte` | dòng 11–24 | 11–24 | 24 |
| 4 | `app/src/lib/features/search/SearchPage.svelte` | dòng 850–905 | 850–905 | 116 |
| 5 | `app/src/lib/features/search/SearchPage.svelte` | dòng 1010–1085 | 1010–1085 | 173 |
| 6 | `app/src/lib/features/search/SearchPage.svelte` | dòng 1187–1230 | 1187–1230 | 96 |
| 7 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 107–206 | 107–206 | 238 |
| 8 | `app/src/lib/features/search/SearchResults.svelte` | dòng 83–142 | 83–142 | 127 |
| 9 | `app/src/lib/ui/overlay/Dropdown.svelte` | dòng 1–60 | 1–60 | 265 |
| 10 | `app/src/lib/ui/token/tokens.css` | dòng 60–70 | 60–70 | 54 |

## Mục tiêu

Tác giả tìm «Lão Lục» trong «Mùa gió chướng». Chữ khớp tô vàng, thấy rõ cả ở dòng đang chọn; chỗ đang xem đậm hơn. Bấm Tab thì vòng focus 2 px chạy qua từng dòng. Ở Nâng cao, dải mật độ cho biết đang xem Chương nào, thuộc Quyển nào.

Sửa mười một dòng 18–28 của sổ nợ hình.

## Bất biến

1. **Chỉ đổi hình.** Không đổi hành vi, dữ liệu, bàn phím, tên đọc cho trình đọc màn hình, trừ chỗ bảng dưới nói rõ. Ca thử cũ chỉ sửa khi nó đang so đúng con số hay chữ bị đổi; ghi từng ca ở PR.
2. **Màu và cỡ qua token** ở `tokens.css`, không ghi mã màu trong màn. Token mới có đủ sáu chủ đề và dùng được ở Tương phản cao.
3. **Giá trị lấy từ sổ nợ hình**, không cần mở canvas. Chỗ sổ ghi khác bảng «Đã chốt» dưới đây thì theo «Đã chốt».
4. **Chữ vẫn đọc được:** chữ thường 4,5:1, viền điều khiển và vòng focus 3:1, ở cả sáu chủ đề (ca tương phản sẵn có).

## Đã chốt

| Dòng | Chốt |
|---|---|
| 18 | Vòng `--focus-ring-width` với `--color-focus` như các màn khác. Giữ `--color-focus` của app, **không** đổi sang `#1D5FD0` (điểm đối chiếu chung, để riêng). |
| 19 | Dùng `--color-find`, `--color-find-current`, `--color-on-find-current` đã có. Chỉ chỗ đang xem ở Xem nhanh và đoạn đang chọn dùng màu «current». Tương phản cao: `Mark`, `Highlight` như `DocEditor.svelte`. |
| 20 | Dùng `Dropdown` sẵn có. Các ô chọn khác của màn đang là `<select>` cũng đổi theo. Hơn ba mục vẫn là dropdown. |
| 21 | Nhãn Quyển và khe giữa hai Quyển lấy từ `volumeId`, `volumes` đã có trong kết quả. «Đang xem…» là tên Chương đang chọn. Truyện dài mà nhãn không đủ chỗ thì cắt bằng «…», tên đủ ở `title`. |
| 22 | Đường dẫn ghép từ phần có thật: Truyện (phạm vi đang tìm), Quyển, «Đoạn k» theo `segmentNumber`. Thiếu phần nào thì bỏ phần đó cùng dấu ngăn. |
| 23 | Tô chỗ khớp trong tên hồ sơ khi `matched_text` nằm trong tên; khớp bằng bí danh thì không tô tên. |
| 24 | Ghi chú số ở tiêu đề nhóm lấy từ số đếm đã có. «Mỗi trang» xuống thanh phân trang, vẫn hiện khi chỉ có một trang nếu tổng số lớn hơn 25. |
| 26 | Dòng mô tả của từng điều kiện lấy từ B5 mục «Thêm điều kiện», chỉ cho ba điều kiện app đang có. |
| 27 | Bốn số liệu lấy từ kết quả và `volumes`; «Nháp» không có dữ liệu thì bỏ ô đó, không ghi 0. |
| 28 | **Không** thêm câu «Mọi thay đổi đã lưu»: màn này không có gì để lưu. Dải 30 px và chấm trạng thái thì làm. |

**Token dùng chung của năm phiếu sửa hình.** Phiếu nào gộp trước thì thêm token nó cần, đúng tên và giá trị này; phiếu sau lấy `main` và dùng lại, không đặt tên khác.

| Token | Sáng, Theo hệ thống | Giấy ấm | Ngà | Đồng cỏ | Tối |
|---|---|---|---|---|---|
| `--color-control-line` (viền điều khiển) | `#77857D` | `#7A8274` | `#7A887D` | `#76857B` | `#8C9C92` |
| `--color-text-soft` (chữ phụ đậm) | `#3A4A42` | `#3D453A` | `#3D4F43` | `#3A4A41` | `#CBD6CE` |
| `--color-chip` (nền nhãn) | `#DCE8DF` | `#DCE6DD` | `#E0EBE2` | `#D3E5D8` | `#28402F` |
| `--color-bg-side` (nền cột trái, dải trạng thái) | `#E9EEE9` | `#EFE9DB` | `#F2F4EC` | `#E4EEE3` | `#141C18` |
## Phạm vi sửa

`app/src/lib/features/search/`, `app/src/lib/ui/token/tokens.css`, tệp chữ của Tìm kiếm, `app/tests/search.spec.js`, `search-b29.spec.js`. Không sửa sổ nợ hình (TL ghi kết quả khi đóng phiếu, tránh xung đột giữa năm phiếu).

## Hợp đồng

Không đổi lệnh, kiểu dữ liệu, danh mục, migration. Chữ mới thêm vào tệp chữ của màn đó, chỉ những câu nêu ở «Đã chốt».

## Miền hỗ trợ

- Trong miền: sáu chủ đề, Tương phản cao của Windows; cửa sổ 1.440, 840 và 360 px.
- Ngoài miền: máy khách không phải Windows; phóng chữ của trình duyệt quá 200%.

## Tiến độ

- [ ] Ca đỏ cho các dòng Rõ
- [ ] Sửa theo bảng
- [ ] Ảnh, bảng đo, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười một dòng 18–28 đúng theo sổ và bảng Đã chốt.
- [ ] Chỗ khớp ở dòng đang chọn: nền khác nền dòng, chữ đạt 4,5:1, ở sáu chủ đề và Tương phản cao.
- [ ] Đi hết màn bằng Tab, mũi tên: mọi phần tử có vòng focus 2 px; dropdown «Trong» chọn được bằng bàn phím, trả focus về nút.
- [ ] Truyện 1 Quyển, 12 Quyển, Chương ngoài Quyển: dải mật độ và nhãn không tràn. Tên Truyện, Quyển dài 200 ký tự không đẩy ngang trang.
- [ ] 360 px: đầu Xem nhanh có khoảng đệm, không cuộn ngang.
- [ ] Bộ thử của P-B27, P-B29 đạt.
- [ ] Ảnh trước và sau ở 1.440 px của mỗi dòng trong bảng đặt ở thân PR, chủ đề Sáng; ba dòng Rõ nhất thêm chủ đề Tối. Không commit ảnh.
- [ ] Bảng ở Bàn giao: mỗi dòng của sổ, giá trị đo được sau khi sửa (`getComputedStyle` hoặc kích thước hộp).
- [ ] `pnpm` (check, lint, format:check, build), Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** xem trên app Windows.

## Không làm

Đổi cách tìm, xếp, đếm; điều kiện mới; đổi màu focus chung; tìm trong tài liệu (P-B74).

## Bàn giao

Điền trước khi mở PR.
