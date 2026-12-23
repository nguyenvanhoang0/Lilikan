# P-B67 · Wiki: đổi tên, gộp và lưu trữ hồ sơ đang dùng

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Wiki
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 theo mô phỏng [#615](https://github.com/nguyenvanhoang0/Lilikan/pull/615) và báo cáo định kì 23/12 01:30 (chủ dự án đồng ý 08:51).

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #615 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 4.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B67`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | dòng 85–146 | 85–146 | 490 |
| 3 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | Tình huống chung | 286–317 | 419 |
| 4 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | 10 · Bảng tương tác | 358–373 | 371 |
| 5 | `docs/thiet-ke/van-ban/A20-Luu-tru-xoa-khoi-phuc.md` | 11 · Ca kiểm và phần còn chờ chốt | 374–408 | 833 |
| 6 | `docs/thiet-ke/bang/A20-Luu-tru-xoa-khoi-phuc.dc.html` | dòng 763–842 | 763–842 | 1.842 |
| 7 | `app/src/lib/ui/overlay/Dialog.svelte` | dòng 12–49 | 12–49 | 162 |
| 8 | `app/src/lib/ui/overlay/Dialog.svelte` | dòng 130–160 | 130–160 | 79 |
| 9 | `app/src/lib/shell/view-state.ts` | dòng 1–19 | 1–19 | 60 |

## Mục tiêu

Hồ sơ «Ông Sáu» đang dùng ở 30 chỗ: 12 liên kết, 8 mệnh đề, 6 quan hệ, 4 bản ghi. Đổi tên thành «Ông Sáu Bến Gió» có bật thay chữ thì thấy trước 12 vị trí; gộp với «Ông lái đò» thì thấy hồ sơ giữ lại nhận gì; lưu trữ thì thấy 30 chỗ vẫn trỏ tới và hiện tên cũ.

## Phạm vi sửa

`app/src/lib/features/wiki-usage/` (mới), `app/tests/wiki-usage.spec.js` (mới), `app/src/lib/ui/overlay/Dialog.svelte` (chỉ thêm một cỡ 560 px, ghi lý do trong PR), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A20-Luu-tru-xoa-khoi-phuc.dc.html` (mục 2). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `wiki-usage` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `wiki_usage.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Đang được dùng:** bốn nhóm kèm số, mở từng nhóm xem vị trí.
- **Đổi tên…** cách «Sửa tên», ô «Thay chữ trong bản văn» tắt sẵn; bật thì chỉ đếm liên kết đã xác nhận của đúng hồ sơ này, theo `profile_id`: 12 vị trí trong mẫu. Bản sao ghi 30 vì cộng cả mệnh đề, quan hệ và bản ghi; ba nhóm đó không phải chữ trong bản văn, đây là chỗ lệch có chủ ý. Ô «Giữ tên cũ làm bí danh» bật sẵn; Hoàn tác trả cả bí danh. Cách «Đổi tên từ mốc» cần Dữ kiện theo mốc nên chưa hiện.
- **Gộp với hồ sơ khác…:** chọn hồ sơ, xem trước, «Gộp hai hồ sơ», có Hoàn tác. Hồ sơ đang mở luôn là bên giữ lại. Đích mẫu «Ông lái đò» («Sáu lái đò» đã gộp sẵn trong bộ mẫu, không dùng lại). Dưới 40 điểm giống nhau thì nêu lý do và hỏi xác nhận lần hai (A20 mục 11); điểm lấy từ bản mẫu, ví dụ «Bà Tư». Hồ sơ của Truyện khác và hồ sơ khác loại thì chặn, kèm lý do.
- **Hoàn tác gộp bị từ chối** (`?case=undo_conflict`): «Không hoàn tác được vì đã sửa chỗ dùng sau khi gộp. Hai hồ sơ giữ như sau khi gộp.», kèm «Xem chỗ đã sửa».
- **Đổi biểu tượng…** hiện trong ⋯ và gọi hàm truyền vào.
- **Lưu trữ…** xem trước rồi mới làm; «Xem trong Lưu trữ» gọi hàm truyền vào.
- Số chỗ dùng đổi khi hộp đang mở: báo, khóa nút chính, có «Xem trước lại». Kích bằng tham số riêng của màn `?case=stale`, như P-B80; không thêm tình huống vào vỏ.
- **Hộp:** cỡ mới 560 px trong `Dialog.svelte`, tên do người làm đặt; ba cỡ cũ giữ nguyên. P-B80 dùng lại cỡ này.
- **Trang** đặt `place: "page"` không có lề từ khung, màn tự đặt lề theo `.main.wp` của bản sao. Không import `features/wiki-browse/`.
- **Tình huống** (`?state=`): `first` (hồ sơ chưa dùng ở đâu; hộp Đổi tên mờ ô thay chữ, câu «Chưa có vị trí đã xác nhận. Chỉ cập nhật tên hồ sơ.»), `loading` (đang kiểm chỗ dùng), `read_only`, `off`, `busy`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; Hoàn tác trên thông báo của từng lượt trả đúng tên, bí danh, số chỗ dùng.
- [x] Gộp với hồ sơ Truyện khác, khác loại: bị chặn, có lý do. «Bà Tư» dưới 40 điểm: hỏi lần hai. `undo_conflict`: đúng câu ở Hợp đồng, hai hồ sơ giữ như sau khi gộp.
- [x] Hai hồ sơ cùng tên «Ông Sáu»: đổi tên một hồ sơ, hồ sơ kia và chữ chưa xác nhận giữ nguyên.
- [x] Hồ sơ chưa dùng ở đâu: Lưu trữ làm ngay kèm Hoàn tác, không có hộp.
- [x] Chỗ dùng đổi giữa chừng: không ghi gì cho tới khi xem trước lại.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng hoặc của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: hộp rộng 520–560 px, nút chính nêu tên việc và luôn thấy khi danh sách dài; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Hộp xem trước mở vào nút Hủy. Đóng hộp bằng Esc thì focus về nút đã mở; hộp mở từ ⋯ thì về ⋯. Gộp xong focus tiêu đề hồ sơ giữ lại. Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Theo hệ thống ở chế độ sáng (`sys`) và Tối (`dark`) đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #653, duyệt vòng 1 Đạt, CI xanh ở `8744f8c`, gộp `dbb6165` 23/12)
- [ ] **Người kiểm:** xem hình trên Windows. (chờ người kiểm)

## Không làm

Xóa vĩnh viễn ([P-B80](P-B80-luu-tru-xoa-khoi-phuc.md)); đổi tên từ mốc; so từng trường khi gộp; việc sinh ra ở Cần xử lý. Nối lệnh thật (P-B47, dự kiến).

## Bàn giao

- **Đã đọc:** 9/9, cộng phần HTML và CSS của A20 mục 2 (dòng 298–335, 483–500, canvas `1797934975-45c6`), `FeatureFrame`, `Toast`, `MenuButton`, `Dropdown`.
- **Đã xong:** `#/p/wiki-usage` trên dữ liệu mẫu, đủ tình huống và hai ca `?case=stale`, `?case=undo_conflict`. `Dialog.svelte` thêm cỡ `preview` 560 px, P-B80 dùng lại. Ảnh ở `app/screenshots/P-B67/`.
- **Kiểm:** `app/tests/wiki-usage.spec.js` 23 ca; 20 ca màn hình đỏ khi chưa đăng ký màn, 3 ca phép tính. Kết quả bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Còn mở:** nối lệnh thật (P-B47, dự kiến): thay `sample.ts`, giữ props của `WikiUsage.svelte`. Lệnh ghi gửi `expected_rev`; lõi chưa có kiểu xem trước chỗ dùng, gộp và Hoàn tác.
- **Câu mới cần TL xem:** «Hồ sơ chưa được dùng ở đâu.», «Hồ sơ đang ở Lưu trữ.» (khi không có chỗ dùng), «Hai hồ sơ ít giống nhau. Vẫn gộp «…» vào «…»?», «Các chỗ dùng hồ sơ đã đổi. Xem lại ảnh hưởng trước khi gộp.»
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Thay chữ | 30 vị trí, nhãn đổi theo số | 12 liên kết, nhãn «Thay chữ trong bản văn» | Hợp đồng |
| Hàng «Cách đổi» | Hai nút đoạn | Không vẽ | «Đổi tên từ mốc» chưa hiện, còn một cách |
| Thẻ «Đang được dùng» | Bốn dòng số | Bốn nhóm mở được | Hợp đồng |
| Đường dẫn trong hộp | Trên tiêu đề | Dưới tiêu đề | `Dialog` chung đặt tiêu đề ở đầu |
| Dải chỉ đọc | «Kho chỉ mở đọc. Tên và bí danh…» | Câu của `ViewStateNotice` | Hợp đồng |
| «Đổi biểu tượng…» khi chỉ đọc | Vẫn bấm được | Mờ | Nghiệm thu: mọi lệnh ghi mờ đi |
| Dữ liệu «Ông Sáu» | Chưa có bí danh | Hai bí danh, tóm tắt của `SAMPLE_WORKSPACE` | Hợp đồng |
| Menu ⋯ | Có biểu tượng ở ba lệnh | Không có | `MenuItem` chung chưa có trường biểu tượng, ngoài phạm vi (TL ghi khi đóng phiếu) |
| Ghi chú ở Đổi tên | «Chỉ đếm neo đã xác nhận…» | «liên kết» | Chữ của phiếu (TL ghi) |
| Gộp khác loại, bên giữ lại | Loại chỉ là một phần của điểm giống; đổi được bên giữ lại (A1.2 #73, F7) | Khác loại thì chặn; hồ sơ đang mở là bên giữ lại | Quyết định TL 23/12 14:01: mẫu giữ nguyên, P-B47 làm theo #73 và F7 |

**Câu hỏi cho TL**

1. Hộp Đổi tên mở vào nút Hủy như hai hộp kia theo Nghiệm thu. Có đổi sang ô «Tên mới» không?
2. Enter trong ô «Tên mới» (không ghép chữ): đã chọn là lưu.
3. Ngưỡng giống nhau 40 và 70 chưa có trong `tham_so_mac_dinh.toml`. Hiện chỉ ở `sample.ts`.
