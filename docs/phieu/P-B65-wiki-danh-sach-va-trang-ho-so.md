# P-B65 · Wiki: danh sách và trang hồ sơ

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện (nhóm Wiki)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** [P-B66](P-B66-wiki-tao-va-soan-ho-so.md), [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md) không chờ phiếu này

## Mục lục đọc

**6 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B65`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A9-Ho-so-Wiki.md` | dòng 19–58 | 19–58 | 308 |
| 3 | `docs/thiet-ke/van-ban/A9-Ho-so-Wiki.md` | 3 · Mục lớn theo loại hồ sơ | 77–92 | 597 |
| 4 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 68–99 | 68–99 | 194 |
| 5 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | 18 mục lưu trong tám nhóm khi đọc | 196–208 | 145 |
| 6 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | Ngân sách mật độ (đường cơ sở F4 17/12, khung 1440 × 900) | 176–184 | 136 |

## Mục tiêu

Vào Thư viện › Wiki, tác giả lọc loại Nhân vật, gõ «sau» thấy «Ông Sáu» và «Sáu lái đò», mở «Ông Sáu» đọc Tổng quan, Tính cách, Nguồn; nhóm chưa có gì không chiếm chỗ. Quay lại thì danh sách còn nguyên chữ lọc và chỗ cuộn.

## Phạm vi sửa

`app/src/lib/features/wiki-browse/` (mới), `app/tests/wiki-browse.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A9-Ho-so-Wiki.dc.html` (mục 1, 3, 5) và `docs/thiet-ke/bang/A23-Wiki-va-Menh-de.dc.html` (mục 3 và 5) và `docs/thiet-ke/bang/B1-Thu-vien.dc.html` (khuôn danh sách). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `wiki` (`library`); `wiki-profile` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `wiki_browse.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Danh sách:** tên, loại, tóm tắt, lần sửa; lọc theo loại (7 loại, dropdown) và ô tìm không phân biệt dấu trên tên và bí danh (`foldVi`); 24 hồ sơ một trang; nút «+ Tạo hồ sơ» gọi hàm truyền vào, phiếu này chưa mở màn tạo.
- **Trang hồ sơ** đọc theo tám nhóm của A23 mục 5; nhóm trống gom vào dòng «+ Thêm», nhóm không hợp loại hồ sơ thì ẩn. Thanh dính trên cùng chỉ có tên, loại và ⋯.
- **Để chỗ mà không vẽ:** thanh mốc, Góc nhìn, Ai biết gì và Tình trạng tại mốc cần mô-đun đợt 4. Khi chưa có thì hồ sơ hiện một giá trị mỗi trường, không có thanh mốc.
- Trích dẫn từ hồ sơ khác hiện một dòng, bấm mới mở.
- **Tình huống** (`?state=`): `first` (chưa có hồ sơ), `loading`, `read_only`, `busy`, `off` (Wiki tắt), `many` (300 hồ sơ), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; giá trị theo mốc.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; tìm «sau» và «Sáu» cho cùng kết quả.
- [ ] Hồ sơ đã gộp «Sáu lái đò» ghi rõ đã gộp vào «Ông Sáu» và dẫn tới hồ sơ giữ lại.
- [ ] Với 300 hồ sơ, gõ ô tìm không làm mất chữ đang ghép Telex.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: trang hồ sơ có không quá 70 điều khiển và 2.000 ký tự thấy được khi mở; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Tạo, sửa hồ sơ ([P-B66](P-B66-wiki-tao-va-soan-ho-so.md)); đổi tên, gộp ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md)); bố cục thẻ, màu thẻ; hồ sơ trong khung tài liệu; quan hệ. Nối lệnh thật (P-B47, dự kiến).

## Bàn giao
