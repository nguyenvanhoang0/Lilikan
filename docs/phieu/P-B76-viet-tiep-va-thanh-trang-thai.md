# P-B76 · Thẻ Viết tiếp và thanh trạng thái

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Soạn thảo
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): điểm Viết tiếp dời theo lần lưu. Sửa 23/12 (TL) theo mô phỏng #649, chủ dự án đồng ý 14:01: dựng theo thiết kế, phần lõi tách sang P-A61; mười hai mục của thanh; câu từng dải; Hoàn tác trả điểm cũ. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: thêm hai ca dự phòng lõi có trả, lỗi sao lưu luôn hiện, mục của vùng viết. Sửa 24/12 (TL) theo mô phỏng #738, chủ dự án đồng ý 14:18: bảng ghép kết quả của lõi với ca của dải, ca Chương đã vào Lưu trữ, câu và chỗ đứng của lỗi sao lưu, số dòng HTML.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #738 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 2.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B76`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 121–143 | 121–143 | 221 |
| 3 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 3 · Thanh trạng thái | 31–44 | 194 |
| 4 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 2 · Kích thước | 21–30 | 130 |
| 5 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 106–106 | 106–106 | 100 |
| 6 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 115–115 | 115–115 | 62 |
| 7 | `app/src/lib/ui/overlay/menu.ts` | dòng 3–18 | 3–18 | 136 |
| 8 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4464–4492 | 4464–4492 | 759 |

## Mục tiêu

Ở màn mẫu `#/p/resume`, thẻ Viết tiếp ghi «Mùa gió chướng › Chương 1 · Cầu Bến Gió · bản đang viết · đoạn 4»; bấm một lần là vào đúng chỗ. Hôm khác bản đó đã vào Lưu trữ: thẻ vẫn mở được bản chính và nói rõ vì sao. Trong lúc viết, thanh trạng thái cho biết đã lưu chưa, bao nhiêu tiếng, đoạn mấy.

## Phạm vi sửa

`app/src/lib/features/resume/` (mới), `app/tests/resume.spec.js` (mới), `docs/phat-trien/no-hinh/P-B76.md` (mới). Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html` (mục 5) và `docs/thiet-ke/bang/L3-Quy-tac-bo-cuc.dc.html` (mục 3) và `docs/thiet-ke/bang/A0-Trang-tong.dc.html` (thanh trạng thái). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Câu của các dải và thông báo ở A24 dòng 625–658 (`S_w`); danh sách mục, cỡ và điều kiện hiện của thanh ở A0 dòng 2361, 4380–4408 (`sItem`), 4483–4485. Số dòng tính lại 24/12.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `resume` (`page`); `status-bar` (`page`). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `resume.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Dữ liệu thêm trong `sample.ts`:** Doc của «Cầu Bến Gió» có thêm một phiên bản «đang viết» khác bản chính và đủ sáu đoạn. Số Chương theo bộ mẫu (Chương 1), khác A24, ghi Chỗ lệch.
- **Thẻ Viết tiếp:** tên Truyện, Chương, bản, đoạn, lần sửa; một nút chính.
- **Dải dự phòng** ở nơi mở tới: mất vị trí thì về đoạn gần nhất còn lại; bản ở Lưu trữ thì mở bản chính, có «Xem trong Lưu trữ»; máy mới chưa có điểm thì mở bản chính. Mỗi ca một câu, mở bằng `?case=lost_position`, `?case=archived`, `?case=new_device`, `?case=document_start` (vẫn bản cũ, không tìm lại được đoạn), `?case=lost_version` (phiên bản đã mất, không có «Xem trong Lưu trữ»), `?case=lost_doc` (cả Chương hoặc nhánh đang viết đã vào Lưu trữ, có «Xem trong Lưu trữ»). `?case=` nào cũng bắt đầu ở thẻ; bấm thẻ thì tới nơi có dải. Dải do `resume/` tự vẽ, cùng kiểu `ViewStateNotice` (thành phần đó không nhận chữ riêng). Câu: «Đoạn đang viết lần trước không còn. Mở ở đoạn 3, chỗ gần nhất còn đúng.»; «Bản v2 đang ở Lưu trữ nên mở bản chính v1 từ đầu Chương.»; «Máy này chưa có điểm Viết tiếp nên mở bản chính v1. Điểm Viết tiếp lưu theo máy, không theo gói.»; «Không tìm lại được đoạn đang viết lần trước nên mở v2 từ đầu Chương.»; «Bản v2 không còn nên mở bản chính v1 từ đầu Chương.» (không tra được nhãn của bản đã mất thì «Bản đang viết lần trước không còn nên mở bản chính v1 từ đầu Chương.»); «Chương đang viết lần trước đang ở Lưu trữ nên mở «Cầu Bến Gió», tài liệu ở khung chính.»
- **Chọn ca nào:** dải nhận **một ca đã tính sẵn** kèm các nhãn. Hàm thuần `resumeNotice` trong `resume/` ghép từ kết quả của lõi (P-A61, #689), theo bảng; phiếu nối lệnh chỉ thay nguồn.

  | `point_source` | `fallback` | `reason.code` | Ca |
  |---|---|---|---|
  | `saved_point` | trống | trống | không có dải |
  | `saved_point` | `nearest_paragraph` | trống | `lost_position` |
  | `saved_point` | `document_start` | trống | `document_start` |
  | `saved_point` | `main_version` | `notfound.archived` | `archived` |
  | `saved_point` | `main_version` | `notfound.object` | `lost_version` |
  | `main_pane` hoặc trống | trống | trống | `new_device` |
  | `main_pane` hoặc trống | bất kỳ | `notfound.*` | `lost_doc` |

  Hàng cuối dễ sai nhất: mã cũng là `notfound.archived` nhưng nói về **Chương**, không phải phiên bản.
- **Dựng theo thiết kế, không theo lõi hiện nay.** Lõi luôn mở bản chính, mất đoạn thì về đầu Doc, bản ở Lưu trữ không có lý do. Props vì vậy có thêm phiên bản của điểm, lý do và đoạn thay thế ngoài `EdResumeGetRes`; phần lõi ở [P-A61](P-A61-viet-tiep-mo-ban-dang-viet.md). Phiếu này không chờ P-A61.
- **Điểm chỉ dời khi chữ đầu tiên được lưu** (A1.2 #105): mở, đọc, hay gõ rồi hoàn tác trước khi lưu không đổi thẻ. Khi điểm dời sang bản khác thì hiện thông báo «Điểm Viết tiếp trên máy này dời sang v2 · đoạn 3.» kèm Hoàn tác: trả **điểm** cũ, chữ đã lưu giữ nguyên. Gõ tiếp ở cùng bản thì điểm dời im lặng, không thông báo. Nhịp đợi lưu đọc từ `params.ts` (`luu.tu_luu_lang`).
- **Thanh trạng thái:** trạng thái lưu luôn hiện, không tắt được, có «Thử lại» khi lỗi; mười hai mục khác theo A0. **Bật sẵn:** Số tiếng, Vị trí đoạn, Phiên bản, Ngôn ngữ (chỉ hiện khi Truyện có từ hai ngôn ngữ), Cần xử lý (khi còn việc), Quyền sửa (khi có từ hai khung), Bản chính (khi có từ hai tab). **Tắt sẵn:** Số ký tự, Mục tiêu, Số Ý tưởng, Thời gian phiên, Lần sao lưu. Menu trên thanh (`MenuButton` có mục ✓) bật tắt từng mục; bản sao chỉ bật tắt ở Cài đặt, ghi Chỗ lệch. Cỡ Gọn 26 px, Vừa 34 px, tính cả viền; chữ Gọn dùng `--font-size-label`. «Ẩn» là một cờ của màn mẫu; ẩn mà lưu lỗi thì thanh tự hiện lại. **Lỗi sao lưu luôn hiện**, kể cả khi mục Lần sao lưu tắt hoặc thanh đang ẩn (`?backup=error`): «Sao lưu lỗi · ổ đích đầy» như A0, bấm thì gọi hàm truyền vào (mở Cài đặt › Dữ liệu). Khi chỗ hẹp, chỉ các mục tắt được dồn vào ⋯, từ cuối lên; trạng thái lưu và lỗi sao lưu **không bao giờ** vào ⋯. Mục tiêu chỉ hiện khi đã đặt mục tiêu. Số tiếng, Số ký tự, Vị trí đoạn, Phiên bản, Mục tiêu chỉ hiện khi đang viết; xem lúc không viết bằng `?writing=0`.
- Mỗi mục là một thành phần nhận giá trị qua props; bấm mục gọi hàm truyền vào.
- **Tình huống** (`?state=`): `first` (chưa có gì để viết tiếp), `loading`, `read_only`; lưu lỗi mở bằng `?save=error`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`: câu của `ViewStateNotice`. `loading`: `LoadingState`. `first`: «Chưa có trên máy này», nút «Mùa gió chướng · mở bản chính»; đây là thẻ lúc chưa có điểm, bấm vào thì tới nơi có dải `new_device`. Lưu lỗi: «Chưa lưu được. Phần bạn đang viết vẫn được giữ lại trên màn hình.» kèm «Thử lại» ở mục trạng thái lưu, không dùng dải.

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

- [x] Tắt hết các mục rồi mở `?backup=error`: vẫn thấy lỗi sao lưu. Sáu ca `?case=` hiện đúng câu; `resumeNotice` đúng cả bảy hàng của bảng.
- [x] Ca ở Mục tiêu.
- [x] Gõ tiếp ở đúng bản của điểm, sang đoạn khác, lưu xong: thẻ đổi đoạn, không có thông báo.
- [x] Bật đủ mười hai mục, `?backup=error`, chỗ chứa 480 px: trạng thái lưu và lỗi sao lưu vẫn ở ngoài ⋯.
- [x] Mở bản khác để đọc rồi về Thư viện: thẻ không đổi; gõ một chữ, đợi lưu xong rồi về: thẻ đổi.
- [x] Gõ ở bản khác, lưu xong rồi Hoàn tác từ thông báo: thẻ về điểm cũ, chữ còn.
- [x] Tắt hết các mục tắt được: vẫn còn trạng thái lưu.
- [x] Lưu lỗi: câu lỗi và «Thử lại» hiện cả khi thanh đang ẩn.
- [x] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: thanh 26 px ở cỡ Gọn, 34 px ở cỡ Vừa; đặt thanh trong chỗ chứa hẹp dần tới 480 px thì mục cuối dồn vào ⋯, không xuống hàng (đo theo chỗ chứa, không theo cửa sổ; A0 không có ⋯, ghi Chỗ lệch); không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng menu bằng Esc thì focus về nút đã mở.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  - Duyệt vòng 2 Đạt mã và hình trên `8dd6814b`, CI xanh; gộp #777 ngày 28/12 theo lệnh chủ dự án 07:18. TL ghép thử bốn PR: Node 410/410, 204 ca Playwright đạt.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Đặt thanh ở cạnh khác; trạng thái lưu lên hàng tab (P-B63); điểm ở nhánh khác và nút «Đặt lại điểm» của bản thử; điểm Viết tiếp trong Mở nhanh ([P-B83](P-B83-bang-lenh-va-mo-nhanh.md)); cổng kết phiên. Nối lệnh thật (phiếu nối dây, dự kiến; `ed_resume_get`, `ed_resume_set` đã có, chờ P-A61).

## Bàn giao

- **Trạng thái:** chờ duyệt vòng 2, PR #777. Đã đọc 8/8. Bản sao thiết kế: canvas `1798042426-8033`; vòng 2 đối chiếu lại A0 trên `main` 26/12.
- **Đã làm:** `#/p/resume` (thẻ, Mục lục, nơi mở tới có vùng viết thật và sáu dải) và `#/p/status-bar`. Quy tắc ở hàm thuần: `resumeNotice`, `noticeMessage`, `movePoint` (`resume.ts`); `visibleItems`, `itemText`, `fitCount` (`status.ts`). Tham số xem ở đầu hai tệp `*Sample.svelte`.
- **Vòng 2:** Quyết định TL 24/12 và 25/12 thay phần Hợp đồng tương ứng: nhãn «Độ dài chương dự kiến»; không viết thì ẩn mọi mục trừ Lần sao lưu; điểm đầu tiên im lặng. Hai mục Nên sửa: thanh biến mất khi giữ focus thì gọi `onleave`, nơi dùng đưa focus về vùng viết (chưa mở tài liệu thì về thẻ); chữ chờ lưu giữ riêng từng bản, «Thử lại» lưu hết, điểm dời một lần tới chỗ gõ sau cùng.
- **Kiểm:** `resume.test.js` 7 ca, `resume.spec.js` 26 ca. Trên mã vòng 1: 2 ca đơn vị và 5 ca trình duyệt của phần đổi đỏ, nay xanh. Kết quả bộ đầy đủ ở thân PR. Chờ Người kiểm xem hình trên Windows.
- **Cho phiếu nối lệnh:** thay `sample.ts`; dải nhận `EdResumeGetRes` qua `resumeNotice`. Chữ chờ lưu phải theo từng Doc. Nhãn của bản đã mất tra từ `lost_version_id`; thiếu nhãn ở ca `archived`, `document_start` thì cần câu riêng, vì câu không tên hiện có chỉ đúng với `lost_version`.
- **Tiêu hao:** 2 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Số Chương, tên bản | Chương 12, VI v5, VI v3.2 | Chương 1, v2, v1 | Bộ mẫu, Hợp đồng |
| Chữ của thẻ | Chương và giờ sửa; dòng phụ là điểm | Truyện › Chương · bản · đoạn; dòng phụ là nhãn bản và giờ sửa | Mục tiêu của phiếu |
| Thẻ khi chưa có điểm | Nút «Viết tiếp» | Nút «Mùa gió chướng · mở bản chính» | Hợp đồng |
| Mục lục | Nút Mở ở một hàng | Mở ở mọi hàng | Hàng nào cũng mở được |
| Tên Chương ở nơi mở tới | Cuối đường dẫn | Tiêu đề cấp 1 dưới đường dẫn | Màn cần một tiêu đề; nhận focus khi kho chỉ đọc |
| «Gõ thử một chữ», «Đặt lại điểm» | Có | Không có, gõ thẳng vào vùng viết | Không làm; điểm chỉ dời khi lưu xong |
| Đoạn đang đứng | Tô nền | Con trỏ và «Đoạn 4 / 6» trên thanh | Vùng viết thật, chưa có lớp tô đoạn |
| Bật tắt mục | Ở Cài đặt | Thêm menu ở cuối thanh | Hợp đồng |
| Thanh khi hẹp | Không có ⋯ | Dồn vào ⋯ từ cuối lên | Hợp đồng |
| Lưu lỗi | «Chưa lưu được · Thử lại» | Câu đủ kèm nút «Thử lại»; quá hẹp thì câu co bằng dấu ba chấm | Hợp đồng |
| Chữ cỡ Gọn | 11,5 px | 12 px (`--font-size-label`) | Hợp đồng |
| Bo góc thẻ | 12 px | 14 px (`--radius-panel`) | Token có sẵn |
| Biểu tượng ở nơi mở tới | Có ở nhãn phiên bản, «Về Thư viện», câu «Mở từ Mục lục…» | Chỉ có chữ | Chữ đã đủ nghĩa; để lô nợ hình quyết |
| Bề rộng vùng viết | Tối đa 680 px | Theo cột 760 px của trang | Dùng chung cột với thẻ và Mục lục; để lô nợ hình quyết |
| Lưu chữ lần đầu khi máy chưa có điểm | Hiện thông báo dời điểm | Im lặng | Quyết định TL 25/12: chưa có điểm cũ để Hoàn tác trả về |

**Câu hỏi cho TL**

Không còn. Hai câu của vòng 1 đã chốt ở Quyết định TL 25/12.
