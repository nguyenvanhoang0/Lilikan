# P-B80 · Lưu trữ, xóa và khôi phục

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện (nhóm Lưu trữ), trang Quyển
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): Xóa Quyển theo lõi, khôi phục chỗ khác là dữ liệu mẫu. Sửa 23/12 (TL) theo mô phỏng #657, chủ dự án đồng ý 14:01: cỡ hộp dùng chung, Quyển còn bản thảo chặn cả hai cách, dòng kết quả sau Xóa vĩnh viễn, câu từng tình huống. Sửa 24/12 (TL) theo báo cáo định kì 08:30, chủ dự án đồng ý 09:23: đặt ngoài Quyển theo lõi P-A60, phân biệt Chương Lưu trữ riêng với Chương đi cùng Quyển.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #657 đã duyệt 23/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B80`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 9–84 | 9–84 | 546 |
| 3 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | Khôi phục về đâu | 269–285 | 468 |
| 4 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | Tình huống chung | 286–317 | 419 |
| 5 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | 8 · Nguyên tắc | 318–327 | 226 |
| 6 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | 10 · Bảng tương tác | 358–373 | 371 |
| 7 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 110–119 | 110–119 | 45 |
| 8 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 251–268 | 251–268 | 518 |
| 9 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 374–394 | 374–394 | 522 |

## Mục tiêu

Xóa Chương 13 không kéo theo gì: đi ngay, thông báo có Hoàn tác. Xóa Chương 12 có 9 mục đi kèm: hộp nêu từng nhóm, nút «Xóa 10 mục». Vào Lưu trữ, khôi phục «Bến đợi» khi Quyển của nó cũng đang ở Lưu trữ: hỏi khôi phục Quyển trước hay đặt ngoài Quyển.

## Phạm vi sửa

`app/src/lib/features/archive/` (mới), `app/tests/archive.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`; cỡ `preview` 560 px của `Dialog.svelte` đã có trên `main` (P-B67, #653), không sửa tệp này. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A20-Luu-tru-xoa-khoi-phuc.dc.html` (mục 1, 7, 8, 11 và phần Lưu trữ của mục 2). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `archive` (`library`); `archive-actions` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `archive.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Xóa và Lưu trữ đều đưa vào Lưu trữ.** «Xóa vĩnh viễn…» chỉ có ở trang Lưu trữ; Truyện thì phải gõ tên. Xóa vĩnh viễn một hồ sơ Wiki còn chỗ dùng thuộc phiếu này: xong thì hiện dòng kết quả (`role="status"`) ở đầu trang Lưu trữ với nút «Xem 30 việc trong Cần xử lý», gọi hàm truyền vào, không có Hoàn tác (màn ở [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md)).
- **Màn `archive-actions`** là trang Quyển mẫu có ⋯, chuột phải, Shift+F10 và Delete trên hàng đang focus; Delete không chạy trong ô nhập hay khi đang ghép Telex.
- **Quyển** theo lõi (`lib_volume_delete`): có nội dung thì chọn «Đưa Chương lên Truyện» hoặc «Lưu trữ cả Quyển»; Quyển rỗng thì xóa hẳn, có Hoàn tác, thông báo **không** có «Xem trong Lưu trữ». Quyển rỗng là không Chương, không bản thảo, không cảnh dự kiến. Quyển còn bản thảo chưa thành Chương thì **chặn cả hai cách** như lõi: nêu lý do và nút mở danh sách bản thảo (bản sao có ba nơi giữ nội dung, ghi Chỗ lệch). Sau «Lưu trữ cả Quyển», trang Quyển hiện «Quyển đang ở Lưu trữ». «Lưu trữ cả Quyển» chỉ hiện ở nhánh chính.
- **Khôi phục Chương khi Quyển của nó đang ở Lưu trữ** theo lõi ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) Bất biến 3), có hai trường hợp:
  - Chương vào Lưu trữ **riêng**, trước Quyển («Bến đợi» ở Mục tiêu): hộp hỏi «Khôi phục Quyển trước» hay «Đặt ngoài Quyển» (`outside_volume = true`).
  - Chương vào Lưu trữ **cùng** Quyển: hàng ghi «Đi cùng Quyển 4», nút «Khôi phục» đổi thành «Khôi phục Quyển 4», không có «Đặt ngoài Quyển», vì lõi luôn từ chối khôi phục riêng. Bản sao A20 chưa tách hai trường hợp, ghi Chỗ lệch.
  - `sample.ts` có đủ cả hai: Quyển 4 đang ở Lưu trữ, «Bến đợi» Lưu trữ riêng, một Chương khác đi cùng Quyển.
- Mọi hộp rộng 560 px, cỡ `preview` của [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md) (bản sao để Xóa vĩnh viễn 520 px, ghi Chỗ lệch).
- **Trang Lưu trữ:** tìm, lọc theo loại và Truyện, 24 mục một trang, không có bộ chọn số mục (ghi Chỗ lệch); cột biểu tượng, Tên, Loại, Vị trí cũ, Ngày lưu trữ, Thao tác. Khôi phục xong giữ trang, lọc và focus sang hàng kế.
- `MenuItem` không có chỗ ghi lý do mờ: ở `read_only` lý do nằm ở dải đầu trang, ghi Chỗ lệch.
- Hộp xóa mở vào nút Hủy (`Dialog` mặc định focus nút ×, màn tự chuyển); Enter không kích nút xóa. Tác động đổi giữa chừng thì phải «Xem trước lại» (`?case=stale`, gõ trên địa chỉ).
- **Tình huống** (`?state=`): `first`, `loading`, `read_only`, `busy`, `locked`, `off` (Wiki, Timeline tắt thì bỏ loại đó khỏi lọc), `many` (300 mục, và một Chương có 200 mục đi kèm chia theo nhóm), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`, `busy`, `locked`: câu của `ViewStateNotice`; `locked` thì ẩn bảng và truyền `onreopen`. `loading`: `LoadingState`. `first`, `off`, `many`, `no_match`: câu của bảng Tình huống chung A20.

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

- [ ] Ca ở Mục tiêu; mỗi lượt có Hoàn tác trả đúng vị trí cũ.
- [ ] «Bến đợi» đặt ngoài Quyển: Chương về ngoài Quyển, Quyển 4 vẫn ở Lưu trữ. Chương đi cùng Quyển 4: không có nút khôi phục riêng, bấm «Khôi phục Quyển 4» thì cả Quyển và Chương đó về, «Bến đợi» vẫn ở Lưu trữ.
- [ ] Từ thông báo «Xem trong Lưu trữ»: bỏ lọc, hàng vừa thêm được tô và trong tầm nhìn.
- [ ] Xóa Quyển rỗng; Quyển có hai Chương theo từng lựa chọn; Quyển còn một bản thảo: cả hai cách đều bị chặn, có lý do.
- [ ] Xóa vĩnh viễn Truyện: gõ sai tên thì nút khóa; gõ đúng không dấu thì mở khóa.
- [ ] Khôi phục mục cuối của trang cuối: về trang trước, không hiện trang trống.
- [ ] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: hộp rộng 560 px; nút Hủy và nút chính «Xóa 201 mục» luôn thấy khi có 200 mục đi kèm, ở cửa sổ 1.100 × 900; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Đổi tên, gộp, lưu trữ hồ sơ Wiki đang dùng ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md)); Lịch sử cấu trúc; mở lại sau tắt đột ngột; xóa vai trò, Arc, bản ghi theo mốc. Nối lệnh thật (phiếu nối dây, dự kiến; lệnh Xóa vĩnh viễn còn chờ chốt).

## Bàn giao
