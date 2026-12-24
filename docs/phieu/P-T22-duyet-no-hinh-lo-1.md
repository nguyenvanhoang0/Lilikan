# P-T22 · Duyệt nợ hình lô 1 (14 dòng của sổ nợ hình)

- **Tạo lúc** 2026-12-22 16:13 (UTC+07:00)
- **Ảnh hưởng đến** [sổ nợ hình](../phat-trien/Lilikan-No-hinh.md); các phiếu sửa hình TL viết sau; canvas gốc (chỉ khi canvas phải theo app, sửa ở [P-T21](P-T21-thiet-ke-chinh-hop-sau-moi-lo.md)).
- **Bản sửa của** Không có. Chủ dự án yêu cầu 22/12 16:12.

- **Làn** TL · **Bước** Duyệt hình theo lô · **Cỡ** M · **Hạng** TL · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0 (đã mở được canvas gốc `1797993055-4eac`; **chỉ** tài khoản đó; không mở được thì dừng, khung tạm không áp cho phiếu này)
- **Cần có trước** —; **Mở khóa** phiếu sửa hình (TL viết từ kết quả)

## Mục lục đọc

**3 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T22`. Đọc đủ 3/3 mục trước khi làm, ghi "Đã đọc 3/3" vào Bàn giao. Không đọc mã, không đọc diff của các PR cũ.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-No-hinh.md` | toàn tệp | 1–58 | 2.063 |
| 2 | `docs/quy-trinh/phien-code.md` | dòng 34–40 | 34–40 | 426 |
| 3 | `docs/thiet-ke/README.md` | 22/12 · Gộp bảng T thành A20–A26; A0 thêm Liền khung, tab Tìm kiếm và Cài đặt; quyết định #92–#108 | 66–77 | 583 |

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
3. **So năm điểm:** bố cục và thứ tự khối; kích thước và khoảng cách; chữ (phông, cỡ, câu); màu ở năm chủ đề; trạng thái (rê, focus, tắt, lỗi, rỗng). Đổi chủ đề bằng thuộc tính `data-chu-de` trên thẻ `html` (`sys`, `giay_am`, `nga`, `dong_co`, `dark`).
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

Chromium không cho biết chữ và màu thật trên WebView2, nên phần này chủ dự án xem một lượt, khoảng tám bước, trả lời «đạt» hoặc ghi chỗ thấy sai. Bản app Windows chưa có chỗ chọn chủ đề, chỉ theo Sáng hoặc Tối của Windows; ba chủ đề Giấy ấm, Ngà, Đồng cỏ trên WebView2 để lại tới khi phần Cài đặt giao diện (P-B77) nối vào app thật.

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

- Trong miền: mười bốn dòng có trong sổ lúc mở phiếu; Chromium trên bản dev; năm chủ đề; cửa sổ 1.440 px và cỡ hẹp mà dòng sổ nêu.
- **Ngoài miền:** các dòng thêm sau 22/12 (đợt UI P-B62 đến P-B86 có lô riêng); đúng sai của hành vi, bàn phím và dữ liệu, vì đã duyệt ở từng PR.

## Tiến độ

- [x] Lô 1 · A19 (23/12)
- [ ] Lô 2 · Thư viện, thanh và màu (P-B20, P-B38 xong 24/12; P-B40 chờ P-B92)
- [ ] Lô 3 · Tìm kiếm, Cài đặt
- [ ] Lô 4 · Vùng viết, thành phần chung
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

- **Đã đọc** 12/12 mục bước + 3/3 mục phiếu. Đọc thêm: phần chốt và Bàn giao của bảy phiếu gốc ở Lô 1, 2 và P-B92 (bước 4); bảng A19, A0; kiểu của trang Truyện, Kệ, `scrollbars.css`, `tokens.css` để tra số đo.
- **Đã xong** Lô 1 (canvas `1797993055-4eac`): P-B21 lệch 7, P-B22 lệch 3, P-B36 lệch 1. Lô 2 (canvas `1798042426-8033`, A0 và A19 trùng sha256 bản sao): P-B20 lệch 6, P-B38 Đạt, chờ xem Windows. P-B23 đổi từ Đạt thành lệch 1: Lô 1 chụp bằng Chromium ẩn thanh cuộn nên sót. Mười bảy dòng ở [sổ nợ hình](../phat-trien/Lilikan-No-hinh.md). Ảnh cặp: [Lô 1](https://claude.ai/artifact/DSPvocoQCbsvLmaHcm4L6X), [Lô 2](https://claude.ai/artifact/D7jrzPecQiUPYvfuvm7gQW) (riêng tư).
- **Kiểm** Lô 2 ở 1.440, 760 và 360 px. Ngón cuộn trùng canvas từng mã màu ở năm chủ đề, cả khi rê và kéo; Tương phản mô phỏng trong Chromium vẫn có thanh 8 px. Bìa giữ 2:3 với tên rất dài. A0 dựng cục bộ từ bản sao bằng bộ dựng tự viết, không phải khung xem của canvas. Chưa kiểm WebView2.
- **Còn mở** P-B40 chờ P-B92 (TL 23/12); Lô 3, 4; tám bước xem trên Windows. Phiếu giữ `dang_lam`.
- **Phiếu sửa hình đề xuất**, gom theo tệp; dòng 1 và 5 đã giao [P-B92](P-B92-thay-logo-va-nut-thu-vien.md):
  - Sự cố: `IncidentWindow.svelte` (3, 6, 7), `IncidentBanner.svelte` (2, 4, 6), màn Chưa mở kho (8, 9, 10 và chữ giải thích 4b tối đa `65ch`, kiểm 1.440 và 360 px), `tokens.css` (4, 6, 9).
  - Thư viện: `StoryPage.svelte` (11, 12, 13, 14, 16), `LibraryPage.svelte` (15).
  - Khung, nối tiếp P-B23: `App.svelte` (17), nút khung 46 × 36 px và vùng ghép Windows.
- **Canvas đổi sau** Nút khung 46 × 36 px (#94). Kệ trống và nút Tạo nháp: P-B59.
- **Điểm đối chiếu A0/A19 và catalog** Vòng focus (canvas `#1D5FD0`, Tối `#8DB8FF`; app dùng màu nhấn) và nền nút chính ở Sáng (canvas `#233D32`; app `#325F4B`). Giữ token app; đổi thì kiểm riêng ở năm chủ đề và Tương phản cao.
- **Tiêu hao** Không đọc được % hạn mức; 2 phiên; ngữ cảnh cao nhất ước trên 150k.

**Câu hỏi cho chủ dự án**

1. Tiêu đề trang: A0 vẽ 34 px, phông Source Serif; bảng Chữ của He-thiet-ke ghi 40/46 và app theo bảng đó. Bảng nào đúng? Tôi giữ app, không ghi lệch.
2. Thẻ Kệ kiểu canvas (tên trên bìa, số Chương, tiến độ) chưa có phiếu nhận: B10-Q3 chờ lệnh, P-B58 chỉ thêm ảnh. Có mở phiếu không?
