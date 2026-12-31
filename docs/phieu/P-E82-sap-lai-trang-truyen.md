# P-E82 · Trang Truyện theo thiết kế: «Viết tiếp», Quyển trước và menu ⋯

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển (bìa).
- **Bản sửa của** Không có. Gộp P-E83 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu thiết kế 18:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1810-truyen.md), HD-13, HD-16 đến HD-20, HD-22, HD-23. HD-21 đã nằm ở [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md). Vòng 2 lần nữa [#1307](https://github.com/nguyenvanhoang0/Lilikan/pull/1307): TL sửa phần không chờ P-T25; viết lại xong thì TL tự chốt, không mô phỏng thêm. TL sửa 30/12 theo [đối chiếu mục đích 13:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1311-luu-tru-xoa.md). TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). TL sửa 31/12 theo [đối chiếu giao diện 4:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0411-truyen.md). TL sửa 31/12 theo [đối chiếu giao diện 5:09](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0509-quyen.md). TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md). [đối chiếu mục đích 31/12 15:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1518-can-xu-ly.md), MD-276.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1266 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-T25](P-T25-danh-sach-va-trang-doc.md) ([P-F73](P-F73-khung-danh-sach-va-trang-doc.md) đã gộp #1534); **Mở khóa** [P-E91](P-E91-sap-lai-trang-quyen.md)
- **Tạm giữ** (chủ dự án 29/12 21:23): chờ [P-T25](P-T25-danh-sach-va-trang-doc.md) áp kiểu danh sách mới. TL viết lại phần danh sách theo bảng mới rồi mới mở.

## Mục lục đọc

**12 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E82`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 448–607 | 448–607 | 317 |
| 2 | `app/src/lib/features/library/StoryPage.svelte` | dòng 727–787 | 727–787 | 154 |
| 3 | `app/src/lib/features/library/CoverField.svelte` | dòng 62–150 | 62–150 | 175 |
| 4 | `app/src/lib/features/library/library-adapter.ts` | dòng 376–392 | 376–392 | 77 |
| 5 | `app/src/app/LiveResumeCard.svelte` | dòng 1–147 | 1–147 | 528 |
| 6 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 155–166 | 155–166 | 191 |
| 7 | `app/src/app/App.svelte` | dòng 436–518 | 436–518 | 304 |
| 8 | `app/src/app/App.svelte` | dòng 1940–2005 | 1940–2005 | 144 |
| 9 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 166–173 | 166–173 | 123 |
| 10 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 5410–5434 | 5410–5434 | 675 |
| 11 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 5460–5460 | 5460–5460 | 42 |
| 12 | `app/src/app/App.svelte` | dòng 1265–1272 | 1265–1272 | 40 |

## Mục tiêu

Mở trang Truyện «Mùa gió chướng»: nút chính là «Viết tiếp · Chương 12», bấm là vào đúng con trỏ. Bấm dòng «Thêm mô tả» thì gõ được. Mục Quyển đứng ngay dưới đầu trang.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Điểm Viết tiếp thuộc Truyện này | «Viết tiếp · Chương 12», mở như thẻ ở Thư viện |
| 2 | Điểm thuộc Truyện khác hoặc chưa có | «Viết tiếp» mở Chương sửa gần nhất của Truyện này |
| 3 | Truyện trống | một khối: câu của A0, «+ Chương 1» là nút chính, «+ Quyển»; không ba câu «chưa có» |
| 4 | Mô tả: bấm sửa, Esc, Enter, xóa trống, lỗi lưu | như ô tên; trống thì gửi chuỗi rỗng (`null` nghĩa là giữ mô tả cũ), hiện «Thêm mô tả», mở lại vẫn trống |
| 5 | Điểm Viết tiếp ở một bản thảo của Truyện; có Quyển mà chưa có Chương | «Viết tiếp · <tên hoặc dòng đầu>»; đầu trang không có «Viết tiếp» |
| 6 | Có Quyển và có Chương ngoài Quyển | tab đầu: Quyển, rồi Chương ngoài Quyển; «Bản thảo» là một tab riêng, có số (A21 mục 2); xếp lại và xen đúng chỗ do [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) |
| 7 | Chưa có Quyển | danh sách Chương lên đầu |
| 8 | Kho chỉ đọc | một dải ở đầu trang, mọi nút ghi mờ, không câu nhỏ cạnh nút |
| 9 | Dời, gom, Hoàn tác một Chương đang khuất | cuộn tới và focus đúng Chương đó |
| 10 | Đổi tên Quyển ở cửa sổ 360 px, tên dài | ô nhập dùng hết bề ngang còn lại, thấy được chữ đang gõ (sửa thêm sau duyệt #1167) |
| 11 | Tab Cần xử lý, Tiến độ (sau này Wiki, Ý tưởng): bìa lớn đẩy nội dung tab xuống y 502; cửa sổ cao 620 px chỉ còn 118 px (HD-303) | ở các tab này đầu trang gọn như A26: «Thư viện», tên Truyện, một dòng số liệu. Tab đầu theo [P-T25](P-T25-danh-sach-va-trang-doc.md) |
| 12 | Cuộn thì mất hàng tab; đổi tab thì hàng tab nhảy 400 px khỏi chỗ con trỏ (HD-304) | hàng tab dính ở trên, dùng cách dính của [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md); đổi tab khi đang dính thì nó đứng yên |
| 13 | Tên 150 chữ cái, mô tả bốn đoạn: bìa bị kéo cao, mất tỉ lệ 2:3 (HD-305) | bìa giữ 2:3 |
| 14 | ⋯ của Chương không có «Mở ở khung Phụ» (HD-306) | có, cùng «Đổi tên…» (F2, HD-309), và nút «Mở cạnh» ở trang đọc, dùng lối mở khung phụ của P-E84 |
| 14b | Tab «Cần xử lý» không có số dù đang có 52 việc (MD-276) | có số việc đang mở, cùng cách đếm với thanh trạng thái; không có việc thì không có số |

## Phạm vi sửa

`app/src/lib/features/library/` (`StoryPage`, `CoverField`, `ChapterList`, `DraftSection`, `NewDraftButton`, `library-adapter`), `app/src/lib/features/transfer/ExportMarkdownView.svelte` (đọc Truyện từ địa chỉ), `app/src/lib/ui/basic/EditableTitle.svelte`, `app/src/lib/bridge/sample-commands.ts`, `app/src/app/LiveResumeCard.svelte`, `app/src/app/App.svelte` (điểm Viết tiếp), `app/src/lib/features/structure/` (chỉ thứ tự khối), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi: `lib_story_update` đã nhận `description`.

## Hợp đồng

- «Chương mới» và «+ Bản thảo» thành nút phụ. Đường mở «Viết tiếp» dùng chung với [P-E26](P-E26-noi-viet-tiep.md), không viết bản thứ hai.
- **Không hiện điều app chưa biết:** bỏ dòng «Thể loại · Chưa chọn» và «Chưa có số chữ» khi lõi trả trống. Có số thì ghi «tiếng», không «chữ».
- Bìa 184 × 276 px ở trang Truyện và trang Quyển; thêm «Sửa lần cuối» theo lịch máy, nguồn ở mục «Đã biết».
- **Menu ⋯** cạnh nút chính: Đổi tên, Đổi ảnh bìa…, Xuất Markdown… (mở thẻ xuất với Truyện chọn sẵn). Bộ công cụ… và gói Truyện chỉ hiện khi [P-E04](P-E04-noi-bo-cong-cu.md), [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) đã gộp. «Lưu trữ Truyện» có khi [P-G31](P-G31-luu-tru-ca-truyen.md) đã gộp, cả ở ⋯ của thẻ trên Kệ; chưa gộp thì không hiện. Kho chỉ đọc: mục ghi mờ kèm lý do.
- Kiểu Lưới không đổi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thể loại, số chữ của Truyện (lõi chưa có nguồn); bộ công cụ.

## Đã biết từ mô phỏng [#1241](https://github.com/nguyenvanhoang0/Lilikan/pull/1241)

TL đưa vào Hợp đồng khi viết lại theo P-T25:

- «Sửa lần cuối» lấy số lớn nhất giữa `updated_utc_ms` và `latest_saved_utc_ms` của các Chương; `updated_utc_ms` không đổi khi viết. Đọc nhãn lỗi thì ẩn dòng.
- `resumeFromCard` không mở gì khi gọi ngoài Thư viện. Điểm ở một **bản thảo** của Truyện: «Viết tiếp · <tên hoặc dòng đầu>». Không có giờ sửa thì mở Chương cuối có Doc.
- Mô tả: mở rộng `ui/basic/EditableTitle.svelte` (nhãn riêng, nhiều dòng; Enter lưu, Shift+Enter xuống dòng). Cầu mẫu `sample-commands.ts` đang bỏ qua `description`.
- «Truyện trống» là chưa có Chương và chưa có Quyển; bản thảo nếu có vẫn hiện. Chưa có Chương thì đầu trang không có «Viết tiếp».
- **Không còn «Hiện thêm»** ([#1266](https://github.com/nguyenvanhoang0/Lilikan/pull/1266)): P-T25 chốt cuộn liền, không phân trang. Truyện 520 Chương chỉ vẽ dòng trong khung nhìn.
- Xuất Markdown với Truyện chọn sẵn: `ExportMarkdown.svelte` đã nhận `initial.story_id`, chỉ thiếu chỗ nối ở `ExportMarkdownView`; thêm một ca. Câu nhỏ cạnh nút khi kho chỉ đọc tắt bằng một thuộc tính riêng.
- Bìa 184 × 276 px cần thêm biến kích thước. Đoạn đúng của A0 là quanh `.shd` của trang Truyện, không phải đoạn Wiki và Timeline mà mục lục cũ trỏ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca. Truyện 520 Chương: trang mở không vẽ quá số Chương đang hiện.
- [ ] Đi hết Mục tiêu chỉ bằng bàn phím.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách gom, dời, đổi nhãn Chương.

## Bàn giao

Điền trước khi mở PR.
