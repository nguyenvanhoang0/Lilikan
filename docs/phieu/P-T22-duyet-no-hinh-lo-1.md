# P-T22 · Duyệt nợ hình lô 1 (14 dòng của sổ nợ hình)

- **Tạo lúc** 2026-12-22 16:13 (UTC+07:00)
- **Ảnh hưởng đến** [sổ nợ hình](../phat-trien/Lilikan-No-hinh.md); các phiếu sửa hình TL viết sau; canvas gốc (chỉ khi canvas phải theo app, sửa ở [P-T21](P-T21-thiet-ke-chinh-hop-sau-moi-lo.md)).
- **Bản sửa của** Không có. Chủ dự án yêu cầu 22/12 16:12. TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539).

- **Làn** TL · **Bước** Duyệt hình theo lô · **Cỡ** M · **Hạng** TL · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0 (đã mở được canvas gốc `1797993055-4eac`; **chỉ** tài khoản đó; không mở được thì dừng, khung tạm không áp cho phiếu này)
- **Cần có trước** —; **Mở khóa** phiếu sửa hình (TL viết từ kết quả)

## Mục lục đọc

**3 mục · khoảng 5.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T22`. Đọc đủ 3/3 mục trước khi làm, ghi "Đã đọc 3/3" vào Bàn giao. Không đọc mã, không đọc diff của các PR cũ.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | toàn tệp | 1–95 | 4.235 |
| 2 | `docs/quy-trinh/phien-code.md` | dòng 34–40 | 34–40 | 446 |
| 3 | `docs/thiet-ke/README.md` | 22/12 · Gộp bảng T thành A20–A26; A0 thêm Liền khung, tab Tìm kiếm và Cài đặt; quyết định #92–#108 | 104–115 | 583 |

## Mục tiêu

Mười bốn màn đã gộp theo khung tạm từ 11/12 tới nay chưa ai đặt cạnh canvas. Sau phiếu này, mỗi dòng của sổ nợ hình có kết luận kèm phiên bản canvas; chỗ nào lệch thì ghi đủ để người khác sửa mà không phải mở canvas. Ví dụ: «P-B22 · màn 4b · cỡ chữ thân: canvas 13 px, app 14 px · Chấp nhận, đã chốt ở phiếu».

## Việc cần làm

Làm theo bốn lô nhỏ, mỗi lô một PR «P-T22 · Lô n»; xong lô nào ghi sổ lô đó.

| Lô | Dòng của sổ | Bảng canvas | Mở trên bản dev |
|---|---|---|---|
| 1 · Khung cửa sổ, sự cố, chưa mở kho | P-B23, P-B21, P-B22, P-B36 | A19 | `/`; `/?incident=crash&count=2`; `/?incident=unresponsive`; `/?backup-missing=workspace`; `/?backup-missing=no-workspace` |
| 2 · Thư viện, thanh và màu | P-B20, P-B38, P-B40 | A0, A19, He-thiet-ke | `/#/library` rồi mở một Truyện; `/?sample=empty`; `/#/catalog` |
| 3 · Tìm kiếm và Cài đặt › Dữ liệu | P-B27, P-B29, P-B26 | B5, B4 | `/#/search`; `/#/settings/data`; `/?sample=error&code=db.busy` |
| 4 · Vùng viết và thành phần chung | P-B25, P-B31, P-B39, P-B51 | A0, T1, A12, B4 (thẻ việc nền), He-thiet-ke | mở một Chương từ Thư viện; `/#/catalog` |

Với mỗi dòng:

1. **Chạy app** (`cd app && pnpm dev`, Chromium) và chụp màn ở 1.440 px, cộng cỡ hẹp mà dòng sổ nêu. Trạng thái không mở được bằng địa chỉ thì dùng ảnh có sẵn ở `app/tests/fixtures/` hoặc chạy ca Playwright của phiếu đó.
2. **Đặt cạnh bảng trên canvas gốc**, ghi phiên bản canvas lúc xem. Bản sao `docs/thiet-ke/bang/` chỉ để tra số khi phiên bản trùng.
3. **So năm điểm:** bố cục và thứ tự khối; kích thước và khoảng cách; chữ (phông, cỡ, câu); màu ở sáu chủ đề; trạng thái (rê, focus, tắt, lỗi, rỗng). Đổi chủ đề bằng thuộc tính `data-chu-de` trên thẻ `html` (`sys`, `sang`, `giay_am`, `nga`, `dong_co`, `dark`).
4. **Đọc mục «Chỗ lệch bản sao» và Quyết định TL** của phiếu gốc trước khi kết luận: chỗ đã chốt thì không báo lại là lỗi.
5. **Xếp từng chỗ lệch vào một trong bốn loại:**

| Loại | Khi nào | Đi đâu |
|---|---|---|
| Sửa app | App khác canvas, không có lý do đã chốt | Bảng «Chỗ lệch cần sửa» trong sổ; TL gom thành phiếu |
| Canvas theo app | App đúng theo quyết định mới hơn canvas | Bàn giao, chuyển P-T21 |
| Canvas đổi sau | Canvas đổi sau khi PR gộp (A0, A20–A26 ngày 22/12) | Ghi phiếu UI đang có làm phần đó; không tính là nợ |
| Chấp nhận | Đã có lý do chốt, hoặc lệch dưới 2 px do thang token | Ghi lý do một dòng |

Không chắc thuộc loại nào thì ghi vào Câu hỏi cho chủ dự án, không tự chọn.

**Cột «Kết quả duyệt lô»** ghi: «Đạt», «Đạt, chờ xem Windows» hoặc «Lệch n chỗ», kèm ngày và phiên bản canvas. Chỗ «Sửa app» ghi thêm ở bảng mới cuối sổ: Phiếu, Màn và trạng thái, Canvas, App, Mức (Rõ hoặc Nhẹ).

## Phần xem trên Windows (chủ dự án)

Chromium không cho biết chữ và màu thật trên WebView2, nên phần này chủ dự án xem một lượt, khoảng tám bước, trả lời «đạt» hoặc ghi chỗ thấy sai. Từ 28/12 app thật chọn được chủ đề ở Cài đặt ([P-E03](P-E03-cai-dat-giao-dien-that.md) đã gộp), nên xem cả sáu chủ đề trên WebView2 trong cùng lượt.

1. Windows Sáng rồi Tối: thanh điều hướng, dải tiêu đề, Thư viện dễ đọc, không có mảng trắng lạc.
2. Bật Tương phản cao của Windows: chữ, viền focus, thanh cuộn đều thấy rõ.
3. Trỏ vào ba nút cửa sổ; kéo, phóng to, thu nhỏ.
4. Mở Chương có «Tiếng, hầu, nắng, bằng, thấy, nhiều, cố, rồi»: dấu nằm trên chữ, không tách rời.
5. Dán một đoạn có dấu phân cảnh: khoảng trống trên và dưới dấu cân nhau.
6. Tìm kiếm: gõ một tên, xem chữ được tô và xem nhanh; thu hẹp cửa sổ.
7. Cài đặt › Dữ liệu: thẻ sao lưu, một lượt sao lưu, đường dẫn tiếng Việt dài.
8. Soạn thảo › ⋯ › Xuất Markdown…: thẻ việc nền không che vùng viết.

Lilikan chưa chạy kịp phần nào thì dòng đó ở «Đạt, chờ xem Windows», không chặn đóng phiếu.

## Phạm vi sửa

`docs/phat-trien/Lilikan-No-hinh.md`, ảnh cặp đặt ở thân PR (không commit), tệp phiếu này. Không sửa `app/`, không sửa canvas, không sửa phiếu gốc.

## Hợp đồng

Không đổi quy tắc duyệt. Lỗi hình không mở lại PR đã gộp và không tính là Chặn, trừ khi làm mất hoặc hỏng dữ liệu ([phien-code.md](../quy-trinh/phien-code.md) §1).

## Miền hỗ trợ

- Trong miền: mười bốn dòng có trong sổ lúc mở phiếu; Chromium trên bản dev; sáu chủ đề; cửa sổ 1.440 px và cỡ hẹp mà dòng sổ nêu.
- **Ngoài miền:** các dòng thêm sau 22/12 (đợt UI P-B62 đến P-B86 có lô riêng); đúng sai của hành vi, bàn phím và dữ liệu, vì đã duyệt ở từng PR.

## Tiến độ

- [x] Lô 1 · A19 (23/12)
- [ ] Lô 2 · Thư viện, thanh và màu (P-B20, P-B38 xong 24/12; P-B40 làm được từ khi P-B92 gộp)
- [x] Lô 3 · Tìm kiếm, Cài đặt (28/12)
- [x] Lô 4 · Vùng viết, thành phần chung (28/12)
- [ ] Gửi chủ dự án tám bước xem trên Windows; Bàn giao

## Nghiệm thu

- [ ] Không dòng nào trong mười bốn dòng còn «chưa duyệt»; mỗi kết quả có ngày và phiên bản canvas.
- [ ] Mỗi dòng có ít nhất một cặp ảnh app và canvas ở thân PR của lô.
- [ ] Mỗi chỗ «Sửa app» ghi đủ màn, trạng thái, giá trị ở canvas và ở app, để sửa được mà không mở canvas.
- [ ] Không báo lại chỗ đã chốt ở phiếu gốc.
- [ ] Bàn giao có danh sách phiếu sửa hình đề xuất, gom theo tệp phải sửa.
- [ ] **Người kiểm:** chủ dự án xem tám bước trên Windows.

## Không làm

Sửa hình trong mã; vẽ hay sửa canvas; viết phiếu sửa (TL); duyệt lại mã; chấm phần UI của phiếu chưa gộp.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 3/3 mục phiếu. Đọc thêm: phần chốt của các phiếu gốc, P-B61, P-B85, P-B92, P-B95.
- **Đã xong** bốn lô, 13 trong 14 dòng; kết quả và chỗ lệch 1–39 ở [sổ nợ hình](../phat-trien/Lilikan-No-hinh.md). Lô 3, 4 so với canvas `1798192084-f62f`, sha256 trùng bản sao. Ảnh cặp riêng tư: [Lô 1](https://claude.ai/artifact/DSPvocoQCbsvLmaHcm4L6X), [Lô 2](https://claude.ai/artifact/D7jrzPecQiUPYvfuvm7gQW), [Lô 3](https://claude.ai/artifact/JX47UHJRx5ngrgnZtpZBaa), [Lô 4](https://claude.ai/artifact/N6LqrjjyY8iFkKFrFED1Eu).
- **Kiểm** Lô 3, 4 ở 1.440 px, sáu chủ đề, Tương phản mô phỏng; cỡ hẹp không tràn ngang. Canvas dựng bằng bộ tự viết. Chưa kiểm WebView2.
- **Còn mở** P-B40; xem bù chủ đề `sang` cho Lô 1, 2; tám bước xem trên Windows. Phiếu giữ `dang_lam`.
- **Phiếu sửa hình đề xuất**, gom theo tệp; dòng 1 và 5 đã giao [P-B92](P-B92-thay-logo-va-nut-thu-vien.md):
  - Sự cố: `IncidentWindow.svelte` (3, 6, 7), `IncidentBanner.svelte` (2, 4, 6), màn Chưa mở kho (8, 9, 10), `tokens.css` (4, 6, 9).
  - Thư viện: `StoryPage.svelte` (11–14, 16), `LibraryPage.svelte` (15). Thẻ Kệ: phiếu riêng, dẫn B10-Q3 (TL 24/12).
  - Khung: `App.svelte` (17), `TitleBar.svelte` (31), nút khung 46 × 36 px.
  - Tìm kiếm: `features/search/` (18–28), dòng 19 dùng `--color-find` sẵn có.
  - Cài đặt: `features/settings/` (29, 30, 32, 33), `VaultFolderRecovery.svelte` (34).
  - Soạn thảo và thành phần chung: `DocEditor.svelte` (35, 36), `MenuButton` (38), `BackgroundJob.svelte` (33, 39); một token viền điều khiển cho `Picker` và các dòng 16, 25, 28, 29, 37.
- **Canvas theo app (P-T21)** Tiêu đề trang 40/46 Segoe UI (TL 24/12). Màn 4c: B4 vẽ canh giữa, A19 và app canh trái. Hủy khi phục hồi (B4), giờ chỉ mục (B5): app bỏ theo chốt.
- **Canvas đổi sau** Tờ giấy, tiêu đề Chương, tab ở Soạn thảo: P-B95. Nhóm khác của Cài đặt: P-B77. Kệ trống: P-B59.
- **Điểm đối chiếu catalog** Vòng focus canvas `#1D5FD0`, app màu nhấn; nền nút chính ở Sáng `#233D32`, app `#325F4B`; nút phụ khi rê nền `#E3EAE4`, app không đổi.
- **Tiêu hao** 3 phiên; không có số % hạn mức.
- **TL · 28/12 13:32** (chủ dự án đồng ý). Bốn lô vào main ở #976. Tiêu đề «Dữ liệu» trong Cài đặt đổi theo chuẩn chung; thẻ sao lưu ở 360 px phải sửa: cả hai vào P-E16. Phiếu sửa hình: P-E13 (Tìm kiếm), P-E14 (Sự cố, Chưa mở kho), P-E15 (trang Truyện, Kệ), P-E16 (Cài đặt), P-E17 (Soạn thảo, thành phần chung), P-E18 (khung cửa sổ, chờ P-B95). Còn lại của phiếu này: P-B40, xem bù `sang` cho Lô 1, 2, tám bước trên Windows.
