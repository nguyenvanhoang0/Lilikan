# P-F43 · Tìm kiếm: chọn được Truyện để tìm, đọc được đoạn trước và sau, có lối sang Ý tưởng và Wiki

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 5:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0515-tim-kiem.md), MD-96 đến MD-98; phần màn của MD-94. TL sửa 30/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0630.md), mục 2, 5, 9. TL sửa 31/12 theo [đối chiếu mục đích 6:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0611-tim-kiem.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md). TL sửa 31/12 theo [đối chiếu giao diện 31/12 12:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1210-tim-kiem.md), HD-343 đến HD-347, HD-349. TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md). TL sửa 31/12 theo mô phỏng [#1661](https://github.com/nguyenvanhoang0/Lilikan/pull/1661).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Mô phỏng** #1661 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md) đã gộp #1333) ([P-G16](P-G16-tim-ra-ten-chuong-va-hai-cach-dat-dau.md) đã gộp #1595) ([P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md) đã gộp #1564); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F43`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/bang/B5-Tim-toan-kho.dc.html` | dòng 780–792 | 780–792 | 278 |
| 2 | `app/src/lib/bridge/tauri-search.ts` | dòng 45–237 | 45–237 | 646 |
| 3 | `app/src/app/App.svelte` | dòng 660–688 | 660–688 | 187 |
| 4 | `app/src/app/App.svelte` | dòng 1335–1350 | 1335–1350 | 33 |
| 5 | `app/src/app/App.svelte` | dòng 2405–2430 | 2405–2430 | 47 |
| 6 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 1–350 | 1–350 | 1.063 |
| 7 | `app/src/lib/features/search/results.ts` | dòng 1–270 | 1–270 | 989 |
| 8 | `app/src/lib/bridge/search.ts` | dòng 150–192 | 150–192 | 122 |
| 9 | `app/src/lib/features/search/SearchResults.svelte` | dòng 115–230 | 115–230 | 303 |
| 10 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 365–378 | 365–378 | 64 |
| 11 | `app/src/lib/features/wiki-browse/WikiBrowseView.svelte` | dòng 1–30 | 1–30 | 156 |

## Mục tiêu

Mở app, bấm Tìm kiếm từ Thư viện, gõ «ông Sáu»: ô «Trong» có đủ các Truyện, chọn sẵn Truyện viết gần nhất, nên ra 34 đoạn. Xem nhanh cho đọc cả câu trước và câu sau chỗ khớp. Nay app tự lấy Truyện đầu kệ, gọi là «Truyện đang mở», ra 0; còn Xem nhanh xếp ba đoạn cách nhau 60 đoạn thành một trang văn.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Chỉ chọn được một Truyện | «Trong» liệt kê mọi Truyện, Truyện viết gần nhất trước; mỗi lần tìm vẫn một Truyện |
| 1b | Câu báo khuyên «chọn phạm vi hẹp hơn» mà không có Quyển để chọn | trong «Trong», dưới Truyện đang chọn có các Quyển của Truyện đó, thụt một bậc; lõi đã có phạm vi Quyển. Truyện không có Quyển thì câu báo bỏ vế đó (MD-238) |
| 2 | Chưa mở Truyện nào thì lấy Truyện đầu kệ | Truyện viết gần nhất; chưa viết gì thì Truyện đầu kệ |
| 2b | Vừa đổi bìa Truyện A, viết Truyện B | B đứng đầu |
| 2c | Truyện trống vừa đổi bìa, Truyện B viết hôm qua | B đứng trước |
| 3 | Luôn ghi «Truyện đang mở» | chỉ ghi khi đúng vậy |
| 4 | Đang viết nháp độc lập: chỉ có Thư viện | có cả các Truyện |
| 5 | Các đoạn khớp không kề nhau hiện liền nhau | có dấu «⋯ Đoạn 33» ở giữa |
| 6 | Chương một chỗ khớp: chỉ một câu | có tới hai đoạn thật ở mỗi bên, chữ nhạt hơn, đúng mốc của kết quả |
| 7 | Đoạn đầu, đoạn cuối Chương; đoạn kề trống | hiện phần có; bỏ qua đoạn trống |
| 8 | Dòng khớp tên Chương ([P-G16](P-G16-tim-ra-ten-chuong-va-hai-cach-dat-dau.md)) | đứng đầu danh sách, ghi «Khớp tên Chương», không tính vào số đoạn; ở trang nào cũng thấy |
| 8b | Chỉ mục cũ mà lượt cập nhật gần nhất lỗi (`stalled` của [P-G26](P-G26-chi-muc-loi-de-lai-dau.md)) | kết quả cũ kèm «Chỉ mục chưa cập nhật được, kết quả có thể thiếu chữ mới»; không có nút, vì tìm lại là app tự thử. |
| 9 | Không có kết quả | thêm «Mới tìm trong bản hiện tại của các Chương và bản thảo; chưa tìm trong bản cũ.» và «Tìm trong Ý tưởng», «Tìm trong Wiki», mang theo câu đang gõ; công cụ tắt thì ẩn lối đó |

## Phạm vi sửa

`app/src/lib/features/search/`, `app/src/lib/bridge/`, `app/src/app/App.svelte` (nơi tìm), `app/src/lib/features/ideas/`, `app/src/lib/features/wiki-browse/` (nhận câu tìm qua địa chỉ), `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. `crates/lilikan-core/src/foundation/n2_library/story.rs`, `src-tauri/src/library.rs` và bộ thử, mô tả `lib_shelf_list` ở `lenh_nen_v0.toml` (phiếu cho phép): chỉ thêm `context_id`; tệp sinh.

## Hợp đồng

- Hàng 1b: B5 chỉ vẽ Quyển đang mở, ghi Chỗ lệch.
- Không phải «Toàn kho»: chủ dự án chốt để sau (P-B27).
- Xếp «viết gần nhất» bằng `edited_utc_ms` của [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md) (Truyện chưa có bài nào đứng sau mọi Truyện đã viết), không thêm cách xếp thứ hai; phiếu này chỉ thêm `context_id` vào kết quả của `lib_shelf_list`.
- Hàng 6: thêm `verRevisionGet` vào `SearchCommands` (cầu thật và cầu mẫu). Đọc lỗi, mốc đã dọn thì ẩn đoạn kề, đoạn trích vẫn còn. Đoạn kề tính trên mọi đoạn có chữ theo thứ tự, kể cả trong danh sách và trích dẫn. Hàng 6 đọc bằng `ver_revision_get` của P-E25 rồi lấy hai đoạn mỗi bên ở giao diện; chỉ thêm lệnh khi đo thấy Chương dài bị chậm, nêu ở PR.
- Đoạn kề đọc khi chọn kết quả, không đọc cho cả danh sách.
- [P-K19](P-K19-tim-ho-so-theo-noi-dung.md) xong thì hàng 9 bỏ câu và lối của Wiki.
- Khi `stalled` đúng thì màn đọc trạng thái mỗi 5 giây (nay 250 ms): tham số mới `hoi_lai_khi_ket` ở `[tim]`. Hết kẹt thì dải báo tự tắt.
- Kẹt thì mỗi câu tìm **mới** được thử lại một lần, cách lần trước ít nhất 30 giây (P-G26); màn không cần nút.
- Hàng 1: `lib_shelf_list` trả từng trang 24 Truyện, nên cầu nối đọc tới hết. Khóa của mỗi dòng ở «Trong» là ID, không phải loại. Đổi Truyện thì đọc lại mục lục của Truyện đó, không thì mất Quyển và dải mật độ.
- Hàng 8: các dòng khớp tên Chương là một khối riêng trên đầu, ở trang nào và cách xếp nào cũng vậy; không vào số đoạn, không vào dải mật độ.
- Hàng 9: địa chỉ nhận `?q=`. Ẩn hay hiện theo công cụ của Truyện đang chọn; đang tìm ở Thư viện thì theo Thư viện.
- Hàng 10: «Truyện · Mùa gió chướng · bản chính hiện tại». Hàng 12: nơi sẽ về là màn đã mở Tìm kiếm («← Cài đặt», «← Mùa gió chướng»), không có thì «← Thư viện».
- `SearchPage.svelte` đã 1.770 dòng: phần mới để ở tệp riêng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 60 Truyện.
- **Ngoài miền:** tìm nhiều Truyện một lượt; tìm từ rời, phân biệt hoa thường ([P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md)).

## Phần 2 · Dòng phạm vi, bàn phím, câu dài và khoảng cách

Một commit riêng, sau Phần 1. Cùng Phạm vi sửa.

| # | Nay | Sau khi sửa |
|---|---|---|
| 10 | Dòng phạm vi chỉ ghi «Truyện · Mùa gió chướng» | thêm «bản chính hiện tại» như B5 (MD-241) |
| 11 | ← → ↑ ↓ chỉ chạy khi con trỏ ở dòng kết quả (HD-343) | chạy khi con trỏ ở danh sách (dòng, đoạn trích), trừ ô nhập và dải mật độ; trong Xem nhanh chỉ lấy ← →, còn ↑ ↓ để cuộn; đang ở đoạn trích thì → sang đoạn trích kế. Chú giải của bốn nút ghi phím |
| 12 | «← Trở lại vùng viết» ở đầu trang sáng cả khi chưa viết gì, rồi đưa về Thư viện hay Cài đặt (HD-344) | có nơi đang viết thì ghi tên, dài thì «…», chú giải «Esc · câu tìm vẫn được giữ»; chưa có thì ghi đúng nơi sẽ về, «← Thư viện». Hai nút trong trang dùng một câu |
| 13 | Câu tìm dài: nút «Tìm không dấu «…»» và câu báo tràn khỏi khung (HD-345) | cột `minmax(0, 1fr)`, câu tìm cắt bằng «…», đủ câu ở chú giải; thử 41, 66, 100 ký tự ở 1.100, 1.440 px |
| 14 | Băng «Đang có 1 điều kiện Nâng cao» không nói điều kiện đang không áp; ô trống vẫn ghi «Khớp không dấu» (HD-346) | thêm «Điều kiện vẫn giữ nhưng chỉ áp khi ở mức Nâng cao.»; ô trống thì ẩn nhãn |
| 15 | Rê dải mật độ không thấy tên Chương ngay; không có lời chỉ cách dùng (HD-347) | dòng «Đang xem» hiện tên và số đoạn của vạch gần nhất khi rê; không chọn gì thì «Bấm vào cột để mở Chương · ←/→ đi qua các Chương có khớp» |
| 16 | «Thử lại» dính vào khối lỗi (HD-349) | cách `--space-3` |

## Tiến độ

- [x] Phần 1 (hàng 1 đến 9): ca đỏ, mã, bộ kiểm
- [x] Phần 2 (hàng 10 đến 16): ca đỏ, mã, bộ kiểm
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca đạt, đỏ trước khi sửa; hàng 1, 2 với hai Truyện trên bộ lệnh thật giả lập.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1676 đã duyệt Đạt).
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1676 đã duyệt Đạt.

## Không làm

Đổi cách khớp.

## Bàn giao

Xong cả hai phần, chờ duyệt. Đã đọc 11/11.

- **Phần 1.** `lib_shelf_list` trả `context_id`. «Trong» có đủ Truyện, Quyển thụt dưới Truyện đang chọn (`scopes.ts`). Xem nhanh đọc mốc khi chọn (`passages.ts`). Dòng khớp tên là khối riêng. Kẹt chỉ mục hỏi lại mỗi 5 giây.
- **Phần 2.** Dải mật độ dời sang `SearchDensity.svelte`; `QueryLine.svelte` cắt câu tìm dài, đủ câu ở chú giải. `App.svelte` ghi tên nơi mở Tìm kiếm lúc rời trang đó (`place-name.ts`). Phím mũi tên: `searchKeys`; bỏ qua khi giữ Shift, Alt, Ctrl.
- **Ca thử.** `search-story-scope.spec.js`, `search-lines-keys.spec.js` (cầu mẫu) và các ca `P-F43` ở `search-b29.spec.js` (bộ lệnh thật giả lập). Ca của Bảng ca đều đỏ trên mã cũ. Hồi quy: hàng 2b, 2c ở lõi; ca so khóa đoạn (`mau-tim/khoa_doan.json`, lõi và `passages.ts` chạy cùng tệp).
- **Ngoài Phạm vi sửa.** `ui/overlay/choice.ts`, `Dropdown.svelte` (`indented`, Dropdown chưa có cách thụt mục); `app/src/app/place-name.ts` (không chép thêm vào `App.svelte`); một ca ở `n5_search/tests/unicode.rs`, tệp mẫu và một dòng README ở `hop-dong/` để so với lõi.
- **Chỗ lệch bản sao.** B5 chỉ vẽ Quyển đang mở, nay có mọi Quyển của Truyện. Phím của bốn nút nằm trong tên nút («Đoạn khớp sau (→)») vì `Button` chưa có chỗ ghi phím riêng. Phần hình: `no-hinh/P-F43.md`.
- **Cách hiểu.** Chưa đọc được tên nơi đang viết thì nút ghi «← Trở lại vùng viết»; chưa biết tên trang đã mở thì «← Trở lại trang trước».

- **Sửa vòng 1 (đã lấy `main`).** Bốn cấp chảy nối nhau nên còn ba dòng ở 1.100 px; danh sách cao 130 px ở 1.100 × 500 (`main` 125, bản trước 106). Câu dài không còn đẩy trạng thái chỉ mục xuống dòng. Ý tưởng bỏ `?q=` sau khi đọc. `khoa_doan.json` thêm danh sách lồng nhau và trích dẫn. Ca `P-E70` ở 1.100 × 500 và bốn ca mới hay sửa đỏ trên bản trước, xanh sau khi sửa. Theo TL, ca `P-E70` nay đo ở 1.100 × 620, cỡ thấp nhất app cho phép (`nho_nhat_cao`); Xem nhanh vẫn tràn ở cỡ đó.

- **Lấy `main` lần hai (sau sửa vòng 1).** Chỉ xung đột ở tệp sinh `bridge/gen/commands.ts`, đã sinh lại; không đổi mã của phiếu. `VaultIdeas.svelte` (P-G02) và `App.svelte` (P-E87) git tự ghép, ca của cả hai bên đều xanh.
- **Câu dài đẩy dòng chỉ mục (CI đỏ, TL báo 22:57 UTC).** Mức trần 216 px của nút «Tìm không dấu…» phụ thuộc phông: với DejaVu Sans hàng vẫn tràn (252 so với 214). Nay hàng tính chỗ theo bề ngang cố định, nút giãn vào phần còn trống; chín phông đo tại máy đều giữ 214. Ca `row 13: a long query keeps…` thêm lượt chữ rộng hơn 0,4 px, đỏ trên bản trước.

**Câu hỏi cho TL**

Mở Tìm kiếm từ Thư viện sau khi đã viết Truyện A: đang chọn A và ghi «Truyện đang mở». Có giữ vậy không?

Tiêu hao: 4 phiên; phiên đầu vượt mốc 150k trước khi xong Phần 1.

**Đóng phiếu (TL, 1/1):** PR #1676 đã gộp vào `main` qua PR ghép #1819. Tìm kiếm chọn được Truyện, đọc đoạn trước và sau, có lối sang Ý tưởng. Ca hàng 9 sửa lúc ghép.
