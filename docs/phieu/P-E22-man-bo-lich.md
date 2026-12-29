# P-E22 · Màn Bộ lịch: tạo từ mẫu, sửa con số ở mức Cơ bản

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** ⋯ › Lịch… của tab Timeline; phiếu nối lệnh lịch về sau.
- **Bản sửa của** Bản 28/12. TL chốt 29/12 theo mô phỏng [#1028](https://github.com/nguyenvanhoang0/Lilikan/pull/1028). Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Nửa đầu của hàng 8B-8, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); nửa sau là [P-E23](P-E23-man-gan-gio-va-truc-the-gioi.md).

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1028 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-D07](P-D07-du-lieu-mau-dot-4.md), [P-M46](P-M46-lich-hu-cau-co-ban.md) đã gộp); **Mở khóa** nối màn Lịch (dự kiến)

## Mục lục đọc

**10 mục · khoảng 7.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E22`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 9–84 | 9–84 | 431 |
| 3 | `docs/thiet-ke/van-ban/A16-Lich-hu-cau.md` | dòng 22–153 | 22–153 | 880 |
| 4 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1329–1376 | 1329–1376 | 1.222 |
| 5 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 396–455 | 396–455 | 2.275 |
| 6 | `crates/lilikan-core/src/modules/m05_cal/mod.rs` | dòng 18–110 | 18–110 | 276 |
| 7 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 9–75 | 9–75 | 253 |
| 8 | `docs/phieu/P-M46-lich-hu-cau-co-ban.md` | dòng 35–48 | 35–48 | 1.182 |
| 9 | `crates/lilikan-core/src/modules/m05_cal/edit.rs` | dòng 75–161 | 75–161 | 305 |
| 10 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1945–1945 | 1945–1945 | 53 |

## Mục tiêu

Từ «Mùa gió chướng» mở Bộ lịch, tác giả thấy lịch Âm dương đang dùng và thời điểm tại con trỏ đọc theo lịch đó. Đổi một ngày thành 20 giờ, cách đọc tại con trỏ đổi theo, cảnh không dời. Nhập tháng 0 ngày thì ô báo lỗi tại chỗ, lịch không đổi. Ở Truyện chưa có lịch, tác giả chọn mẫu «Chỉ đếm ngày» là có lịch ngay.

## Phạm vi sửa

`app/src/lib/features/calendar/` (mới), `app/tests/calendar.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

A25 mục 1 (khung «Bộ lịch của Truyện») là khung trang; A16 mục 1–2 cho làn lịch và bảng sửa (`docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` dòng 1329–1397). Phần của mức Nâng cao và bước 2 thì **không vẽ**: từ lịch thứ hai trở đi (TL-11, Nâng cao), khu vực và nơi dùng, tốc độ theo khúc, dấu đếm, trạng thái chủ lịch, bộ đếm có điều kiện, neo vào lịch khác, sự kiện lặp, thời gian đặc biệt. Bỏ thêm «Số đầu», ô tên đoạn, nút thêm và bớt đoạn: lõi chưa sửa được tên đoạn. A16 để đổi tên bậc và neo ở Nâng cao: ở đây đặt tên bậc ngay trên hàng của bậc, neo ở một hàng riêng cuối bảng. Ghi các khối bỏ vào «Chỗ lệch bản sao».

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `calendar` (`tab`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `calendar.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm trong `sample.ts`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Một lịch mỗi Truyện** ở mức Cơ bản. Lịch là một làn trên trục thời gian thế giới, có tên và màu kèm chữ; con trỏ dời bằng ‹ › và bàn phím, đọc thời điểm đó theo thời gian thế giới và theo lịch. Dựng phần làn sao cho sau này thêm làn được. Con trỏ đi qua giờ của bảy cảnh mẫu. Quy đổi là bảng tính sẵn ở `sample.ts`, lấy số từ `from_world_min`: ngày 20 giờ, neo dời một ngày, ba mẫu còn lại, tại bảy vị trí đó; không viết lại bộ quy đổi của lõi. Số tác giả gõ nằm ngoài bảng thì vẫn giữ trong bộ nhớ, dòng đọc ghi «Bản mẫu chưa tính được lịch này», không hiện số cũ.
- `?case=greg`: Truyện dùng lịch Gregory. Lịch Âm dương không có bậc bảng, nên việc đổi độ dài đoạn và lỗi `exceeds_parent` chỉ thử được ở đây.
- **Tạo lịch** (chỉ khi Truyện chưa có): chọn một trong bốn mẫu của lõi (Gregory, Âm dương, Chỉ đếm ngày, Không năm), mỗi mẫu một câu mô tả và ví dụ cách ghi, lấy ở A16 dòng 1945; bốn mẫu là thẻ chọn có mô tả, không dùng dropdown. Tên lịch sửa được ngay.
- **Sửa ở mức Cơ bản,** đúng bảy việc lõi có: đổi tên lịch; đổi tên bậc; một bậc bằng bao nhiêu bậc dưới; độ dài các đoạn (ví dụ mười hai tháng) và ô nhận phần dư; nhuận (không, 4 năm, Gregory; chỉ hiện khi số của bậc là số nguyên, nên không có ở năm Âm dương); vị trí neo; dựng lại từ mẫu. Dựng lại từ mẫu hỏi trước, nêu giữ tên và neo, mọi con số và tên bậc đã chỉnh sẽ thay bằng của mẫu, cảnh không dời. Neo nhập bằng ngày, giờ, phút như [P-E23](P-E23-man-gan-gio-va-truc-the-gioi.md), kèm «Lấy tại con trỏ». Tên lịch, tên bậc trống thì báo ngay dưới ô, không lưu.
- **Việc nào áp cho bậc nào,** đúng như lõi: đổi số ở bậc gom đều; độ dài đoạn và ô nhận phần dư ở bậc bảng; giờ của «Chỉ đếm ngày» và «Không năm» là bậc chia nhỏ, chỉ đọc «1 ngày = 24 giờ» kèm câu «Muốn đổi thì dựng lại từ mẫu khác».
- **Lỗi nhập** hiện ngay dưới ô, theo khóa của lõi: `out_of_range`, `precision`, `exceeds_parent`. Số viết kiểu Việt (dấu phẩy thập phân). Sai thì không lưu, chữ vừa gõ còn nguyên. Lõi trỏ lỗi vào bậc khác bậc vừa sửa (đổi năm thành 300 ngày thì lỗi ở bảng tháng): hiện ở cả hai ô, dưới ô vừa sửa ghi «Năm ngắn hơn tổng 12 tháng». Phép kiểm số nhập được viết trong mẫu.
- **Sửa lịch không dời cảnh:** nói rõ một lần ở đầu bảng sửa.
- Mức Nâng cao và Bỏ lịch này: lõi chưa có, không hiện nút.
- **Tình huống** (`?state=`): `first` (chưa có lịch, mời chọn mẫu), `loading`, `read_only`, `off` (lịch tắt), `many` (lịch 40 đoạn, tên dài).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast` (`toast.ts`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Bộ chọn có ô lọc, nhóm, chọn nhiều: `app/src/lib/ui/overlay/Picker.svelte`. Dữ liệu mẫu đợt 4: [P-D07](P-D07-du-lieu-mau-dot-4.md) (đã gộp #986).

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; lịch ở mức Nâng cao.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [x] Bảy việc sửa đều có Hoàn tác; ba loại lỗi nhập hiện đúng ô, trình đọc màn hình đọc được.
- [x] «Đêm trước khi đi» (phút 397.320): ngày 24 giờ đọc «ngày 11 tháng 10 năm 1, 22:00»; ngày 20 giờ đọc «ngày 8 tháng 12 năm 1, 02:00»; dòng thời gian thế giới không đổi.
- [x] Gregory, năm 300 ngày: lỗi hiện dưới ô năm và ở bảng tháng.
- [x] «Chỉ đếm ngày»: không có ô số nào bấm được mà lõi không nhận.
- [x] Bốn mẫu hiện đúng tên bậc của `templates.json`.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [x] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
  Hình và mục còn lại vào nợ hình của phiếu, không chặn gộp (khung tạm; PR #1040 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1040 đã duyệt Đạt, PR ghép #1126 CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Nâng cao, khu vực, nơi dùng, sự kiện lặp (đợt sau, xem [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)); lệnh thật; hộp Gắn thời gian và trục thế giới (P-E23).

## Bàn giao

- **Trạng thái:** đã sửa vòng 1, chờ duyệt vòng 2, PR #1040. Đã đọc 10/10, bước sửa 6/6. Đọc thêm: #1028, `templates.json`, `scene-forms/` (khuôn).
- **Đã làm:** `#/p/calendar`, `?case=greg`, `?state=`. `calendar.ts` giữ kiểu, việc sửa và phép kiểm chép từ `edit.rs`; `CalendarPage` nhận dữ liệu và hàm qua props, `onedit` trả `FieldError[]` như lõi.
- **Số đọc:** chạy `from_world_min` của lõi bằng bộ thử tạm, bảy vị trí, bảy lịch.
- **Sửa vòng 1:** bộ thử ghi sẵn dữ liệu bốn mẫu, không đọc `crates/`. Chữ bị từ chối còn nguyên khi sửa chỗ khác, câu lỗi tính lại theo lịch mới; áp cho cả ô neo. Vị trí có giây đọc như không có. Năm số lẻ còn nhuận thì vẫn hiện hàng nhuận kèm câu (Quyết định TL).
- **Kiểm:** `calendar.test.js` 6 ca, `calendar.spec.js` 36 ca. Ca đỏ của vòng 1 ở bình luận trên PR.
- **Cho phiếu nối lệnh:** thay `sample.ts` và `CalendarSample.svelte`. **Phải so `templates.ts` với lõi thật:** bộ thử giao diện giờ chỉ giữ số cố định, `templates.json` đổi thì nó không báo. Lõi chưa có lệnh hoàn tác; mẫu đặt lại cả lịch cũ. Dựng lại từ mẫu cũng cần khôi phục được các bậc cũ.
- **Ảnh chụp:** đã chụp Sáng, Tối, lỗi, chưa có lịch. API không đính được ảnh vào PR nên ảnh gửi trong phiên làm; ô đó để trống.
- **Tiêu hao:** 2 phiên, không đo được.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Khu vực, Thêm lịch, Thời gian đặc biệt, Sự kiện lặp, nơi dùng, Bỏ lịch, chế độ Nâng cao | Có | Không vẽ | Phiếu |
| «Số đầu», tên đoạn, thêm và bớt ô | Có | Không vẽ | Lõi chưa sửa được |
| Tên bậc, neo | Ở Nâng cao | Trên hàng của bậc; hàng cuối bảng | Phiếu |
| Làn | Chấm ranh giới năm, tháng theo tỉ lệ | Ngày đọc được tại bảy cảnh, cách đều | Không quy đổi trong mẫu; sáu cảnh nằm trong ba ngày sẽ chồng nhau |
| Con trỏ | Thêm « » | Chỉ ‹ › | Phiếu |
| Con số | Chữ giữa − và + | Ô gõ được giữa − và + | Phiếu cần lỗi nhập |
| «Số 1» | Hàng riêng, kèm «Đổi “1” ở Nâng cao» | Gộp vào «Các bậc»: «1 = phút, bậc gốc của lịch» | Mức Cơ bản không đổi được «1»; tên bậc gốc vẫn sửa ngay trên hàng đó |
| «Đặt lại lịch này» | Có, khi lịch đã chỉnh | Không vẽ | Không thuộc bảy việc của phiếu; «Dựng lại từ mẫu» đưa số về mẫu |

**Câu hỏi cho TL**

1. Năm 300 ngày bị từ chối, rồi tác giả rút ngắn các tháng cho vừa: ô năm còn «300», hết lỗi, nhưng chỉ lưu khi bấm Enter hoặc rời ô. Giữ vậy, hay tự lưu?
2. Câu TL chốt ghi «Chọn Không để bỏ», nút trên màn là «Không nhuận». Có đổi câu cho khớp nút?

**Đóng phiếu (TL, 29/12):** PR #1040 đã gộp vào `main` qua PR ghép #1126. TL trả lời: giữ như nay, số từng bị từ chối chỉ lưu khi bấm Enter hoặc rời ô. Câu «Chọn Không để bỏ» sửa ở [P-E40](P-E40-noi-man-lich.md) cho khớp nút «Không nhuận».
