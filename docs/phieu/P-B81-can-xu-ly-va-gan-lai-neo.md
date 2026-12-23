# P-B81 · Cần xử lý và gắn lại đoạn

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện (lối Cần xử lý)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): bốn tình trạng, gồm Nguồn đã đổi.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B81`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 31–56 | 31–56 | 143 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 288–302 | 288–302 | 145 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Cần xử lý: nguồn và việc làm tiếp | 305–315 | 225 |
| 5 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 147–169 | 147–169 | 229 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Tình huống chung | 367–396 | 438 |

## Mục tiêu

Thanh trạng thái báo 3 việc. Tác giả mở Cần xử lý, chọn «Đoạn ở bến gió đã mất chỗ gắn», bấm Gắn lại: bên trái là đoạn cũ, bên phải là bản đang làm việc, chọn đoạn đúng rồi lưu. Việc xong tự rời danh sách. Bỏ qua một việc khác rồi Mở lại.

## Phạm vi sửa

`app/src/lib/features/review-queue/` (mới), `app/tests/review-queue.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 1 (Cần xử lý), 3 và 4) và `docs/thiet-ke/bang/A20-Luu-tru-xoa-khoi-phuc.dc.html` (mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `review-queue` (`story`); `review-source` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `review_queue.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Danh sách:** Việc, Nguồn, Tình trạng, một nút làm tiếp cho mỗi hàng; lọc theo Nguồn và Tình trạng; ⋯ có Bỏ qua, Đóng việc, Mở lại.
- **Bốn tình trạng** theo `review_queue.state`: Đang mở (`open`), Đã xong (`done`, từ «Đóng việc»), Đã bỏ qua (`dismissed`), Nguồn đã đổi (`stale`, do nguồn đặt, không có Mở lại). Lệnh thêm việc và Mở lại chưa có ở lõi, dùng dữ liệu mẫu.
- **Đủ sáu nguồn** của bảng nguồn, gồm «Xóa hồ sơ» và «Lưu trữ Quyển, xóa Chương, gộp hồ sơ». Nút làm tiếp gọi hàm truyền vào; đích chưa có màn thì mở một trang giữ chỗ nêu tên đích.
- **Vào Cần xử lý** (màn `review-source`): bấm lần đầu thêm việc, sau đó thành «Mở việc»; không tạo việc trùng.
- **Gắn lại:** cửa sổ 760 px hai khung; không tự chọn đoạn gần nhất. Đoạn đổi trước khi lưu thì báo, bỏ chọn, không ghi (`?case=stale`).
- Việc chỉ xong khi nguồn hoặc tác giả xác nhận.
- **Tình huống** (`?state=`): `first`, `loading`, `read_only`, `busy`, `locked`, `off` (nguồn đang tắt thì giữ việc, nêu số bị ẩn), `many`, `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; tự gắn lại theo gợi ý.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] Vào Cần xử lý hai lần cho một phát hiện: số việc chỉ tăng một.
- [ ] Việc «Nguồn đã đổi»: lọc ra được, ⋯ không có Mở lại.
- [ ] Mở việc, quay lại: đúng trang, lọc, hàng.
- [ ] Đóng việc rồi Hoàn tác: hàng về chỗ cũ, số ở đầu trang khớp.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: cửa sổ gắn lại 760 px, hai khung cuộn riêng; ở 1.100 px bảng không mất cột nút; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Mục trong thanh trạng thái ([P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md)); Điền giờ cho cảnh; các màn đích. Nối lệnh thật (phiếu nối dây, dự kiến; hàng việc do N2 ghi).

## Bàn giao
