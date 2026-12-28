# P-E22 · Màn Bộ lịch: tạo từ mẫu, sửa con số ở mức Cơ bản

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** ⋯ › Lịch… của tab Timeline; phiếu nối lệnh lịch về sau.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Nửa đầu của hàng 8B-8, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); nửa sau là [P-E23](P-E23-man-gan-gio-va-truc-the-gioi.md).

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-D07](P-D07-du-lieu-mau-dot-4.md), [P-M46](P-M46-lich-hu-cau-co-ban.md) đã gộp); **Mở khóa** nối màn Lịch (dự kiến)

## Mục lục đọc

**8 mục · khoảng 10.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E22`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 9–84 | 9–84 | 431 |
| 3 | `docs/thiet-ke/van-ban/A16-Lich-hu-cau.md` | dòng 22–153 | 22–153 | 880 |
| 4 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1329–1397 | 1329–1397 | 4.254 |
| 5 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 396–455 | 396–455 | 2.275 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 18–110 | 18–110 | 276 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 9–75 | 9–75 | 253 |
| 8 | `docs/phieu/P-M46-lich-hu-cau-co-ban.md` | dòng 35–48 | 35–48 | 1.182 |

## Mục tiêu

Từ «Mùa gió chướng» mở Bộ lịch, tác giả thấy lịch Âm dương đang dùng và thời điểm tại con trỏ đọc theo lịch đó. Đổi một ngày thành 20 giờ, cách đọc tại con trỏ đổi theo, cảnh không dời. Nhập tháng 0 ngày thì ô báo lỗi tại chỗ, lịch không đổi. Ở Truyện chưa có lịch, tác giả chọn mẫu «Chỉ đếm ngày» là có lịch ngay.

## Phạm vi sửa

`app/src/lib/features/calendar/` (mới), `app/tests/calendar.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

A25 mục 1 (khung «Bộ lịch của Truyện») là khung trang; A16 mục 1–2 cho làn lịch và bảng sửa (`docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` dòng 1329–1397). Phần của mức Nâng cao và bước 2 thì **không vẽ**: từ lịch thứ hai trở đi (TL-11, Nâng cao), khu vực và nơi dùng, tốc độ theo khúc, dấu đếm, trạng thái chủ lịch, bộ đếm có điều kiện, neo vào lịch khác, sự kiện lặp, thời gian đặc biệt. Ghi các khối bỏ vào «Chỗ lệch bản sao».

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `calendar` (`tab`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `calendar.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm trong `sample.ts`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Một lịch mỗi Truyện** ở mức Cơ bản. Lịch là một làn trên trục thời gian thế giới, có tên và màu kèm chữ; con trỏ dời bằng ‹ › và bàn phím, đọc thời điểm đó theo thời gian thế giới và theo lịch. Dựng phần làn sao cho sau này thêm làn được. Quy đổi trong bản mẫu là bảng tính sẵn ở `sample.ts` cho các vị trí con trỏ dùng tới, không viết lại bộ quy đổi của lõi.
- **Tạo lịch** (chỉ khi Truyện chưa có): chọn một trong bốn mẫu của lõi (Gregory, Âm dương, Chỉ đếm ngày, Không năm), mỗi mẫu một câu mô tả và ví dụ cách ghi. Tên lịch sửa được ngay.
- **Sửa ở mức Cơ bản,** đúng bảy việc lõi có: đổi tên lịch; đổi tên bậc; một bậc bằng bao nhiêu bậc dưới; độ dài các đoạn (ví dụ mười hai tháng) và ô nhận phần dư; nhuận (không, 4 năm, Gregory); vị trí neo; dựng lại từ mẫu. Dựng lại từ mẫu hỏi trước, nêu giữ tên và neo, mọi con số và tên bậc đã chỉnh sẽ thay bằng của mẫu, cảnh không dời. Neo nhập bằng ngày, giờ, phút như [P-E23](P-E23-man-gan-gio-va-truc-the-gioi.md), kèm «Lấy tại con trỏ». Tên lịch, tên bậc trống thì báo ngay dưới ô, không lưu.
- **Lỗi nhập** hiện ngay dưới ô, theo khóa của lõi: `out_of_range`, `precision`, `exceeds_parent`. Số viết kiểu Việt (dấu phẩy thập phân). Sai thì không lưu, chữ vừa gõ còn nguyên.
- **Sửa lịch không dời cảnh:** nói rõ một lần ở đầu bảng sửa.
- Mức Nâng cao và Bỏ lịch này: lõi chưa có, không hiện nút.
- **Tình huống** (`?state=`): `first` (chưa có lịch, mời chọn mẫu), `loading`, `read_only`, `off` (lịch tắt), `many` (lịch 40 đoạn, tên dài).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast` (`toast.ts`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Bộ chọn có ô lọc, nhóm, chọn nhiều: `app/src/lib/ui/overlay/Picker.svelte`. Dữ liệu mẫu đợt 4: [P-D07](P-D07-du-lieu-mau-dot-4.md) (đã gộp #986).

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; lịch ở mức Nâng cao.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [ ] Bảy việc sửa đều có Hoàn tác; ba loại lỗi nhập hiện đúng ô, trình đọc màn hình đọc được.
- [ ] Bốn mẫu hiện đúng tên bậc của `templates.json`.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [ ] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Nâng cao, khu vực, nơi dùng, sự kiện lặp (đợt sau, xem [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)); lệnh thật; hộp Gắn thời gian và trục thế giới (P-E23).

## Bàn giao

Điền trước khi mở PR.
