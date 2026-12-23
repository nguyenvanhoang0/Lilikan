# P-B73 · Trang Tiến độ và Ghi lần đăng

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện (lối Tiến độ)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): Hoàn tác là hoãn ghi vài giây. Sửa 23/12 (TL) theo mô phỏng #648, chủ dự án đồng ý 14:01: thứ tự và số lần gọi `onclose`, phạm vi của Đã đăng, Bổ sung bản, dữ liệu mẫu; nhận việc xác nhận Sẵn sàng đăng.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #648 đã duyệt 23/12 · **Trạng thái** dang_lam · **Nhận** Hope23232 (tự động II)
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B73`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 94–114 | 94–114 | 120 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 129–142 | 129–142 | 51 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Tiến độ: bốn mục trên hàng mục lớn | 326–334 | 174 |
| 5 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | 3 · Đã đăng ở đâu | 39–44 | 78 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Tình huống chung | 367–396 | 438 |
| 7 | `app/src/lib/shell/Toast.svelte` | dòng 24–51 | 24–51 | 127 |
| 8 | `app/src/lib/shell/toast.ts` | dòng 1–37 | 1–37 | 174 |
| 9 | `docs/phat-trien/sqlite/workspace/m09_pub/0001_khoi_tao.sql` | dòng 24–54 | 24–54 | 185 |

## Mục tiêu

Tác giả mở Tiến độ của «Mùa gió chướng», thấy Chương nào Xong nháp, Sẵn sàng đăng, Đã đăng. Bấm «Ghi lần đăng…», chọn Chương 12, bản v2, đích «Trang tác giả», ngày hôm nay: Chương 12 sang Đã đăng kèm đúng bản. Sang Lần đăng thấy một lần cũ chưa gắn bản và bấm «Bổ sung bản».

## Phạm vi sửa

`app/src/lib/features/progress/` (mới), `app/tests/progress.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`; riêng `app/src/lib/shell/toast.ts` và ca thử của nó (`app/tests/feature-views.spec.js`) cho `onclose` (sửa 23/12), cỡ `preview` 560 px của `Dialog.svelte` nếu [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md) (#653) chưa gộp, hành vi của các chỗ gọi cũ giữ nguyên. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 1, màn Tiến độ, và mục 4) và `docs/thiet-ke/bang/A13-Phien-ban-va-luong-mo.dc.html` (mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Dữ liệu và hành vi của bản thử A26 ở dòng 729–799. Chỗ lệch đã biết: hộp 520 px của bản sao dùng cỡ `preview` 560 px; chọn bản là dropdown khi trên ba bản; ghi xong không tự sang Lần đăng, hàng có dấu «Đang ghi».

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `progress` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `progress.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Dữ liệu thêm trong `sample.ts`:** Chương 12 có bản đã lưu v1, v2; một lần đăng chưa gắn bản thuộc Chương đó; đích thứ hai «Bản tin» không mặc định; gỡ và đăng lại chỉ là dữ liệu mẫu, không vẽ nút «Ghi đã gỡ…», «Ghi đăng lại…» (Nâng cao, ghi Chỗ lệch).
- **Ba cách xem ở mức Cơ bản:** Theo Chương, Kho sẵn sàng, Lần đăng. Lịch đăng thuộc mức Nâng cao, chưa hiện.
- **Ghi lần đăng:** bắt buộc Chương, bản đã lưu, đích (điền sẵn đích mặc định), ngày (mặc định hôm nay); liên kết không bắt buộc. Hộp dùng lại được từ Soạn thảo với Chương điền sẵn.
- **Hoàn tác là hoãn ghi** (chốt 23/12, chủ dự án đồng ý 09:24), vì lõi chỉ ghi thêm lần đăng. Bấm ghi thì hàng hiện ngay với dấu «Đang ghi», chỉ gửi đi khi thông báo có Hoàn tác tự ẩn (8 giây của `Toast`). Bấm Hoàn tác trong lúc đó thì không gửi gì. Rời trang, đóng cửa sổ, ghi lần đăng khác hoặc đóng thông báo thì **gửi ngay**, không bỏ. `showToast` chưa báo lúc đóng: phiếu này thêm `onclose?` tùy chọn vào `ToastRequest`, chạy **đúng một lần** khi thông báo tự ẩn, bị đóng hoặc bị thông báo khác thay, và luôn **sau** `onundo`, `onview`: `Toast.close()` gọi `ondismiss` trước việc của nút, nên `dismissToast` hoãn `onclose` bằng microtask. Đã Hoàn tác thì hàm gửi bỏ qua lượt gọi đó. `showToast` trả về yêu cầu đã lưu; rời trang thì màn gọi `dismissToast` với nó, gửi theo cùng một đường. Hết hạn thì không còn Hoàn tác; sửa nhầm bằng ghi lần gỡ (lõi chưa có lệnh, nêu ở Bàn giao).
- **Sự kiện không sửa đè:** gỡ và đăng lại là hàng mới; Chương có lần gần nhất là gỡ thì không tính Đã đăng. Xét trong nhánh chính, ngôn ngữ mặc định của Truyện, theo từng đích; Đích là «Tất cả» thì Đã đăng khi ít nhất một đích còn đăng. Ví dụ «Cầu Bến Gió» tiếng Việt đã gỡ thì không Đã đăng, dù bản tiếng Anh còn đăng.
- **«Bổ sung bản…»** là ngoại lệ được phép sửa lần đăng cũ: mở cùng hộp, Chương, Đích, Ngày bị khóa, chỉ chọn bản đã lưu; cùng cách hoãn ghi và Hoàn tác.
- **Sẵn sàng đăng khi Đăng kỳ bật** làm ở đây (chủ dự án chốt 23/12 14:01): ⋯ của hàng ở Theo Chương có «Xác nhận sẵn sàng đăng…» (điền sẵn đích mặc định và bản đã lưu mới nhất) và «Thu hồi sẵn sàng đăng», ứng với `pub_readiness_confirm`, `pub_readiness_revoke`; đều có Hoàn tác. Đây là chỗ duy nhất đặt mốc này kèm đích; trang Quyển ([P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md)) để mờ.
- Sáu nhãn tiến độ của Chương, Truyện bật nhãn nào thì hiện nhãn đó. Mẫu bật Xong nháp, Sẵn sàng đăng, Đã đăng: Chương ở Đã biên tập hiện «Xong nháp» (nhãn bật gần nhất phía trước), ở Dự kiến, Đang viết thì ô nhãn trống. Không làm «Có bản cập nhật chờ đăng». Trang 24 hàng, bằng mặc định của `lib.page_size`, ghi nguồn trong mã.
- **Tình huống** (`?state=`): `first` (chưa có Chương), `loading`, `read_only`, `busy`, `locked`, `off` (Đăng kỳ tắt, nhãn vẫn xem được), `many` (500 Chương), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`, `busy`, `locked`: câu của `ViewStateNotice`. `loading`: `LoadingState`. `first`, `off`, `no_match`: câu của bản thử A26. Ngày đăng ở tương lai: «Ngày đăng không thể sau hôm nay.» tại ô.

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; giờ đăng theo múi giờ khác máy.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu; Hoàn tác trả nhãn và bỏ hàng vừa ghi.
- [ ] Hàm gửi truyền vào: Hoàn tác trước 8 giây thì không gọi; hết 8 giây thì gọi một lần; rời trang ở giây thứ 3 thì gọi ngay một lần, chờ hết hạn vẫn một lần và Hoàn tác không còn tác dụng; ghi lần B khi A còn chờ thì A gửi ngay, đúng một lần.
- [ ] Ngày tương lai: không lưu, báo tại ô.
- [ ] Chương đăng, gỡ, đăng lại: ba hàng ở Lần đăng, Theo Chương ghi Đã đăng.
- [ ] Hai lần đăng cùng Chương, hai đích: hiện tách nhau.
- [ ] Bổ sung v1 cho lần chưa gắn bản: hàng hết «chưa gắn bản»; Hoàn tác thì trở lại.
- [ ] Xác nhận rồi thu hồi Sẵn sàng đăng ở Theo Chương: nhãn và Kho sẵn sàng đổi theo; Hoàn tác trả lại.
- [ ] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: 24 hàng một trang; hộp Ghi lần đăng rộng 560 px, không cuộn ở 900 px chiều cao, kể cả khi đang báo lỗi ngày; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lịch đăng, quản lý đích, edition; tự đăng lên trang ngoài; đổi nhãn ở trang Quyển ([P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md)). Nối lệnh thật (P-B49, dự kiến).

## Bàn giao
