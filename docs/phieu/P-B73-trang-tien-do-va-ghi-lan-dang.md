# P-B73 · Trang Tiến độ và Ghi lần đăng

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện (lối Tiến độ)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): Hoàn tác là hoãn ghi vài giây.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B73`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 94–114 | 94–114 | 120 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 129–142 | 129–142 | 51 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Tiến độ: bốn mục trên hàng mục lớn | 326–334 | 174 |
| 5 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | 3 · Đã đăng ở đâu | 39–44 | 78 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Tình huống chung | 367–396 | 438 |

## Mục tiêu

Tác giả mở Tiến độ của «Mùa gió chướng», thấy Chương nào Xong nháp, Sẵn sàng đăng, Đã đăng. Bấm «Ghi lần đăng…», chọn Chương 12, bản v2, đích «Trang tác giả», ngày hôm nay: Chương 12 sang Đã đăng kèm đúng bản. Sang Lần đăng thấy một lần cũ chưa gắn bản và bấm «Bổ sung bản».

## Phạm vi sửa

`app/src/lib/features/progress/` (mới), `app/tests/progress.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`; riêng `app/src/lib/shell/toast.ts` và bộ thử của nó cho `onclose` (sửa 23/12), hành vi của các chỗ gọi cũ giữ nguyên. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 1, màn Tiến độ, và mục 4) và `docs/thiet-ke/bang/A13-Phien-ban-va-luong-mo.dc.html` (mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `progress` (`story`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `progress.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Ba cách xem ở mức Cơ bản:** Theo Chương, Kho sẵn sàng, Lần đăng. Lịch đăng thuộc mức Nâng cao, chưa hiện.
- **Ghi lần đăng:** bắt buộc Chương, bản đã lưu, đích (điền sẵn đích mặc định), ngày (mặc định hôm nay); liên kết không bắt buộc. Hộp dùng lại được từ Soạn thảo với Chương điền sẵn.
- **Hoàn tác là hoãn ghi** (chốt 23/12, chủ dự án đồng ý 09:24), vì lõi chỉ ghi thêm lần đăng. Bấm ghi thì hàng hiện ngay với dấu «Đang ghi», chỉ gửi đi khi thông báo có Hoàn tác tự ẩn (8 giây của `Toast`). Bấm Hoàn tác trong lúc đó thì không gửi gì. Rời trang, đóng cửa sổ, ghi lần đăng khác hoặc đóng thông báo thì **gửi ngay**, không bỏ. `showToast` chưa báo lúc đóng: phiếu này thêm `onclose?` tùy chọn vào `ToastRequest`, gọi khi thông báo tự ẩn, bị đóng hoặc bị thông báo khác thay; đã Hoàn tác thì hàm gửi bỏ qua lượt gọi đó. Hết hạn thì không còn Hoàn tác; sửa nhầm bằng ghi lần gỡ (lõi chưa có lệnh, nêu ở Bàn giao).
- **Sự kiện không sửa đè:** gỡ và đăng lại là hàng mới; Chương có lần gần nhất là gỡ thì không tính Đã đăng.
- Sáu nhãn tiến độ của Chương, Truyện bật nhãn nào thì hiện nhãn đó (mẫu bật ba nhãn).
- **Tình huống** (`?state=`): `first` (chưa có Chương), `loading`, `read_only`, `busy`, `locked`, `off` (Đăng kỳ tắt, nhãn vẫn xem được), `many` (500 Chương), `no_match`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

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
- [ ] Hàm gửi truyền vào: Hoàn tác trước 8 giây thì không gọi; hết 8 giây thì gọi một lần; rời trang ở giây thứ 3 thì gọi ngay một lần.
- [ ] Ngày tương lai: không lưu, báo tại ô.
- [ ] Chương đăng, gỡ, đăng lại: ba hàng ở Lần đăng, Theo Chương ghi Đã đăng.
- [ ] Hai lần đăng cùng Chương, hai đích: hiện tách nhau.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: 24 hàng một trang; hộp Ghi lần đăng không cuộn ở 900 px chiều cao; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lịch đăng, nhiều đích nâng cao; tự đăng lên trang ngoài; xác nhận, thu hồi mốc và đổi nhãn ở trang Quyển ([P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md)). Nối lệnh thật (P-B49, dự kiến).

## Bàn giao
