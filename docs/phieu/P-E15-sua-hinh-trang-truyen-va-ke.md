# P-E15 · Sửa hình trang Truyện và thẻ Kệ

- **Tạo lúc** 2026-12-28 13:37 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện (kiểu Cột, Lưới), Kệ ở Thư viện.
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 13:32; tách từ kết quả [P-T22](P-T22-duyet-no-hinh-lo-1.md) (#976). Sửa 28/12 (TL) theo mô phỏng #992, chủ dự án đồng ý 16:34: tên đọc của «Mở trang Quyển ›», cỡ chữ dưới bìa, tệp chữ thật.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #992 đã duyệt 28/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B20](P-B20-thu-vien-va-trang-truyen-theo-canvas-0912.md), [P-B57](P-B57-doi-ten-tai-cho.md), [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E15`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | dòng 64–69 | 64–69 | 321 |
| 2 | `app/src/lib/features/library/StoryPage.svelte` | dòng 453–553 | 453–553 | 203 |
| 3 | `app/src/lib/features/library/StoryPage.svelte` | dòng 551–643 | 551–643 | 214 |
| 4 | `app/src/lib/features/library/StoryPage.svelte` | dòng 818–903 | 818–903 | 193 |
| 5 | `app/src/lib/features/library/StoryPage.svelte` | dòng 928–1032 | 928–1032 | 272 |
| 6 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 478–530 | 478–530 | 148 |
| 7 | `docs/thiet-ke/van-ban/A0-Trang-tong.md` | dòng 25–60 | 25–60 | 114 |
| 8 | `app/src/lib/features/library/StoryPage.svelte` | dòng 664–670 | 664–670 | 8 |
| 9 | `app/src/lib/features/library/StoryPage.svelte` | dòng 768–789 | 768–789 | 68 |
| 10 | `app/src/lib/features/library/StoryPage.svelte` | dòng 915–920 | 915–920 | 11 |
| 11 | `app/tests/library.spec.js` | dòng 135–146 | 135–146 | 66 |

## Mục tiêu

Trang «Mùa gió chướng», kiểu Cột: dưới tên «Quyển 1 · Mùa nước nổi» có ngay hai lệnh «Mở trang Quyển ›» và «+ Chương cuối Quyển 1», rồi mới tới danh sách Chương. Mũi tên ▾ cho biết Quyển gập được. Kiểu Lưới hiện đủ tên Quyển ở 1.440 px.

Sửa các dòng 11–16 của sổ nợ hình.

## Bất biến

1. **Chỉ đổi hình.** Không đổi hành vi, dữ liệu, bàn phím, tên đọc cho trình đọc màn hình, trừ chỗ bảng dưới nói rõ. Ca thử cũ chỉ sửa khi nó đang so đúng con số hay chữ bị đổi; ghi từng ca ở PR.
2. **Màu và cỡ qua token** ở `tokens.css`, không ghi mã màu trong màn. Token mới có đủ sáu chủ đề và dùng được ở Tương phản cao.
3. **Giá trị lấy từ sổ nợ hình**, không cần mở canvas. Chỗ sổ ghi khác bảng «Đã chốt» dưới đây thì theo «Đã chốt».
4. **Chữ vẫn đọc được:** chữ thường 4,5:1, viền điều khiển và vòng focus 3:1, ở cả sáu chủ đề (ca tương phản sẵn có).

## Đã chốt

| Dòng | Chốt |
|---|---|
| 11 | Hai lệnh lên ngay dưới tên Quyển, vẫn nằm trong phần gập (gập thì ẩn cả hai). Chữ hiện «Mở trang Quyển ›»; tên đọc (`aria-label`) giữ khóa `library.story.open_volume` như nay («Mở trang Quyển 2 ›»), để không trùng tên đọc của bìa. Cả hai lệnh cỡ `--font-size-secondary`, đậm 600. Lỗi tạo Chương hiện ngay dưới hai lệnh. Thứ tự Tab theo thứ tự nhìn. |
| 12 | Đặt cỡ chữ thân `--font-size-body` cho cả trang, rồi chỉnh ba cỡ nêu trong sổ bằng token gần nhất (lệch tới 1 px được chấp nhận). Tên dưới bìa dùng `--font-size-body`; bị cắt ở 1.440 px thì `--font-size-secondary`. Kiểm các khối khác của trang không bị nhỏ đi ngoài ý. |
| 13 | Mũi tên ▾, ▸ vẽ bằng CSS hoặc `aria-hidden`; giữ `<details>`. Rê thì nền dòng `--color-bg-side`. |
| 14 | Bóng theo `--shadow-rgb` của từng chủ đề, không ghi mã màu cứng. Tôn trọng «giảm chuyển động»: không thêm chuyển động. Rê sáng thêm bằng `filter: brightness(1.06)` cho cả ảnh lẫn bìa chữ; chữ trên bìa vẫn đạt 4,5:1 ở sáu chủ đề. |
| 15, 16 | Viền `--color-control-line`; thẻ Kệ khi rê thêm bóng như sổ. |
| Thẻ Kệ | Chỉ sửa viền và bóng. Tên trên bìa, số Chương, tiến độ là phiếu riêng (B10-Q3). |

**Token dùng chung của năm phiếu sửa hình.** Phiếu nào gộp trước thì thêm token nó cần, đúng tên và giá trị này; phiếu sau lấy `main` và dùng lại, không đặt tên khác.

| Token | Sáng, Theo hệ thống | Giấy ấm | Ngà | Đồng cỏ | Tối |
|---|---|---|---|---|---|
| `--color-control-line` (viền điều khiển) | `#77857D` | `#7A8274` | `#7A887D` | `#76857B` | `#8C9C92` |
| `--color-bg-side` (nền cột trái, dải trạng thái) | `#E9EEE9` | `#EFE9DB` | `#F2F4EC` | `#E4EEE3` | `#141C18` |
## Phạm vi sửa

`StoryPage.svelte`, `LibraryPage.svelte` ở `app/src/lib/features/library/`, `app/src/lib/ui/token/tokens.css`, `app/src/lib/i18n/vi.json` (khối `library.story.*`), `app/tests/library.spec.js`. PR #938, #971 cũng thêm liên kết ở đầu `StoryPage.svelte`: bên gộp sau lấy `main`. Không sửa sổ nợ hình (TL ghi kết quả khi đóng phiếu, tránh xung đột giữa năm phiếu).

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

- [ ] Sáu dòng 11–16 đúng theo sổ và bảng Đã chốt.
- [ ] Quyển rỗng, Quyển 200 Chương, tên Quyển 200 ký tự; Truyện không có Quyển: không lệch, không tràn.
- [ ] Gập, mở, F2 đổi tên, tạo Chương, lỗi tạo Chương chạy như trước; focus không mất sau khi tạo Chương.
- [ ] Kho chỉ đọc: lệnh tạo Chương mờ, «Mở trang Quyển ›» vẫn bấm được.
- [ ] 1.440 px kiểu Lưới: «Quyển 1 · Mùa nước nổi» không bị cắt. 360 px không cuộn ngang.
- [ ] Bộ thử của P-B20, P-B57, P-B58, P-E02 đạt.
- [ ] Ảnh trước và sau ở 1.440 px của mỗi dòng trong bảng đặt ở thân PR, chủ đề Sáng; ba dòng Rõ nhất thêm chủ đề Tối. Không commit ảnh.
- [ ] Bảng ở Bàn giao: mỗi dòng của sổ, giá trị đo được sau khi sửa (`getComputedStyle` hoặc kích thước hộp).
- [ ] `pnpm` (check, lint, format:check, build), Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** xem trên app Windows.

## Không làm

Tên, số Chương, tiến độ trên thẻ Kệ; kéo thả Chương; trang Quyển.

## Bàn giao

Điền trước khi mở PR.
