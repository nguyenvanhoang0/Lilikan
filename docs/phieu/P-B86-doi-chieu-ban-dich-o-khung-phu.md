# P-B86 · Đối chiếu bản dịch ở khung Phụ

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (tab Đối chiếu)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): khung theo P-B63, bỏ ngưỡng riêng. Sửa 23/12 (TL) theo mô phỏng #683, chủ dự án đồng ý 22:07: số của P-B63, cách so ngôn ngữ, các nút bỏ ở khung tạm, tình huống `off`. Sửa 24/12 (TL) theo mô phỏng #781, chủ dự án đồng ý 24/12 22:13: «Cần rà» theo đúng lõi, «Đánh dấu đã rà» là đổi mốc nguồn, màn mở ra một khung, hộp «Tạo bản dịch…», số đo thật ở 1.100 px.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #781 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**12 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B86`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 193–198 | 193–198 | 47 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 258–265 | 258–265 | 42 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Khung Phụ bản dịch | 341–352 | 139 |
| 5 | `docs/thiet-ke/van-ban/M07-Ngon-ngu-doi-chieu.md` | toàn tệp | 1–33 | 255 |
| 6 | `docs/phieu/P-B45-lenh-tauri-doi-chieu-ban-dich.md` | Hợp đồng | 36–54 | 263 |
| 7 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 48–70 | 48–70 | 160 |
| 8 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 121–147 | 121–147 | 103 |
| 9 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 145–150 | 145–150 | 29 |
| 10 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 57–86 | 57–86 | 92 |
| 11 | `app/src/lib/features/studio-tabs/layout.ts` | dòng 80–119 | 80–119 | 228 |
| 12 | `app/src/lib/features/studio-tabs/StudioSample.svelte` | dòng 22–49 | 22–49 | 92 |

## Mục tiêu

Đang viết Chương 12 bản Việt, tác giả bấm «Đối chiếu bản dịch…», chọn bản Anh: hai khung cạnh nhau, bản gốc sửa được, bản dịch chỉ đọc. Bản Anh dịch từ VI v1; sau đó v1 được sửa tiếp rồi mới tách ra v2, nên đầu khung ghi «Cần rà · nguồn đã có v2»; đối chiếu xong thì bấm «Đánh dấu đã rà», đầu khung ghi «Đã rà với VI v2». Bản thảo English chưa liên kết thì bấm «Đánh dấu là bản dịch…».

## Phạm vi sửa

`app/src/lib/features/translation/` (mới), `app/tests/translation.spec.js` (mới), `docs/phat-trien/no-hinh/P-B86.md` (mới). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 2 (Đối chiếu bản dịch) và mục 4, bảng Khung Phụ bản dịch) và `docs/thiet-ke/bang/M07-Ngon-ngu-doi-chieu.dc.html` (toàn bảng). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `translation` (`tab`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `translation.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Hai khung:** bản gốc ở khung Chính, bản dịch ở khung Phụ, theo độ rộng và ngưỡng chuyển thành tab của [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) (chép số vào hằng của màn mẫu, kèm nguồn `features/studio-tabs/layout.ts`): tỷ lệ đầu `[3, 2]`, khung chính không dưới 560 px (thiếu thì lấy từ khung phụ, như `layout.ts` 80–119), khung phụ ≥ 320 px, kiểu Có khe (khe 16, lề 16) nên **vùng khung** dưới 928 px thì thành tab con. Màn tự đặt chiều cao cố định như `StudioSample.svelte` để hai khung cuộn riêng; khung ẩn vẫn giữ trong cây; mỗi khung có `lang` đúng ngôn ngữ, cuộn độc lập; đầu khung ghi ngôn ngữ và bản.
- **Mở màn:** chỉ có khung gốc, đầu khung có nút «Đối chiếu bản dịch…» mở hộp chọn (bản sao đặt lệnh ở menu Thêm công cụ, ghi Chỗ lệch). Chọn xong mới có khung Phụ; × đóng về một khung.
- **«Tạo bản dịch…»** là hộp hai ô, ngôn ngữ và bản nguồn: tạo bản dịch trống trong bộ nhớ, đã liên kết, mở ở khung Phụ. Không dựng hộp A3 F10 (ghi Chỗ lệch).
- **Chọn bản dịch:** danh sách bản đã liên kết; chưa có thì «Tạo bản dịch…» và «Đánh dấu là bản dịch…» (chọn bản thảo và mốc của bản gốc). Cùng ngôn ngữ thì không cho, so như lõi: phần trước dấu `-` của mã BCP 47, không phân biệt hoa thường (`vi` trùng `vi-VN`). Câu chặn ở `translation.*`, vì lõi chỉ trả `input.invalid` ở `source_doc_id`.
- **Trạng thái nguồn** theo P-M25, kiểu `SourceStatus`: `current` (khớp), `needs_review` («Cần rà»), `source_missing` (thiếu bản nguồn). So mốc đã gắn với đầu của **chính phiên bản chứa mốc đó**: chỉ khi v1 được sửa tiếp mới «Cần rà»; có thêm v2 mà v1 không đổi thì vẫn `current`.
  - Có phiên bản mới hơn là **gợi ý riêng**, hiện được cả khi `current`: «Nguồn đã có v2». Kèm «Cần rà» thì ghi «Cần rà · nguồn đã có v2»; chỉ v1 bị sửa thì «Cần rà · nguồn đã sửa sau lần dịch».
  - Gõ tiếp ở bản gốc sau khi rà thì về `needs_review` ngay, không chờ mở lại.
- **«Đánh dấu đã rà»** ở phiếu này là đổi nguồn sang mốc hiện tại của bản gốc; mọi lần đổi nguồn đều hỏi xác nhận. Hoàn tác đặt lại nguồn cũ; nguồn cũ không còn thì thông báo không có Hoàn tác. Câu «Lượt rà ghi mốc của cả hai bên» của M07 chưa dựng, ghi Chỗ lệch: lõi làm ở [P-M74](P-M74-luot-ra-ban-dich.md).
- **Mốc** hiện bằng tên phiên bản kèm giờ lưu; lõi không đánh số mốc («v1.4», «v2.3» của bản sao: ghi Chỗ lệch).
- **Bộ mẫu thêm:** VI v1 có hai mốc, VI v2 viết tiếp, EN gắn mốc cũ của VI v1; một bản thảo English và một bản thảo tiếng Việt chưa liên kết; chữ đủ dài để cuộn.
- **Cảnh tương ứng** chưa có dữ liệu ánh xạ nên hiện câu «Chưa có cảnh tương ứng. Hai khung cuộn độc lập.», không có nút chọn. Bản sao gộp phần này với Chuẩn bị chương thành một nút hai phần: bỏ cả nút, ghi Chỗ lệch.
- **Chuẩn bị chương** (duyệt tên, gói ngữ cảnh) chưa dựng: chờ màn Thuật ngữ bản dịch của [P-T21](P-T21-thiet-ke-chinh-hop-sau-moi-lo.md).
- **Tình huống** (`?state=`): `first` (chưa có bản dịch), `loading`, `read_only`, `busy`, `off`. `ViewStateNotice` không có `off`: dùng `EmptyState` với tiêu đề `loi.module.off` như màn Wiki. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề (có `sang`, P-B90); chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] Ở `#/p/translation`: gõ ở khung gốc khi khung dịch đang focus: chữ không vào khung dịch, F6 chuyển focus tới vùng viết. (Trong `#/p/studio`, F6 do `studio-tabs` giữ.)
- [x] Đánh dấu đã rà, rồi gõ ở khung gốc: về «Cần rà».
- [x] Có VI v2 mà v1 không đổi: không «Cần rà», có gợi ý «Nguồn đã có v2».
- [x] Đánh dấu đã rà rồi Hoàn tác: nguồn về mốc cũ của VI v1, không chỉ đổi nhãn.
- [x] Thu hẹp dưới ngưỡng rồi mở rộng lại: chữ vừa gõ, Ctrl+Z và vị trí cuộn còn nguyên; cuộn khung gốc không làm khung dịch hay trang cuộn theo.
- [x] Đánh dấu nhầm bản thảo cùng ngôn ngữ với bản gốc: không cho, nêu lý do.
- [x] Đổi nguồn rồi Hủy ở hộp xác nhận: nguồn và trạng thái giữ nguyên.
- [x] Bản nguồn không còn: nêu thiếu bản nguồn, bản dịch vẫn đọc được.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học (thanh điều hướng mở rộng, ± 1 px): 743 và 496 px ở cửa sổ 1.440 px; 560 và 339 px ở 1.100 px; thành tab con ở 1.080 px; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  - Duyệt vòng 2 Đạt mã và hình trên `be92c297`, CI xanh; gộp #945 ngày 28/12 theo lệnh chủ dự án 07:18. TL ghép thử bốn PR: Node 410/410, 204 ca Playwright đạt.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

«Chuyển quyền sửa», «Xem thay đổi nguồn từ v1.4» của M07, «Chọn cảnh tương ứng…», các hàng về xuất và tình huống Kho khóa của A26 (ghi Chỗ lệch bản sao); thuật ngữ và gói ngữ cảnh; ánh xạ cảnh; dịch tự động; ngôn ngữ viết phải sang trái. Nguồn ngoài (`external`, không có trạng thái). Nối lệnh thật (P-B50, dự kiến, sau [P-M74](P-M74-luot-ra-ban-dich.md): nối lệnh Đối chiếu bản dịch và màn Chuẩn bị chương sau P-T21).

## Bàn giao

- **Đã đọc** 12/12. Đọc thêm: cây khối của A26 mục 2 và M07 trong tệp HTML (Thiết kế dẫn tới); `DocFrame`, `FrameArea` (P-B63) để giữ khung ẩn trong cây; `modal.ts` để biết cách hộp trả focus.
- **Đã xong** Màn mẫu `#/p/translation` ở `app/src/lib/features/translation/`. Luật nguồn là hàm thuần ở `sample.ts`, chữ ở `model.ts`; `TranslationView` nhận dữ liệu và hàm xử lý qua props.
- **Bộ mẫu** EN v2 gắn mốc cũ của VI v1 (ca ở Mục tiêu), EN v1 gắn đầu của VI v1 (chỉ có gợi ý), FR v1 mất nguồn. Số phiên bản EN lấy đúng `SAMPLE_WORKSPACE`, nên bản cần rà là EN v2, không phải EN v1 như M07.
- **Sửa sau vòng 1** Thu hẹp cửa sổ thì khung vừa giữ focus còn thấy, kể cả khi bấm chuột vào; khung thành tab con có `role="tabpanel"` và tên lấy từ tab; «Thử lại» ở tình huống bận chỉ có tác dụng cho lần đó. 3 ca trình duyệt đỏ trên mã `aa22c6b0`, nay xanh. Câu xác nhận khi nguồn đã ở mốc hiện tại chưa sửa, chờ TL (câu 1 dưới đây).
- **Kiểm** `translation.spec.js` 21 ca, `sample.test.js` 6 ca. Màn mới nên không có mã cũ để chạy ca đỏ. Kết quả bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Số đo** Thanh điều hướng rộng theo phông của máy (153 px trên Linux, hẹp hơn trên Windows), nên ca đo đặt thẳng vùng khung 1.287, 947 và 927 px thay vì cửa sổ 1.440, 1.100, 1.080 px. Trên Windows, cửa sổ 1.080 px vẫn đủ chỗ cho hai khung.
- **Cho phiếu nối lệnh** Kiểu sinh `ActiveSource` đã có `review` (lượt rà hai bên); màn mẫu để `null` theo phiếu và tự giữ cờ `reviewed`. Mỗi lần gõ, mẫu coi là một mốc mới.
- **Tiêu hao** 2 phiên; % hạn mức và ngữ cảnh không đo được trong phiên.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Lệnh «Đối chiếu bản dịch…» | Menu Thêm công cụ | Nút ở đầu khung gốc | Phiếu |
| Tạo bản dịch | Hộp A3 F10 | Hộp hai ô | Phiếu |
| Hộp chọn | 520 px, đường dẫn trên tiêu đề, không × | 480 px, không đường dẫn, có × | `Dialog` dùng chung |
| Hộp chọn khi đã có bản dịch | Chỉ danh sách | Thêm «Tạo bản dịch…» và hàng bản thảo chưa liên kết | Mục tiêu cần đánh dấu bản thảo khi đã có bản Anh |
| Nút «Đánh dấu đã rà» | Dưới hai khung (M07) | Đầu khung Phụ, cạnh trạng thái | Như A26; thấy được cả khi thành tab con |
| Kiểu nút «Đánh dấu đã rà» | Nút chính, nền màu nhấn, có dấu tích (M07) | Nút phụ, không biểu tượng | Khung tạm, để nợ hình |
| Bản dịch trong hộp chọn | Mỗi bản một ô có viền, dòng phụ dưới tên (A26 mục 2) | Danh sách kẻ dòng, dòng phụ bên phải, tên thụt vào | Khung tạm, để nợ hình |
| Nút × của khung Phụ | Không viền, không nền (A26 mục 2) | Có viền | Khung tạm, để nợ hình |
| Mốc | «v1.4», «v2.3» | Tên phiên bản kèm giờ lưu | Phiếu |
| «Lượt rà ghi mốc của cả hai bên.» | Có | Không | Phiếu, P-M74 |
| Nút Cảnh tương ứng, Chuẩn bị chương; «Chọn cảnh tương ứng…» | Có | Chỉ câu chưa có cảnh | Phiếu |
| «Chuyển quyền sửa», «Xem thay đổi nguồn từ v1.4» | Có | Không | Phiếu |
| Các hàng về xuất, Kho khóa | Có | Không | Phiếu |
| Danh sách phiên bản, hai cột (M07) | Có | Không | Phiếu chỉ dựng hai khung; việc chọn nằm ở hộp |
| Khung Phụ | 420 px cố định | Tỷ lệ 3:2 | Phiếu, P-B63 |

**Câu hỏi cho TL**

1. Phiếu chưa cho chữ của ba câu: «Khớp với VI v1», câu chặn cùng ngôn ngữ, và hai câu ở hộp xác nhận. Tôi tự viết; TL duyệt chữ. Cần thêm một câu khi nguồn đã ở mốc hiện tại (ví dụ bản dịch vừa tạo): nay hộp ghi đổi từ một mốc sang chính mốc đó.
   **Trả lời (chủ dự án, 28/12 08:12):** giữ các câu đã viết. Khi mốc nguồn không đổi, hộp hiện «{name} đang gắn đúng bản hiện tại của {next}. Đánh dấu đã rà?». P-B50 thêm câu này.
2. Bản dịch vừa tạo mở ra trống mà chỉ đọc, nên chưa viết được ở đây. Có cần một câu chỉ chỗ viết không?
   **Trả lời (chủ dự án, 28/12 08:12):** không thêm câu. P-B50 lo cách mở bản dịch vừa tạo để viết.
