# P-E73 · Thư viện theo thiết kế: Kệ tìm và sắp được, thẻ đủ thông tin, đầu trang có «Viết tiếp» và ⋯

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện.
- **Bản sửa của** Không có. Gộp P-A91, P-E74 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL viết 29/12 theo [đối chiếu thiết kế 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1710-thu-vien.md), HD-01, HD-02, HD-08, HD-09, HD-11, HD-12. TL sửa 30/12 theo [đối chiếu mục đích 18:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1813-bat-dau-viet.md). TL sửa 30/12 theo mô phỏng [#1485](https://github.com/nguyenvanhoang0/Lilikan/pull/1485). TL chốt 30/12 theo mô phỏng vòng 2 [#1494](https://github.com/nguyenvanhoang0/Lilikan/pull/1494). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Mô phỏng** #1494 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**15 mục · khoảng 5.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E73`; không mở cả tệp. Đọc đủ 15/15 mục trước khi sửa, ghi "Đã đọc 15/15" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 1–130 | 1–130 | 768 |
| 2 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 231–424 | 231–424 | 692 |
| 3 | `docs/thiet-ke/bang/B1-Thu-vien.dc.html` | dòng 150–175 | 150–175 | 280 |
| 4 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 205–216 | 205–216 | 38 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4878–4891 | 4878–4891 | 211 |
| 6 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 163–175 | 163–175 | 252 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 45–125 | 45–125 | 325 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 208–318 | 208–318 | 391 |
| 9 | `app/src/app/LiveResumeCard.svelte` | dòng 1–147 | 1–147 | 528 |
| 10 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 1–97 | 1–97 | 546 |
| 11 | `app/src/lib/shell/registry.ts` | dòng 1–125 | 1–125 | 664 |
| 12 | `app/src/lib/features/library/LoadError.svelte` | dòng 1–83 | 1–83 | 443 |
| 13 | `app/src/lib/features/library/library-adapter.ts` | dòng 30–60 | 30–60 | 174 |
| 14 | `app/src/lib/features/library/library-adapter.ts` | dòng 248–257 | 248–257 | 30 |
| 15 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 262–300 | 262–300 | 155 |

## Mục tiêu

Tác giả có 25 Truyện gõ «gio» vào ô tìm ở đầu khu Truyện thì còn «Mùa gió chướng»; thẻ ghi «2 Quyển · 16 Chương» và «Sửa hôm nay · Chương 12». Đổi sang «Sửa gần nhất» thì Truyện đang viết đứng đầu. Nay thẻ chỉ có tên và phải lật từng trang để tìm.

## Phạm vi sửa

`app/src/lib/features/library/` (`LibraryPage.svelte`, `library-adapter.ts`), `app/src/app/App.svelte` (chỉ bề rộng của Thư viện), `app/src/lib/i18n/vi.json`, `app/tests/library.spec.js`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- **Tìm và sắp xếp** ở đầu khu Truyện, gửi `title_filter` và `sort` có sẵn của lõi: Thứ tự Kệ (mặc định), Sửa gần nhất, Tên A–Z, Tạo mới nhất. Tìm bằng cách so tên của lõi, không lọc ở TypeScript. Đổi điều kiện thì về trang 1; không có kết quả thì có câu riêng và «Xóa tìm». Bản thiết kế để ở trang «Danh sách có lọc»: đặt ngay ở Kệ, ghi Chỗ lệch.
- Ô tìm hiện khi có trên 12 Truyện hoặc đang có chữ tìm. Rời Thư viện rồi quay lại giữ điều kiện và trang.
- **Thẻ:** dưới bìa có tên (tối đa hai dòng, đủ tên ở `title`), số Quyển và Chương, lần sửa cuối theo lịch máy. Chưa chia Quyển thì ghi «Chưa chia Quyển · 3 Chương». Không vẽ thanh tiến độ, ghi Chỗ lệch.
- **Đổi trang:** đang đọc thì Kệ có `aria-busy` và mờ đi, nhãn trang chỉ đổi khi thẻ đã đổi; lần đầu có hàng thẻ chờ, giữ tiêu đề và thanh công cụ. Kết quả về trễ của lượt cũ bị bỏ. Nút vừa bấm bị khóa ở trang đầu hay cuối, hoặc đọc lỗi, thì focus sang nút còn lại hay «Thử lại».
- Chữ thân của trang dùng `--font-size-body`. Kệ dùng hết bề ngang vùng giữa, đệm `--space-6` (32 px; A0 vẽ 36 px, ghi Chỗ lệch); các trang khác giữ 1.180 px.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100, 1.440, 1.920 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 500 Truyện.
- **Ngoài miền:** kiểu xem danh sách; lọc theo trạng thái, ngôn ngữ, thể loại.

## Phần 2 · Kệ trả số Quyển, số Chương, lần sửa cuối và sắp theo sửa gần nhất (từ P-A91 cũ)

### Mục tiêu

Kệ có «Mùa gió chướng», 2 Quyển, 16 Chương, vừa sửa Chương 12 sáng nay. `lib_shelf_list` trả đủ ba điều đó trong một lượt đọc, và sắp «Sửa gần nhất» đưa Truyện này lên đầu. Nay `updated_utc_ms` của Truyện chỉ đổi khi sửa tên hay mô tả, không đổi khi viết.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | 2 Quyển, 16 Chương, lần sửa là lúc lưu Chương 12, kèm số và tên Chương đó |
| 2 | Chương, Quyển ở Lưu trữ | không đếm |
| 3 | Vừa sửa một bản thảo thuộc Truyện, không phải Chương | lần sửa theo bản thảo đó, phần Chương để trống |
| 4 | Truyện chưa có Doc nào | 0 Quyển, 0 Chương; lần sửa là `updated_utc_ms` của Truyện |
| 5 | Mở Chương mà không sửa; nhập gói; phục hồi | lần sửa theo mốc của bản đang viết, không theo lúc mở |
| 6 | Sắp «Sửa gần nhất», hai Truyện cùng mốc; phân trang | thứ tự ổn định, không sót, không lặp |
| 7 | 500 Truyện, mỗi Truyện 200 Chương | số câu SQL không tăng theo số Truyện |
| 8 | Không gửi `sort` | thứ tự Kệ như nay |
| 9 | Vừa sửa bài viết của hồ sơ «Hạnh»; vừa sửa bản dịch của Chương 12 | không tính là sửa Truyện; «Chương 12» |

### Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/story.rs` và bộ thử; mô tả của `lib_shelf_list` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml`; Kệ mẫu ở `app/src/lib/samples/`; mọi chỗ gọi `lib_shelf_list` ở `src-tauri/`, `app/` và bộ thử (chỉ theo kiểu mới, không đổi hành vi); tệp sinh (phiếu cho phép). Không migration, không lệnh mới.

### Hợp đồng

- Mỗi Truyện của `LibShelfListRes` kèm `volume_count`, `chapter_count`, `last_edited { utc_ms, chapter }`; `chapter` gồm số và tên, hoặc trống. Để thành trường của một kiểu mới bọc `Story`, không thêm vào `Story` vì nhiều lệnh khác trả kiểu đó.
- `ShelfSort` thêm `edited_utc_ms`, mới nhất trước, cùng mốc thì theo ID.
- **Lần sửa** là lần ghi nội dung mới nhất (`doc_heads.last_content_write_utc_ms`) của các Doc đang dùng thuộc Truyện, trừ loại `body` (nội dung dài của ý tưởng, hồ sơ) như điểm Viết tiếp; sửa bản dịch thì tính cho Chương của nó; chưa có lần nào thì `updated_utc_ms` của Truyện. Cùng mốc thì lấy Chương trước bản thảo, rồi theo ID. Đổi tên Truyện không tính là sửa.
- Gom số liệu bằng số câu SQL không đổi; lọc, sắp, cắt trang giữ trong Rust như nay. Thứ tự theo tên tiếng Việt giữ nguyên.

### Miền hỗ trợ

- Trong miền: MHT-01, MHT-02, MHT-05; 500 Truyện.
- **Ngoài miền:** thanh tiến độ của thẻ (chưa chốt tính theo gì); số chữ; lọc theo trạng thái, ngôn ngữ.

## Phần 3 · Đầu trang Thư viện theo thiết kế: «Viết tiếp» là chính, menu ⋯, chỉ đọc rõ ràng (từ P-E74 cũ)

### Mục tiêu

Mở Thư viện ở 1.440 × 900: hàng tiêu đề có «Viết tiếp», «Tạo nháp» và ⋯; «+ Tạo Truyện» nằm ở đầu khu Truyện; Kệ bắt đầu cao hơn. Kho chỉ đọc thì có một dải báo và mọi nút ghi đều mờ.

### Phạm vi sửa

`app/src/lib/features/library/LibraryPage.svelte`, `NewDraftButton`, `LoadError.svelte`; `app/src/app/LiveResumeCard.svelte`, `App.svelte` (chỗ ghép); `app/src/lib/shell/LibraryGroups.svelte`, `registry.ts` (thêm một hàm đếm không bắt buộc cho mỗi màn), `crates/lilikan-core/src/modules/m02_wiki/commands.rs` (`total`), mô tả `wiki_profile_list` ở `lenh_nen_v0.toml` (phiếu cho phép) và `register.ts` của Wiki, Ý tưởng, Timeline, Lưu trữ; `app/src/lib/i18n/vi.json`; `app/tests/library.spec.js`, `feature-views.spec.js` (ca thứ tự tab); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

### Hợp đồng

- **Nút** cùng hàng với tiêu đề, bên phải. Có điểm viết tiếp thì «Viết tiếp» là nút chính, dùng đúng đường mở của P-E26; chưa có thì «Tạo nháp» là nút chính. «+ Tạo Truyện» là nút không viền ở đầu khu Truyện; tên nút này dùng thống nhất ở mọi câu. Kho trống giữ như P-B59. **Kho trống** là khi cả Truyện, bản thảo, hồ sơ, ý tưởng và Timeline độc lập đều chưa có, **và Lưu trữ cũng trống**; đã có một loại thì ghi «Chưa có Truyện nào.» với cùng các nút; chỉ còn mục ở Lưu trữ thì thêm lối «Lưu trữ». Nhãn tab kèm số như B1 («Wiki 6», «Timeline 1»); chưa có bản thảo nào thì mở sẵn tab đầu tiên có nội dung (MD-186).
- **Menu ⋯:** «Sao lưu, phục hồi…» mở Cài đặt › Dữ liệu; «Nhập gói…» chỉ hiện khi màn của [P-E28](P-E28-noi-man-nhap-goi.md) đã đăng ký. «Xây dựng thế giới…» và «Chế độ xem…» chưa làm: tạo Truyện mà không bắt có Chương đã có sẵn ở «+ Tạo Truyện»; ghi Chỗ lệch.
- **Chỉ đọc:** một dải `loi.vault.read_only` ở đầu trang thay câu nhỏ cạnh nút; «+ Tạo Truyện», «Tạo nháp» mờ cùng điều kiện. «Mỗi trang» lưu ở kho nên giữ khóa.
- **Số trên tab** do từng màn tự trả qua hàm đếm ở `registry.ts` (`wiki-browse/`, `ideas/`, `scene-forms/`, `archive/`; Timeline của Thư viện nằm ở `scene-forms/register.ts`), và bằng đúng số hàng tab đó hiện ra. `wiki_profile_list` thêm `total` ở trang đầu như `idea_list`, để không phải đọc hết hồ sơ mỗi lần mở Thư viện; đọc lỗi thì không hiện số và **không** coi là kho trống.
- **Tab:** Lưu trữ đứng cuối, sau một vạch ngăn (CSS ở `LibraryGroups`, không sửa `Tabs`). Dải tab dính dưới dải khung khi cuộn; tab nhận focus không bị che.
- `vault.locked` khi đang ở Thư viện: nút «Mở lại kho» thay «Thử lại», gọi `vault_open` với đúng kho đó. Không dựng được tình huống này trên kho thật thì ghi ở Bàn giao.

### Miền hỗ trợ

- Trong miền: 1.100 và 1.440 px, cửa sổ cao 600 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** nút «Bố cục Thư viện»; kiểu xem.

## Tiến độ

- [x] Phần 2 (lõi, lệnh, Kệ mẫu), kèm `total` của `wiki_profile_list` cho Phần 3
- [x] Ca đỏ theo Nghiệm thu
- [x] Phần 1 và Phần 3 (giao diện)
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím, có gõ Telex chưa xong tổ hợp.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1564 đã duyệt Đạt).
- [x] Giữ lệnh đọc trang 2: nhãn chưa đổi, Kệ có `aria-busy`. Tới trang cuối bằng Enter: focus không rơi về `body`.
- [x] Tên rất dài không kéo cao cả hàng. Không cuộn ngang ở 1.100 px.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [x] Phần 2: Mọi ca của Bảng ca đạt; ca 1, 3, 6 đỏ trước khi sửa.
- [x] Phần 3: Ở 1.440 × 900 có dải nhắc sao lưu: thứ tự nút và chỗ đặt như B1; focus đi theo thứ tự nhìn thấy.
- [x] Phần 3: `?vault=read-only`: một dải, không nút ghi nào bấm được, không hai câu khác nhau cho một chuyện.
- [x] Phần 3: Cửa sổ cao 600 px, tab Wiki, cuộn tới cuối: dải tab còn thấy và đổi được tab.
- [ ] Phần 3: **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1564 đã duyệt Đạt.

## Không làm

Kiểu xem danh sách.

## Bàn giao

- **Đã đọc:** 15/15; thêm bước `tiep-tuc`, `ma-ts`, bốn màn có tab, `ui/` dùng chung và Quyết định TL 31/12 trên PR.
- **Đã xong:** cả ba phần. Chỗ TL chốt: «Bộ công cụ cho Truyện mới» vào ⋯; thẻ Viết tiếp thành một dòng dưới tiêu đề và một nút; dải «Sao lưu lỗi» có viền, nền, biểu tượng lỗi và `role="status"`.
- **Ca thử:** `library.spec.js` nhóm `P-E73` (13 ca: tìm, ghép chữ, sắp, thẻ, giữ trang, câu trả lời trễ, thẻ chờ, đầu trang, chỉ đọc, dải tab dính, kho trống, chỉ còn Lưu trữ, kho bị khóa); `n2_library/tests/shelf.rs` và `tests/import_package/shelf.rs` (nhập gói, phục hồi) cho Bảng ca của Phần 2.
- **Quyết định TL 31/12 07:45:** «Sửa gần nhất» để Truyện chưa viết sau mọi Truyện đã viết; ca `edited_sort_puts_unwritten_stories_after_written_ones` đỏ trước khi sửa.
- **Đỏ trên mã cũ:** cả 13 ca giao diện đỏ, phần lớn vì ô tìm, số trên tab, nút hay menu chưa có. Hai ca nhập gói, phục hồi viết sau khi lõi đã xong, chưa chạy trên cách tính cũ.
- **Kiểm:** đạt fmt, clippy, mọi `check_*.py`, hai bộ kiểm hợp đồng và DDL, `pnpm` check, lint, format; bộ thử Rust (ba ca `rebuild_faults` về tệp chỉ đọc chỉ xanh khi chạy bằng tài khoản thường); 740 ca Playwright của các tệp dùng Thư viện. Các tệp Playwright còn lại để CI chạy.
- **Ca cũ đổi kỳ vọng:** P-E26, P-E70 ở `resume.spec.js`, `writing-place.spec.js` (thẻ thành dòng và nút); P-B59 ở `drafts.spec.js` (thứ tự nút, câu chỉ đọc); P-B62 ở `feature-views.spec.js` (số trên tab, Lưu trữ đứng cuối); P-E04 ở `live-toolset.spec.js` (qua ⋯). Các tệp khác chỉ đổi tên nút thành «+ Tạo Truyện».
- **Ngoài Phạm vi sửa:** `m02_wiki/wiki_reader.rs` (đếm trước khi cắt trang); `sample-wiki.ts`, `sample-terms.ts` (cầu mẫu trả `total` như lõi); `shell/view-count.ts`.
- **Chỗ lệch bản sao:** tìm và sắp ở ngay Kệ, không có trang «Danh sách có lọc»; không có thanh tiến độ và nút «Bố cục Thư viện»; đệm 32 px thay 36 px; từ bảy ngày trở đi ghi ngày thay cho «tuần trước»; ⋯ chưa có «Xây dựng thế giới…», «Chế độ xem…».
- **Chưa dựng được:** `vault.locked` khi đang ở Thư viện chỉ thử trên cầu mẫu, chưa thử trên kho thật.
- **Chưa thử đủ:** Mục tiêu có ca cho gõ tìm bằng bàn phím và chữ đang ghép, chưa đi trọn một lượt chỉ bằng bàn phím với bộ gõ thật.
- **Còn biết:** tab Wiki, Timeline ở kho chỉ đọc vẫn có dải riêng của màn đó, cùng câu với dải đầu trang.
- **Lấy main 31/12 chiều (310522-27177):** gỡ xung đột với P-E78 (#1608) ở `LibraryPage.svelte`. Dòng «Kho của bạn ở…» và nhắc cùng ổ nằm dưới đầu trang mới; «Đã có truyện ở máy khác?» ở màn kho trống. «Bộ công cụ cho Truyện mới» chỉ còn ở ⋯. `studio-flush.spec.js` đổi tên nút thành «+ Tạo Truyện».
- **Sửa theo duyệt vòng 1 (Đạt, ba mục Nên sửa):** câu `total` dời sang `wiki_profile_list`; phần chừa dưới dải tab cộng viền và vòng focus, ca «whole focus ring» đỏ trên CSS cũ (che 5,1 px), 10/10 sau khi sửa; cầu mẫu và lõi chạy chung `hop-dong/mau-ke/shelf_edited_sort.json`. Hai mục Gợi ý (chữ tìm gõ dở khi rời trang trong 200 ms, ca 7 chưa có bài đã viết) chưa làm.
- **Tiêu hao:** không đo được hạn mức; ba phiên.

**Câu hỏi cho TL** (TL trả lời 31/12 11:41: giữ cả ba lựa chọn dưới đây)

1. Mục tiêu cần gõ «gio» ra «Mùa gió chướng», nhưng phép so tên của lõi giữ dấu. Đã chọn: gõ không dấu thì so bỏ dấu, gõ có dấu thì vẫn giữ dấu.
2. Sửa ở nhánh có tính là sửa Truyện không? Đã chọn có; số Chương lấy theo mạch chính.
3. Ở tab Wiki, Timeline của kho chỉ đọc có bỏ dải riêng của màn không? Phiếu này giữ, vì hai màn đó còn dùng ở nơi khác.

**Đóng phiếu (TL, 31/12):** PR #1564 đã gộp vào `main` qua PR ghép #1627. Khi ghép đợt, hai bộ thử của P-F07, P-F27 đổi sang tên nút «+ Tạo Truyện».
