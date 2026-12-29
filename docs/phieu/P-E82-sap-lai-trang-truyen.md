# P-E82 · Trang Truyện theo thiết kế: «Viết tiếp», Quyển trước, tab Wiki, Timeline, Ý tưởng và menu ⋯

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển (bìa).
- **Bản sửa của** Không có. Gộp P-E83 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu thiết kế 18:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1810-truyen.md), HD-13, HD-16 đến HD-20, HD-22, HD-23. HD-21 đã nằm ở [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1241 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-T25](P-T25-danh-sach-va-trang-doc.md) (P-E15 đã gộp #1167); **Mở khóa** [P-E91](P-E91-sap-lai-trang-quyen.md)
- **Tạm giữ** (chủ dự án 29/12 21:23): chờ [P-T25](P-T25-danh-sach-va-trang-doc.md) áp kiểu danh sách mới. TL viết lại phần danh sách theo bảng mới rồi mới mở.

## Mục lục đọc

**14 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E82`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 375–503 | 375–503 | 231 |
| 2 | `app/src/lib/features/library/StoryPage.svelte` | dòng 623–683 | 623–683 | 141 |
| 3 | `app/src/lib/features/library/CoverField.svelte` | dòng 62–150 | 62–150 | 175 |
| 4 | `app/src/lib/features/library/library-adapter.ts` | dòng 376–392 | 376–392 | 95 |
| 5 | `app/src/app/LiveResumeCard.svelte` | dòng 1–124 | 1–124 | 420 |
| 6 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 155–166 | 155–166 | 191 |
| 7 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 5438–5444 | 5438–5444 | 258 |
| 8 | `app/src/lib/features/library/StoryPage.svelte` | dòng 424–459 | 424–459 | 62 |
| 9 | `app/src/app/App.svelte` | dòng 328–358 | 328–358 | 146 |
| 10 | `app/src/app/App.svelte` | dòng 1459–1515 | 1459–1515 | 143 |
| 11 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 1–97 | 1–97 | 467 |
| 12 | `app/src/lib/features/wiki-browse/WikiBrowseView.svelte` | dòng 1–75 | 1–75 | 305 |
| 13 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 166–173 | 166–173 | 123 |
| 14 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 68–90 | 68–90 | 135 |

## Mục tiêu

Mở trang Truyện «Mùa gió chướng»: nút chính là «Viết tiếp · Chương 12», bấm là vào đúng con trỏ. Bấm dòng «Thêm mô tả» thì gõ được. Mục Quyển đứng ngay dưới đầu trang; Quyển 25 Chương hiện 10 Chương và «Hiện thêm 15 chương».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Điểm Viết tiếp thuộc Truyện này | «Viết tiếp · Chương 12», mở như thẻ ở Thư viện |
| 2 | Điểm thuộc Truyện khác hoặc chưa có | «Viết tiếp» mở Chương sửa gần nhất của Truyện này |
| 3 | Truyện trống | một khối: câu của A0, «+ Chương 1» là nút chính, «+ Quyển»; không ba câu «chưa có» |
| 4 | Mô tả: bấm sửa, Esc, Enter, xóa trống, lỗi lưu | như ô tên; trống thì hiện «Thêm mô tả» |
| 5 | Quyển có 10, 11, 25 Chương; Truyện chưa chia Quyển có 40 Chương | tối đa 10 rồi «Hiện thêm N chương»; mở thêm rồi đọc lại Truyện thì vẫn mở |
| 6 | Có Quyển và có Chương ngoài Quyển | Quyển, rồi Chương ngoài Quyển, rồi Bản thảo; xếp lại và xen đúng chỗ do [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) |
| 7 | Chưa có Quyển | danh sách Chương lên đầu |
| 8 | Kho chỉ đọc | một dải ở đầu trang, mọi nút ghi mờ, không câu nhỏ cạnh nút |
| 9 | Dời, gom, Hoàn tác một Chương đang nằm sau «Hiện thêm» | focus tới được đúng Chương đó |
| 10 | Đổi tên Quyển ở cửa sổ 360 px, tên dài | ô nhập dùng hết bề ngang còn lại, thấy được chữ đang gõ (sửa thêm sau duyệt #1167) |

## Phạm vi sửa

`app/src/lib/features/library/` (`StoryPage`, `CoverField`, `ChapterList`, `DraftSection`, `library-adapter`), `app/src/app/App.svelte` (điểm Viết tiếp), `app/src/lib/features/structure/` (chỉ thứ tự khối và «Hiện thêm»), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi: `lib_story_update` đã nhận `description`. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- «Chương mới» và «+ Bản thảo» thành nút phụ. Đường mở «Viết tiếp» dùng chung với [P-E26](P-E26-noi-viet-tiep.md), không viết bản thứ hai.
- **Không hiện điều app chưa biết:** bỏ dòng «Thể loại · Chưa chọn» và «Chưa có số chữ» khi lõi trả trống. Có số thì ghi «tiếng», không «chữ».
- Bìa 184 × 276 px ở trang Truyện và trang Quyển; thêm «Sửa lần cuối» từ `updated_utc_ms`, theo lịch máy.
- Kiểu Lưới không đổi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** thể loại, số chữ của Truyện (lõi chưa có nguồn); bộ công cụ.

## Phần 2 · Trang Truyện có tab Wiki, Timeline, Ý tưởng và menu ⋯ (từ P-E83 cũ)

### Mục tiêu

Ở trang Truyện, bấm tab «Wiki 6» thấy ngay sáu hồ sơ của Truyện này, không phải ra Thư viện rồi lọc lại. Bấm ⋯ › «Xuất Markdown…» thì Truyện đã chọn sẵn. Nay trang Truyện không có lối nào tới Wiki hay Ý tưởng.

### Phạm vi sửa

`app/src/lib/features/library/StoryPage.svelte`, `app/src/app/App.svelte`, `app/src/lib/shell/` (chỗ đặt `story`), `register.ts` của `wiki-browse`, `ideas`, `scene-forms`, `timeline`, `progress`, `review-queue`, `translation` và phần nhận phạm vi của ba màn đầu; `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

### Hợp đồng

- **Tab trong trang** (A1.2 #119, chủ dự án chốt 29/12): «Quyển và Chương», Wiki, Timeline, Ý tưởng, Cần xử lý, Tiến độ. Dùng lại dải tab của Thư viện và cách đăng ký của P-B62: trang Truyện không gọi tên mô-đun nào.
- Wiki, Ý tưởng ở đây là **đúng màn của Thư viện với phạm vi khóa ở Truyện này**, không dựng màn thứ hai; bộ lọc phạm vi ẩn đi, có «Xem cả Thư viện».
- **Cần xử lý, Tiến độ, Timeline** của Truyện hết là trang riêng: hiện ngay dưới hàng tab, bỏ tiêu đề lớn và nút «Về <tên Truyện>». Địa chỉ cũ của ba màn mở đúng tab tương ứng, kể cả liên kết từ nơi khác trong app. Công cụ tắt thì không có tab.
- **Hành trình viết, Thuật ngữ bản dịch** là tab trong Soạn thảo ([P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md)): ở đây giữ liên kết. Cài đặt của Truyện (hộp từ ⋯), Lịch sử cấu trúc (bảng bên phải) cũng chưa làm.
- Trang Tiến độ còn chữ hay lượt ghi chưa xong mà đổi tab: qua đúng cổng chờ như khi đổi trang nay.
- Số cạnh tab chỉ hiện khi lệnh sẵn có trả tổng; không đọc thêm chỉ để đếm.
- Nhớ tab đang xem của từng Truyện trong phiên; tab nằm ở địa chỉ để Lùi, Tiến chạy đúng.
- **Menu ⋯** cạnh nút chính: Đổi tên, Đổi ảnh bìa…, Xuất Markdown… (mở thẻ xuất với Truyện chọn sẵn). Bộ công cụ… và gói Truyện chỉ hiện khi [P-E04](P-E04-noi-bo-cong-cu.md), [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) đã gộp. «Lưu trữ Truyện» chưa có lệnh ở lõi: không hiện.
- Câu «Đăng và tiến độ ở tab Tiến độ» ở menu nhãn khớp với tên tab.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** trang Quyển ([P-E32](P-E32-wiki-o-trang-quyen.md)); nhiều tab cùng lúc.

## Đã biết từ mô phỏng [#1241](https://github.com/nguyenvanhoang0/Lilikan/pull/1241)

TL đưa vào Hợp đồng khi viết lại theo P-T25:

- «Sửa lần cuối» lấy số lớn nhất giữa `updated_utc_ms` và `latest_saved_utc_ms` của các Chương; `updated_utc_ms` không đổi khi viết. Đọc nhãn lỗi thì ẩn dòng.
- `resumeFromCard` không mở gì khi gọi ngoài Thư viện. Điểm ở một **bản thảo** của Truyện: «Viết tiếp · <tên hoặc dòng đầu>». Không có giờ sửa thì mở Chương cuối có Doc.
- Mô tả: mở rộng `ui/basic/EditableTitle.svelte` (nhãn riêng, nhiều dòng; Enter lưu, Shift+Enter xuống dòng). Cầu mẫu `sample-commands.ts` đang bỏ qua `description`.
- «Truyện trống» là chưa có Chương và chưa có Quyển; bản thảo nếu có vẫn hiện. Chưa có Chương thì đầu trang không có «Viết tiếp».
- «Hiện thêm» chỉ ở trang Truyện. Câu nhỏ cạnh nút khi kho chỉ đọc tắt bằng một thuộc tính riêng.
- Bìa 184 × 276 px cần thêm biến kích thước. Đoạn đúng của A0 là quanh `.shd` của trang Truyện, không phải đoạn Wiki và Timeline mà mục lục cũ trỏ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca. Truyện 520 Chương: trang mở không vẽ quá số Chương đang hiện.
- [ ] Đi hết Mục tiêu chỉ bằng bàn phím.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Phần 2: Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím; hai Truyện khác nhau không thấy hồ sơ, ý của nhau.
- [ ] Phần 2: Mở hồ sơ từ tab Wiki rồi quay lại: về đúng tab, đúng chỗ cuộn.
- [ ] Phần 2: Mở bằng địa chỉ cũ của Cần xử lý, Tiến độ, Timeline: đúng tab. Đang ghi ở Tiến độ rồi đổi tab: không mất lượt ghi.
- [ ] Phần 2: Tắt Timeline cho Truyện: tab mất, đang đứng ở tab đó thì về «Quyển và Chương».
- [ ] Phần 2: Kho chỉ đọc: mục ghi ở ⋯ mờ kèm lý do.
- [ ] Phần 2: **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách gom, dời, đổi nhãn Chương.

## Bàn giao

Điền trước khi mở PR.
