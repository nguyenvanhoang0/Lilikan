# P-B83 · Bảng lệnh và Mở nhanh

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** vỏ app, Soạn thảo
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): danh mục gồm cả lệnh A24, kho chỉ đọc thì mờ thay vì ẩn.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B83`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 9–27 | 9–27 | 199 |
| 3 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | Danh mục lệnh | 158–175 | 379 |
| 4 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | Tình huống chung | 185–215 | 385 |
| 5 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | 9 · Bảng tương tác | 259–274 | 295 |
| 6 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 506–510 | 506–510 | 58 |

## Mục tiêu

Ctrl+P, dòng đầu là «Viết tiếp · Chương 12», Enter là về chỗ viết. Ctrl+P rồi gõ «12» ra Chương 12 đầu tiên. Ctrl+Shift+P, gõ «>bo cuc» ra các lệnh bố cục, có Hai cột. Gõ «@sau» ra hồ sơ Ông Sáu.

## Phạm vi sửa

`app/src/lib/features/command-palette/` (mới), `app/tests/command-palette.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html` (mục 1 và mục 6) và `docs/thiet-ke/bang/A11-Cac-dang-cua-so.dc.html` (mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `command-palette` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `command_palette.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Một khung** rộng 620 px cho cả Bảng lệnh (Ctrl+Shift+P) và Mở nhanh (Ctrl+P). Tiền tố `>` lệnh, `@` hồ sơ, `#` thẻ. Tiền tố gõ được ở cả hai lối; Mở nhanh không tiền tố thì chỉ tìm Chương và tài liệu.
- **Danh mục lệnh** ở `commands.ts` của thư mục: mã, khóa chữ, menu nguồn, phím, điều kiện. Gồm lệnh của các màn đã đăng ký ở `registry.ts` và lệnh bố cục của A24; lệnh A24 chưa có màn thì ghi chú `mẫu` trong mã, chọn thì báo ở màn mẫu, không gọi gì.
- **Tìm** không phân biệt dấu; Chương tìm theo số hoặc tên, khớp đúng số đứng đầu. Tối đa 8 kết quả một nhóm, còn thì ghi «Còn n kết quả, gõ thêm để lọc».
- **Mở nhanh:** ô trống thì dòng đầu là «Viết tiếp · …» (A1.2 #105), rồi các tài liệu gần đây.
- Phím chỉ gắn trong màn mẫu. Đóng thì focus và vùng chọn về đúng chỗ cũ.
- **Tình huống** (`?state=`): `first`, `loading`, `read_only` (lệnh ghi mờ, có lý do, Enter không chạy), `off` (lệnh của mô-đun tắt không hiện), `many` (500 Chương, 300 hồ sơ), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] Đang ghép Telex: Enter và mũi tên thuộc bộ gõ, danh sách không nhảy.
- [ ] Mũi tên xuống ở dòng cuối về dòng đầu; dòng đang chọn luôn trong tầm nhìn.
- [ ] 500 Chương và 300 hồ sơ: gõ liên tục không mất ký tự, danh sách luôn ứng với chữ cuối cùng.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: khung 620 px, không chạm mép ở 840 px; mỗi dòng ≥ 40 px; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lệnh thật của từng màn; gán phím ([P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md)); tìm toàn kho. Nối lệnh thật (phiếu nối dây, dự kiến).

## Bàn giao
