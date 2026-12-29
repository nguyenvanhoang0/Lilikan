# P-E24 · Màn Wiki × Timeline: dữ kiện của hồ sơ theo từng Chương

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** tab Wiki × Timeline; phiếu nối lệnh 9-7 về sau.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1046](https://github.com/nguyenvanhoang0/Lilikan/pull/1046). Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phần hình của hàng 9-7, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), tách khỏi phần lệnh vì phần lệnh còn chờ [P-M85](P-M85-codec-goi-du-kien-theo-moc.md). Vòng 2 [#1055](https://github.com/nguyenvanhoang0/Lilikan/pull/1055).

- **Làn** B · **Bước** Đợt 4 (9) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1055 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-D07](P-D07-du-lieu-mau-dot-4.md), [P-M59](P-M59-hop-dong-doc-moc-v1.md) đã gộp); **Mở khóa** 9-7 (lệnh và nối màn, dự kiến)

## Mục lục đọc

**13 mục · khoảng 7.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E24`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 151–175 | 151–175 | 197 |
| 3 | `docs/thiet-ke/van-ban/A5-Wiki-x-Timeline.md` | dòng 50–140 | 50–140 | 1.907 |
| 4 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 461–465 | 461–465 | 1.296 |
| 5 | `crates/lilikan-core/src/contracts/facts.rs` | dòng 1–120 | 1–120 | 544 |
| 6 | `docs/phat-trien/hop-dong/doc/moc.v1.toml` | dòng 1–40 | 1–40 | 559 |
| 7 | `docs/phieu/P-D07-du-lieu-mau-dot-4.md` | dòng 29–52 | 29–52 | 594 |
| 8 | `docs/phieu/P-M63-giu-ban-ghi-da-go.md` | dòng 38–40 | 38–40 | 147 |
| 9 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 351–362 | 351–362 | 39 |
| 10 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 663–690 | 663–690 | 601 |
| 11 | `docs/thiet-ke/bang/A5-Wiki-x-Timeline.dc.html` | dòng 923–987 | 923–987 | 186 |
| 12 | `docs/thiet-ke/bang/A5-Wiki-x-Timeline.dc.html` | dòng 1101–1136 | 1101–1136 | 527 |
| 13 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | dòng 32–39 | 32–39 | 676 |

## Mục tiêu

Mở Wiki × Timeline của «Mùa gió chướng», tác giả thấy Ông Sáu, Hạnh, Đèn bão theo từng Chương. Nghề của Ông Sáu đổi ở Chương «Cầu Bến Gió»; nơi ở của Hạnh từ Chương đó là «Chưa xác định»; người giữ Đèn bão hiện «Cần đối chiếu» với cả hai bản ghi. Sửa một bản ghi. Gỡ «lái đò»: Chương «Cầu Bến Gió» thành ô trống, không hiện nghề cũ; Hoàn tác thì có lại.

## Phạm vi sửa

`app/src/lib/features/facts-timeline/` (mới), `app/tests/facts-timeline.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

**A25 mục 4 cho khung trang** (`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` dòng 461–465: đầu trang, dòng đọc giao điểm, khung Tại mốc, hộp sửa). **A5 cho lưới** (`docs/thiet-ke/bang/A5-Wiki-x-Timeline.dc.html` dòng 923–987, 1112–1130: hàng trường, băng giá trị, chú giải). Lưới của A25 là chấm ● Có mặt, ○ Được nhắc: không vẽ, vì dữ kiện theo mốc không có dữ liệu đó. A5 rộng hơn phần lõi có: chỉ vẽ trục Được kể, lớp Trạng thái, góc nhìn Sự thật. Không vẽ trục Xảy ra, lớp Quan hệ và Người biết, góc nhìn Độc giả, POV, nhân vật, thử dời sự kiện; ghi vào «Chỗ lệch bản sao».

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `facts-timeline` (`tab`), nhận `?profile=<id>`, `?chapter=<id>` để mở đúng giao điểm. Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `facts_timeline.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, khai kiểu tại chỗ theo hình của `moc.v1` vì chưa có kiểu sinh từ lõi. `sample.ts` thêm một bản ghi mất Chương làm mốc ở hàng Hạnh › Nghề và một bản ghi biên chưa rõ ở hàng Ông Sáu › Đang ở; không đặt vào ba hàng của P-D07, kẻo hỏng ca ở Mục tiêu. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Lưới:** cột là Chương theo thứ tự kể, gom theo Quyển; Chương không thuộc Quyển là nhóm cột riêng, đứng đúng chỗ, nhãn «Chương ngoài Quyển»; mỗi hồ sơ một hàng đầu và các hàng trường có bản ghi. Các cột liền nhau cùng giá trị gộp thành một băng. Hàng đầu và cột tên giữ khi cuộn; lưới cuộn hai chiều trong khung.
- **Bốn cách hiện**, khác nhau bằng chữ hoặc nét chứ không chỉ màu: có giá trị; «Chưa xác định» (tác giả chưa quyết; do mất Chương làm biên, `boundary_missing`, thì ghi «Chưa xác định · mất Chương làm mốc» kèm lối Sửa bản ghi, và `sample.ts` có một bản ghi như vậy); ô trống (chưa có bản ghi); «Cần đối chiếu» (nhiều giá trị chồng nhau). Còn tiếp diễn thì có ▸ ở cột cuối; biên chưa rõ thì ghi «Chưa xác định · biên chưa rõ».
- **Chọn:** bấm tên hồ sơ giữ Chương, bấm số Chương giữ hồ sơ; dòng đọc giao điểm nói bằng câu. Bàn phím đi bốn chiều, Enter là «Xem tại mốc».
- **Khung Tại mốc:** giá trị, khoảng hiệu lực, căn cứ, biến chuyển trước và sau; «Cần đối chiếu» liệt kê đủ các bản ghi.
- **Ghi từ Chương này**, **Sửa bản ghi…** (Giá trị, Hiệu lực từ và đến; Căn cứ chỉ đọc «Tác giả xác lập»), **Gỡ bản ghi**. `sample.ts` khai ba trường «Nghề», «Đang ở», «Người giữ», kiểu chữ; ô Giá trị là ô nhập chữ, kèm ô chọn «Chưa xác định» (tác giả chưa quyết). Bộ chọn theo kiểu để [P-E44](P-E44-noi-wiki-x-timeline.md) làm khi có từ điển thật. Hộp ghi có dòng «Thuộc tính» (ba trường, nút đoạn), chọn sẵn trường của băng đang chọn; hộp sửa chỉ đọc trường đó. Hồ sơ chọn bằng `Picker`; Chương chọn bằng `Dropdown`, theo thứ tự kể (`Picker` tự xếp theo chữ nên «Chương 10» đứng trước «Chương 2»). Gỡ không kéo dài bản ghi trước ([P-M63](P-M63-giu-ban-ghi-da-go.md) Bất biến 3, thắng A25): không còn bản ghi nào phủ thì nói «Từ Chương này chưa có giá trị», còn bản ghi khác thì nêu giá trị đó. Mỗi lượt có Hoàn tác.
- **Dựng băng trong bản mẫu:** một hàm nhỏ ở `sample.ts` dựng lại băng và kết quả tại mốc từ danh sách bản ghi, biên chỉ theo Chương, theo đúng Bất biến 1–8 của [P-M47](P-M47-trang-thai-theo-moc.md) và Bất biến 3 của P-M63. Sửa và hoàn tác theo Bất biến 1, 3 của [P-K06](P-K06-sua-va-hoan-tac-du-kien-theo-moc.md): sửa chỉ đổi một bản ghi, chồng lên thì Cần đối chiếu; cuối không sau đầu thì báo dưới ô, không lưu. Nhờ vậy ghi, sửa hiệu lực được ở mọi Chương. Có ca khóa kết quả trên các bản ghi mẫu. P-E44 bỏ hàm này khi có `moc_grid_get`; thành phần màn không được gọi nó trực tiếp.
- **Lọc hồ sơ:** chọn nhiều bằng `Picker`; mặc định các hồ sơ có bản ghi.
- **Tình huống** (`?state=`): `first` (chưa bản ghi nào), `loading`, `no_match`, `read_only`, `off` (Timeline tắt; thêm `?case=facts` là dữ kiện theo mốc tắt), `many` (100 hồ sơ, 300 Chương).
- **Câu của tình huống:** `first`: «Chưa có dữ kiện nào theo Chương. Chọn một hồ sơ và một Chương để ghi bản ghi đầu tiên.» `no_match`: «Các hồ sơ đang chọn chưa có bản ghi nào.» Timeline tắt: «Tra tại mốc cần Timeline. Dữ kiện đã ghi vẫn được giữ.» Dữ kiện theo mốc tắt: «Dữ kiện theo mốc đang tắt ở Truyện này. Dữ kiện đã ghi vẫn được giữ.»

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast` (`toast.ts`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Bộ chọn có ô lọc, nhóm, chọn nhiều: `app/src/lib/ui/overlay/Picker.svelte`; giữ thứ tự: `Dropdown.svelte`. Dữ liệu mẫu đợt 4: [P-D07](P-D07-du-lieu-mau-dot-4.md) (đã gộp #986).

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; bản ghi neo theo cảnh hoặc giờ thế giới.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [x] Sáu bản ghi của P-D07 hiện đúng băng; bốn cách hiện phân biệt được khi bỏ màu.
- [x] `many`: số ô có trong trang không quá phần đang thấy cộng một màn đệm mỗi chiều; đi bằng mũi tên sang ô chưa vẽ không mất focus.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [x] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1140 đã duyệt Đạt).
  Bàn giao đã có «Chỗ lệch bản sao». Ảnh đã chụp và xem ở hai chủ đề, nhưng phiên này chỉ có REST nên không đính tệp ảnh vào PR được.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1140 đã duyệt Đạt.
  Các lệnh ở máy đạt; CI xem trên PR.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Lệnh thật; các phần của A5 nêu ở Thiết kế; sửa hồ sơ Wiki.

## Bàn giao

- **Đã đọc:** 13/13. Đọc thêm `m07_facts/mod.rs` (`coverage_at`, `StateAt::pick`), `storage.rs` (`record_from`): mẫu phải cho cùng kết quả với lõi ở biên mất và nhiều bản ghi cùng đầu. P-K06 Bất biến 1–6.
- **Đã xong:** tab `facts-timeline`, xem ở `#/p/facts-timeline`. Hàm dựng băng nằm ở `sample-bands.ts`, tách khỏi `sample.ts` để `node --test` chạy được; P-E44 bỏ cả hai.
- **Kiểm:** 8 ca Node, 16 ca Playwright. Cài 8 lỗi vào hàm dựng băng, lỗi nào cũng bị bắt. Chromium 1243 có sẵn trên máy, không phải bản 1255 của gói; CI chạy đúng bản.
- **Ngoài Phạm vi sửa:** `app/tests/studio-tabs.spec.js`, năm chỗ tìm mục menu «Timeline» đổi sang khớp đúng cả tên, vì tab «Wiki × Timeline» mới cũng chứa chữ đó.
- **Còn mở:** P-E44 nối lệnh. Ảnh chụp chưa đính được vào PR. Người kiểm xem hình trên Windows.
- **Tiêu hao:** 1 phiên, vượt mốc 150k token (không đo được số chính xác).

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Ô lưới A25 | chấm ● Có mặt, ○ Được nhắc | băng giá trị A5 | phiếu chốt |
| Trục Xảy ra; lớp Quan hệ, Người biết; góc nhìn; hàng Sự kiện; thử dời | có ở A5 | không vẽ | phiếu chốt |
| Biểu tượng loại hồ sơ, gập nhóm | A5 có | tên loại bằng chữ, không gập | chưa có bộ biểu tượng dùng chung |
| Khung Tại mốc | A25 đóng khi đổi ô | giữ mở, đổi theo ô, có nút Đóng | để dùng được «Biến chuyển trước/sau» của A5 |
| Hiệu lực ở hộp sửa | chữ cố định | hai dropdown | phiếu chốt |
| Lọc hồ sơ | A25 không có | `Picker` trên lưới | phiếu chốt |
| Thanh dưới cửa sổ | «Mọi thay đổi đã lưu», số hồ sơ | không vẽ | thuộc khung Soạn thảo |

**Câu hỏi cho TL**

1. Biên cuối không thuộc khoảng, nên hộp ghi «Hiệu lực đến: Trước Chương N» và khung ghi «đến trước Chương N». Giữ cách nói này?
2. Đã có nhiều bản ghi bắt đầu ở cùng Chương thì «Ghi từ Chương này» báo dưới ô và không ghi, như `record_from` của lõi. Câu báo do người làm đặt.

**Đóng phiếu (TL, 29/12):** PR #1140 đã gộp vào `main` qua PR ghép #1177. TL trả lời: giữ «Trước Chương N», và báo dưới ô khi đã có bản ghi cùng Chương.
