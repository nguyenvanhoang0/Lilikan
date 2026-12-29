# P-E17 · Sửa hình vùng viết và thành phần chung: thụt đầu dòng, Picker, menu ⋯, thẻ việc nền

- **Tạo lúc** 2026-12-28 13:37 (UTC+07:00)
- **Ảnh hưởng đến** mọi Chương đang mở, mọi màn dùng Picker và thẻ việc nền.
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 13:32; tách từ kết quả [P-T22](P-T22-duyet-no-hinh-lo-1.md) (#976). Sửa 28/12 (TL) theo mô phỏng #1000, chủ dự án đồng ý 16:34: câu chữ menu ⋯, viền menu của Picker, ba nơi đặt thẻ việc nền.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1000 đã duyệt 28/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B25](P-B25-editor-go-dinh-dang-dan-hoan-tac.md), [P-B39](P-B39-bo-chon-co-o-loc-nhom-va-chon-nhieu.md), [P-B51](P-B51-sao-chep-va-xuat-chuong-tu-soan-thao.md), [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**18 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E17`; không mở cả tệp. Đọc đủ 18/18 mục trước khi sửa, ghi "Đã đọc 18/18" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | dòng 86–86 | 86–86 | 60 |
| 2 | `docs/phat-trien/Lilikan-No-hinh.md` | dòng 88–92 | 88–92 | 270 |
| 3 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 230–253 | 230–253 | 164 |
| 4 | `app/src/lib/editor/DocEditor.svelte` | dòng 84–149 | 84–149 | 226 |
| 5 | `app/src/lib/ui/overlay/Picker.svelte` | dòng 365–420 | 365–420 | 96 |
| 6 | `app/src/lib/ui/overlay/Picker.svelte` | dòng 454–545 | 454–545 | 176 |
| 7 | `app/src/lib/ui/basic/BackgroundJob.svelte` | dòng 28–156 | 28–156 | 242 |
| 8 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 854–915 | 854–915 | 133 |
| 9 | `app/src/app/StudioPage.svelte` | dòng 940–950 | 940–950 | 15 |
| 10 | `app/src/app/StudioPage.svelte` | dòng 976–1086 | 976–1086 | 247 |
| 11 | `app/src/lib/ui/overlay/menu.ts` | dòng 1–25 | 1–25 | 188 |
| 12 | `app/src/lib/ui/overlay/Floating.svelte` | dòng 182–195 | 182–195 | 51 |
| 13 | `app/src/lib/ui/overlay/MenuButton.svelte` | dòng 1–111 | 1–111 | 295 |
| 14 | `app/src/lib/ui/overlay/MenuList.svelte` | dòng 95–160 | 95–160 | 167 |
| 15 | `app/src/lib/features/transfer/JobCard.svelte` | dòng 92–135 | 92–135 | 107 |
| 16 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 1229–1244 | 1229–1244 | 27 |
| 17 | `app/src/app/StudioPage.svelte` | dòng 458–489 | 458–489 | 97 |
| 18 | `app/src/app/StudioPage.svelte` | dòng 1205–1215 | 1205–1215 | 30 |

## Mục tiêu

Mở Chương «Bến đợi»: mỗi đoạn thụt đầu dòng, hai đoạn cách nhau 8 px, đọc như trang sách. Xuất Chương xong, thẻ báo có một nút «Đóng», không che thanh điều hướng ở cửa sổ hẹp.

Sửa các dòng 33, 35, 36, 37, 38, 39 của sổ nợ hình.

## Bất biến

1. **Chỉ đổi hình.** Không đổi hành vi, dữ liệu, bàn phím, tên đọc cho trình đọc màn hình, trừ chỗ bảng dưới nói rõ. Ca thử cũ chỉ sửa khi nó đang so đúng con số hay chữ bị đổi; ghi từng ca ở PR.
2. **Màu và cỡ qua token** ở `tokens.css`, không ghi mã màu trong màn. Token mới có đủ sáu chủ đề và dùng được ở Tương phản cao.
3. **Giá trị lấy từ sổ nợ hình**, không cần mở canvas. Chỗ sổ ghi khác bảng «Đã chốt» dưới đây thì theo «Đã chốt».
4. **Chữ vẫn đọc được:** chữ thường 4,5:1, viền điều khiển và vòng focus 3:1, ở cả sáu chủ đề (ca tương phản sẵn có).

## Đã chốt

| Dòng | Chốt |
|---|---|
| 35 | Thụt 1,4em và cách 8 px cho **đoạn thường nằm trực tiếp trong tài liệu**. Đoạn căn giữa, căn phải, đoạn trong danh sách và trích dẫn không thụt (nay chưa có các loại này, chọn `.ProseMirror > p` là đủ). Chỉ là kiểu hiện: không thêm khoảng trắng vào nội dung, không đổi tệp xuất, bản chép. |
| 36 | Cách 14 px trên và dưới, đổi `✦ ✦ ✦` thành `✦✦✦` rồi giãn 0,6em bằng `letter-spacing`; phần giãn thừa ở cuối được bù để ba dấu vẫn ở giữa. |
| 37 | Nút, menu, ô lọc, ô chọn trống của `Picker` dùng `--color-control-line`. Viền menu đang do `Floating.svelte` đặt: ghi đè trong `Picker`, không đổi `Floating`. |
| 38 | Nút ⋯ ở Soạn thảo 34 × 30 px, không viền; vùng bấm vẫn đủ 32 px theo chiều cao bằng khoảng đệm. **Chỉ nút này**, không đổi `MenuButton` ở các nơi khác: thêm một biến thể cho `MenuButton`. Menu dùng `heading` sẵn có để chia nhóm. Dòng phụ: thêm trường tùy chọn `detail` vào `MenuItem`, gắn bằng `aria-describedby`: tên mục không đổi, trình đọc màn hình đọc thêm dòng phụ. |
| Chữ của menu ⋯ | Nhóm **«Mang ra ngoài»**: «Sao chép Markdown» · *giữ đoạn và nhấn mạnh*; «Sao chép văn bản thuần» · *chỉ chữ, bỏ định dạng*; «Xuất Markdown…» · *lưu thành tệp .md*. Nhóm **«Bản thảo»**: «Dời vào Truyện…» · *giữ nguyên lịch sử*; mục tạo Chương từ bản thảo · *thành một Chương của Truyện*. Tên mục giữ như nay; nhóm không có mục nào thì không hiện tiêu đề. |
| 33, 39 | Khi trong thẻ đã có nút «Đóng» thì không hiện dấu ×. Lỗi: «Đóng» là nút phụ, việc sửa lỗi («Đổi nơi lưu…», «Thử lại») là nút chính. Chữ thân `--font-size-secondary`, câu phụ `--font-size-label`. Tên dài cắt sau hai dòng, tên đủ ở `title`. |
| 39 | 390 px: thẻ nằm trong vùng trang, không chạm thanh điều hướng, ở cả Soạn thảo, Cài đặt và `JobCard` của Nhập, Xuất: cả ba nơi đang dùng cùng một công thức bề rộng nên cùng sai. Thanh đặt được ở bốn cạnh; đo ở 390 px với thanh trái và thanh phải. |

**Token dùng chung của năm phiếu sửa hình.** Phiếu nào gộp trước thì thêm token nó cần, đúng tên và giá trị này; phiếu sau lấy `main` và dùng lại, không đặt tên khác.

| Token | Sáng, Theo hệ thống | Giấy ấm | Ngà | Đồng cỏ | Tối |
|---|---|---|---|---|---|
| `--color-control-line` (viền điều khiển) | `#77857D` | `#7A8274` | `#7A887D` | `#76857B` | `#8C9C92` |
## Phạm vi sửa

`app/src/lib/editor/DocEditor.svelte` (phần kiểu), `app/src/lib/ui/overlay/` (`Picker`, `MenuButton`, `MenuList`, `menu.ts`), `app/src/lib/ui/basic/BackgroundJob.svelte`, nơi gọi thẻ việc nền ở `StudioPage.svelte`, `SettingsPage.svelte`, `features/transfer/`, `tokens.css`, `app/src/lib/i18n/vi.json` (khối `studio.menu.*`), bộ thử `editor`, `picker`, `chapter-export`, `backup-settings`, `catalog`. P-B95 (PR #834) đang làm Soạn thảo mới: bên gộp sau lấy `main` và giữ menu ⋯ theo phiếu này. Không sửa sổ nợ hình (TL ghi kết quả khi đóng phiếu, tránh xung đột giữa năm phiếu).

## Hợp đồng

Không đổi lệnh, kiểu dữ liệu, danh mục, migration. Chữ mới thêm vào `app/src/lib/i18n/vi.json`, chỉ những câu nêu ở «Đã chốt».

## Miền hỗ trợ

- Trong miền: sáu chủ đề, Tương phản cao của Windows; cửa sổ 1.440, 840 và 360 px.
- Ngoài miền: máy khách không phải Windows; phóng chữ của trình duyệt quá 200%.

## Tiến độ

- [ ] Ca đỏ cho các dòng Rõ
- [ ] Sửa theo bảng
- [ ] Ảnh, bảng đo, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Sáu dòng của sổ đúng theo sổ và bảng Đã chốt.
- [ ] Gõ Telex, VNI ở đầu đoạn thụt: chữ và con trỏ đúng chỗ, dấu không nhảy. Chọn chữ qua hai đoạn, Tìm trong tài liệu, «Về đoạn đang viết»: vị trí đúng như trước.
- [ ] Xuất Markdown và chép ra ngoài: nội dung giống hệt trước khi sửa.
- [ ] Menu ⋯: mũi tên bỏ qua tiêu đề nhóm; trình đọc màn hình đọc tên và dòng phụ.
- [ ] Các nơi khác dùng `MenuButton` không đổi (so ảnh ở catalog).
- [ ] Thẻ việc nền: đang chạy, xong, lỗi, tên Truyện 200 ký tự; 390 px không đè thanh điều hướng.
- [ ] Chương 3.000 đoạn: gõ không chậm hơn trước.
- [ ] Bộ thử của P-B25, P-B39, P-B51, P-B74, P-B85 đạt.
- [ ] Ảnh trước và sau ở 1.440 px của mỗi dòng trong bảng đặt ở thân PR, chủ đề Sáng; ba dòng Rõ nhất thêm chủ đề Tối. Không commit ảnh.
- [ ] Bảng ở Bàn giao: mỗi dòng của sổ, giá trị đo được sau khi sửa (`getComputedStyle` hoặc kích thước hộp).
- [ ] `pnpm` (check, lint, format:check, build), Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** xem trên app Windows.

## Không làm

Cho tác giả chỉnh thụt dòng; tờ giấy, tab, tiêu đề Chương (P-B95); kiểu hiện ở Xem trước, So sánh phiên bản.

## Bàn giao

Điền trước khi mở PR.
