# P-B80 · Lưu trữ, xóa và khôi phục

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện (nhóm Lưu trữ), trang Quyển
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): Xóa Quyển theo lõi, khôi phục chỗ khác là dữ liệu mẫu. Sửa 23/12 (TL) theo mô phỏng #657, chủ dự án đồng ý 14:01: cỡ hộp dùng chung, Quyển còn bản thảo chặn cả hai cách, dòng kết quả sau Xóa vĩnh viễn, câu từng tình huống. Sửa 24/12 (TL) theo báo cáo định kì 08:30, chủ dự án đồng ý 09:23: đặt ngoài Quyển theo lõi P-A60, phân biệt Chương Lưu trữ riêng với Chương đi cùng Quyển. Sửa 24/12 (TL) theo mô phỏng #740, chủ dự án đồng ý 14:18: «Khôi phục Quyển trước» đưa cả Chương về, Hoàn tác sau «Đặt ngoài Quyển», hàng đi cùng, nghĩa của số mục đi kèm. Sửa 24/12 (TL) theo mô phỏng #779, chủ dự án đồng ý 24/12 22:13: Quyển còn Chương ở Lưu trữ không phải Quyển rỗng, xóa vĩnh viễn Quyển khi còn Chương lưu trữ riêng, nghĩa của `busy`, thứ tự hàng. Sửa 24/12 (TL) theo thiết kế #804, chủ dự án đồng ý 23:42: một hộp Xóa Quyển, bản thảo đi theo Quyển, không chặn nữa. Sửa 25/12 (TL) theo mô phỏng #811, chủ dự án đồng ý 08:26: bốn mục cùng về với Quyển 4, bản thảo đi cùng cũng chỉ khôi phục từ Quyển, Hủy ở hộp Lưu trữ thì đóng hẳn.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #811 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B80`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 9–86 | 9–86 | 583 |
| 3 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | Khôi phục về đâu | 245–261 | 468 |
| 4 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | Tình huống của màn này | 262–292 | 406 |
| 5 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | 8 · Nguyên tắc | 293–302 | 226 |
| 6 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | 10 · Bảng tương tác | 333–348 | 371 |
| 7 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 112–120 | 112–120 | 39 |
| 8 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 227–234 | 227–234 | 137 |
| 9 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 349–369 | 349–369 | 534 |
| 10 | `docs/phieu/P-A60-luu-tru-chuong-va-bao-mo-dun.md` | dòng 37–46 | 37–46 | 288 |
| 11 | `docs/phieu/P-A63-hoan-tac-dat-chuong-ngoai-quyen.md` | Bất biến | 30–37 | 169 |

## Mục tiêu

Xóa Chương 13 không kéo theo gì: đi ngay, thông báo có Hoàn tác. Xóa Chương 12 có 9 mục đi kèm: hộp nêu từng nhóm, nút «Xóa 10 mục». Vào Lưu trữ, khôi phục «Bến đợi» khi Quyển của nó cũng đang ở Lưu trữ: hỏi khôi phục Quyển trước hay đặt ngoài Quyển.

## Phạm vi sửa

`app/src/lib/features/archive/` (mới), `app/tests/archive.spec.js` (mới), `docs/phat-trien/no-hinh/P-B80.md` (mới); cỡ `preview` 560 px của `Dialog.svelte` đã có trên `main` (P-B67, #653), không sửa tệp này. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A20-Luu-tru-xoa-khoi-phuc.dc.html` (mục 1, 7, 8, 11 và phần Lưu trữ của mục 2; dòng 621–633 `BASE`, 680 `QDG`, 681 `RS`, 724 `resGo`; cây khối bốn hộp ở dòng 476–479). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `archive` (`library`); `archive-actions` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `archive.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Xóa và Lưu trữ đều đưa vào Lưu trữ.** «Xóa vĩnh viễn…» chỉ có ở trang Lưu trữ; Truyện thì phải gõ tên. Xóa vĩnh viễn một hồ sơ Wiki còn chỗ dùng thuộc phiếu này: xong thì hiện dòng kết quả (`role="status"`) ở đầu trang Lưu trữ với nút «Xem 30 việc trong Cần xử lý», gọi hàm truyền vào, không có Hoàn tác (màn ở [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md)).
- **Màn `archive-actions`** là trang Quyển mẫu, `?volume=<id>` chọn Quyển. `sample.ts` có ít nhất: Quyển 2 (Chương 11–14), Quyển hai Chương, Quyển còn một bản thảo, Quyển rỗng, Quyển chỉ còn Chương đang ở Lưu trữ. Quyển 3 của bản sao (bốn Chương, một bản thảo) dùng cho cả hai hộp. Màn có ⋯, chuột phải, Shift+F10 và Delete trên hàng đang focus; Delete không chạy trong ô nhập hay khi đang ghép Telex.
- **Xóa Quyển** theo A20 mục 1 (A1.2 #118, chủ dự án chốt 24/12 23:42): **một** hộp, không phải chọn cách. Câu «Chỉ bỏ nhóm Quyển. Nội dung bên trong về cấp Truyện, giữ dữ liệu, liên kết và vị trí kể.», rồi các nhóm: Chương (ở đúng chỗ cũ, thành Chương ngoài Quyển), Bản thảo (về Bản thảo của Truyện), Mốc gọi theo Quyển. Dòng «Mất theo Quyển: tên, mô tả, ảnh bìa, thẻ riêng của Quyển; Hoàn tác trả lại đủ.» Ba nút: «Lưu trữ cả Quyển…» (đóng hộp này, mở hộp Lưu trữ; Hủy ở hộp Lưu trữ thì **đóng hẳn**, focus về nút đã mở hộp Xóa, không quay lại), «Hủy», «Xóa Quyển, giữ nội dung».
  - Quyển còn Chương ở Lưu trữ thì thêm câu «2 Chương của Quyển đang ở Lưu trữ. Xóa Quyển thì khi khôi phục, chúng về ngoài Quyển.» Bản thảo ở Lưu trữ thì câu tương tự: «1 bản thảo của Quyển đang ở Lưu trữ. Xóa Quyển thì khi khôi phục, bản thảo về Bản thảo của Truyện.»
  - **Quyển rỗng** (không Chương, không bản thảo, **kể cả ở Lưu trữ**; không cảnh dự kiến) xóa ngay, không hộp, có Hoàn tác, thông báo **không** có «Xem trong Lưu trữ».
  - **Hộp «Lưu trữ cả Quyển»** nêu Chương và bản thảo đi cùng lượt; hồ sơ, ý tưởng và cảnh dự kiến của Quyển chuyển lên Truyện, và Hoàn tác **không** trả chúng về Quyển ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) Bất biến 4). Xong thì trang Quyển hiện «Quyển đang ở Lưu trữ». Chỉ có ở nhánh chính.
  - Bản thảo đi theo Quyển: lõi làm ở [P-A66](P-A66-xoa-quyen-con-ban-thao.md), phiếu nối lệnh chờ phiếu đó.
- **Khôi phục Chương khi Quyển của nó đang ở Lưu trữ** theo lõi ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) Bất biến 3), có hai trường hợp:
  - Chương vào Lưu trữ **riêng**, trước Quyển («Bến đợi» ở Mục tiêu): hộp hỏi «Khôi phục cả Quyển 4 trước» hay «Đặt ngoài Quyển» (`outside_volume = true`). Chọn cách đầu thì **cả Quyển và «Bến đợi»** cùng về, như bản sao: màn gọi hai lượt (Quyển, rồi Chương), thông báo nêu cả hai, Hoàn tác đảo cả hai; lượt sau lỗi thì báo Quyển đã về, Chương còn ở Lưu trữ. Hoàn tác «Đặt ngoài Quyển» đưa Chương về Lưu trữ và **vẫn thuộc Quyển 4**; lõi đã có ở [P-A63](P-A63-hoan-tac-dat-chuong-ngoai-quyen.md) (`undo_restore_chapter`, cần mã lượt khôi phục).
  - Chương vào Lưu trữ **cùng** Quyển: hàng ghi «Đi cùng Quyển 4», nút «Khôi phục» đổi thành «Khôi phục Quyển 4», không có «Đặt ngoài Quyển», vì lõi luôn từ chối khôi phục riêng. **Bản thảo** đi cùng Quyển cũng vậy. Bản sao A20 chưa tách hai trường hợp, ghi Chỗ lệch.
  - Quyển đã **xóa vĩnh viễn** hoặc đã bị bỏ nhóm: hàng ghi Vị trí cũ là «Ngoài Quyển», khôi phục thì về thẳng ngoài Quyển, không hỏi. Hộp xóa vĩnh viễn Quyển nêu «1 Chương lưu trữ riêng của Quyển này được giữ lại, khi khôi phục sẽ về ngoài Quyển.» Lõi chưa có hàm xóa vĩnh viễn Quyển, ghi vào Bàn giao cho phiếu nối.
  - `sample.ts` có đủ cả hai: Quyển 4 đang ở Lưu trữ, «Bến đợi» Lưu trữ riêng, một Chương khác đi cùng Quyển; Quyển 4 có thêm một bản thảo đi cùng. Bản sao để hai Chương đi cùng, phiếu này một (ghi Chỗ lệch).
- Mọi hộp rộng 560 px, cỡ `preview` của [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md) (bản sao để Xóa vĩnh viễn 520 px, ghi Chỗ lệch).
- **Thứ tự hàng:** lượt mới nhất đứng đầu; trong một lượt, gốc trước, Chương đi cùng ngay sau theo thứ tự kể, rồi bản thảo. Phân trang đếm từng hàng, lượt được vắt sang trang sau. Tổng «N mục» đếm mọi hàng. «Đi cùng Quyển 4» suy từ lượt lưu trữ, không ghi bằng cờ.
- **`busy`** ở màn này là một lượt ghi chưa xong, theo A20: bảng vẫn hiện, hàng ở nguyên, dải có «Thử lại» làm lại đúng việc đó. (Cần xử lý và Tiến độ hiểu `busy` là chưa đọc được.)
- **«Xem trong Lưu trữ»** mở `#/p/archive?focus=<id>`: bỏ lọc, tới đúng trang, tô hàng.
- **Xóa vĩnh viễn** đóng thông báo Hoàn tác đang hiện của mục đó (`dismissToast`).
- **Trang Lưu trữ:** tìm, lọc theo loại và Truyện, 24 mục một trang, không có bộ chọn số mục (ghi Chỗ lệch); cột biểu tượng, Tên, Loại, Vị trí cũ, Ngày lưu trữ, Thao tác. Khôi phục xong giữ trang, lọc và focus sang hàng kế **còn lại** (khôi phục Quyển làm mất nhiều hàng một lúc). Chương và bản thảo đi cùng Quyển có hàng riêng; mục đi cùng Truyện chỉ là số ở hàng của Truyện. Hàng đi cùng **không** có «Xóa vĩnh viễn…», chỉ xóa được từ gốc.
- **«9 mục đi kèm» của Chương 12** là thứ đi theo Chương (bản thảo cấu thành, ghi chú, phiên bản), không phải mục của Lưu trữ: lưu trữ Chương chỉ thêm **một** hàng ở trang Lưu trữ. Phiếu nối lệnh cần một lệnh đọc số này, nêu ở Bàn giao.
- `MenuItem` không có chỗ ghi lý do mờ: ở `read_only` lý do nằm ở dải đầu trang, ghi Chỗ lệch.
- Hộp xóa mở vào nút Hủy (`Dialog` mặc định focus nút ×, màn tự chuyển); Enter không kích nút xóa. Tác động đổi giữa chừng thì phải «Xem trước lại» (`?case=stale`, gõ trên địa chỉ).
- **Tình huống** (`?state=`): `first`, `loading`, `read_only`, `busy`, `locked`, `off` (Wiki, Timeline tắt thì bỏ loại đó khỏi lọc), `many` (300 mục, và một Chương có 200 mục đi kèm chia theo nhóm), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`, `busy`, `locked`: câu của `ViewStateNotice`; `locked` thì ẩn bảng và truyền `onreopen`. `loading`: `LoadingState`. `first`, `off`, `many`, `no_match`: câu ở mục «Tình huống của màn này» của A20.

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

- [x] Ca ở Mục tiêu; mỗi lượt có Hoàn tác trả đúng vị trí cũ.
- [x] «Bến đợi» đặt ngoài Quyển: Chương về ngoài Quyển, Quyển 4 vẫn ở Lưu trữ. Chương đi cùng Quyển 4: không có nút khôi phục riêng, bấm «Khôi phục Quyển 4» thì cả Quyển và Chương đó về, «Bến đợi» vẫn ở Lưu trữ.
- [x] «Bến đợi» đặt ngoài Quyển rồi Hoàn tác: Chương trở lại Lưu trữ, vị trí cũ vẫn ghi Quyển 4, khôi phục lại vẫn hỏi như lần đầu. «Khôi phục cả Quyển 4 trước»: Quyển, Chương đi cùng, «Bến đợi» và bản thảo đi cùng đều về; Hoàn tác thì cả bốn trở lại Lưu trữ.
- [x] Khôi phục Quyển làm trống trang cuối: về trang trước, focus ở hàng còn lại.
- [x] Từ thông báo «Xem trong Lưu trữ»: bỏ lọc, hàng vừa thêm được tô và trong tầm nhìn.
- [x] Xóa Quyển rỗng; Quyển 3 (bốn Chương, một bản thảo) theo từng hộp, Hoàn tác trả đủ năm mục; «Lưu trữ cả Quyển…» trong hộp Xóa mở đúng hộp Lưu trữ, Hủy ở đó đóng hẳn và không xóa gì.
- [x] Quyển chỉ còn hai Chương ở Lưu trữ: hộp có câu nêu trên; xóa Quyển thì Vị trí cũ của hai Chương thành «Ngoài Quyển», Hoàn tác thì thuộc lại Quyển.
- [x] Xóa vĩnh viễn Quyển 4 rồi khôi phục «Bến đợi»: về ngoài Quyển, không hỏi.
- [x] Lưu trữ Chương 13, sang Lưu trữ xóa vĩnh viễn nó khi thông báo cũ còn hiện: thông báo đóng, không Hoàn tác được nữa.
- [x] Quyển ở hàng 24 của trang 1: Chương đi cùng ở đầu trang 2, vẫn ghi «Đi cùng Quyển 4».
- [x] Xóa vĩnh viễn Truyện: gõ sai tên thì nút khóa; gõ đúng không dấu thì mở khóa (`foldVi` ở `app/src/lib/text/fold-vi.ts`).
- [x] Khôi phục mục cuối của trang cuối: về trang trước, không hiện trang trống.
- [x] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: hộp rộng 560 px; nút Hủy và nút chính «Xóa 201 mục» luôn thấy khi có 200 mục đi kèm, ở cửa sổ 1.100 × 900; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #832, duyệt vòng 2 mã và hình Đạt; CI xanh sau một lần chạy lại, gộp `dc2f560` 25/12 17:21)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Đổi tên, gộp, lưu trữ hồ sơ Wiki đang dùng ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md)); Lịch sử cấu trúc; mở lại sau tắt đột ngột; xóa vai trò, Arc, bản ghi theo mốc. Nối lệnh thật (phiếu nối dây, dự kiến; lệnh Xóa vĩnh viễn còn chờ chốt).

## Bàn giao

- **Đã đọc** 11/11. Đọc thêm: cây khối và kiểu dáng của A20 mục 1 trong tệp HTML (Thiết kế dẫn tới); `UsageDialog` (P-B67), `ChapterRows` của `structure` (P-B79) để theo cùng cách đóng hộp và mở menu.
- **Đã xong** Hai màn mẫu `archive` và `archive-actions` ở `app/src/lib/features/archive/`. Luật nằm ở `archive.ts` (hàm thuần), màn nhận dữ liệu và `onrun(command)` qua props. Tham số xem thử: `?volume=`, `?case=stale`, `?branch=other` (không phải nhánh chính), `?focus=`.
- **Kiểm** `archive.spec.js` 49 ca, `archive.test.js` 9 ca. Kết quả bộ đầy đủ ở bình luận PR. Chờ Người kiểm xem hình trên Windows.
- **Cho phiếu nối lệnh**
  - Cần lệnh đọc số mục đi kèm của một Chương (bản thảo cấu thành, ghi chú, phiên bản): «9 mục» của Chương 12.
  - Lõi chưa có hàm xóa vĩnh viễn Quyển.
  - «Khôi phục Quyển 4 trước» gọi hai lượt; lượt sau lỗi thì màn đã báo Quyển về, Chương còn ở Lưu trữ.
  - Bản thảo đi theo Quyển chờ P-A66.
  - Màn nhận toàn bộ hàng rồi tự lọc, phân trang; nối lệnh có thể đổi sang đọc theo trang.
- **Hạn chế** Khôi phục mục thuộc một Timeline hay Truyện cũng đang ở Lưu trữ thì mẫu cho về thẳng, chưa hỏi.
- **Sửa sau duyệt vòng 1** Bất biến: lệnh trong hộp đã ghi xong thì kết quả được báo đúng một lần, dù hộp đóng xong hay màn bị gỡ trước; lệnh chưa ghi thì không báo gì. Trên mã cũ, 10 ca mới hoặc sửa đỏ (rời màn ngay trong lượt bấm, dải Thử lại còn sau Hoàn tác, nút xóa hiện sẵn ở kho chỉ đọc, chữ theo canvas), nay đạt.
- **Tiêu hao** 2 phiên; % hạn mức và ngữ cảnh không đo được trong phiên.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Đầu trang Lưu trữ | «Thư viện», hàng nhóm, nút về | Không vẽ | Vỏ Thư viện vẽ (P-B62) |
| Mục mỗi trang, ‹ 1/3 › | Có bộ chọn 12, 24, 48 | Không bộ chọn; `Pagination` dùng chung | Phiếu; thành phần có sẵn |
| Hàng đi cùng Quyển | Như mọi hàng | «Đi cùng Quyển 4», «Khôi phục Quyển 4», không Xóa vĩnh viễn | Phiếu, P-A60 |
| Quyển 4 | Hai Chương đi cùng | Một Chương, một bản thảo | Phiếu |
| Hộp hỏi nơi khôi phục | «Đặt vào Chương ngoài Quyển» | «Đặt ngoài Quyển» | Phiếu |
| Hộp Xóa vĩnh viễn | 520 px | 560 px | Phiếu |
| Đầu hộp | Đường dẫn trên tiêu đề, không nút × | Tiêu đề trước, có × | `Dialog` dùng chung |
| Menu | Có biểu tượng; lý do khi mờ | Không biểu tượng; lý do ở dải đầu trang | `MenuItem` không có chỗ |
| Trang Quyển 2, 3 | Hai bộ nút khác nhau | Cùng một bộ, có cả ⋯ và Lưu trữ | Một màn cho mọi Quyển |
| Ô tìm | Chữ gợi ý, kính lúp | Nhãn phía trên | `TextField` dùng chung |
| Đang tải, bận, khóa | Năm hàng chờ; câu riêng | `LoadingState`, `ViewStateNotice` | Phiếu |
| Lần đầu | Ô lọc mờ | Không có bộ lọc | Bảng tình huống A20 |
| Trang Quyển 3 | «Viết tiếp · Chương 28» | «Viết tiếp · Chương 29» | Cùng bản sao ghi Chương 28 «Xong nháp», Chương 29 «Đang viết»; Quyển 2 cũng trỏ Chương đang viết |
| Cột cuối của hàng tiêu đề | «Thao tác» cho trình đọc màn hình | Không có | Bảng là danh sách, hàng tiêu đề ẩn với trình đọc; mỗi nút đã đọc kèm tên mục |
| Công cụ tắt | Không có câu | Một câu «Các mục vẫn còn trong kho» | Bảng tình huống A20 |

**Câu hỏi cho TL**

1. Bản thảo lưu trữ riêng mà Quyển của nó cũng ở Lưu trữ: phiếu chỉ nói về Chương. Đã chọn hỏi cùng hộp, lựa chọn sau là «Đặt vào Bản thảo của Truyện». Người duyệt vòng 1 xác nhận đúng theo bảng «Khôi phục về đâu».
2. Danh mục `KIND` chưa có mã cho Timeline và thẻ Wiki. Màn mẫu dùng tạm `tl_timeline`, `wiki_tag`; phiếu nối lệnh cần mã chính thức.
