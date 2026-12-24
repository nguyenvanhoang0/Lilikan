# P-B85 · Màn nhập gói và xuất Markdown

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, trang Truyện
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL) theo báo cáo định kì 08:30, chủ dự án đồng ý 14:01: lỗi theo mã và lý do, «Nhận từ gói» khi nối lệnh. Sửa 23/12 (TL) theo mô phỏng #682, chủ dự án đồng ý 22:07: mặc định của dòng xung đột, «Áp cho tất cả», hai câu báo đã có khóa, nút theo bảng lỗi. Sửa 24/12 theo Quyết định TL trên #719, chủ dự án đồng ý 09:23: mục không chép riêng được, dòng mẫu thứ năm, câu nối lệnh.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #682 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B85`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | Nhập gói: xem trước | 160–181 | 147 |
| 3 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | Nhập gói: mục trùng | 182–202 | 247 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 203–228 | 203–228 | 142 |
| 5 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | Thẻ việc nền | 230–253 | 164 |
| 6 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | Bảng lỗi | 254–274 | 350 |
| 7 | `app/src/lib/ui/basic/BackgroundJob.svelte` | dòng 5–59 | 5–59 | 93 |
| 8 | `app/src/lib/features/settings/backup-text.ts` | dòng 128–209 | 128–209 | 242 |

## Mục tiêu

Tác giả chọn gói «Mua-gio-chuong.lilikan»: trước khi ghi gì, thấy 14 mục mới, 120 mục trùng hệt, 4 mục khác nhau, 1 xung đột. Năm mục cần chọn: bốn mục khác nhau mặc định Giữ trong kho, một xung đột mặc định Bỏ mục này. Ở màn xuất, chọn Quyển 2 và thư mục, thẻ việc nền chạy rồi báo số tệp.

## Phạm vi sửa

`app/src/lib/features/transfer/` (mới), `app/tests/transfer.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/B4-Cai-dat.dc.html` (các khối Nhập gói: xem trước, Nhập gói: mục trùng, Xuất Markdown, Bảng lỗi). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `import-package` (`settings`); `export-markdown` (`settings`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `transfer.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Nhập gói ba bước:** xem trước, chọn cách xử lý, thẻ việc nền. Trùng hết thì «Không có gì mới»; không có mục khác nhau thì bỏ bước hai, nút chính là «Nhập».
- **Mục trùng:** Giữ trong kho (mặc định), Nhận từ gói, Tạo bản sao; xung đột định danh chỉ có Bỏ mục này (mặc định), Tạo bản sao. «Áp cho tất cả» chưa chọn gì cho tới khi bấm, và chỉ đổi những dòng có lựa chọn đó: Giữ trong kho, Nhận từ gói bỏ qua dòng xung đột; Tạo bản sao áp mọi dòng trừ dòng bị chặn, dòng đó giữ lựa chọn cũ. Mẫu vẽ đủ ba lựa chọn ở mọi loại (chủ dự án chốt 23/12 14:01).
- **Mục không chép riêng được:** lõi chặn sao chép ở một số mục và báo trước trong `ImportPreview.copy_restrictions`. `ImportItem.copy_blocked` là câu lý do, trống khi chép được; `choicesFor()` bỏ `copy` khi có giá trị, nên xung đột định danh bị chặn chỉ còn «Bỏ mục này». Ở dòng đó «Tạo bản sao» vẫn hiện nhưng mờ, kèm một dòng lý do. Mẫu có một dòng như vậy: «Chương này vào Lưu trữ cùng Quyển 3. Muốn có bản sao thì chép cả Quyển.»
- **Xuất Markdown:** Chương, Quyển, Truyện; ô «Gồm cả Chương đang ở Lưu trữ»; thư mục đích. Tệp đã có thì hỏi trước khi thay, dùng lại bốn khóa `studio.export.keep_old`, `replace_confirm`, `replace_description`, `replace_title` của P-B51. Kết quả xuất mẫu có một tệp bị rút gọn tên. `?error=io.unreadable.missing_asset` dùng số mẫu 3.
- **Lỗi:** mỗi ca một câu và một nút theo bảng lỗi; mở bằng `?error=<mã>` hoặc `?error=<mã>.<lý do>`, ví dụ `io.unreadable.target_lost`. Câu lấy từ khóa `loi.*` có sẵn, không viết câu mới dưới `transfer.`. TL đã thêm hai câu còn thiếu vào `app/src/lib/i18n/vi.json` 23/12: `loi.io.unreadable.missing_asset` (tham số `count`) và `studio.export.truncated_names`. Hàm ánh xạ mã, lý do sang câu và nút nhận qua props, cùng dạng kết quả với `backupError()` của `features/settings/backup-text.ts`, để phiếu nối dây đưa hàm đó vào (RG-06 cấm import chéo, kể cả `middlePath()` cùng tệp: chép phần cắt giữa vào thư mục này). Hàm giả ở `sample.ts` theo đúng bảng lỗi B4: `io.legacy_encoding` và `io.unreadable` có nút «Chọn tệp khác…». `backupError()` nay trả «Đóng» ở hai mã đó khi không phải phục hồi; phiếu nối dây sửa trước khi đưa vào. `conflict.state` kèm `exists` khi xuất thì hiện câu hỏi thay tệp, không hiện dòng bảng lỗi. Thẻ dùng `BackgroundJob` có sẵn, không có phần trăm.
- Chỗ bảng ghi «Cần chốt» thì bỏ phần đó, không thêm trường. «Mở thư mục» chưa có lệnh nên không hiện.
- **Tình huống** (`?state=`): `loading` (đang kiểm gói), `read_only`, `many` (500 mục khác nhau). Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; gói thật trên đĩa.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] «Áp cho tất cả» Nhận từ gói rồi đổi riêng một mục: chỉ mục đó khác.
- [x] «Áp cho tất cả» Tạo bản sao: dòng bị chặn giữ lựa chọn cũ, bốn dòng kia đổi; yêu cầu gửi đi không có `copy` cho dòng đó. «Tạo bản sao» của dòng đó mờ, có câu lý do.
- [x] Quay lại từ bước hai: lựa chọn còn nguyên.
- [x] Dừng việc giữa chừng: câu nêu mục đã nhập vẫn giữ, có «Chạy lại».
- [x] Đủ mười hai mã của Bảng lỗi hiện đúng câu và nút, gồm các dòng theo lý do. «Tên tệp bị rút gọn» không phải lỗi: hiện câu ở kết quả xuất, không có nút cho tới khi có lệnh mở thư mục.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: 500 mục khác nhau cuộn trong bảng, đầu bảng và nút Nhập luôn thấy; đường dẫn dài cắt giữa; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #719, duyệt vòng 2 Đạt, CI xanh, gộp `d4da572` 24/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Nhập .docx, .md, .txt; phục hồi toàn Thư viện (P-B26); màn 4c nối lại thư mục; chuyển kho. Nối lệnh thật (phiếu nối dây, dự kiến: chỉ hiện «Nhận từ gói» cho loại bản ghi mà lõi thay được, vì codec mô-đun nay trả `conflict.state`; `vault_import_preview`, `vault_import`, `vault_export` đã có; đưa `copy_restrictions`, `conflicts`, `child_groups` vào `VaultImportPreviewRes`, nay chưa có, và chỉ cho «Tạo bản sao» ở mục không bị chặn).

## Bàn giao

- **Đã đọc:** 8/8, cộng HTML và CSS của B4 mục 4–8 (kích thước, token), B4 mục 9 (văn bản: «Bỏ mục này» là không gửi quyết định), mô phỏng #682. Mở mã `lib/shell/`, `Dialog`, `Dropdown`, `SegmentedControl` để lấy chữ ký và cách trả focus.
- **Đã xong:** `#/p/import-package` và `#/p/export-markdown` trên dữ liệu mẫu, theo canvas `1798042426-8033`. Ngoài các tình huống của Hợp đồng, có `?case=same`, `new_only`, `partial` cho màn nhập; `?state=first` ở màn xuất là chưa chọn thư mục. Ảnh ở `app/screenshots/P-B85/`.
- **Kiểm:** `app/tests/transfer.spec.js` 42 ca; 39 ca đầu có 36 ca đỏ khi chưa đăng ký màn (ba ca còn lại thử luật trong `transfer.ts`). Sửa vòng 1 thêm ba ca, chạy trên `17fca36`: phông rộng (DejaVu Sans) đỏ, nhóm lựa chọn cao 66 px; Tab ngược đỏ, đầu bảng che 28 px; Tab xuôi là hồi quy, xanh trên mã cũ. Sửa theo Quyết định TL 24/12 thêm ba ca, nay 45 ca; trên `2037019` ba ca đó và hai ca đếm dòng đỏ. Bỏ riêng phần lọc `copy` hoặc phần làm mờ thì ca tương ứng đỏ. Kết quả bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Còn mở:** phiếu nối dây (dự kiến) thay `sample.ts`, giữ props của `ImportPackage.svelte`, `ExportMarkdown.svelte`. `VaultImportMatch` chưa có tên mục, hai mốc sửa; kết quả xem trước chưa có số mục mới và ngày tạo gói. Câu lý do của `copy_blocked` dựng từ `parent_kind`, `parent_id`, `reason_key`; mới có câu cho Quyển.
- **Ngoài phạm vi:** `app/src/lib/ui/basic/SegmentedControl.svelte` thêm `disabled` tùy chọn cho từng lựa chọn, vì thành phần chung chưa làm mờ riêng được một lựa chọn; nơi gọi cũ không đổi.
- **Tiêu hao:** 3 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Bảng mục trùng | Không giới hạn chiều cao | Cao tối đa nửa cửa sổ, đầu bảng và hàng nút dính | Nghiệm thu |
| Dòng không chép riêng được | Không có | «Tạo bản sao» mờ, câu lý do dưới nhóm lựa chọn | Quyết định TL 24/12 |
| Cỡ chữ | Tiêu đề 17 px, số đếm 22 px | 15 px, 18,5 px | Token |
| Nút phụ | Không viền | `Button` thường, có viền | `Button` chưa có kiểu không viền |
| Dropdown Truyện, Quyển | Chữ thường | Chữ đậm | `Dropdown` có sẵn |
| Câu tên tệp rút gọn | «Một tên tệp được rút gọn… Nội dung đầy đủ.» | Câu `studio.export.truncated_names` | Hợp đồng |
| «Mở thư mục» | Có ở kết quả và thẻ | Không có | Chưa có lệnh |
| Thu gọn thẻ | Ô trên thanh trạng thái | Ô ở đúng góc của thẻ | Màn mẫu không có thanh trạng thái |

**Câu hỏi cho TL**

1. Câu cho gói có phần chưa hiểu: bản sao chỉ mô tả, chưa có chữ. Đã viết «Lilikan chưa hiểu phần {parts} nên giữ nguyên phần đó trong gói. Các phần còn lại được nhập.» Dùng câu này không? **TL trả lời 24/12 (chủ dự án đồng ý 13:50):** dùng câu này.
2. Thẻ nhập xong chưa có hình. Đã ghi «Xong · {count} mục», đếm mục mới cùng mục nhận từ gói và tạo bản sao; «Đóng» thì rời màn. Đúng ý không? **TL trả lời 24/12 (chủ dự án đồng ý 13:50):** đúng, giữ cách đếm và cách đóng này.
3. `Dialog` chung: mở lại hộp trong khoảng 5 ms sau Esc thì hộp mới bị đóng theo sự kiện `close` đến trễ. Người dùng khó gặp, chỉ thấy ở bộ thử, chưa sửa vì ngoài phạm vi. Có cần phiếu không? TL trả lời 24/12: lỗi ở `Dialog.svelte`, không thuộc PR này; đã sửa ở #737.
