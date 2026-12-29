# P-E16 · Sửa hình Cài đặt › Dữ liệu: thẻ sao lưu nêu lý do lỗi, hộp Dựng lại bộ tệp

- **Tạo lúc** 2026-12-28 13:37 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, dải trạng thái sao lưu, màn mất thư mục kho.
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 13:32; tách từ kết quả [P-T22](P-T22-duyet-no-hinh-lo-1.md) (#976). Sửa 28/12 (TL) theo mô phỏng #999, chủ dự án đồng ý 16:34: thêm nhóm «Chung», lý do ngắn, đổi nơi lưu thì bỏ lý do cũ, dấu cách khi tên bị cắt.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #999 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md), [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**19 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E16`; không mở cả tệp. Đọc đủ 19/19 mục trước khi sửa, ghi "Đã đọc 19/19" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | dòng 82–87 | 82–87 | 382 |
| 2 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 70–86 | 70–86 | 162 |
| 3 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 149–158 | 149–158 | 73 |
| 4 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 100–140 | 100–140 | 137 |
| 5 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 334–372 | 334–372 | 169 |
| 6 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 545–605 | 545–605 | 103 |
| 7 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 905–945 | 905–945 | 100 |
| 8 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 1035–1110 | 1035–1110 | 165 |
| 9 | `app/src/lib/features/settings/VaultFolderRecovery.svelte` | dòng 134–181 | 134–181 | 82 |
| 10 | `app/src/lib/features/settings/backup-text.ts` | dòng 112–208 | 112–208 | 282 |
| 11 | `app/src/app/TitleBar.svelte` | dòng 58–75 | 58–75 | 39 |
| 12 | `app/src/app/TitleBar.svelte` | dòng 27–33 | 27–33 | 20 |
| 13 | `app/src/app/TitleBar.svelte` | dòng 184–197 | 184–197 | 21 |
| 14 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 265–332 | 265–332 | 204 |
| 15 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 454–515 | 454–515 | 117 |
| 16 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 744–845 | 744–845 | 194 |
| 17 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 1221–1239 | 1221–1239 | 37 |
| 18 | `app/src/lib/features/settings-general/SettingsGeneral.svelte` | dòng 196–212 | 196–212 | 37 |
| 19 | `app/src/lib/ui/token/tokens.css` | dòng 340–361 | 340–361 | 44 |

## Mục tiêu

Ổ đích đầy nên lượt sao lưu lỗi. Tác giả đóng thẻ việc nền, vẫn thấy ở thẻ sao lưu câu «Ổ đích đã đầy nên chưa sao lưu hoặc xuất được.» và nút chính «Thử lại». Thu cửa sổ còn 360 px, câu đó vẫn đọc được, không bị ép thành cột tám dòng.

Sửa các dòng 29, 30, 31, 32, 34 của sổ nợ hình, cộng hai câu chủ dự án chốt 28/12 13:32. Dòng 33 ở P-E17.

## Bất biến

1. **Chỉ đổi hình.** Không đổi hành vi, dữ liệu, bàn phím, tên đọc cho trình đọc màn hình, trừ chỗ bảng dưới nói rõ. Ca thử cũ chỉ sửa khi nó đang so đúng con số hay chữ bị đổi; ghi từng ca ở PR.
2. **Màu và cỡ qua token** ở `tokens.css`, không ghi mã màu trong màn. Token mới có đủ sáu chủ đề và dùng được ở Tương phản cao.
3. **Giá trị lấy từ sổ nợ hình**, không cần mở canvas. Chỗ sổ ghi khác bảng «Đã chốt» dưới đây thì theo «Đã chốt».
4. **Chữ vẫn đọc được:** chữ thường 4,5:1, viền điều khiển và vòng focus 3:1, ở cả sáu chủ đề (ca tương phản sẵn có).

## Đã chốt

| Dòng | Chốt |
|---|---|
| 29 | Câu lý do lấy từ `backupError` đang dùng cho thẻ việc nền. Màn giữ lỗi của lượt gần nhất theo từng phạm vi, kể cả khi đã đóng thẻ việc nền, tới lượt sao lưu kế tiếp của phạm vi đó, hoặc tới khi tác giả đổi nơi lưu: lý do của ổ cũ không hiện cho ổ mới. Mở lại app mà chỉ còn trạng thái `failed` thì không đoán lý do: ghi như nay. Vẫn nêu gói còn giữ. |
| 30 | Dấu trạng thái vẽ bằng CSS: chấm đặc, chấm rỗng, ô vuông; chữ trạng thái luôn đi kèm nên không chỉ dựa vào màu. Bỏ ký tự «…», «!», «✓» trong dấu, sửa ba phép so chữ ở `backup-settings.spec.js`; khung 34 × 34 px giữ nguyên. Dải trạng thái là dải của `SettingsPage.svelte`, ghi thêm lý do ngắn chỉ khi biết lý do: «ổ đích đầy», «không thấy nơi lưu», «không có quyền ghi». Lỗi khác chỉ ghi «Sao lưu lỗi». |
| 31 | Dấu cách trước đoạn cuối phải còn cả khi phần đầu bị cắt: tách « · » cuối thành phần riêng không co, vì `white-space: pre` ở phần đầu vẫn mất dấu cách khi bị cắt. Tên dài vẫn cắt bằng «…». Đây là chỗ duy nhất được sửa ở `TitleBar.svelte`. |
| 32 | Cột trái dùng `--color-bg-side`. Biểu tượng Dữ liệu hình trụ, cùng nét với các biểu tượng khác. Nút «Trở lại» không viền là nút riêng của màn, không thêm biến thể cho `Button`. |
| 34 | **Khác canvas:** không điền sẵn thư mục cũ, vì hộp này mở khi thư mục cũ không còn thấy. Chưa chọn thì ghi «Chưa chọn thư mục», nút «Dựng lại» khóa như nay. Bỏ câu «Hỏi khi sao lưu» ở đây. |
| Tiêu đề «Dữ liệu» | Đổi theo chuẩn chung của app: `--font-size-page-title`, phông giao diện, như Thư viện và Tìm kiếm. Tiêu đề các nhóm Cài đặt khác cùng kiểu thì đổi theo. |
| 360 px | Thẻ sao lưu xếp dọc: dấu và chữ một hàng, nút xuống hàng dưới; cột chữ rộng ít nhất 200 px. |

**Token dùng chung của năm phiếu sửa hình.** Phiếu nào gộp trước thì thêm token nó cần, đúng tên và giá trị này; phiếu sau lấy `main` và dùng lại, không đặt tên khác.

| Token | Sáng, Theo hệ thống | Giấy ấm | Ngà | Đồng cỏ | Tối |
|---|---|---|---|---|---|
| `--color-control-line` (viền điều khiển) | `#77857D` | `#7A8274` | `#7A887D` | `#76857B` | `#8C9C92` |
| `--color-bg-side` (nền cột trái, dải trạng thái) | `#E9EEE9` | `#EFE9DB` | `#F2F4EC` | `#E4EEE3` | `#141C18` |
| `--color-error-text` | `#8A2A1D` | `#8A2A1D` | `#8A2A1D` | `#8A2A1D` | `#F4B3A6` |
## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/settings-general/SettingsGeneral.svelte` (chỉ kiểu tiêu đề), `app/src/app/TitleBar.svelte` (dòng 31), `app/src/lib/ui/token/tokens.css`, `app/src/lib/i18n/vi.json` (khối `settings.*`; «Chưa chọn thư mục» là khóa mới, không sửa khóa dùng chung `settings.backup.ask_destination`), `app/tests/backup-settings.spec.js`, `window-frame.spec.js`. PR #955 cũng sửa `SettingsPage.svelte` và ba bộ thử sao lưu: bên gộp sau lấy `main`. Không sửa sổ nợ hình (TL ghi kết quả khi đóng phiếu, tránh xung đột giữa năm phiếu).

## Hợp đồng

Không đổi lệnh, kiểu dữ liệu, danh mục, migration. Chữ mới thêm vào `app/src/lib/i18n/vi.json`, chỉ những câu nêu ở «Đã chốt».

## Miền hỗ trợ

- Trong miền: sáu chủ đề, Tương phản cao của Windows; cửa sổ 1.440, 840 và 360 px.
- Ngoài miền: máy khách không phải Windows; phóng chữ của trình duyệt quá 200%.

## Tiến độ

- [x] Ca đỏ cho các dòng Rõ
- [x] Sửa theo bảng
- [ ] Ảnh (chưa đặt được vào thân PR, xem Còn mở); bảng đo, bộ kiểm đầy đủ, Bàn giao đã xong

## Nghiệm thu

- [x] Năm dòng của sổ và hai câu bổ sung đúng theo bảng Đã chốt.
- [x] Lỗi ổ đầy, mất ổ đích, không có quyền ghi: thẻ nêu đúng lý do, còn sau khi đóng thẻ việc nền, hết sau lượt sao lưu thành công và sau khi đổi nơi lưu.
- [x] Hai phạm vi cùng lỗi khác lý do: thẻ nêu lý do của phạm vi đang hiện, không lẫn.
- [x] Trình đọc màn hình đọc lý do một lần, không đọc lại mỗi lần vẽ.
- [ ] Tiêu đề khung: «Cài đặt · Dữ liệu · Kho và sao lưu» đủ dấu cách, cả khi phần đầu bị cắt.
  Hình và mục còn lại vào nợ hình của phiếu, không chặn gộp (khung tạm; PR #1052 đã duyệt Đạt).
- [x] 360 px: chữ trong thẻ không quá bốn dòng với câu dài nhất, không cuộn ngang.
- [x] Bộ thử của P-B26, P-B36, P-B61 đạt.
- [ ] Ảnh trước và sau ở 1.440 px của mỗi dòng trong bảng đặt ở thân PR, chủ đề Sáng; ba dòng Rõ nhất thêm chủ đề Tối. Không commit ảnh.
  Hình và mục còn lại vào nợ hình của phiếu, không chặn gộp (khung tạm; PR #1052 đã duyệt Đạt).
- [x] Bảng ở Bàn giao: mỗi dòng của sổ, giá trị đo được sau khi sửa (`getComputedStyle` hoặc kích thước hộp).
- [ ] `pnpm` (check, lint, format:check, build), Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1052 đã duyệt Đạt, PR ghép #1126 CI xanh.
- [ ] **Người kiểm:** xem trên app Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Ghi lý do lỗi vào kho hay Rust; đổi luồng dựng lại, nối lại; thẻ việc nền (P-E17); Nhập và Xuất.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 1/1 mục `ma-ts`, 19/19 mục phiếu, báo cáo mô phỏng #999. Đọc thêm phần còn lại của `SettingsPage.svelte`, `SettingsGeneral.svelte`, CSS của bản sao B4 và `sample-backup.ts`.
- **Đã xong** Năm dòng của sổ, tiêu đề nhóm và thẻ hẹp. Bảng đo ở chủ đề Sáng:

| Dòng | Đo được sau khi sửa |
|---|---|
| 29 | Thẻ nêu lý do và gói còn giữ, còn sau khi đóng thẻ việc nền; tên `#8A2A1D`; «Thử lại» nền `#325F4B`; viền lúc chờ, đang chạy `#77857D` |
| 30 | Dấu 8 × 8 px vẽ bằng viền; chữ 600, lỗi 700 `#8A2A1D`; dải nền `#E9EEE9`, ghi «Sao lưu lỗi · ổ đích đầy» |
| 31 | Dấu « · » cuối rộng 10,6 px, không co khi phần đầu bị cắt |
| 32 | Nền `#E9EEE9`; hình trụ; «Trở lại» viền và nền trong suốt, có mũi tên |
| 34 | «Chưa chọn thư mục» trong ô viền `#77857D`; «Dựng lại» khóa |
| Tiêu đề | 40 px, phông giao diện, ở Dữ liệu và các nhóm khác |
| 360 px | Cột chữ 212 px (vòng 1: 204 px); ba lỗi ở Nghiệm thu nhiều nhất 4 dòng, kể cả với phông rộng DejaVu Sans; không cuộn ngang |

- **Kiểm** Ca mới đỏ trên mã cũ rồi xanh. Lệnh và kết quả ở PR #1052.
- **Sửa sau duyệt vòng 1** B1: lề ngang của thẻ dưới 540 px còn 8 px; ca đếm dòng theo tâm chữ, thử ba phông và sáu vị trí thẻ; trước khi sửa CSS, ca `target_lost` đỏ 5 dòng với DejaVu Sans. B2: giới hạn cắt tính từ bề rộng đo được, ba mức, hai phông. N3: thêm hai ca (lượt sao lưu đầu chọn nơi lưu rồi lỗi; đóng hộp chọn nơi lưu).
- **Ca cũ đổi** Ba phép so ký tự «…», «!», «✓» ở `backup-settings.spec.js`.
- **Ngoài phạm vi ghi** Từ #955, cột trái và «Trở lại» mà tác giả thấy nằm ở `SettingsGeneral.svelte`, nên dòng 32 sửa ở đó (nền, biểu tượng, nút), không chỉ kiểu tiêu đề. Cột trái cũ trong `SettingsPage.svelte` không còn được app dựng; chỉ đổi nền và biểu tượng.
- **Chỗ lệch bản sao** Dấu lớn 34 px dùng hình thay ký tự (theo Đã chốt). Dưới 540 px tên, lý do và câu về gói nối liền để đủ bốn dòng. Khung cửa sổ nay chỉ ghi «Cài đặt · Dữ liệu», vì #955 bỏ đoạn cuối. [Nợ hình](../phat-trien/no-hinh/P-E16.md).
- **Còn mở** Ô «Tiêu đề khung»: dấu cách đã đúng, nhưng đoạn «Kho và sao lưu» không còn (câu hỏi 3). Ảnh trước và sau đã chụp nhưng chưa đặt vào thân PR: phiên này chỉ có REST, không tải ảnh lên được. Người kiểm xem trên Windows.
- **Tiêu hao** 2 phiên; không có số đo hạn mức.

**Câu hỏi cho TL**

1. Câu dài nhất trong danh mục (nơi lưu bị OneDrive, Dropbox đồng bộ, 115 ký tự) cần 6 dòng ở 360 px. Đã hiểu «câu dài nhất» là trong ba lỗi của Nghiệm thu. Có cần rút ngắn câu này không?
2. Chữ ở cột trái và nhóm của `SettingsGeneral.svelte` đang rơi về phông có chân, vì khung không đặt phông. Lỗi có từ trước; chỉ sửa tiêu đề nhóm và «Trở lại». Mở phiếu riêng?
3. Khung cửa sổ có cần thêm lại đoạn «Kho và sao lưu» không? Việc này ở `App.svelte`, ngoài phạm vi.
4. Duyệt vòng 1, N2 (đọc mã, chưa chạy trên kho thật): lượt sao lưu tay lỗi có thể đọc lại thành `pending` sau khi rời rồi mở lại màn, nên lý do mất. Sửa ở Rust, ngoài phạm vi. Mở phiếu riêng?

**Đóng phiếu (TL, 29/12):** PR #1052 đã gộp vào `main` qua PR ghép #1126. TL trả lời: không rút ngắn câu 115 ký tự; phông rơi về có chân ở `SettingsGeneral.svelte` do [P-E57](P-E57-cai-dat-soan-thao-that.md) sửa; đoạn «Kho và sao lưu» trên khung cửa sổ do [P-E18](P-E18-sua-hinh-khung-cua-so.md) đối chiếu. **Còn mở:** lý do lỗi của lượt sao lưu tay có thể mất khi rời rồi mở lại màn, mới đọc mã, chưa thử trên kho thật.
