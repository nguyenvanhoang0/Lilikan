# P-B65 · Wiki: danh sách và trang hồ sơ

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện (nhóm Wiki)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 theo mô phỏng [#613](https://github.com/nguyenvanhoang0/Lilikan/pull/613) và báo cáo định kì 23/12 07:30 (chủ dự án đồng ý 08:51).

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #613 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** [P-B66](P-B66-wiki-tao-va-soan-ho-so.md), [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md) không chờ phiếu này

## Mục lục đọc

**10 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B65`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A9-Ho-so-Wiki.md` | dòng 19–58 | 19–58 | 308 |
| 3 | `docs/thiet-ke/van-ban/A9-Ho-so-Wiki.md` | 3 · Mục lớn theo loại hồ sơ | 77–92 | 597 |
| 4 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 68–99 | 68–99 | 194 |
| 5 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | 18 mục lưu trong tám nhóm khi đọc | 196–208 | 145 |
| 6 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | Ngân sách mật độ (đường cơ sở F4 17/12, khung 1440 × 900) | 176–184 | 136 |
| 7 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | Tình huống chung | 209–239 | 410 |
| 8 | `docs/thiet-ke/van-ban/A9-Ho-so-Wiki.md` | 5 · Quy tắc của trang hồ sơ | 106–130 | 383 |
| 9 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 135–165 | 135–165 | 317 |
| 10 | `app/src/lib/samples/workspace.json` | dòng 1077–1195 | 1077–1195 | 258 |

## Mục tiêu

Mở `#/p/wiki` (màn mẫu; app thật chưa có lối vào), tác giả lọc loại Nhân vật, gõ «sau» thấy một hàng «Ông Sáu», ghi tên khớp «Sáu lái đò (đã gộp)», mở «Ông Sáu» đọc Tổng quan, Tính cách, Nguồn; nhóm chưa có gì không chiếm chỗ. Quay lại thì danh sách còn nguyên chữ lọc và chỗ cuộn.

## Phạm vi sửa

`app/src/lib/features/wiki-browse/` (mới), `app/tests/wiki-browse.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A9-Ho-so-Wiki.dc.html` (mục 1, 3, 5) và `docs/thiet-ke/bang/A23-Wiki-va-Menh-de.dc.html` (mục 3 và 5) và `docs/thiet-ke/bang/B1-Thu-vien.dc.html` (khuôn danh sách). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `wiki` (`library`); `wiki-profile` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `wiki_browse.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Phạm vi danh sách:** hồ sơ của mọi Truyện và Dùng chung (16 §3). Mỗi hàng có nhãn nguồn: tên Truyện hoặc «Dùng chung». Dropdown **Nguồn**: Mọi nguồn, Riêng, Dùng chung. Trong mẫu, Hạnh, Ông Sáu, Bến Gió thuộc «Mùa gió chướng»; Đèn bão, Gió chướng là Dùng chung.
- **Danh sách:** tên, loại, nguồn, tóm tắt, lần sửa, xếp theo tên bằng `Intl.Collator("vi")`; ô tìm không phân biệt dấu trên tên và bí danh (`foldVi`); cỡ trang theo mặc định `lib.page_size` của danh mục (24). Lọc loại là dropdown lấy các loại có trong danh mục loại của phạm vi: bảy loại dựng sẵn, cộng loại tự đặt, bỏ loại đã ẩn; hồ sơ nhiều loại khớp với mỗi loại của nó. Mẫu có một loại tự đặt. Nút «+ Tạo hồ sơ» gọi hàm truyền vào, phiếu này chưa mở màn tạo.
- **Hồ sơ đã gộp** không thành hàng riêng. Tên của nó là tên phụ để tìm hồ sơ giữ lại. Mở thẳng địa chỉ của nó thì hiện «Đã gộp vào Ông Sáu» và nút dẫn tới hồ sơ giữ lại.
- **Trang hồ sơ** (`#/p/wiki-profile?id=…`) đọc theo tám nhóm ở A23 «18 mục lưu trong tám nhóm khi đọc»; nhóm trống gom vào dòng «+ Thêm». Nhóm hợp loại khi có ít nhất một mục lưu mà `ap_dung` trong `danh_muc_ma.toml` có loại của hồ sơ; không hợp thì ẩn. Chỗ này khác ma trận ●/○ của A9 §3, ghi vào Chỗ lệch bản sao. `id` thiếu hoặc lạ: câu không tìm thấy và nút Quay lại. Thanh dính trên cùng chỉ có tên, loại và ⋯.
- **Lệnh ghi chỉ gọi hàm truyền vào:** ⋯ có «Sửa», «Đổi tên…», «Gộp với hồ sơ khác…», «Lưu trữ…»; «+ Thêm» gọi hàm kèm mã nhóm. Ở mẫu các hàm này chưa làm gì.
- **Để chỗ mà không vẽ:** thanh mốc và Góc nhìn (đợt 4). Nhóm **Tình trạng tại mốc vẫn vẽ**, một giá trị mỗi trường (Tình trạng, Tập tính và môi trường, Vị trí và địa lý). Ai biết gì ẩn vì `moc.know` tắt. Quan hệ chỉ hiện trường có trong mẫu, không có lệnh sửa.
- **Giữ chỗ khi Quay lại:** chữ lọc, trang và chỗ cuộn giữ ở trạng thái cấp mô-đun của thư mục này trong một lần mở app; cuộn theo khoảng cách của hàng vừa mở, như `ShelfReturn` của Kệ. Không đổi Hợp đồng của vỏ.
- Trích dẫn từ hồ sơ khác hiện một dòng, bấm mới mở.
- **Tình huống** (`?state=`): `first` (chưa có hồ sơ), `loading`, `read_only`, `busy`, `off` (Wiki tắt), `many` (300 hồ sơ), `no_match`. `read_only`, `busy` dùng câu có sẵn của `ViewStateNotice`; `no_match`: «Không có hồ sơ khớp.» kèm «+ Tạo hồ sơ»; `loading`: «Đang đọc hồ sơ…». `first`, `off` chưa có câu ở bản sao: người làm viết, ghi ở Bàn giao để TL xem.
- **Kiểu dữ liệu còn thiếu ở lõi**, thêm trong `sample.ts`: `WikiProfileListItem` chưa có tóm tắt, lần sửa, nguồn, dấu gộp; `WikiProfileGetRes` chưa có mục, trường, chuyển hướng. Liệt kê ở Bàn giao cho P-B47.

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; giá trị theo mốc.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; tìm «sau» và «Sáu» cho cùng kết quả.
- [x] Mở thẳng địa chỉ của «Sáu lái đò»: ghi rõ đã gộp vào «Ông Sáu» và dẫn tới hồ sơ giữ lại. Địa chỉ lạ: câu không tìm thấy.
- [x] Lọc Nguồn: Riêng, Dùng chung cho đúng hồ sơ; lọc theo loại tự đặt ra đúng hồ sơ mang loại đó.
- [x] Hồ sơ Địa điểm hiện «Vị trí và địa lý» trong nhóm Tình trạng tại mốc.
- [x] Với 300 hồ sơ, gõ ô tìm không làm mất chữ đang ghép Telex.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu ở Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học, đếm trong `[data-feature-frame]` ở cửa sổ 1.440 × 900: trang hồ sơ có không quá 70 điều khiển và 2.000 ký tự thấy được khi mở; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter trong ô tìm khi đang ghép Telex không mở hồ sơ.
- [x] Ảnh chụp chủ đề Theo hệ thống ở chế độ sáng (`sys`) và Tối (`dark`) đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #624, duyệt Đạt vòng 1, CI xanh, gộp `fbc50fa` 23/12)
- [ ] **Người kiểm:** xem hình trên Windows. (chờ người kiểm)

## Không làm

Tạo, sửa hồ sơ ([P-B66](P-B66-wiki-tao-va-soan-ho-so.md)); đổi tên, gộp ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md)); bố cục thẻ, màu thẻ; hồ sơ trong khung tài liệu; quan hệ. Nối lệnh thật (P-B47, dự kiến).

## Bàn giao

- **Đã đọc:** 10/10, cộng phần chữ và CSS của ba bảng bản sao (A9, A23, B1 theo canvas `1797934975-45c6`), hợp đồng thành phần UI, `LibraryPage.svelte` (cách `ShelfReturn` đặt lại chỗ cuộn), `App.svelte` (đường quay lại).
- **Đã xong:** `#/p/wiki` và `#/p/wiki-profile` trên dữ liệu mẫu, đủ các tình huống. Ảnh ở `app/screenshots/P-B65/`.
- **Kiểm:** `app/tests/wiki-browse.spec.js` 18 ca, đỏ hết khi chưa có màn. Kết quả bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Câu mới cần TL xem:** `first` «Chưa có hồ sơ nào.»; `off` «Wiki đang tắt.»; địa chỉ lạ «Không tìm thấy hồ sơ này.»; kèm một dòng giải thích mỗi câu, ở `vi.json` của thư mục.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Hàng hồ sơ | B1 chỉ có hàng bản thảo, bốn cột | Khuôn `sh-row`, thêm cột Nguồn và dòng «Tên khớp» | B1 không vẽ danh sách Wiki; phiếu đòi nguồn và tên khớp |
| Bố cục hồ sơ | A9 có cột «Mục lớn» và lưới thẻ | Một cột thẻ mục như A23 §3, hàng trường của A9 | A23 mới hơn; thanh dính chỉ có tên, loại, ⋯ |
| Nhóm hợp loại | Ma trận ●/○ của A9 §3 | Theo `ap_dung` | Hợp đồng |
| Thanh mốc, Góc nhìn, Gõ nhanh, Tùy chọn, ★ | Có | Không vẽ | Đợt 4 hoặc ngoài phiếu |

**Kiểu lõi còn thiếu (cho P-B47):** `WikiProfileListItem` thiếu tóm tắt, lần sửa, nguồn, tên khác kèm dấu đã gộp; `WikiProfileGetRes` thiếu mục, trường, trích dẫn, chuyển hướng; chưa có kiểu cho danh mục loại và danh mục mục lưu.

**Câu hỏi cho TL:** đã trả lời trên PR 23/12 10:06, giữ cả ba cách như mã. Ba mục Nên sửa của vòng 1 (ca Enter khi không ghép chữ, focus khi mở hồ sơ, dấu «» ở khối trích dẫn) để phiếu dọn dẹp.

1. Enter trong ô tìm khi không ghép chữ: phiếu chưa nói. Đã chọn không làm gì. Vì vậy ca «Enter khi đang ghép không mở hồ sơ» đúng sẵn, chỉ là ca giữ chỗ.
2. Nhóm Quan hệ trống: phiếu ghi nhóm trống gom vào «+ Thêm», nhưng cũng ghi Quan hệ không có lệnh sửa. Đã chọn không mời thêm Quan hệ.
3. Mã nhóm gửi cho «+ Thêm»: danh mục chưa có mã nhóm. Đã dùng mã mục lưu đầu tiên của nhóm (ví dụ `status`).
