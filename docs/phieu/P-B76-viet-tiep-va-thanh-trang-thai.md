# P-B76 · Thẻ Viết tiếp và thanh trạng thái

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Soạn thảo
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): điểm Viết tiếp dời theo lần lưu.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B76`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 133–155 | 133–155 | 221 |
| 3 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | Tình huống chung | 185–215 | 385 |
| 4 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 3 · Thanh trạng thái | 31–44 | 194 |
| 5 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 2 · Kích thước | 21–30 | 130 |

## Mục tiêu

Mở Thư viện, thẻ Viết tiếp ghi «Mùa gió chướng › Chương 12 · bản đang viết · đoạn 14»; bấm một lần là vào đúng chỗ. Hôm khác bản đó đã vào Lưu trữ: thẻ vẫn mở được bản chính và nói rõ vì sao. Trong lúc viết, thanh trạng thái cho biết đã lưu chưa, bao nhiêu tiếng, đoạn mấy.

## Phạm vi sửa

`app/src/lib/features/resume/` (mới), `app/tests/resume.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html` (mục 5) và `docs/thiet-ke/bang/L3-Quy-tac-bo-cuc.dc.html` (mục 3) và `docs/thiet-ke/bang/A0-Trang-tong.dc.html` (thanh trạng thái). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `resume` (`page`); `status-bar` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `resume.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Thẻ Viết tiếp:** tên Truyện, Chương, bản, đoạn, lần sửa; một nút chính.
- **Dải dự phòng** ở nơi mở tới: mất vị trí thì về đoạn gần nhất còn lại; bản ở Lưu trữ thì mở bản chính, có «Xem trong Lưu trữ»; máy mới chưa có điểm thì mở bản chính. Mỗi ca một câu.
- **Điểm chỉ dời khi chữ đầu tiên được lưu** (A1.2 #105): mở, đọc, hay gõ rồi hoàn tác trước khi lưu không đổi thẻ.
- **Thanh trạng thái:** trạng thái lưu luôn hiện, không tắt được, có «Thử lại» khi lỗi; các mục khác theo L3 mục 3 và A1.2 #96: Cần xử lý bật sẵn và chỉ hiện khi còn việc, Mục tiêu và Số Ý tưởng tắt sẵn, Ngôn ngữ chỉ hiện khi Truyện có từ hai ngôn ngữ. Menu của thanh bật tắt từng mục.
- Mỗi mục là một thành phần nhận giá trị qua props; bấm mục gọi hàm truyền vào.
- **Tình huống** (`?state=`): `first` (chưa có gì để viết tiếp), `loading`, `read_only`, `busy` (lưu lỗi). Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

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

- [ ] Ca ở Mục tiêu, đủ ba dải dự phòng.
- [ ] Mở bản khác để đọc rồi về Thư viện: thẻ không đổi; gõ một chữ, đợi lưu xong rồi về: thẻ đổi.
- [ ] Tắt hết các mục tắt được: vẫn còn trạng thái lưu.
- [ ] Lưu lỗi: câu lỗi và «Thử lại» hiện cả khi thanh đang ẩn.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: thanh 26 px ở cỡ Gọn, 34 px ở cỡ Vừa; mục thừa dồn vào ⋯, không xuống hàng; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Đặt thanh ở cạnh khác; điểm Viết tiếp trong Mở nhanh ([P-B83](P-B83-bang-lenh-va-mo-nhanh.md)); cổng kết phiên. Nối lệnh thật (phiếu nối dây, dự kiến; `ed_resume_get`, `ed_resume_set` đã có).

## Bàn giao
