# P-B77 · Cài đặt: giao diện, phím tắt và trợ giúp

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Cài đặt; trang Tìm kiếm (kiểu nhúng trong tab); [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): chủ đề Sáng là lựa chọn riêng, mã `sang` ([P-B90](P-B90-chu-de-sang.md)). Sửa 22/12 theo mô phỏng [#566](https://github.com/nguyenvanhoang0/Lilikan/pull/566) của P-B63, chủ dự án đồng ý 16:25. Sửa 23/12 (TL) theo mô phỏng #699, chủ dự án đồng ý 22:07: nguồn A0 cho phím và thanh trạng thái, loại phím bị từ chối, kiểu nhúng, giữ chủ đề khi đổi cỡ cửa sổ. Sáu thiết lập chưa có mã trong `danh_muc_ma.toml`: TL đặt ở phiếu nối dây. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: thêm Làm lại vào bảng phím.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #699 đã duyệt 23/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** [P-B90](P-B90-chu-de-sang.md) ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**14 mục · khoảng 4.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B77`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 49–95 | 49–95 | 274 |
| 3 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 132–136 | 132–136 | 40 |
| 4 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 175–209 | 175–209 | 144 |
| 5 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | 3 · Phím tắt | 57–62 | 124 |
| 6 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 8 · Chủ đề | 95–108 | 232 |
| 7 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 2369–2377 | 2369–2377 | 242 |
| 8 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4466–4497 | 4466–4497 | 1.211 |
| 9 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4650–4677 | 4650–4677 | 582 |
| 10 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 106–109 | 106–109 | 460 |
| 11 | `app/src/lib/ui/token/appearance.ts` | dòng 4–40 | 4–40 | 130 |
| 12 | `app/src/app/main.ts` | dòng 50–59 | 50–59 | 70 |
| 13 | `app/src/lib/features/search/SearchPage.svelte` | dòng 498–505 | 498–505 | 23 |
| 14 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 463–485 | 463–485 | 50 |

## Mục tiêu

Mở `#/p/settings-general` (phím Ctrl+, thuộc phiếu nối dây); gõ «thanh cuon» nhảy tới đúng dòng Thanh cuộn. Đổi chủ đề sang Ngà thấy màu đổi ngay. Vào Phím tắt, gán Ctrl+B cho Gạch chân: báo đang dùng cho In đậm, nút thành «Gán và bỏ ở lệnh kia». Mất mạng vẫn đọc được giấy phép phông.

## Phạm vi sửa

`app/src/lib/features/settings-general/` (mới), `app/tests/settings-general.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. `app/src/lib/features/search/SearchPage.svelte` và `app/src/lib/features/settings/SettingsPage.svelte`: chỉ thêm prop `embedded`. `app/src/app/main.ts`: đúng một chỗ, khi cửa sổ qua mốc 1.024 px thì giữ chủ đề đang đặt trên `:root` thay vì áp lại `DEFAULT_THEME`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, phần khác của các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Còn lại chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A22-Cong-cu-va-Cai-dat.dc.html` (mục 2, nhóm Giao diện, Phím tắt, Trợ giúp) và `docs/thiet-ke/bang/P10b-Danh-muc-cai-dat.dc.html` (mục 2–3). Nhóm Giao diện theo cây khối của A22, thêm hai khối «Thanh trạng thái» và «Tab và khung soạn thảo» lấy hàng từ `docs/thiet-ke/bang/A0-Trang-tong.dc.html` (ba khoảng dòng ở mục lục; tệp 926 KB, không mở cả tệp), không chia bốn tab con như A0. Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `settings-general` (`settings`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `settings_general.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Khung Cài đặt:** cột nhóm 272 px gồm Giao diện, Soạn thảo, Phím tắt, Dữ liệu, Trợ giúp. Phiếu này dựng Giao diện, Phím tắt, Trợ giúp; Soạn thảo và Dữ liệu là chỗ trống nhận nội dung qua props.
- **Tìm thiết lập** không phân biệt dấu; chọn kết quả thì focus vào đúng điều khiển.
- **Giao diện:** Chủ đề (6 lựa chọn theo thứ tự của `THEMES`: Theo hệ thống, Sáng, Ngà, Đồng cỏ, Giấy ấm, Tối; dropdown; `sang` có từ P-B90), Thanh cuộn, vị trí thanh điều hướng (V0 ba vị trí: Trái, Phải, Trên), Kiểu xem, Số mục mỗi trang, «Mở Tìm kiếm và Cài đặt vào», «Khoảng cách giữa các khung» (A1.2 #98, #99), mục của thanh trạng thái (#96: Cần xử lý bật; Mục tiêu chương, Số Ý tưởng tắt). Chủ đề áp thử ngay qua `applyAppearance`; mục khác chỉ giữ trong bộ nhớ.
- **«Khoảng cách giữa các khung»** dùng đúng hai giá trị `"gap"` và `"line"` của `frameGap` ở [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md); phiếu nối dây nối hai chỗ.
- **Kiểu nhúng trong tab** (A1.2 #99): `SearchPage` và `SettingsPage` nhận `embedded?: boolean`, mặc định `false`, app thật không đổi. Bật thì không vẽ tiêu đề lớn và mọi nút Quay lại, **Esc không rời trang** (nay `SearchPage` còn gọi `onback`), liên kết nhóm Dữ liệu của Cài đặt không đổi tuyến; vùng trang vẫn có tên cho trình đọc màn hình. Hai thư mục tính năng không import nhau (RG-06), nên bộ thử dựng thẳng từng trang trong trình duyệt như `app/tests/editor.spec.js`.
- **Phím tắt:** 31 lệnh, năm nhóm (Viết, Định dạng, Điều hướng, Công cụ, Tab và khung) chép từ `KEYS` của A0 (30 lệnh) và thêm **Làm lại, Ctrl+Y** ở nhóm Viết, vì A0 còn thiếu (ghi Chỗ lệch); gồm Ctrl+U, Ctrl+K, Ctrl+Shift+I, Ctrl+Shift+O, Ctrl+Shift+K (A1.2 #97); lọc, gán, bỏ phím, về mặc định. **Từ chối, nêu lý do:** phím hệ thống (Alt+F4, Ctrl+Alt+Del, Win+L), Ctrl+Alt+… (trùng AltGr), Ctrl+Space và Alt+Shift+… (đổi bộ gõ). **Cảnh báo rồi cho gán:** Alt + chữ cái (menu), Ctrl+Shift + số (bộ gõ). Ctrl+Tab, Ctrl+1…9, F6, Shift+F6 chỉ hiện, không có nút Gán. Trong lúc chờ gán, phím của app không chạy lệnh.
- **Trợ giúp:** Bắt đầu với Lilikan, danh sách phím, giấy phép phông (`OFL.txt` đã có trong bản dựng) và phần mềm: danh sách mẫu ngắn, danh sách thật do phiếu riêng sinh trước khi màn vào app thật. Đọc được khi kho khóa.
- **Tình huống** (`?state=`): `read_only`, `locked` (Trợ giúp vẫn đọc), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề, gồm `sang` của P-B90; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] Gán phím trùng rồi Hủy: hai lệnh giữ phím cũ. Gán Ctrl+Y cho lệnh khác: báo đang dùng cho Làm lại.
- [ ] Nhấn Ctrl+Alt+M (trùng AltGr): từ chối, nêu lý do.
- [ ] `embedded` bật ở Tìm kiếm và Cài đặt: không có `h1` lớn, không có nút Quay lại, Esc không rời trang, vùng trang vẫn có tên; tắt thì các ca cũ của hai trang giữ nguyên và xanh.
- [ ] Đổi chủ đề rồi rời trang, rồi kéo cửa sổ qua mốc 1.024 px hai chiều: màu vẫn theo lựa chọn trong phiên, kiểu Phẳng ở cửa sổ hẹp vẫn áp.
- [ ] Đang chờ gán, nhấn Ctrl+Shift+F: nhận làm phím mới, không mở Tìm kiếm.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: cột nhóm 272 px; mỗi dòng thiết lập một dòng mô tả, phần dài ở nút ?; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Windows đang Tối, chọn Sáng: màu Sáng; chọn Theo hệ thống: về Tối.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md`, ba lệnh `pnpm` ở `docs/quy-trinh/phien-code.md` mục 4 và bộ thử Node, Playwright của `app/` đạt; CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Nhóm Soạn thảo ([P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md)); nhóm Dữ liệu (đã có, P-B26, P-B28); Thống kê sử dụng; Thư viện chức năng; ngôn ngữ giao diện. Nối lệnh thật (phiếu nối dây, dự kiến).

## Bàn giao
