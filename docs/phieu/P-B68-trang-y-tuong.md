# P-B68 · Trang Ý tưởng

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện (nhóm Ý tưởng)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B68`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 57–93 | 57–93 | 193 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 115–155 | 115–155 | 141 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Ý tưởng: bộ lọc | 316–325 | 142 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Tình huống chung | 367–396 | 438 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | 7 · Bảng tương tác | 440–455 | 293 |

## Mục tiêu

Tác giả lọc vòng đời «Giữ», tag «Bến sông», mở ý «Ngọn đèn dưới chân cầu» ở cột bên phải, gắn thêm nơi dùng Chương 12 «Dự định dùng», gỡ một nơi dùng khác rồi Hoàn tác. Đóng cột chi tiết thì bộ lọc và hàng đang đứng còn nguyên.

## Phạm vi sửa

`app/src/lib/features/ideas/` (mới), `app/tests/ideas.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 1, màn Ý tưởng, và mục 4). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `ideas` (`library`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `ideas.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Bốn dropdown lọc** Phạm vi, Vòng đời, Nơi dùng, Tag đúng lựa chọn ở bảng; ô tìm không phân biệt dấu.
- **Danh sách** 24 ý một trang; hàng có tên, tag, vòng đời, nơi dùng.
- **Cột chi tiết** 360 px: nội dung sửa được, tag, danh sách nơi dùng với trạng thái riêng (Tham khảo, Dự định dùng, Đã dùng), «Gắn nơi dùng…», «Gỡ nơi dùng này». Gỡ nơi dùng không đụng ý gốc.
- **Gợi ý tên Wiki** là một dòng: Tạo hồ sơ…, Bỏ qua, Để sau; xem ý không ghi gì.
- **Quản lý tag…** ở ⋯: thêm, đổi tên, bỏ tag. Ưu tiên, bộ lọc đã lưu, chọn nhiều ý thuộc mức Nâng cao, chưa hiện.
- **Tình huống** (`?state=`): `first`, `loading`, `read_only`, `busy`, `locked`, `off`, `many` (5.000 ý), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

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
- [ ] Một ý có ba nơi dùng, đổi trạng thái một nơi: hai nơi kia giữ nguyên.
- [ ] Lọc ra 0 ý: có «Bỏ lọc», bấm thì về đủ danh sách.
- [ ] Đi tới trang 3, mở ý rồi đóng: vẫn ở trang 3, focus về hàng.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: cột chi tiết 360 px; ở 1.100 px danh sách còn ít nhất 480 px; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Ghi ý nhanh, Duyệt nhanh, bảng Ý tưởng cạnh bản văn ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md)); đưa ý thành hồ sơ; «Sao chép để dùng riêng…». Nối lệnh thật (P-B46, dự kiến).

## Bàn giao
