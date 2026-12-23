# P-B66 · Wiki: tạo và soạn hồ sơ

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (tab Wiki)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 theo mô phỏng [#614](https://github.com/nguyenvanhoang0/Lilikan/pull/614) và báo cáo định kì 23/12 01:30 (chủ dự án đồng ý 08:51).

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #614 đã duyệt 23/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B66`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 9–40 | 9–40 | 590 |
| 3 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | dòng 42–107 | 42–107 | 388 |
| 4 | `docs/thiet-ke/van-ban/A15-Soan-Wiki.md` | 3 · Quy tắc | 126–145 | 1.211 |
| 5 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 68–117 | 68–117 | 337 |
| 6 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | Tình huống chung | 209–239 | 410 |
| 7 | `docs/quy-trinh/thiet-ke-man.md` | dòng 55–61 | 55–61 | 125 |
| 8 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 135–165 | 135–165 | 317 |
| 9 | `app/src/lib/editor/DocEditor.svelte` | dòng 15–47 | 15–47 | 105 |
| 10 | `app/src/lib/samples/workspace.json` | dòng 1077–1195 | 1077–1195 | 258 |

## Mục tiêu

Mở `#/p/wiki-new` là có ngay trang trống với ô tên. Gõ «Ông Sáu»: dải báo tên đã có, hai lựa chọn Mở hồ sơ đó, Vẫn tạo hồ sơ mới. Đổi thành «Bà Tư», gắn nhãn Nhân vật, thêm mục Tính cách và động cơ, điền hai trường, ẩn một trường rồi hiện lại.

## Phạm vi sửa

`app/src/lib/features/wiki-edit/` (mới), `app/tests/wiki-edit.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A15-Soan-Wiki.dc.html` (mục 1–3) và `docs/thiet-ke/bang/A23-Wiki-va-Menh-de.dc.html` (mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `wiki-new` (`tab`); `wiki-edit` (`tab`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `wiki_edit.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Tạo không qua biểu mẫu:** trang mở như một tài liệu (A15 mục 1), không có ô Loại và nút «Tạo hồ sơ» của màn A23; ghi chỗ này vào Chỗ lệch bản sao. Hồ sơ vào danh sách khi ô tên có chữ và mất focus hoặc nhấn Enter. Đang có dải trùng tên thì chờ tác giả chọn «Vẫn tạo hồ sơ mới».
- **Địa chỉ:** `wiki-edit?profile=<id>`; thiếu `profile` thì mở «Con đò của ông Sáu».
- **Mục Wiki ▾:** gắn nhãn (chọn được nhiều), đi tới mục, thêm hoặc bỏ mục theo bảng mục của A15 mục 1. Bỏ mục, Ẩn trường đều giữ nội dung và có «Hiện lại». Ẩn trường áp cho cả Truyện, không riêng hồ sơ đang mở (cột `hidden` ở `wiki_attribute_defs`); dải báo nói rõ điều đó.
- **Hai cách soạn:** Bản thảo (viết liền, dùng `DocEditor`) và Điền trường (hai cột). Đổi qua lại không mất chữ. Bản thảo chỉ viết bài theo mục; gán chữ vào trường (gạch liền, gạch đứt) để phiếu sau. `read_only` tắt sửa bằng `docEditor()?.editor.setEditable(false)` từ thư mục này, không sửa `DocEditor`.
- **⋯ của mục:** «Tách thành hồ sơ riêng…», «Trích dẫn từ hồ sơ khác…», «Bỏ mục». «Tách» chỉ hiện ở mục viết tại chỗ và tách đúng mục đó: chỗ cũ thành một dòng trích dẫn. Hoàn tác xóa hồ sơ vừa tạo và trả nội dung về đúng vị trí. Hồ sơ mẫu «Con đò của ông Sáu» có mục «Chèo đò ngược con nước», thêm trong `sample.ts`.
- **Trùng tên:** so `foldVi` của tên đã bỏ khoảng trắng hai đầu với tên chính và bí danh của hồ sơ trong Truyện, bỏ chính hồ sơ đang soạn. Khớp đủ dấu xếp trước. Trùng với hồ sơ đã gộp thì dẫn tới hồ sơ giữ lại. Không tự gộp.
- **Không có «Thêm làm bí danh»** ở dải này, khác A15 và A23: tên trùng sau khi bỏ dấu thì lõi không thêm bí danh mới. Nút để dành cho gợi ý tên gần giống sau này.
- **«Mở hồ sơ đó» khi trang mới đã có nhãn, mục hay chữ:** hỏi trước khi bỏ trang mới. Trang còn trống thì đóng luôn.
- **Mã nhãn và mã mục** chép từ `[wiki_type]`, `[wiki_section]` của `danh_muc_ma.toml` vì `codes.ts` chưa có; một ca thử so danh sách trong `sample.ts` với tệp TOML.
- **Lớp nổi** dùng `Dialog`, `MenuButton`, `Dropdown`, `Picker` của `app/src/lib/ui/overlay/`, không chép `.pop`, `.dlg` của bản sao.
- **Tình huống** (`?state=`): `first` (trang trống), `read_only`, `busy`, `off`, `no_match` (bộ chọn hồ sơ). `first` dùng câu trang trống của A15; `off` là Quan hệ (`wiki.rel`) tắt: mục Quan hệ và trường «từ Quan hệ» ẩn; `no_match`: «Không có hồ sơ khớp.». Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; Hồ sơ Dùng chung giữa nhiều Truyện.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] Trang mới đã gắn nhãn rồi đổi tên thành «Ông Sáu», bấm Mở hồ sơ đó: hỏi trước; trang còn trống: đóng luôn.
- [ ] Tách «Chèo đò ngược con nước» thành hồ sơ loại Thuật ngữ rồi Hoàn tác: nội dung trở lại đúng mục.
- [ ] Đổi Bản thảo sang Điền trường rồi về: chữ và trường nguyên vẹn.
- [ ] Trường lấy từ Quan hệ ghi «từ Quan hệ», không có ô nhập.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu ở Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: thanh dính và đầu mục không che dòng đang gõ; trang soạn không quá 70 điều khiển và 2.000 ký tự, đếm phần tử trong khung nhìn ở 1.440 × 900, menu đóng; không cuộn ngang trang ở 1.100 px cả khi Mục Wiki ▾ và ⋯ đang mở; không đích bấm nào dưới 24 px, trừ chữ bấm được nằm trong dòng bài. Bám mật độ của A23 mục 3, không chép nguyên A15 (F4 đo mức Ngợp).
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Theo hệ thống ở chế độ sáng (`sys`) và Tối (`dark`) đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Gán chữ vào trường trong Bản thảo; biểu tượng hồ sơ; gán trạng thái theo mốc; chia khung cho từng mục; mục nhỏ tự tạo; tạo từ vùng chọn trong Chương; Duyệt Wiki. Nối lệnh thật (P-B47, dự kiến).

## Bàn giao
