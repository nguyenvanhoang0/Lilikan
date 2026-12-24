# P-B83 · Bảng lệnh và Mở nhanh

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** vỏ app, Soạn thảo
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): danh mục gồm cả lệnh A24, kho chỉ đọc thì mờ thay vì ẩn. Sửa 23/12 (TL) theo mô phỏng #662, chủ dự án đồng ý 14:01: năm bố cục của L3, khớp theo menu nguồn, cách xếp số Chương, 14 Chương mẫu, câu từng tình huống.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #662 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B83`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 9–27 | 9–27 | 199 |
| 3 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | Danh mục lệnh | 158–175 | 379 |
| 4 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | Tình huống chung | 185–215 | 385 |
| 5 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | 9 · Bảng tương tác | 259–274 | 295 |
| 6 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 506–510 | 506–510 | 58 |
| 7 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 82–90 | 82–90 | 180 |
| 8 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 115–115 | 115–115 | 62 |
| 9 | `app/src/lib/ui/overlay/keyboard.ts` | dòng 1–57 | 1–57 | 355 |

## Mục tiêu

Ctrl+P, dòng đầu là «Viết tiếp · Chương 12», Enter là về chỗ viết. Ctrl+P rồi gõ «12» ra Chương 12 đầu tiên. Ctrl+Shift+P, gõ «>bo cuc» ra các lệnh bố cục, có Hai cột. Gõ «@sau» ra hồ sơ Ông Sáu.

## Phạm vi sửa

`app/src/lib/features/command-palette/` (mới), `app/tests/command-palette.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html` (mục 1 và mục 6) và `docs/thiet-ke/bang/A11-Cac-dang-cua-so.dc.html` (mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Khối và hành vi của bản thử A24 ở dòng 256–270, 482–511.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `command-palette` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `command_palette.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Dựng 14 Chương theo bản thử A24; Chương 12 là «Cầu Bến Gió», dùng lại `chapter_id`, `doc_id` thật (bộ mẫu chung chỉ có hai Chương). Hồ sơ đã gộp thì bỏ; thẻ theo bản thử, số hồ sơ tự đếm. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Một khung** rộng 620 px (theo A24; A11 ghi 640), canh giữa vùng giữa chứ không theo cửa sổ, cho cả Bảng lệnh (Ctrl+Shift+P) và Mở nhanh (Ctrl+P). Tiền tố `>` lệnh, `@` hồ sơ, `#` thẻ. Tiền tố gõ được ở cả hai lối; Mở nhanh không tiền tố thì chỉ tìm Chương và tài liệu.
- **Danh mục lệnh** ở `commands.ts` của thư mục: mã, khóa chữ, menu nguồn, phím, điều kiện. Gồm: danh mục lệnh của A24; năm bố cục của L3 §7 (Một khung, Hai cột, Ba cột, Một lớn hai chồng, Hai trên một dưới) và «Bố cục kế tiếp»; mỗi màn đã đăng ký một lệnh «Mở <tên màn>», lấy qua props, trừ `command-palette`, các màn `demo-` và màn `page` cần tham số. Lệnh chưa có màn thì ghi chú `mẫu` trong mã. Mỗi lệnh có `writes` (đúng cho Định dạng, Kiểu đoạn, Chèn, Hoàn tác, Làm lại, Cắt, thêm hay gắn cảnh, tạo hồ sơ, đổi tên, tạo phiên bản) và `feature` theo `[feature]` của `danh_muc_ma.toml`.
- **Enter:** kết quả gọi `onopen(item)`, lệnh gọi `onrun(command)` qua props. Màn mẫu đóng khung, báo bằng `showToast` theo câu của bản thử và trả focus về trang giấy.
- **Tìm** không phân biệt dấu; lệnh khớp theo **tên hoặc menu nguồn** («>bo cuc» ra cả «Hai cột» thuộc menu Bố cục tab). Chương tìm theo số hoặc tên: gõ «12» thì Chương 12 đứng đầu, rồi 120, 121…, rồi Chương khớp tên; 112 và 212 không hiện. Xếp theo số Chương, không theo chữ. Tối đa 8 kết quả một nhóm, còn thì ghi «Còn n kết quả, gõ thêm để lọc».
- **Mở nhanh:** ô trống thì dòng đầu là «Viết tiếp · …» (A1.2 #105), rồi tối đa 8 tài liệu gần đây dựng ở `sample.ts`. Bảng lệnh khi ô trống có nhóm «Gần đây» như bản thử.
- Phím chỉ gắn trong màn mẫu. Đóng thì focus và vùng chọn về đúng chỗ cũ.
- **Tình huống** (`?state=`): `first`, `loading`, `read_only` (lệnh ghi mờ, có lý do, Enter không chạy), `off` (tắt `tl.lin`: lệnh của Timeline không hiện), `many` (500 Chương, 300 hồ sơ), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`: câu của `ViewStateNotice`, mỗi lệnh mờ có lý do ngắn ở khóa `command_palette.*`. `loading`: `LoadingState`. `first`: không có dòng Viết tiếp, hiện «Chưa có Chương nào để mở.» `off`: chỉ ẩn lệnh, không có câu. `no_match`: «Không có kết quả khớp. Thử sửa chữ tìm.»

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] «>chen» ra cả nhóm Chèn; Ctrl+P rồi gõ «>tập» vẫn ra nhóm Lệnh. Ở trang khác (`#/library`), Ctrl+P không mở khung này.
- [x] Đang ghép Telex: Enter và mũi tên thuộc bộ gõ, danh sách không nhảy.
- [x] Mũi tên xuống ở dòng cuối về dòng đầu; dòng đang chọn luôn trong tầm nhìn.
- [x] 500 Chương và 300 hồ sơ: gõ liên tục không mất ký tự, danh sách luôn ứng với chữ cuối cùng.
- [x] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: khung 620 px; ở cửa sổ 840 px mỗi bên cách mép vùng giữa ít nhất 16 px; mỗi dòng ≥ 40 px (bản sao 38 px, ghi Chỗ lệch); không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #718, duyệt vòng 2 Đạt, CI xanh, gộp `7f2e7e3` 24/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lệnh thật của từng màn; gán phím ([P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md)); tìm toàn kho. Nối lệnh thật (phiếu nối dây, dự kiến).

## Bàn giao

- **Đã đọc:** 9/9, cộng phần HTML, CSS và bản thử của A24 mục 1 (dòng 105–270, 441, 475–503), A11 `.wn-cmd`, `[feature]` của danh mục mã, mô phỏng #662. Mở mã `lib/shell/` và `Dialog` để lấy chữ ký và cách trả focus.
- **Đã xong:** `#/p/command-palette` trên dữ liệu mẫu, theo canvas `1798042426-8033`: Ctrl+P, Ctrl+Shift+P, ba tiền tố, sáu tình huống. Ảnh ở `app/screenshots/P-B83/`.
- **Kiểm:** `app/tests/command-palette.spec.js` 25 ca (23 ca lúc nộp vòng 1, 2 ca thêm ở lượt sửa). Ở vòng 1, 22 ca đỏ khi chưa đăng ký màn (ca «phím không chạy ở `#/library`» là hồi quy). `palette.test.js` 9 ca. Kết quả bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Sửa vòng 1** (lượt duyệt 24/12 06:44): bôi ngược rồi mở và đóng khung thì chiều bôi giữ nguyên (`selection.ts`); nền mờ 18 % như canvas; hai chỗ lệch hình còn lại ghi lý do ở bảng dưới; bỏ lệnh «Mở Hồ sơ đang dùng» vì màn cần tham số `id`. Trên mã `593d5a0`, ca «a backward selection keeps its direction» và ca danh mục lệnh đỏ; ca bôi xuôi là hồi quy.
- **Còn mở:** nối lệnh thật (phiếu nối dây, dự kiến): thay `sample.ts`, gắn hai phím vào Soạn thảo, giữ props của `CommandPalette.svelte`.
- **Câu mới cần TL xem:** «Kho chỉ đọc» (lý do ở lệnh mờ), «Các màn» (menu nguồn của lệnh «Mở <tên màn>»).
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Vị trí khung | Canh theo cả vùng app, cách đỉnh 70 px | Canh theo vùng giữa, 72 px | Hợp đồng; token gần nhất |
| Kích thước | Dòng 38 px; đệm 10, 14 px; chữ 11,5, 13,5 px; A11 rộng 640 px | 40 px; 8, 12, 16 px; 12, 14 px; 620 px | Nghiệm thu, token, Hợp đồng |
| Số dòng mỗi nhóm | 10, 6, 4 hoặc 3 tùy nhóm; một dòng «Còn n…» ở cuối | 8, dòng «Còn n…» dưới từng nhóm | Hợp đồng |
| Nhóm «Chương» của Bảng lệnh | Chỉ có Chương | «Chương và tài liệu» | Phạm vi ghi «Tất cả»; mục tiêu A24 |
| Mở nhanh khi trống | Chỉ có Viết tiếp | Thêm nhóm «Gần đây» | Hợp đồng |
| Lệnh «Chèn bảng» | Bản thử «Chèn bảng», bảng danh mục «Bảng» | «Bảng», menu nguồn «Chèn» | Theo bảng danh mục |
| Biểu tượng lệnh ở «Gần đây» | Bút và lớp | Biểu tượng lệnh chung | Một lệnh một biểu tượng |
| Viền khung | `--ctl`, đậm hơn đường kẻ | `--color-line` | Chưa có token cho `--ctl`; các khung nổi khác cũng dùng `--color-line` |
| Phím tắt ở cuối dòng | Chữ đơn cách 10,5 px, viền `--ctl` | Chữ giao diện 12 px, viền `--color-line` | Chưa có token chữ đơn cách; 12 px là token gần nhất |
| Tab, thanh trạng thái | Có quanh trang viết | Không vẽ | Thuộc P-B63, P-B76 |

**Câu hỏi cho TL**

1. Sổ đăng ký chưa ghi màn nào cần tham số. Hiện `CommandPaletteSample.svelte` tự loại `wiki-profile` và `wiki-usage`. Có thêm trường này vào `FeatureView` không? **TL trả lời 24/12 (chủ dự án đồng ý 13:50):** có, trường `needsParams`, làm ở [P-B94](P-B94-menu-hop-thoai-va-lenh-can-hai-tinh-nang.md).
2. «Liên kết», «Đậm», «Nghiêng» không có tên trong danh sách `writes` của phiếu; đã xếp là lệnh ghi vì đổi bản văn. «Đổi tên tab» cũng vậy, vì phiếu ghi «đổi tên». «Ngôn ngữ» để là lệnh đọc. Đúng ý không? **TL trả lời 24/12 (chủ dự án đồng ý 13:50):** đúng, giữ cách xếp này.
3. «Wiki × Timeline» cần hai tính năng nhưng mỗi lệnh chỉ có một `feature`. Đã gắn `tl.lin`: tắt riêng Wiki thì lệnh vẫn hiện. Giữ vậy không? **TL trả lời 24/12 (chủ dự án đồng ý 13:50):** không, tắt một trong hai thì ẩn; làm ở [P-B94](P-B94-menu-hop-thoai-va-lenh-can-hai-tinh-nang.md).
