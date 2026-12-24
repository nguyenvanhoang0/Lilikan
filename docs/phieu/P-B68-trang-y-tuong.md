# P-B68 · Trang Ý tưởng

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện (nhóm Ý tưởng)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL) theo mô phỏng #626, chủ dự án đồng ý 10:05. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: Hoàn tác gỡ khi đã gắn lại cùng đích. Sửa 24/12 (TL) theo mô phỏng #734, chủ dự án đồng ý 14:18: đích gắn được, tag theo phạm vi và hỏi lại khi bỏ, ý Lưu trữ là lựa chọn riêng, ca Hoàn tác khi đã gắn lại, số dòng HTML.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #734 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B68`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 57–81 | 57–81 | 135 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 115–129 | 115–129 | 50 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 143–148 | 143–148 | 25 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Ý tưởng: bộ lọc | 316–325 | 142 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Tình huống chung | 367–396 | 438 |
| 7 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | 7 · Bảng tương tác | 440–455 | 293 |
| 8 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 90–121 | 90–121 | 103 |
| 9 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 165–208 | 165–208 | 251 |
| 10 | `crates/lilikan-core/src/modules/m01_idea/uses.rs` | dòng 270–297 | 270–297 | 94 |
| 11 | `crates/lilikan-core/src/modules/m01_idea/tags.rs` | dòng 57–140 | 57–140 | 311 |

## Mục tiêu

Tác giả lọc vòng đời «Giữ», tag «Bến sông», mở ý «Ngọn đèn dưới chân cầu» ở cột bên phải, gắn thêm nơi dùng «Chương 12 · Cầu Bến Gió» rồi đổi sang «Dự định dùng», gỡ nơi dùng «Đêm trước khi đi» (đang «Đã dùng») rồi Hoàn tác: nơi đó trở lại, vẫn «Đã dùng». Đóng cột chi tiết thì bộ lọc và hàng đang đứng còn nguyên.

## Phạm vi sửa

`app/src/lib/features/ideas/` (mới), `app/tests/ideas.spec.js` (mới), `docs/phat-trien/no-hinh/P-B68.md` (mới). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 1, màn Ý tưởng, và mục 4). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Cây khối ở dòng 462, 490–498, 521–528 của tệp HTML (`a_cntTxt`, `a_dOn`); câu thông báo và cách lọc ở khối script, dòng 774–782 (`dOn`, `useGo`) và 805–808 (`dd('ps'…)`). Số dòng tính lại 24/12; lệch thì tìm theo tên biến.

Hai chỗ bản sao tự mâu thuẫn, làm theo phiếu và ghi vào «Chỗ lệch bản sao»:

- Cột chi tiết: CSS vẽ 320 px (dòng 368), đặc tả của bảng ghi 360 px (dòng 619). Dùng **360 px**, viết bằng `calc(var(--space-8) * 5)`.
- CSS dòng 347 xếp `.page` theo cột, làm cột chi tiết rơi xuống dưới danh sách. Dùng **xếp ngang**.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `ideas` (`library`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `ideas.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Bộ mẫu còn thiếu**, `sample.ts` thêm: đích «Chương 12 · Cầu Bến Gió»; một ý có ba nơi dùng (mỗi nơi một trạng thái); nội dung cho vài ý; 5.000 ý cho `many` (209 trang); một ý đang Lưu trữ; một nơi dùng có đích đang Lưu trữ và một nơi có đích đã mất.
- **Bốn dropdown lọc.** Phạm vi, Vòng đời, Nơi dùng đúng lựa chọn ở bảng. «Mọi vòng đời» **không** gồm ý đang Lưu trữ; «Lưu trữ» là lựa chọn riêng, ý mở ra chỉ xem (lõi đọc riêng hai nhóm; bản sao gộp, ghi Chỗ lệch). **Tag lấy từ dữ liệu:** «Mọi tag» rồi tên các tag của những ý đang xem được, gộp tên trùng bằng `foldVi`, xếp theo chữ. Ví dụ: tag «Bến sông» có ở cả Truyện và Thư viện thì danh sách chỉ có một dòng; lọc «Giữ» và «Bến sông» ra bốn ý. Đổi bộ lọc thì về trang 1. Ô tìm không phân biệt dấu (`foldVi`).
- **Truyện và bản thảo đang mở** (cho «Trong Truyện này», «Gắn với bản thảo này») truyền qua props; `sample.ts` cố định «Mùa gió chướng» và «Cầu Bến Gió».
- **Danh sách** 24 ý một trang; hàng có tên, tag, vòng đời, nơi dùng.
- **Cột chi tiết** 360 px: nội dung sửa được, tag, danh sách nơi dùng với trạng thái riêng (Tham khảo, Dự định dùng, Đã dùng), «Gắn nơi dùng…», «Gỡ nơi dùng này». Gỡ nơi dùng không đụng ý gốc.
  - Nội dung là ô nhiều dòng, tag thêm và bỏ tại cột. Bản sao chưa vẽ hai khối này: dựng theo phiếu bằng thành phần có sẵn, ghi vào «Chỗ lệch bản sao». Thêm tag chỉ chọn hoặc tạo tag **cùng phạm vi** với ý.
  - Hộp «Gắn nơi dùng…» chỉ cho chọn **Chương, cảnh, bản thảo**, như lõi. Bỏ «Quyển 2 · Gió chướng» của bản sao và sửa câu dẫn, ghi Chỗ lệch.
  - Gắn nơi dùng luôn ra «Tham khảo», như lõi; chọn lại đích đang gắn thì không thêm hàng và **không** hiện Hoàn tác (Hoàn tác lúc đó sẽ gỡ mất nơi dùng cũ).
  - Nơi dùng có đích đang Lưu trữ hay đã mất: giữ hàng, ghi chữ tình trạng; đã mất thì bỏ «Mở nơi dùng».
  - **Hoàn tác gỡ trả nguyên nơi dùng cũ**, đúng trạng thái trước khi gỡ, qua hàm riêng `onrestoreuse` trong props. Không gắn lại từ đầu, vì gắn mới luôn là «Tham khảo». Tác giả đã gắn lại cùng đích rồi mới bấm Hoàn tác thì không ghi gì, báo câu `loi.conflict.state`, nơi dùng đang gắn giữ nguyên (P-M61 Bất biến 2). Trên chính màn này thông báo «Đã gắn…» đã thay nút Hoàn tác cũ, nên ca kiểm gọi thẳng hàm Hoàn tác giữ lại; đường khác (bảng Ý tưởng cạnh bản văn) vẫn gặp được. Lõi làm ở [P-M61](P-M61-khoi-phuc-noi-dung-da-go.md).
  - Tên trong nội dung là chữ thường, chưa bấm được.
- **Gợi ý tên Wiki** là một dòng: Tạo hồ sơ…, Bỏ qua, Để sau; xem ý không ghi gì.
- **Quản lý tag…** ở ⋯: thêm, đổi tên, bỏ tag. Hộp liệt kê **theo phạm vi**, mỗi tag một dòng ghi «Thư viện» hoặc tên Truyện, kể cả khi trùng tên. Bỏ tag thì **hỏi lại**, nêu số ý đang dùng, không hứa Hoàn tác, vì lõi xóa hẳn tag và mọi liên kết. Bản sao chỉ có hộp chữ giữ chỗ; dựng bằng `Dialog`, ghi vào «Chỗ lệch bản sao».
- **Không vẽ nút chết.** Ẩn «Ghi ý», «Duyệt nhanh» khi không có hàm truyền vào (màn này không truyền); ẩn hẳn «Sao chép để dùng riêng…», «Lưu bộ lọc này…», «Chọn nhiều ý…», Ưu tiên. Ghi các nút đã ẩn vào «Chỗ lệch bản sao».
- **Tình huống** (`?state=`): `first`, `loading`, `read_only`, `busy`, `locked`, `off`, `many` (5.000 ý), `no_match`. `busy`, `locked`: chỉ có dải báo, ẩn danh sách; bỏ câu phụ của bản sao, ghi lệch. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề (có `sang`, P-B90); chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] Dropdown Tag có một dòng «Bến sông»; lọc cùng «Giữ» ra bốn ý, có cả ý của Thư viện.
- [x] Một ý có ba nơi dùng, đổi trạng thái một nơi: hai nơi kia giữ nguyên.
- [x] Gỡ nơi dùng, gắn lại cùng đích, rồi gọi hàm Hoàn tác giữ lại: không ghi gì, có câu `loi.conflict.state`, nơi dùng giữ nguyên.
- [x] Bỏ tag đang có ba ý dùng: hộp hỏi nêu 3; Hủy thì không đổi gì.
- [x] Lọc ra 0 ý: có «Bỏ lọc», bấm thì về đủ danh sách.
- [x] Ở `?state=many`, đi tới trang 3, mở ý rồi đóng: vẫn ở trang 3, focus về hàng.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: cột chi tiết 360 px; ở 1.100 px vùng danh sách (cha của hàng công cụ và các hàng) còn ít nhất 480 px. Cách tính: 1.100 − 153 (thanh điều hướng) − 2 × 32 (lề của khung) − 360 = 523; không thêm lề ngang trong. Không cuộn ngang trang và cột chi tiết ở 1.100 px. Mọi nút đứng riêng cao ít nhất 24 px, kể cả tên nơi dùng trong thẻ; liên kết nằm giữa câu được miễn.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #774, duyệt vòng 2: mã và hình Đạt, CI xanh ở `94cf839`, gộp `a13f2a5` 24/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Ghi ý nhanh, Duyệt nhanh, bảng Ý tưởng cạnh bản văn ([P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md)); đưa ý thành hồ sơ; «Sao chép để dùng riêng…». Nối lệnh thật (P-B46, dự kiến); lệnh cho nơi dùng, đổi tên và bỏ tag ở phiếu lệnh sau.

## Bàn giao

- **Đã đọc:** 11/11, cộng HTML, CSS và script của A26 (canvas `1798042426-8033`), hàm `name_key` ở `tags.rs`, báo cáo mô phỏng #734 (thân PR), và ba màn mẫu làm khuôn (`idea-capture`, `wiki-browse`, `shell/demo`).
- **Đã xong:** `#/p/ideas` với chín tình huống ở `?state=`. Ảnh ở `app/screenshots/P-B68/`; nợ hình ở `docs/phat-trien/no-hinh/P-B68.md`.
- **Kiểm:** `app/tests/ideas.spec.js` 25 ca. Màn là mới nên cả tệp đỏ trên mã cũ; ba quy tắc dễ sai được thử thêm bằng cách phá mã: bỏ chặn khi đã gắn lại, Hoàn tác về «Tham khảo», gắn trùng thêm hàng. Mỗi lần đúng một ca đỏ. Bốn ca «keyboard undo…» thêm ở vòng 1: ba ca (gỡ nơi dùng, «Bỏ qua», «Để sau») đỏ trên `e5c6004`, ca gắn nơi dùng là hồi quy, xanh trên mã cũ.
- **Bộ kiểm trên máy đám mây:** ba ca `rebuild_faults` của lõi đỏ vì phiên chạy bằng root nên không bị từ chối ghi, chạy bằng tài khoản thường thì xanh. Playwright đủ 972 ca xanh ở vòng 1 (Chromium 1243, không phải bản 1255 của gói). PR không chạm Rust.
- **Điểm nối cho phiếu sau:** `IdeasPage.svelte` nhận mọi dữ liệu và lệnh qua props (`actions.ts`), chỉ thay `sample.ts` và `IdeasSample.svelte`. `ontriage`, `oncapture` để trống nên chưa có nút «Duyệt nhanh», «Ghi ý». `onbody` gọi ở mỗi lần gõ, trừ lúc bộ gõ đang ghép; bên nối lệnh tự gộp nhịp lưu. Màn không import `idea-capture`, vì màn không được import màn khác, nên hai bên có kiểu `Idea` riêng.
- **Bản mẫu:** «Mở nơi dùng» chỉ hiện thông báo; «Tạo hồ sơ…» mở `#/p/wiki-new` nhưng chưa điền tên.
- **Còn mở:** Người kiểm xem hình trên Windows; nối lệnh thật (P-B46, dự kiến).
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Cột chi tiết | CSS 320 px, rơi xuống dưới danh sách | 360 px, xếp ngang, đứng yên khi cuộn trang | Thiết kế của phiếu; app cuộn cả trang |
| Nội dung, tag trong cột | Đoạn chữ; không có tag | Ô nhiều dòng; tag có × và «Thêm tag…» | Hợp đồng |
| Tên trong nội dung | Bấm được | Chữ thường | Hợp đồng |
| Mọi vòng đời | Gồm Lưu trữ | Không gồm; ý Lưu trữ chỉ xem | Hợp đồng |
| Danh sách Tag | Bốn tag cố định | Lấy từ dữ liệu | Hợp đồng |
| Hộp gắn | Có Quyển; câu dẫn nói Truyện, Quyển | Chương, cảnh, bản thảo; sửa câu dẫn | Hợp đồng |
| Đích Lưu trữ, đã mất | Không có | Dòng chữ tình trạng | Hợp đồng |
| Quản lý tag, bỏ tag | Hộp chữ giữ chỗ | `Dialog` liệt kê theo phạm vi, hộp hỏi lại | Hợp đồng |
| Ghi ý, Duyệt nhanh, Sao chép để dùng riêng…, Lưu bộ lọc này…, Chọn nhiều ý…, Ưu tiên | Có | Ẩn | Không vẽ nút chết |
| Kho bận, kho khóa | Khối có câu phụ | Dải `ViewStateNotice` | Hợp đồng |
| ⋯ của nơi dùng khi chỉ đọc | Mờ cả nút | Mở được, chỉ «Gỡ» mờ | Vẫn phải mở được nơi dùng |
| Ô tìm, bộ lọc | Nhãn ẩn, 36 px, không có tên bộ lọc | Nhãn hiện, 32 px, «Nhãn: giá trị» | `TextField`, `Dropdown` chung |
| Phân trang | «Trang 1 / 5» | Nút số trang | `Pagination` chung |
| Ô tìm | Có biểu tượng kính lúp | Không có | `TextField` chung không có chỗ cho biểu tượng |
| «×», hai nút «⋯», «Bỏ qua», «Để sau» | `.btn.ghost`, không viền, không nền | Có viền và nền | `Button`, `MenuButton` chung không có dạng này |
| Nền cột chi tiết | `--bg2` | `--color-bg`, như nền trang | Chưa có token tương ứng `--bg2` |
| Trang và thanh trạng thái quanh màn | Có | Không vẽ | Thuộc vỏ, ngoài phiếu |

**Câu hỏi cho TL**

1. Câu mới chưa có trong bản sao, xin xem chữ: `ideas.attach.hint`, `ideas.attach.exists`, `ideas.detail.archived`, `ideas.detail.use_archived`, `ideas.detail.use_missing`, `ideas.tags.*`, `ideas.tag_name.*`.
   **TL trả lời (24/12):** đã đọc đủ các câu, giữ nguyên.
