# P-B79 · Dời, gom Chương và thứ tự kể

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Quyển, trang Truyện
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): nhãn Chương cần bản đã lưu.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B79`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 9–58 | 9–58 | 288 |
| 3 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 67–101 | 67–101 | 241 |
| 4 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Tình huống chung | 174–203 | 355 |
| 5 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | 6 · Nguyên tắc | 204–213 | 198 |
| 6 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | 8 · Bảng tương tác | 240–253 | 255 |

## Mục tiêu

Ở trang Quyển 2, tác giả dời Chương 12 sang Quyển 1, sau Chương 3: bước xem trước ghi «Chương 12 → 4» và các Chương khác đổi số; bấm Dời Chương mới ghi, có Hoàn tác. Ở trang Truyện, gom ba Chương ngoài Quyển vào «Quyển mới».

## Phạm vi sửa

`app/src/lib/features/structure/` (mới), `app/tests/structure.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A21-Cau-truc-Truyen.dc.html` (mục 1 và mục 2). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `structure-volume` (`story`); `structure-story` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `structure.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Hộp hai bước dùng chung** `MoveSteps.svelte`: bước 1 chọn nơi đến, bước 2 xem số đổi «trước → sau»; chỉ bước 2 ghi. Số mới tính bằng hàm thuần `renumber.ts`, đánh số theo Truyện như lõi.
- **Dời…, Lên, Xuống** ở ⋯ của dòng; kéo thả hiện đường chèn, thả thì mở xem trước, thả ngoài đích không đổi gì.
- **Nhãn Chương** là nút riêng trên dòng: chọn là áp, có Hoàn tác. Bốn nhãn Xong nháp, Đã biên tập, Sẵn sàng đăng, Đã đăng gắn vào **bản đã lưu mới nhất** của bản chính; Chương chưa có bản lưu thì bốn nhãn này mờ, kèm lý do. Dự kiến, Đang viết luôn chọn được.
- **Gom vào Quyển…:** đánh dấu nhiều Chương, chọn Quyển hoặc «+ Quyển mới…»; hoàn tác bỏ cả Quyển vừa tạo.
- Chương đã đăng giữ số của bản đã đăng, xem trước nêu ở nhóm «Giữ».
- Vị trí đổi khi hộp đang mở: dải cảnh báo, nút ghi mờ cho tới khi «Xem trước lại». Mở bằng `?case=moved`.
- **Tình huống** (`?state=`): `first` (chưa có Quyển), `read_only`, `many` (500 Chương, 24 Quyển), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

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
- [ ] `renumber.ts`: dời đầu, giữa, cuối, qua Quyển trống, Chương ngoài Quyển; số luôn liền từ 1, thử bằng Node.
- [ ] Chương chưa có bản lưu: chọn được Dự kiến, Đang viết; bốn nhãn kia mờ.
- [ ] Lên ở dòng đầu và Xuống ở dòng cuối mờ đi.
- [ ] Dời xong focus theo đúng Chương ở chỗ mới, hoặc về tiêu đề khối nếu Chương đã rời trang.
- [ ] Dời chỉ bằng bàn phím làm được đủ mọi việc của kéo thả.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: hộp rộng 520–560 px; danh sách đổi số cuộn trong hộp, hai nút luôn thấy; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Ảnh bìa (P-B58); đổi tên (P-B57); đưa bản thảo vào Truyện (P-B60); lưu trữ, xóa ([P-B80](P-B80-luu-tru-xoa-khoi-phuc.md)); dời Chương sang Truyện khác. Nối lệnh thật (phiếu nối dây, dự kiến).

## Bàn giao
