# P-E14 · Sửa hình màn Sự cố và Chưa mở kho

- **Tạo lúc** 2026-12-28 13:37 (UTC+07:00)
- **Ảnh hưởng đến** dải báo sau sự cố ở đầu trang và ở Soạn thảo, cửa sổ Sự cố, màn Chưa mở kho.
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 13:32; tách từ kết quả [P-T22](P-T22-duyet-no-hinh-lo-1.md) (#976). Sửa 28/12 (TL) theo mô phỏng #991, chủ dự án đồng ý 16:34: dòng 8 chưa xong nên sửa luôn, nút riêng đậm 600, Tương phản cao.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #991 đã duyệt 28/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B21](P-B21-man-su-co-theo-a19.md), [P-B22](P-B22-man-chua-mo-kho-theo-a19.md), [P-B36](P-B36-man-4c-mo-kho-khac-khi-chua-co-ban-lam-viec.md), [P-B92](P-B92-thay-logo-va-nut-thu-vien.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**12 mục · khoảng 3.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E14`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | dòng 55–63 | 55–63 | 320 |
| 2 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 64–172 | 64–172 | 1.453 |
| 3 | `app/src/app/IncidentBanner.svelte` | dòng 24–115 | 24–115 | 174 |
| 4 | `app/src/app/IncidentWindow.svelte` | dòng 104–259 | 104–259 | 272 |
| 5 | `app/src/app/VaultGate.svelte` | dòng 264–340 | 264–340 | 157 |
| 6 | `app/src/lib/ui/token/tokens.css` | dòng 60–112 | 60–112 | 200 |
| 7 | `app/src/lib/ui/basic/Button.svelte` | dòng 1–60 | 1–60 | 224 |
| 8 | `app/src/app/VaultGate.svelte` | dòng 90–135 | 90–135 | 101 |
| 9 | `app/src/app/IncidentWindow.svelte` | dòng 55–102 | 55–102 | 104 |
| 10 | `app/src/app/IncidentOpening.svelte` | dòng 1–34 | 1–34 | 68 |
| 11 | `app/src/lib/ui/basic/Button.svelte` | dòng 61–120 | 61–120 | 102 |
| 12 | `app/src/lib/ui/token/tokens.css` | dòng 112–263 | 112–263 | 429 |

## Mục tiêu

Lilikan vừa phải đóng ép. Mở lại, tác giả thấy dải vàng nhạt có dấu «i» cùng màu cảnh báo, đọc rõ ở cả sáu chủ đề. Các nút phụ «Xem chi tiết», «Mở lại một lần nữa» có viền nên nhìn là biết bấm được.

Sửa các dòng 2, 3, 4, 6, 7, 8, 9, 10 của sổ nợ hình. Dòng 1 và 5 đã xong ở P-B92; dòng 8 thì chưa.

## Bất biến

1. **Chỉ đổi hình.** Không đổi hành vi, dữ liệu, bàn phím, tên đọc cho trình đọc màn hình, trừ chỗ bảng dưới nói rõ. Ca thử cũ chỉ sửa khi nó đang so đúng con số hay chữ bị đổi; ghi từng ca ở PR.
2. **Màu và cỡ qua token** ở `tokens.css`, không ghi mã màu trong màn. Token mới có đủ sáu chủ đề và dùng được ở Tương phản cao.
3. **Giá trị lấy từ sổ nợ hình**, không cần mở canvas. Chỗ sổ ghi khác bảng «Đã chốt» dưới đây thì theo «Đã chốt».
4. **Chữ vẫn đọc được:** chữ thường 4,5:1, viền điều khiển và vòng focus 3:1, ở cả sáu chủ đề (ca tương phản sẵn có).

## Đã chốt

| Dòng | Chốt |
|---|---|
| 2, 3 | Nút phụ có viền luôn, không chờ rê. Giữ nút riêng của màn (`Button` chung đậm 500, không khớp), đặt đậm 600, cỡ và đệm theo token gần nhất. |
| 4 | Dải cảnh báo dùng `--color-warning-bg`, dấu «i» dùng `--color-warning`, bỏ `color-mix` từ `--color-warm`. Dải thường (không cảnh báo) giữ nguyên. Viền dải theo `--color-warning` 30 %. Thêm `@media (forced-colors: active)` cho dải và dấu, như `IncidentWindow.svelte`. |
| 6, 9 | Chữ thân dùng `--color-text-soft`; tiêu đề giữ `--color-text`. Chữ phụ đang là `--color-text-muted` giữ nguyên. |
| 8 | P-B92 sót màn 4a: `VaultGate.svelte` vẫn vẽ chữ «L». Thay bằng `LogoMark` 40 px, nền `--color-logo-tile`, chữ `--color-logo-text`, như `IncidentOpening.svelte`. Dấu «!» của các màn khác giữ nguyên. |
| 7, 10 | Liên kết đậm 600, giữ gạch chân. |
| Cỡ chữ | 15/14 px đã chốt ở P-B22, không đổi về 16/13 px. |

**Token dùng chung của năm phiếu sửa hình.** Phiếu nào gộp trước thì thêm token nó cần, đúng tên và giá trị này; phiếu sau lấy `main` và dùng lại, không đặt tên khác.

| Token | Sáng, Theo hệ thống | Giấy ấm | Ngà | Đồng cỏ | Tối |
|---|---|---|---|---|---|
| `--color-text-soft` (chữ phụ đậm) | `#3A4A42` | `#3D453A` | `#3D4F43` | `#3A4A41` | `#CBD6CE` |
| `--color-warning` | `#8F5409` | `#8F5409` | `#8F5409` | `#8F5409` | `#E8C27A` |
| `--color-warning-bg` | `#FBF1DC` | `#F8EDD3` | `#F8EDD3` | `#F8EDD3` | `#3A3020` |
## Phạm vi sửa

`app/src/app/IncidentBanner.svelte`, `IncidentWindow.svelte`, `VaultGate.svelte`, `app/src/lib/ui/token/tokens.css`, `app/tests/incident.spec.js`, `vault-gate.spec.js`. Không sửa sổ nợ hình (TL ghi kết quả khi đóng phiếu, tránh xung đột giữa năm phiếu).

## Hợp đồng

Không đổi lệnh, kiểu dữ liệu, danh mục, migration. Chữ mới thêm vào `app/src/lib/i18n/vi.json`, chỉ những câu nêu ở «Đã chốt».

## Miền hỗ trợ

- Trong miền: sáu chủ đề, Tương phản cao của Windows; cửa sổ 1.440, 840 và 360 px.
- Ngoài miền: máy khách không phải Windows; phóng chữ của trình duyệt quá 200%.

## Tiến độ

- [x] Ca đỏ cho các dòng Rõ
- [x] Sửa theo bảng
- [x] Ảnh, bảng đo, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Tám dòng của sổ đúng theo sổ và bảng Đã chốt.
- [x] Dải cảnh báo: chữ và dấu «i» đạt tương phản ở sáu chủ đề; Tương phản cao vẫn thấy viền dải và dấu.
- [x] Dải ở Soạn thảo (`StudioPage`) và ở đầu trang trông như nhau.
- [x] 360 px và cửa sổ cao 240 px: nút xuống dòng, không bị cắt.
- [x] Bộ thử sự cố và chưa mở kho đạt; không đổi thứ tự focus.
- [ ] Ảnh trước và sau ở 1.440 px của mỗi dòng trong bảng đặt ở thân PR, chủ đề Sáng; ba dòng Rõ nhất thêm chủ đề Tối. Không commit ảnh.
  Hình và mục còn lại vào nợ hình của phiếu, không chặn gộp (khung tạm; PR #1009 đã duyệt Đạt).
- [x] Bảng ở Bàn giao: mỗi dòng của sổ, giá trị đo được sau khi sửa (`getComputedStyle` hoặc kích thước hộp).
- [ ] `pnpm` (check, lint, format:check, build), Node và Playwright đạt; CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1009 đã duyệt Đạt, PR ghép #1126 CI xanh.
- [ ] **Người kiểm:** xem trên app Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi câu chữ, luồng phục hồi, khung cửa sổ; màn 4c trong Cài đặt (P-E16).

## Bàn giao

- Đã đọc: 12/12 mục lục (`bat-dau` 12/12, `P-E14` 12/12). Đọc thêm: `tokens.css:1–65,264–362`, `VaultGate.svelte:1–35,135–265`, `IncidentBanner.svelte:1–25`, `IncidentWindow.svelte:1–55`, `LogoMark.svelte`, `App.svelte:1230–1255`, `StudioPage.svelte:945–965`, `A19…dc.html:30–45,130–140,209`, báo cáo #991.
- Đã xong: thêm `--color-text-soft`, `--color-warning`, `--color-warning-bg` cho sáu chủ đề (`tokens.css`); sửa `IncidentBanner`, `IncidentWindow`, `VaultGate` theo 8 dòng Đã chốt; thêm 7 ca Playwright (đỏ 7/7 trên mã cũ).
- Đo sau sửa (1.440 px, Sáng; dòng 4 thêm Tối):

| Dòng | `getComputedStyle` / hộp |
|---|---|
| 2 | `1px solid rgba(32,48,42,0.16)`, `600`, `14px`, đệm `16px` |
| 3 | `1px solid rgba(32,48,42,0.16)`, `600`, `12.5px`, đệm `16px` |
| 4 | Sáng `#FBF1DC` / dấu `#8F5409` chữ `#FFF`; Tối `#3A3020` / dấu `#E8C27A` chữ `#19231F`; viền 30 % `--color-warning`; `forced-colors` `1px solid` |
| 6 | thân `#3A4A42` (Tối `#CBD6CE`); tiêu đề `#20302A`; `.detail` `#58655E` |
| 7 | đậm `600`, `underline` |
| 8 | `LogoMark` `28×28` trong ô `40×40` (Quyết định TL 29/12), nền `#233D32`, nét `#F3EFE3` |
| 9 | thân `#3A4A42`; `.secondary` `#58655E` |
| 10 | đậm `600`, `underline` |

- Kiểm: `pnpm` (`check` 0/0, `lint`, `format:check`, `build` 2,36s); Node 343/343; Playwright `incident`+`catalog`+`basic`+`rail-theme` 67/67, `vault-gate` 38/38; `kiem_tra.py` 2428/0, `kiem_hop_dong.py` 558/0, `check_boundaries.py` 382/0, `check_generated_ts.py` khớp, `check_phieu_doc.py` 331/0, `cargo fmt --check` đạt. Chờ CI xanh và **Người kiểm** Windows.
- **Sửa sau duyệt vòng 1** (Quyết định TL 29/12):
  1. Logo màn 4a 28 px, ô giữ 40 px. Ca `P-E14 replaces the 4a L badge…` đỏ trên mã cũ (40 thay vì 28), xanh sau sửa.
  2. Ca 360 × 240: đi bằng Tab, mỗi nút cuối nhận tiêu điểm phải nằm trọn trong 240 px. Là ca hồi quy, mã cũ đã đạt; cố ý ghim trang không cho cuộn thì đỏ 2/2 (250 và 254 px).
  3. Viền nút phụ giữ `--color-line`; tăng tương phản ở P-E55.
  4. Kiểm đủ trên Linux: Playwright 1501/1501, Node 414/414, `pnpm` bốn lệnh, `fmt`, `clippy`, SQLite, hợp đồng, `tools/check_*.py` đạt. `cargo test` 3.212 đạt; ba ca `p_c13_*` chỉ đọc đỏ vì chạy bằng root, đạt khi chạy bằng người dùng thường.
- Còn mở: **Người kiểm** Windows. TL sửa số «40 px» ở Đã chốt và sổ nợ hình khi đóng. Ảnh trước, sau: TL miễn.
- Tiêu hao: 2 phiên (môi trường tự động không hiện % hạn mức).
- Câu hỏi: không còn.

**Đóng phiếu (TL, 29/12):** PR #1009 đã gộp vào `main` qua PR ghép #1126. Logo 28 × 28 px trong ô 40 × 40 px (chủ dự án chốt 29/12 07:07), thay cho «`LogoMark` 40 px» ở bảng Đã chốt.
