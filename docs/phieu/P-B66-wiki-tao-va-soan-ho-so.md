# P-B66 · Wiki: tạo và soạn hồ sơ

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (tab Wiki)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 theo mô phỏng [#614](https://github.com/nguyenvanhoang0/Lilikan/pull/614) và báo cáo định kì 23/12 01:30 (chủ dự án đồng ý 08:51).

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #614 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** Hope23232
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
- **Tạo không qua biểu mẫu:** trang mở như một tài liệu (A15 mục 1), không có ô Loại và nút «Tạo hồ sơ» của màn A23; ghi chỗ này vào Chỗ lệch bản sao. Hồ sơ vào danh sách khi ô tên có chữ và mất focus hoặc nhấn Enter. Đang có dải trùng tên thì chờ tác giả chọn «Vẫn tạo hồ sơ mới». Rời hẳn tuyến, đổi cửa sổ hoặc đang ghép vần thì không tự tạo. Hồ sơ đã vào danh sách thì ô tên khóa; sửa tên bằng «Đổi tên…» của P-B67 (chốt 23/12, [#636](https://github.com/nguyenvanhoang0/Lilikan/pull/636)).
- **Địa chỉ:** `wiki-edit?profile=<id>`; thiếu `profile` thì mở «Con đò của ông Sáu». `wiki-edit?profile=<id>&section=<mã mục>` (Quyết định TL 23/12): mở soạn, đưa con trỏ tới đầu mục đó; mục chưa có thì thêm vào trang trước. `section` là mã mục của `[wiki_section]`, ví dụ `status`. Mã lạ, mục không áp cho nhãn của hồ sơ, hoặc thuộc tính năng đang tắt: bỏ qua. Kho chỉ đọc hoặc bị khóa: không thêm mục.
- **Mục Wiki ▾:** gắn nhãn (chọn được nhiều), đi tới mục, thêm hoặc bỏ mục theo bảng mục của A15 mục 1. Bỏ mục, Ẩn trường đều giữ nội dung và có «Hiện lại». Ẩn trường áp cho cả Truyện, không riêng hồ sơ đang mở (cột `hidden` ở `wiki_attribute_defs`); dải báo nói rõ điều đó.
- **Hai cách soạn:** Bản thảo (viết liền, dùng `DocEditor`) và Điền trường (hai cột). Đổi qua lại không mất chữ. Bản thảo chỉ viết bài theo mục; gán chữ vào trường (gạch liền, gạch đứt) để phiếu sau. `read_only` tắt sửa bằng `docEditor()?.editor.setEditable(false)` từ thư mục này, không sửa `DocEditor`.
- **⋯ của mục:** «Tách thành hồ sơ riêng…», «Trích dẫn từ hồ sơ khác…», «Bỏ mục». «Tách» chỉ hiện ở mục viết tại chỗ và tách đúng mục đó: chỗ cũ thành một dòng trích dẫn. Hoàn tác xóa hồ sơ vừa tạo và trả nội dung về đúng vị trí. Hồ sơ mẫu «Con đò của ông Sáu» có mục «Chèo đò ngược con nước», thêm trong `sample.ts`.
- **Trùng tên:** so `foldVi` của tên đã bỏ khoảng trắng hai đầu với tên chính và bí danh của hồ sơ trong Truyện, bỏ chính hồ sơ đang soạn. Khớp đủ dấu xếp trước. Trùng với hồ sơ đã gộp thì dẫn tới hồ sơ giữ lại. Không tự gộp.
- **Không có «Thêm làm bí danh»** ở dải này, khác A15 và A23: tên trùng sau khi bỏ dấu thì lõi không thêm bí danh mới. Nút để dành cho gợi ý tên gần giống sau này.
- **«Mở hồ sơ đó» khi trang mới đã có nhãn, mục hay chữ:** hỏi trước khi bỏ trang mới. Trang còn trống thì đóng luôn. Cùng quy tắc và cùng hộp («Ở lại», «Bỏ trang mới») khi tác giả rời tuyến lúc trang chưa vào danh sách (chốt 23/12).
- **Mã nhãn và mã mục** chép từ `[wiki_type]`, `[wiki_section]` của `danh_muc_ma.toml` vì `codes.ts` chưa có; một ca thử so danh sách trong `sample.ts` với tệp TOML.
- **Lớp nổi** dùng `Dialog`, `MenuButton`, `Dropdown`, `Picker` của `app/src/lib/ui/overlay/`, không chép `.pop`, `.dlg` của bản sao.
- **Tình huống** (`?state=`): `first` (trang trống), `read_only`, `busy`, `off`, `no_match` (bộ chọn hồ sơ). `first` dùng câu trang trống của A15; `off` là Quan hệ (`wiki.rel`) tắt: mục Quan hệ và trường «từ Quan hệ» ẩn; `no_match`: «Không có hồ sơ khớp.». Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; Hồ sơ Dùng chung giữa nhiều Truyện.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] Trang mới đã gắn nhãn rồi đổi tên thành «Ông Sáu», bấm Mở hồ sơ đó: hỏi trước; trang còn trống: đóng luôn.
- [x] Tách «Chèo đò ngược con nước» thành hồ sơ loại Thuật ngữ rồi Hoàn tác: nội dung trở lại đúng mục.
- [x] Đổi Bản thảo sang Điền trường rồi về: chữ và trường nguyên vẹn.
- [x] Trường lấy từ Quan hệ ghi «từ Quan hệ», không có ô nhập.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu ở Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: thanh dính và đầu mục không che dòng đang gõ; trang soạn không quá 70 điều khiển và 2.000 ký tự, đếm phần tử trong khung nhìn ở 1.440 × 900, menu đóng; không cuộn ngang trang ở 1.100 px cả khi Mục Wiki ▾ và ⋯ đang mở; không đích bấm nào dưới 24 px, trừ chữ bấm được nằm trong dòng bài. Bám mật độ của A23 mục 3, không chép nguyên A15 (F4 đo mức Ngợp).
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Theo hệ thống ở chế độ sáng (`sys`) và Tối (`dark`) đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Mở với `section=status` ở hồ sơ chưa có Tình trạng: có mục đó và con trỏ nằm trong mục; mở lần nữa không thêm mục thứ hai; `section=khong_co` thì trang không đổi.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #636, duyệt vòng 2 Đạt, CI xanh, gộp `65b0f3b` 24/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Gán chữ vào trường trong Bản thảo; biểu tượng hồ sơ; gán trạng thái theo mốc; chia khung cho từng mục; mục nhỏ tự tạo; tạo từ vùng chọn trong Chương; Duyệt Wiki. Nối lệnh thật (P-B47, dự kiến).

## Bàn giao

- **Đã đọc:** 10/10, cộng khối mục 3 của `A23` (HTML, script), Bàn giao và bộ mẫu của #624 (để cùng cách dựng hồ sơ), thành phần `ui/overlay/`, `ui/basic/`. Bản sao theo canvas `1797939879-0320`.
- **Đã xong:** `#/p/wiki-new`, `#/p/wiki-edit?profile=<id>` trên dữ liệu mẫu, đủ tình huống. Ảnh ở `app/screenshots/P-B66/`.
- **Sửa sau duyệt vòng 1:** đọc tệp TOML nhận cả CRLF; focus không rơi về đầu trang khi nút vừa bấm biến mất; nhãn theo thứ tự gắn; hoàn tác tách từ hồ sơ mới thì về hồ sơ nguồn; hỏi trước khi rời trang mới; địa chỉ có `section`. Chạy tệp thử mới trên mã cũ: 10 ca đỏ. Phép tách cũ với tệp TOML đổi sang CRLF: `Cannot read properties of undefined (reading 'split')`.
- **Kiểm:** `app/tests/wiki-edit.spec.js` 29 ca. Bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Cho P-B47:** thay `sample-store.ts`; `ProfileEditor` chỉ nhận props, riêng `leave-guard.ts` nghe sự kiện `navigate` của cửa sổ. Hàm sửa nhận ID và phép sửa, nên Hoàn tác bấm muộn không ghi đè chữ gõ sau.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Hồ sơ mới | A23 có ô Loại, nút «Tạo hồ sơ» | Trang trống, chỉ ô tên | Hợp đồng |
| Mục Wiki ▾ | A15: một bảng nổi ba phần | Menu: «Gắn nhãn…», «Thêm hoặc bỏ mục…» mở hộp, và «Đi tới» | Dùng `MenuButton`, `Dialog` có sẵn; chọn nhiều không bị đóng |
| Dải trùng tên | Có số chỗ dùng, «Thêm làm bí danh» | Bỏ cả hai | Bộ mẫu chưa có số; hợp đồng bỏ nút |
| Thanh dính | Mốc xem, Gõ nhanh, Tùy chọn | Cách soạn, Mục Wiki | Việc của phiếu khác, không để nút cụt |
| «Đổi tên trường…», «Mở Quan hệ để sửa» | Có | Không vẽ | Chưa có màn đích |
| Thẻ và «+ Thẻ» ở đầu hồ sơ | Có (A15 §2–3) | Không vẽ | Hợp đồng chỉ có nhãn; bộ mẫu chưa có thẻ của hồ sơ |
| Nhãn nguồn Riêng của Truyện, Dùng chung | Có (A15 §3) | Không vẽ | Hồ sơ Dùng chung ở ngoài miền, nên mọi hồ sơ đều riêng của Truyện |
| «Thêm bộ gợi ý» | Có trong Mục Wiki ▾ | Không vẽ | Hợp đồng của Mục Wiki ▾ chỉ có gắn nhãn, đi tới, thêm hoặc bỏ mục |
| «Toàn hồ sơ» với ‹ › | Khung chỉ hiện một mục, sang mục kề | Trang luôn hiện đủ mục, «Đi tới» cuộn tới mục | Theo mật độ của A23 §3; chia khung không làm ở phiếu này |
| Neo đậu, Chủ sở hữu | Thẻ riêng từng trường | Trường trong mục của nó | Mục lưu theo danh mục mã |

**Câu hỏi cho TL:** không còn; bốn câu vòng 1 đã chốt 23/12 ở #636, đưa vào Hợp đồng. Khi nối lệnh thật, ID trường lấy từ lõi, không từ `sample.ts`.
