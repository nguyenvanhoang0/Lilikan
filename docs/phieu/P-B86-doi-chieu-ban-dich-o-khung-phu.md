# P-B86 · Đối chiếu bản dịch ở khung Phụ

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (tab Đối chiếu)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): khung theo P-B63, bỏ ngưỡng riêng. Sửa 23/12 (TL) theo mô phỏng #683, chủ dự án đồng ý 22:07: số của P-B63, cách so ngôn ngữ, các nút bỏ ở khung tạm, tình huống `off`.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #683 đã duyệt 23/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B86`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 188–203 | 188–203 | 77 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 252–259 | 252–259 | 42 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Khung Phụ bản dịch | 355–366 | 139 |
| 5 | `docs/thiet-ke/van-ban/M07-Ngon-ngu-doi-chieu.md` | toàn tệp | 1–33 | 255 |
| 6 | `docs/phieu/P-B45-lenh-tauri-doi-chieu-ban-dich.md` | Hợp đồng | 36–54 | 263 |
| 7 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 48–70 | 48–70 | 160 |
| 8 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 121–147 | 121–147 | 103 |
| 9 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 145–150 | 145–150 | 29 |

## Mục tiêu

Đang viết Chương 12 bản Việt, tác giả mở «Đối chiếu bản dịch…», chọn bản Anh: hai khung cạnh nhau, bản gốc sửa được, bản dịch chỉ đọc. Bản Anh dịch từ VI v1, nay đã có VI v2, nên đầu khung ghi «Cần rà · nguồn đã có v2»; đối chiếu xong thì bấm «Đánh dấu đã rà». Bản thảo English chưa liên kết thì bấm «Đánh dấu là bản dịch…».

## Phạm vi sửa

`app/src/lib/features/translation/` (mới), `app/tests/translation.spec.js` (mới), `docs/phat-trien/no-hinh/P-B86.md` (mới). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 2 (Đối chiếu bản dịch) và mục 4, bảng Khung Phụ bản dịch) và `docs/thiet-ke/bang/M07-Ngon-ngu-doi-chieu.dc.html` (toàn bảng). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `translation` (`tab`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `translation.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Hai khung:** bản gốc ở khung Chính, bản dịch ở khung Phụ, theo độ rộng và ngưỡng chuyển thành tab của [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (chép số vào hằng của màn mẫu, kèm nguồn `features/studio-tabs/layout.ts`): tỷ lệ đầu `[3, 2]`, khung chính ≥ 560 px, khung phụ ≥ 320 px, kiểu Có khe (khe 16, lề 16) nên dưới 928 px thì thành tab con; mỗi khung có `lang` đúng ngôn ngữ, cuộn độc lập; đầu khung ghi ngôn ngữ và bản.
- **Chọn bản dịch:** danh sách bản đã liên kết; chưa có thì «Tạo bản dịch…» và «Đánh dấu là bản dịch…» (chọn bản thảo và mốc của bản gốc). Cùng ngôn ngữ thì không cho, so như lõi: phần trước dấu `-` của mã BCP 47, không phân biệt hoa thường (`vi` trùng `vi-VN`). Câu chặn ở `translation.*`, vì lõi chỉ trả `input.invalid` ở `source_doc_id`.
- **Trạng thái nguồn** theo P-M25, kiểu `SourceStatus`: `current` (khớp), `needs_review` («Cần rà»), `source_missing` (thiếu bản nguồn). «Đánh dấu đã rà» gắn bản dịch với mốc hiện tại của bản gốc; mọi lần đổi nguồn đều hỏi xác nhận.
- **Cảnh tương ứng** chưa có dữ liệu ánh xạ nên hiện câu «Chưa có cảnh tương ứng. Hai khung cuộn độc lập.», không có nút chọn.
- **Chuẩn bị chương** (duyệt tên, gói ngữ cảnh) chưa dựng: chờ màn Thuật ngữ bản dịch của [P-T21](P-T21-thiet-ke-chinh-hop-sau-moi-lo.md).
- **Tình huống** (`?state=`): `first` (chưa có bản dịch), `loading`, `read_only`, `busy`, `off`. `ViewStateNotice` không có `off`: dùng `EmptyState` với tiêu đề `loi.module.off` như màn Wiki. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề (có `sang`, P-B90); chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] Gõ ở khung gốc khi khung dịch đang focus: chữ không vào khung dịch, có đường chuyển focus bằng F6.
- [ ] Đánh dấu nhầm bản thảo cùng ngôn ngữ với bản gốc: không cho, nêu lý do.
- [ ] Đổi nguồn rồi Hủy ở hộp xác nhận: nguồn và trạng thái giữ nguyên.
- [ ] Bản nguồn không còn: nêu thiếu bản nguồn, bản dịch vẫn đọc được.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: tỷ lệ hai khung và ngưỡng thành tab con đúng số của P-B63; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

«Chuyển quyền sửa», «Xem thay đổi nguồn từ v1.4» của M07, «Chọn cảnh tương ứng…», các hàng về xuất và tình huống Kho khóa của A26 (ghi Chỗ lệch bản sao); thuật ngữ và gói ngữ cảnh; ánh xạ cảnh; dịch tự động; ngôn ngữ viết phải sang trái. Nối lệnh thật (P-B50, dự kiến: nối lệnh Đối chiếu bản dịch và màn Chuẩn bị chương sau P-T21).

## Bàn giao
