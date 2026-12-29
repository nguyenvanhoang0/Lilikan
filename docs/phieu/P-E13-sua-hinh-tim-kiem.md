# P-E13 · Sửa hình màn Tìm kiếm: chỗ khớp thấy rõ, focus, ô «Trong», dải mật độ

- **Tạo lúc** 2026-12-28 13:37 (UTC+07:00)
- **Ảnh hưởng đến** màn Tìm kiếm thật và bản mẫu.
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 13:32; tách từ kết quả [P-T22](P-T22-duyet-no-hinh-lo-1.md) (#976). Sửa 28/12 (TL) theo mô phỏng #990, chủ dự án đồng ý 16:34: cho sửa thành phần dùng chung ở ba dòng, cỡ gần nhất, tệp chữ thật.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #990 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md), [P-B29](P-B29-noi-man-tim-lenh-that.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**18 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E13`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | dòng 71–81 | 71–81 | 687 |
| 2 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | dòng 41–86 | 41–86 | 920 |
| 3 | `app/src/lib/features/search/Highlight.svelte` | dòng 11–24 | 11–24 | 35 |
| 4 | `app/src/lib/features/search/SearchPage.svelte` | dòng 850–905 | 850–905 | 117 |
| 5 | `app/src/lib/features/search/SearchPage.svelte` | dòng 1010–1085 | 1010–1085 | 138 |
| 6 | `app/src/lib/features/search/SearchPage.svelte` | dòng 1187–1230 | 1187–1230 | 86 |
| 7 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 107–206 | 107–206 | 325 |
| 8 | `app/src/lib/features/search/SearchResults.svelte` | dòng 83–142 | 83–142 | 150 |
| 9 | `app/src/lib/ui/overlay/Dropdown.svelte` | dòng 1–60 | 1–60 | 285 |
| 10 | `app/src/lib/ui/token/tokens.css` | dòng 60–70 | 60–70 | 70 |
| 11 | `app/src/lib/features/search/SearchPage.svelte` | dòng 540–697 | 540–697 | 343 |
| 12 | `app/src/lib/features/search/SearchPage.svelte` | dòng 928–965 | 928–965 | 108 |
| 13 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 218–405 | 218–405 | 358 |
| 14 | `app/src/lib/features/search/SearchResults.svelte` | dòng 311–371 | 311–371 | 130 |
| 15 | `app/src/lib/features/search/ConditionChip.svelte` | dòng 1–60 | 1–60 | 116 |
| 16 | `app/src/lib/ui/overlay/menu.ts` | dòng 1–25 | 1–25 | 190 |
| 17 | `app/src/lib/ui/overlay/Picker.svelte` | dòng 108–131 | 108–131 | 79 |
| 18 | `app/src/lib/editor/DocEditor.svelte` | dòng 120–132 | 120–132 | 45 |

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
| 20 | Dùng `Dropdown` sẵn có. Các ô chọn khác của màn đang là `<select>` cũng đổi theo. Hơn ba mục vẫn là dropdown. Mười một chỗ `.selectOption(…)` ở hai bộ thử Tìm kiếm đổi sang thao tác của `Dropdown`. |
| 21 | Nhãn Quyển và khe giữa hai Quyển lấy từ `volumeId`, `volumes` đã có trong kết quả. «Đang xem…» là tên Chương đang chọn. Truyện dài mà nhãn không đủ chỗ thì cắt bằng «…», tên đủ ở `title`. |
| 22 | Đường dẫn ghép từ phần có thật: Truyện (phạm vi đang tìm), Quyển, «Đoạn k» theo `segmentNumber`. Thiếu phần nào thì bỏ phần đó cùng dấu ngăn. |
| 23 | Tô chỗ khớp trong tên hồ sơ khi `matched_text` nằm trong tên; khớp bằng bí danh thì không tô tên. `matched_text` là cả tên thì tô cả tên, không tự cắt theo chữ đang gõ. |
| 24 | Ghi chú số ở tiêu đề nhóm lấy từ số đếm đã có. «Mỗi trang» xuống thanh phân trang, vẫn hiện khi chỉ có một trang nếu tổng số lớn hơn 25. |
| 26 | Dòng mô tả của từng điều kiện lấy từ B5 mục «Thêm điều kiện», chỉ cho ba điều kiện app đang có. Dùng trường tùy chọn `detail` của `MenuItem`, gắn bằng `aria-describedby` để tên mục không đổi; [P-E17](P-E17-sua-hinh-vung-viet-va-thanh-phan-chung.md) cũng cần trường này, bên gộp sau dùng lại. `Picker` chọn hết thì ghi «tất cả». |
| Cỡ, bo góc | Token gần nhất đã có, lệch tới 1 px được chấp nhận. Chỉ thêm token mới cho chiều cao dải trạng thái 30 px và bo góc chỗ khớp 3 px. |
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

`app/src/lib/features/search/`, `app/src/lib/ui/token/tokens.css`, `app/src/lib/i18n/vi.json` (khối `search.*`); thành phần dùng chung `ui/overlay/` (`menu.ts`, `MenuList`, `MenuButton`, `Picker`, `Dropdown`) và `ui/basic/SegmentedControl.svelte`: **chỉ thêm tùy chọn**, mặc định giữ nguyên nên màn khác không đổi hình (so ở catalog); `app/tests/search.spec.js`, `search-b29.spec.js`. Không sửa sổ nợ hình (TL ghi kết quả khi đóng phiếu, tránh xung đột giữa năm phiếu).

## Hợp đồng

Không đổi lệnh, kiểu dữ liệu, danh mục, migration. Chữ mới thêm vào `app/src/lib/i18n/vi.json`, chỉ những câu nêu ở «Đã chốt».

## Miền hỗ trợ

- Trong miền: sáu chủ đề, Tương phản cao của Windows; cửa sổ 1.440, 840 và 360 px.
- Ngoài miền: máy khách không phải Windows; phóng chữ của trình duyệt quá 200%.

## Tiến độ

- [x] Ca đỏ cho các dòng Rõ
- [x] Sửa theo bảng
- [ ] Ảnh, bảng đo, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười một dòng 18–28 đúng theo sổ và bảng Đã chốt.
- [x] Chỗ khớp ở dòng đang chọn: nền khác nền dòng, chữ đạt 4,5:1, ở sáu chủ đề và Tương phản cao.
- [x] Đi hết màn bằng Tab, mũi tên: mọi phần tử có vòng focus 2 px; dropdown «Trong» chọn được bằng bàn phím, trả focus về nút.
- [x] Truyện 1 Quyển, 12 Quyển, Chương ngoài Quyển: dải mật độ và nhãn không tràn. Tên Truyện, Quyển dài 200 ký tự không đẩy ngang trang.
- [x] 360 px: đầu Xem nhanh có khoảng đệm, không cuộn ngang.
- [x] Bộ thử của P-B27, P-B29 đạt.
- [ ] Ảnh trước và sau ở 1.440 px của mỗi dòng trong bảng đặt ở thân PR, chủ đề Sáng; ba dòng Rõ nhất thêm chủ đề Tối. Không commit ảnh.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1178 đã duyệt Đạt).
- [x] Bảng ở Bàn giao: mỗi dòng của sổ, giá trị đo được sau khi sửa (`getComputedStyle` hoặc kích thước hộp).
- [ ] `pnpm` (check, lint, format:check, build), Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1178 đã duyệt Đạt.
- [ ] **Người kiểm:** xem trên app Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi cách tìm, xếp, đếm; điều kiện mới; đổi màu focus chung; tìm trong tài liệu (P-B74).

## Bàn giao

- **Đã đọc** 18/18, cộng 12 mục `bat-dau` và 1 mục `ma-ts`. Đọc thêm: dòng 27, 28 của sổ nợ hình (mục lục dừng ở dòng 26); khối trang Tìm kiếm của bản sao B5; phần còn lại của các tệp phải sửa.
- **Đã xong** mười một dòng 18–28, đo bằng `getComputedStyle` hoặc hộp ở chủ đề Sáng:

| Dòng | Đo được sau khi sửa |
|---|---|
| 18 | Mọi phần tử đi qua bằng Tab: vòng 2 px `--color-focus` |
| 19 | Chỗ khớp `#F4E6B8`, đang xem `#E2BE5E`, bo 3 px, không gạch chân; chữ trên 4,5:1 ở sáu chủ đề; Tương phản cao `Mark`, `Highlight` |
| 20 | `Dropdown` cao 32 px, viền `#77857D`, có dòng phụ |
| 21 | Cột mờ 55 %, cột đang xem `#E2BE5E`, khe hai Quyển 4 px; có tên Truyện, số Chương, số nhiều nhất, «Đang xem» (cả ở cấp Đoạn), nhãn Quyển |
| 22 | Tên 22 px/500; thân 16/27,2 px; đầu, chân `#FFFFFF`; đoạn đang xem `#E3EAE4`; «Mùa gió chướng › Quyển 2 · Đoạn 1» |
| 23 | «khớp tên» cách tên 8 px, nền `#DCE8DF`, 12 px/600; đoạn trích `#3A4A42`; rê bằng 9 % màu chữ |
| 24 | Chỉ số đậm; ghi chú ở tiêu đề nhóm; «Mỗi trang» dưới danh sách |
| 25 | Ô tìm 16 px, bo 12 px, viền `#77857D`; nhãn khớp cao 28 px; nút đoạn có vạch 1 px; «Trở lại» không viền |
| 26 | Hai nhóm, có dòng mô tả; nút mở không viền; «tất cả»; mục đã chọn không nền |
| 27 | Ba ô số liệu, thêm «Nháp» khi có; nút «Xem các Chương» |
| 28 | Dải 30 px nền `#E9EEE9`, có chấm; nét đứt `#77857D`; đầu Xem nhanh đệm 5 px |

- **Kiểm** Bộ kiểm ở `AGENTS.md` đạt trên Linux. Hai chỗ đỏ ở lần đầu, đạt khi chạy lại: 3 ca `p_c13_…` (đỏ khi chạy bằng root, đạt bằng người dùng thường) và 13/1.806 ca Playwright (5 ca hết giờ chờ lúc máy quá tải, 8 ca `scrollbar` thiếu bản trình duyệt được ghim). 26 ca mới, đều đỏ trên mã cũ.
- **Ca cũ đã sửa:** mười một chỗ `.selectOption` sang `Dropdown`; ca «beyond the first shelf page» so tên mục trong danh sách mới.
- **Chỗ lệch bản sao:**
  - «Đang xem» nằm dưới dải như sổ ghi; bản sao đặt ở đầu dải.
  - Chỉ chữ số đậm như sổ ghi; bản sao đậm cả cụm «53 đoạn trong 20 Chương».
  - Khi lõi chỉ trả một phần đoạn khớp (quá 100), bỏ «nhiều nhất», ghi chú của từng Quyển và số liệu Quyển ở Xem nhanh vì số sẽ sai.
  - Đệm đầu Xem nhanh 5 px thay 6 px để giữ chiều cao 44 px đã có ca đo.
- **Sửa sau duyệt vòng 1** (phiên 291222-26827), đã lấy `main` và giữ cả `quiet` lẫn `ghost` ở `MenuButton`:
  - Chặn: dải lấy Chương đang xem từ chỗ khớp đang chọn, dùng chung cho màu cột, điểm Tab và dòng «Đang xem». Ca «density strip follows the chapter of the selected segment» đỏ trên mã cũ (dòng «Đang xem» rỗng); phủ Chương đầu, giữa, cuối, nháp và mũi tên.
  - Nên sửa và hai gợi ý: Xem nhanh của Quyển không ghi số khi mới đọc một phần; bỏ «0 / 0» khi chỉ có nháp; ghi chú ở tiêu đề Quyển không gãy dòng. Ba ca, đều đỏ trên mã cũ.
  - Bộ kiểm đạt trên mã đã ghép `main`: Playwright 2.073/2.073, Node 563/563, Rust 3.871 ca (3 ca `p_c13_…` chạy bằng người dùng thường).
- **Còn mở** Chưa đặt được ảnh trước và sau vào thân PR (phiên không tải ảnh lên GitHub được, phiếu dặn không commit ảnh). Người kiểm xem trên Windows; phần hình ở [nợ hình](../phat-trien/no-hinh/P-E13.md). Dòng kết quả cấp Quyển vẫn đếm từ phần đã đọc khi quá 100 đoạn, có từ trước phiếu, chưa sửa.
- **Tiêu hao** một phiên; ngữ cảnh ước chừng vượt mốc 150k. Không có số đo hạn mức.

**Câu hỏi cho TL:** dòng phụ của ô «Trong» lấy chữ của bản sao B5 («Truyện đang mở», «Chương và nháp của Quyển», «Chỉ Chương này», «Bản thảo ngoài Truyện»), vì sổ dòng 20 đòi có dòng phụ mà «Đã chốt» không nêu chữ. Giữ hay đổi chữ?

**Câu hỏi cho chủ dự án:** không có.

**Đóng phiếu (TL, 30/12):** PR #1178 đã gộp vào `main` qua PR ghép #1263. TL trả lời: giữ chữ của B5 ở dòng phụ. Dòng kết quả cấp Quyển đếm thiếu khi quá 100 đoạn để phiếu dọn sau.
