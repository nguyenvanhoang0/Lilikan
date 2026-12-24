# P-B76 · Thẻ Viết tiếp và thanh trạng thái

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Soạn thảo
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): điểm Viết tiếp dời theo lần lưu. Sửa 23/12 (TL) theo mô phỏng #649, chủ dự án đồng ý 14:01: dựng theo thiết kế, phần lõi tách sang P-A61; mười hai mục của thanh; câu từng dải; Hoàn tác trả điểm cũ. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: thêm hai ca dự phòng lõi có trả, lỗi sao lưu luôn hiện, mục của vùng viết.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #649 đã duyệt 23/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B76`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 133–155 | 133–155 | 221 |
| 3 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | Tình huống chung | 185–215 | 385 |
| 4 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 3 · Thanh trạng thái | 31–44 | 194 |
| 5 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 2 · Kích thước | 21–30 | 130 |
| 6 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 106–106 | 106–106 | 100 |
| 7 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 115–115 | 115–115 | 62 |
| 8 | `app/src/lib/ui/overlay/menu.ts` | dòng 3–18 | 3–18 | 136 |

## Mục tiêu

Ở màn mẫu `#/p/resume`, thẻ Viết tiếp ghi «Mùa gió chướng › Chương 1 · Cầu Bến Gió · bản đang viết · đoạn 4»; bấm một lần là vào đúng chỗ. Hôm khác bản đó đã vào Lưu trữ: thẻ vẫn mở được bản chính và nói rõ vì sao. Trong lúc viết, thanh trạng thái cho biết đã lưu chưa, bao nhiêu tiếng, đoạn mấy.

## Phạm vi sửa

`app/src/lib/features/resume/` (mới), `app/tests/resume.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html` (mục 5) và `docs/thiet-ke/bang/L3-Quy-tac-bo-cuc.dc.html` (mục 3) và `docs/thiet-ke/bang/A0-Trang-tong.dc.html` (thanh trạng thái). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Câu của các dải và thông báo ở A24 dòng 631–664; danh sách mục, cỡ và điều kiện hiện của thanh ở A0 dòng 2366, 4488–4490.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `resume` (`page`); `status-bar` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `resume.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Dữ liệu thêm trong `sample.ts`:** Doc của «Cầu Bến Gió» có thêm một phiên bản «đang viết» khác bản chính và đủ sáu đoạn. Số Chương theo bộ mẫu (Chương 1), khác A24, ghi Chỗ lệch.
- **Thẻ Viết tiếp:** tên Truyện, Chương, bản, đoạn, lần sửa; một nút chính.
- **Dải dự phòng** ở nơi mở tới: mất vị trí thì về đoạn gần nhất còn lại; bản ở Lưu trữ thì mở bản chính, có «Xem trong Lưu trữ»; máy mới chưa có điểm thì mở bản chính. Mỗi ca một câu, mở bằng `?case=lost_position`, `?case=archived`, `?case=new_device`, `?case=document_start` (vẫn bản cũ, không tìm lại được đoạn), `?case=lost_version` (phiên bản đã mất, không có «Xem trong Lưu trữ»). Props `reason` nhận đúng các giá trị `fallback` và `reason` của P-A61. Câu: «Đoạn đang viết lần trước không còn. Mở ở đoạn 3, chỗ gần nhất còn đúng.»; «Bản v2 đang ở Lưu trữ nên mở bản chính v1 từ đầu Chương.»; «Máy này chưa có điểm Viết tiếp nên mở bản chính v1. Điểm Viết tiếp lưu theo máy, không theo gói.»; «Không tìm lại được đoạn đang viết lần trước nên mở v2 từ đầu Chương.»; «Bản v2 không còn nên mở bản chính v1 từ đầu Chương.»
- **Dựng theo thiết kế, không theo lõi hiện nay.** Lõi luôn mở bản chính, mất đoạn thì về đầu Doc, bản ở Lưu trữ không có lý do. Props vì vậy có thêm phiên bản của điểm, lý do và đoạn thay thế ngoài `EdResumeGetRes`; phần lõi ở [P-A61](P-A61-viet-tiep-mo-ban-dang-viet.md). Phiếu này không chờ P-A61.
- **Điểm chỉ dời khi chữ đầu tiên được lưu** (A1.2 #105): mở, đọc, hay gõ rồi hoàn tác trước khi lưu không đổi thẻ. Khi điểm dời sang bản khác thì hiện thông báo «Điểm Viết tiếp trên máy này dời sang v2 · đoạn 3.» kèm Hoàn tác: trả **điểm** cũ, chữ đã lưu giữ nguyên. Nhịp đợi lưu đọc từ `params.ts` (`luu.tu_luu_lang`).
- **Thanh trạng thái:** trạng thái lưu luôn hiện, không tắt được, có «Thử lại» khi lỗi; mười hai mục khác theo A0. **Bật sẵn:** Số tiếng, Vị trí đoạn, Phiên bản, Ngôn ngữ (chỉ hiện khi Truyện có từ hai ngôn ngữ), Cần xử lý (khi còn việc), Quyền sửa (khi có từ hai khung), Bản chính (khi có từ hai tab). **Tắt sẵn:** Số ký tự, Mục tiêu, Số Ý tưởng, Thời gian phiên, Lần sao lưu. Menu trên thanh (`MenuButton` có mục ✓) bật tắt từng mục; bản sao chỉ bật tắt ở Cài đặt, ghi Chỗ lệch. Cỡ Gọn 26 px, Vừa 34 px, tính cả viền; chữ Gọn dùng `--font-size-label`. «Ẩn» là một cờ của màn mẫu; ẩn mà lưu lỗi thì thanh tự hiện lại. **Lỗi sao lưu luôn hiện**, kể cả khi mục Lần sao lưu tắt hoặc thanh đang ẩn (`?backup=error`). Số tiếng, Số ký tự, Vị trí đoạn, Phiên bản, Mục tiêu chỉ hiện khi đang viết.
- Mỗi mục là một thành phần nhận giá trị qua props; bấm mục gọi hàm truyền vào.
- **Tình huống** (`?state=`): `first` (chưa có gì để viết tiếp), `loading`, `read_only`; lưu lỗi mở bằng `?save=error`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`: câu của `ViewStateNotice`. `loading`: `LoadingState`. `first`: «Chưa có trên máy này», nút «Mùa gió chướng · mở bản chính». Lưu lỗi: «Chưa lưu được. Phần bạn đang viết vẫn được giữ lại trên màn hình.» kèm «Thử lại» ở mục trạng thái lưu, không dùng dải.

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

- [ ] Tắt hết các mục rồi mở `?backup=error`: vẫn thấy lỗi sao lưu. Năm ca `?case=` hiện đúng câu.
- [ ] Ca ở Mục tiêu, đủ ba dải dự phòng.
- [ ] Mở bản khác để đọc rồi về Thư viện: thẻ không đổi; gõ một chữ, đợi lưu xong rồi về: thẻ đổi.
- [ ] Gõ ở bản khác, lưu xong rồi Hoàn tác từ thông báo: thẻ về điểm cũ, chữ còn.
- [ ] Tắt hết các mục tắt được: vẫn còn trạng thái lưu.
- [ ] Lưu lỗi: câu lỗi và «Thử lại» hiện cả khi thanh đang ẩn.
- [ ] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Ca đo hình học: thanh 26 px ở cỡ Gọn, 34 px ở cỡ Vừa; đặt thanh trong chỗ chứa hẹp dần tới 480 px thì mục cuối dồn vào ⋯, không xuống hàng (đo theo chỗ chứa, không theo cửa sổ; A0 không có ⋯, ghi Chỗ lệch); không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Đóng menu bằng Esc thì focus về nút đã mở.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Đặt thanh ở cạnh khác; trạng thái lưu lên hàng tab (P-B63); điểm ở nhánh khác và nút «Đặt lại điểm» của bản thử; điểm Viết tiếp trong Mở nhanh ([P-B83](P-B83-bang-lenh-va-mo-nhanh.md)); cổng kết phiên. Nối lệnh thật (phiếu nối dây, dự kiến; `ed_resume_get`, `ed_resume_set` đã có, chờ P-A61).

## Bàn giao
