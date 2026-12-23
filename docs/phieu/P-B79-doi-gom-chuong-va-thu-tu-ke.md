# P-B79 · Dời, gom Chương và thứ tự kể

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Quyển, trang Truyện
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): nhãn Chương cần bản đã lưu. Sửa 23/12 (TL) theo mô phỏng #656, chủ dự án đồng ý 14:01: cỡ hộp 560 px, sáu nhãn và hai nhãn đăng, Hoàn tác nhãn, chỗ đứng khi Gom, cách đánh số. Sửa 23/12 (TL) theo mô phỏng [#678](https://github.com/nguyenvanhoang0/Lilikan/pull/678), chủ dự án đồng ý 19:04: số Chương khi dời ra ngoài Quyển, «+ Quyển mới…» ở cả hộp Dời, ca `no_match`, dữ liệu mẫu cho Hoàn tác nhãn.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #678 đã duyệt 23/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B79`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 9–58 | 9–58 | 288 |
| 3 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 67–101 | 67–101 | 241 |
| 4 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Tình huống chung | 174–203 | 355 |
| 5 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | 6 · Nguyên tắc | 204–213 | 198 |
| 6 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | 8 · Bảng tương tác | 240–253 | 255 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 317–332 | 317–332 | 63 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 445–487 | 445–487 | 231 |
| 9 | `app/src/lib/ui/overlay/Dialog.svelte` | dòng 12–49 | 12–49 | 162 |
| 10 | `app/src/lib/ui/overlay/choice.ts` | dòng 26–29 | 26–29 | 23 |

## Mục tiêu

Ở trang Quyển 2, tác giả dời Chương 12 sang Quyển 1, sau Chương 3: bước xem trước ghi «Chương 12 → 4», 8 Chương khác đổi số (4–11 thành 5–12), nhóm «Giữ» nêu Chương 4–6 đã đăng; bấm Dời Chương mới ghi, có Hoàn tác. Ở trang Truyện, gom ba Chương ngoài Quyển vào «Quyển mới».

## Phạm vi sửa

`app/src/lib/features/structure/` (mới), `app/tests/structure.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Cỡ `preview` 560 px của `Dialog.svelte` đã có trên `main` ([P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md), #653). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A21-Cau-truc-Truyen.dc.html` (mục 1 và mục 2). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Dữ liệu và hành vi của bản thử ở dòng 435–531.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `structure-volume` (`story`); `structure-story` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `structure.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Dữ liệu thêm trong `sample.ts`:** Quyển 1 (6 Chương), Quyển 2 (25 Chương), Ngoại truyện, Chương 32 và 33 ngoài Quyển, theo bản thử; dùng lại ID của «Cầu Bến Gió» cho Chương 12. Số Chương tính bằng `renumber.ts`, không lấy `chapter_no` của bộ mẫu. Ngoại truyện: `counts_in_order = false`, `numbering = 'own_seq'`. Có sẵn một Chương mang mốc Xong nháp ở r5 và bản lưu mới r7 cho ca Hoàn tác nhãn.
- **Hộp hai bước dùng chung** `MoveSteps.svelte` (cả ba hộp Dời, Gom, Thứ tự kể rộng 560 px, cỡ `preview`; bản sao để Thứ tự kể 520 px, ghi Chỗ lệch): bước 1 chọn nơi đến, bước 2 xem số đổi «trước → sau»; chỉ bước 2 ghi. Số mới tính bằng hàm thuần `renumber.ts`, đánh số theo Truyện như lõi: dãy chính liền từ 1 theo cả Truyện, loại Chương không đánh số thì để trống, loại có dãy riêng đếm riêng. Danh sách đổi số gồm cả Chương đã đăng (số làm việc). Mở hộp thì focus ở ô Quyển; Quay lại giữ lựa chọn.
- **Dời ra «Chương ngoài Quyển»:** đặt ở cuối Truyện, số nối tiếp Chương cuối. Bản thử gán số 0 ở đây (`dc.html:473`), sai với lõi: không chép.
- **«+ Quyển mới…»** có ở cả hộp Dời và hộp Gom, theo bản sao; Hoàn tác bỏ cả Quyển vừa tạo.
- **Dời…, Lên, Xuống** ở ⋯ của dòng; kéo thả hiện đường chèn, thả thì mở xem trước, thả ngoài đích không đổi gì.
- **Nhãn Chương** là nút riêng trên dòng: chọn là áp, có Hoàn tác. Sáu nhãn (bản sao vẽ bốn, ghi Chỗ lệch). Bốn nhãn Xong nháp, Đã biên tập, Sẵn sàng đăng, Đã đăng gắn vào **bản đã lưu mới nhất** của bản chính; Chương chưa có bản lưu thì bốn nhãn này mờ, kèm lý do. Dự kiến, Đang viết luôn chọn được.
- **Sẵn sàng đăng, Đã đăng** (chủ dự án chốt 23/12 14:01) theo prop `pubEnabled`: Đăng kỳ **tắt** thì chọn là áp như bốn nhãn kia; **bật** thì hai nhãn mờ, kèm lý do «Đăng và tiến độ ở tab Tiến độ», vì hai mốc này cần đích và đặt ở [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md). Màn mẫu mặc định bật, `?pub=off` là tắt.
- **Hoàn tác nhãn:** trước đó đã có mốc cùng loại ở bản khác thì xác nhận **lại bản cũ**, không chỉ thu hồi, để Chương giữ ngày xong nháp đầu tiên (P-M50); chưa có thì thu hồi.
- **Gom vào Quyển…:** đánh dấu nhiều Chương, chọn Quyển hoặc «+ Quyển mới…»; hoàn tác bỏ cả Quyển vừa tạo. Quyển đã có Chương: xếp sau Chương cuối của Quyển, giữ thứ tự cũ. Quyển mới, hoặc dời vào Quyển trống: giữ chỗ kể, chỉ đổi Quyển. Ví dụ gom Chương 32, 33 vào Quyển 1 thì thành 7, 8 và Quyển 2 lùi thành 9–33; gom vào Quyển 2 thì không số nào đổi.
- Chương đã đăng giữ số của bản đã đăng, xem trước nêu ở nhóm «Giữ».
- Vị trí đổi khi hộp đang mở: dải cảnh báo, nút ghi mờ cho tới khi «Xem trước lại». Mở bằng `?case=moved`.
- **Tình huống** (`?state=`): `first` (chưa có Quyển), `read_only`, `many` (500 Chương, 24 Quyển), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`: câu của `ViewStateNotice` (hai câu riêng của bản sao ghi Chỗ lệch). `first`: «Truyện này chưa có Quyển. Có thể đặt Chương ngoài Quyển.» `no_match`: «Không có lựa chọn khớp» trong ô lọc, ca kiểm gõ chữ không khớp vào ô lọc. Ô lọc chỉ hiện khi có từ 8 lựa chọn (`FILTER_MIN_OPTIONS`), nên `?state=no_match` nạp 24 Quyển như `many`. `?case=moved`: «Vị trí kể đã đổi kể từ lúc mở hộp».

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. `Dialog` mặc định focus nút ×, màn tự đưa focus sau khi mở.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu.
- [ ] `renumber.ts`: dời đầu, giữa, cuối, vào Quyển trống, Chương ngoài Quyển, Ngoại truyện, loại có dãy riêng; dãy chính liền từ 1 theo cả Truyện, thử bằng Node.
- [ ] Chương chưa có bản lưu: chọn được Dự kiến, Đang viết; bốn nhãn kia mờ.
- [ ] Đăng kỳ bật: Sẵn sàng đăng, Đã đăng mờ, có lý do; tắt: chọn là áp, có Hoàn tác.
- [ ] Đổi Xong nháp từ r5 sang r7 rồi Hoàn tác: hàm truyền vào nhận lệnh xác nhận lại r5.
- [ ] Lên ở dòng đầu và Xuống ở dòng cuối mờ đi.
- [ ] Dời xong focus theo đúng Chương ở chỗ mới, hoặc về tiêu đề khối nếu Chương đã rời trang.
- [ ] Dời chỉ bằng bàn phím làm được đủ mọi việc của kéo thả.
- [ ] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: ba hộp rộng 560 px; danh sách đổi số cuộn trong hộp, hai nút luôn thấy; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Ảnh bìa (P-B58); đổi tên (P-B57); đưa bản thảo vào Truyện (P-B60); lưu trữ, xóa ([P-B80](P-B80-luu-tru-xoa-khoi-phuc.md)); dời Chương sang Truyện khác. Nối lệnh thật (phiếu nối dây, dự kiến).

## Bàn giao
