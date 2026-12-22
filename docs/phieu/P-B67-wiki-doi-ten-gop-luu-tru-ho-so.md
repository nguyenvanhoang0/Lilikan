# P-B67 · Wiki: đổi tên, gộp và lưu trữ hồ sơ đang dùng

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Wiki
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B67`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 85–146 | 85–146 | 490 |
| 3 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | Tình huống chung | 286–317 | 419 |
| 4 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | 10 · Bảng tương tác | 358–373 | 371 |

## Mục tiêu

Hồ sơ «Ông Sáu» đang dùng ở 30 chỗ: 12 liên kết, 8 mệnh đề, 6 quan hệ, 4 bản ghi. Đổi tên thành «Ông Bảy» có bật thay chữ thì thấy trước 12 vị trí; gộp với «Sáu lái đò» thì thấy hồ sơ giữ lại nhận gì; lưu trữ thì thấy 30 chỗ vẫn trỏ tới và hiện tên cũ.

## Phạm vi sửa

`app/src/lib/features/wiki-usage/` (mới), `app/tests/wiki-usage.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A20-Luu-tru-xoa-khoi-phuc.dc.html` (mục 2). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `wiki-usage` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `wiki_usage.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Đang được dùng:** bốn nhóm kèm số, mở từng nhóm xem vị trí.
- **Đổi tên…** cách «Sửa tên», ô «Thay chữ trong bản văn» tắt sẵn; bật thì chỉ đếm liên kết đã xác nhận của đúng hồ sơ này. Cách «Đổi tên từ mốc» cần Dữ kiện theo mốc nên chưa hiện.
- **Gộp với hồ sơ khác…:** chọn hồ sơ, chọn bên giữ lại, xem trước, «Gộp hai hồ sơ», có Hoàn tác. Dưới 40 điểm giống nhau thì nêu lý do và hỏi xác nhận lần hai (A1.2 #100); điểm lấy từ bản mẫu.
- **Lưu trữ…** xem trước rồi mới làm; «Xem trong Lưu trữ» gọi hàm truyền vào.
- Số chỗ dùng đổi khi hộp đang mở: báo, khóa nút chính, có «Xem trước lại».
- **Tình huống** (`?state=`): `first` (hồ sơ chưa dùng ở đâu), `loading` (đang kiểm chỗ dùng), `read_only`, `off`, `busy`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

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

- [ ] Ca ở Mục tiêu; Hoàn tác từng lượt trả đúng tên, số chỗ dùng.
- [ ] Hai hồ sơ cùng tên «Ông Sáu»: đổi tên một hồ sơ, hồ sơ kia và chữ chưa xác nhận giữ nguyên.
- [ ] Hồ sơ chưa dùng ở đâu: Lưu trữ làm ngay kèm Hoàn tác, không có hộp.
- [ ] Chỗ dùng đổi giữa chừng: không ghi gì cho tới khi xem trước lại.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: hộp rộng 520–560 px, nút chính nêu tên việc và luôn thấy khi danh sách dài; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Xóa vĩnh viễn ([P-B80](P-B80-luu-tru-xoa-khoi-phuc.md)); đổi tên từ mốc; so từng trường khi gộp; việc sinh ra ở Cần xử lý. Nối lệnh thật (P-B47, dự kiến).

## Bàn giao
