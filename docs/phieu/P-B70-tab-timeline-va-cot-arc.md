# P-B70 · Tab Timeline và cột Arc

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (tab Timeline)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): Arc là danh sách thành viên, xóa Arc là đưa vào Lưu trữ.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B70`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 9–84 | 9–84 | 431 |
| 3 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | Mật độ trước và sau | 203–214 | 140 |
| 4 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | Tình huống chung | 215–246 | 395 |
| 5 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | 9 · Bảng tương tác | 285–298 | 219 |
| 6 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 313–330 | 313–330 | 104 |

## Mục tiêu

Mở tab Timeline của «Mùa gió chướng», tác giả xem tám cảnh theo thứ tự kể, thêm cảnh dự kiến «Trả lại lá thư», sửa tên một cảnh, rồi mở ⋯ › Arc…, tạo Arc «Lá thư cha để lại» từ Chương 12 tới 14: các cảnh trong khoảng được tô theo Arc.

## Phạm vi sửa

`app/src/lib/features/timeline/` (mới), `app/tests/timeline.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` (mục 1) và `docs/thiet-ke/bang/A0-Trang-tong.dc.html` (tab Timeline). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `timeline` (`tab`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `timeline.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Danh sách cảnh** theo thứ tự kể, gom theo Chương; cảnh dự kiến viền đứt, có chữ «Dự kiến». Bản đồ Chương thu sẵn, bấm mới mở; vùng dạng canvas kéo được hai chiều.
- **Cảnh dự kiến:** thêm, «Sửa cảnh…», «Xóa cảnh…» (vào Lưu trữ, có Hoàn tác) từ ⋯, chuột phải và Shift+F10.
- **Cột Arc** 300 px: phạm vi Cả Truyện hoặc một Quyển, tìm, tạo, sửa, xóa. Tạo Arc: tên, Từ Chương, Đến Chương; Đến trước Từ thì báo tại ô.
- **Arc là danh sách thành viên** (Chương hoặc cảnh), như lõi. «Từ, Đến» chỉ là cách thêm nhanh một dãy: lúc lưu, mọi Chương trong dãy thành thành viên. Chương chèn vào giữa sau đó **không** tự vào Arc. Ví dụ: Arc gồm Chương 12–14, thêm Chương mới sau Chương 12 thì Arc vẫn ba Chương.
- **Xóa Arc… là đưa vào Lưu trữ**, có Hoàn tác. Phiếu này dùng dữ liệu mẫu; lõi làm ở [P-M49](P-M49-luu-tru-arc.md).
- **Chưa hiện:** Lịch…, Gắn thời gian…, kiểu xem Ngang và Làn, dấu Thiếu giờ. Các phần này cần mô-đun Lịch của đợt 4.
- **Tình huống** (`?state=`): `first`, `loading`, `read_only`, `off` (kèm nút Công cụ và kiểm tra), `many` (500 Chương). Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; thời gian thế giới.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] Arc đi qua hai Quyển hiện đủ khi xem Cả Truyện, và phần thuộc Quyển khi lọc theo Quyển.
- [ ] Xóa Arc: Chương và cảnh giữ nguyên; Hoàn tác trả Arc với đủ thành viên cũ.
- [ ] Chèn Chương vào giữa dãy của Arc: Arc không thêm thành viên.
- [ ] Truyện chưa có Chương vẫn thêm được cảnh dự kiến.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: cột Arc 300 px; màn lúc mở không quá 20 điều khiển, bản đồ Chương thu; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Tạo cảnh từ vùng chọn, cột Timeline ([P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md)); lịch và giờ; Wiki × Timeline; Arc chồng nhiều tầng trên bản đồ. Nối lệnh thật (P-B48, dự kiến).

## Bàn giao
