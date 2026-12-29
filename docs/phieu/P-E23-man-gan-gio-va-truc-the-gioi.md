# P-E23 · Hộp Gắn thời gian cho cảnh và Timeline theo thời gian thế giới

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** ⋯ › Gắn thời gian… của cảnh; việc Thiếu giờ ở Cần xử lý; phiếu nối lệnh lịch về sau.
- **Bản sửa của** Bản 28/12. TL chốt 29/12 theo mô phỏng [#1029](https://github.com/nguyenvanhoang0/Lilikan/pull/1029). Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Nửa sau của hàng 8B-8, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md). Theo chốt của chủ dự án 28/12 16:34 về giờ của cảnh.

- **Làn** B · **Bước** Đợt 4 (8B) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1029 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-D07](P-D07-du-lieu-mau-dot-4.md), [P-B70](P-B70-tab-timeline-va-cot-arc.md) đã gộp); **Mở khóa** nối màn Lịch (dự kiến)

## Mục lục đọc

**7 mục · khoảng 5.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E23`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 63–121 | 63–121 | 434 |
| 3 | `docs/thiet-ke/van-ban/A16-Lich-hu-cau.md` | dòng 192–248 | 192–248 | 482 |
| 4 | `docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` | dòng 1398–1456 | 1398–1456 | 2.345 |
| 5 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 42–84 | 42–84 | 1.130 |
| 6 | `docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` | dòng 446–453 | 446–453 | 214 |
| 7 | `app/src/lib/shell/view-state.ts` | dòng 1–30 | 1–30 | 100 |

## Mục tiêu

Ở «Mùa gió chướng», cảnh «Đèn tắt bên sông» chưa có giờ. Tác giả mở Gắn thời gian…, nhập đầu theo lịch Âm dương, để trống cuối và đọc được «Cuối lấy từ đầu cảnh sau». Ví dụ đầu «ngày 13 tháng 10 năm 1, 22:00» là phút 400.200, cuối lấy 400.620. Trên trục thời gian thế giới, cảnh hồi tưởng «Chuyện cũ trong quán» đứng trước cảnh kể liền trước nó, số thứ tự kể vẫn hiện trong chấm.

## Phạm vi sửa

`app/src/lib/features/world-time/` (mới), `app/tests/world-time.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình. Không sửa `features/timeline/`: màn đó mở hộp này ở phiếu nối.

## Thiết kế

A25 mục 1–2 cho hộp gọn; A16 mục 3–4 cho các ô nhập và trục (`docs/thiet-ke/bang/A16-Lich-hu-cau.dc.html` dòng 1398–1456). Chỉ vẽ hai cách nhập lõi nhận: phút thế giới và theo lịch. Các cách «sau cảnh… bao lâu», «ước lượng», «nhãn tự do», sai số, mạch cảnh, tuổi nhân vật, sự kiện lặp: không vẽ, ghi vào «Chỗ lệch bản sao».

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `world-time` (`tab`), nhận `?scene=<id>` để mở thẳng hộp của một cảnh. Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `world_time.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm trong `sample.ts`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Hộp Gắn thời gian:** Đầu, Cuối. Mỗi mốc chọn «Thời gian thế giới» (mặc định) hoặc một lịch của Truyện; lịch chỉ có khi `tl.cal` bật, `tl.world` luôn được khi một trong hai bật. Thời gian thế giới nhập bằng ngày, giờ, phút tính từ mốc 0, chữ hiện «ngày 276, 22 giờ», không bắt tác giả đọc số phút. Ngày đếm từ 1 như lịch: phút 0 là ngày 1, 0 giờ; phút 1.440 là ngày 2. Trước mốc 0 ghi «trước mốc 0: 3 ngày 2 giờ» và nhập được bằng nút «Trước mốc 0». Theo lịch thì mỗi bậc một ô. Đổi cách ghi giữa hai loại giữ nguyên phút đã nhập.
- **Cuối để trống:** kết quả hiện ngay khi nhập đầu, chưa cần lưu; app thật hỏi lõi bằng hàm xem trước của P-M89, trong mẫu `sample.ts` giữ phép suy này. Không vẽ khối đặt ngưỡng của A16 mục 3, ghi Chỗ lệch; mẫu đặt sẵn một ngưỡng.
- Câu hiện ra nói rõ kết quả: lấy đầu cảnh sau (nêu tên và giờ), hoặc vì sao không lấy được, theo `end_reason` của P-M89: cảnh sau chưa có giờ, sớm hơn, quá xa, không có cảnh sau. Cảnh dự kiến thì nói «Cảnh chưa có bản văn nên chưa lấy được giờ cuối». Cuối trước đầu thì cảnh báo, vẫn cho lưu như lõi.
- **Xóa giờ** là một nút trong hộp, có Hoàn tác. Có cuối thì phải có đầu.
- **Trục thời gian thế giới:** chấm theo giờ đầu, số trong chấm là thứ tự kể; cảnh có cuối thì có thanh; cảnh trùng giờ xếp chồng và đếm được. Hiện theo thời gian thế giới hoặc theo một lịch. Khoảng cách đều (mặc định) hoặc theo tỉ lệ; ở tỉ lệ thật các chấm chạm nhau thì gộp thành một chấm có số đếm, phóng to thì tách. Cảnh chưa có giờ nằm ở «Chưa đặt được lên trục», bấm là mở hộp.
- Trục là vùng kéo hai chiều được, có nút phóng to, thu nhỏ; bàn phím ← → đi theo giờ, Enter mở hộp. Cùng dữ liệu có dạng danh sách cho trình đọc màn hình.
- Quy đổi trong bản mẫu là bảng ngày đầu của 37 tháng Âm dương năm 1–3 cộng phép nhân ngày, giờ, phút, khớp `start_world_min` của P-D07. Tám cảnh của P-D07 đều là dự kiến, mà lõi chỉ suy cuối giữa các cảnh đã có bản văn: `sample.ts` dựng một mạch kể riêng, đặt các cảnh ở Mục tiêu là đã có bản văn, giữ một cảnh dự kiến, và ghi rõ điều đó; không viết lại bộ quy đổi của lõi. Ngày không có trong tháng thì báo dưới ô, không tràn sang tháng sau. Mẫu có thêm hai cảnh trùng giờ và một cặp quá ngưỡng. Giá trị nhập ngoài bảng thì mẫu báo «Bản mẫu chỉ có lịch Âm dương năm 1–3», ghi vào Bàn giao.
- **Tình huống** (`?state=`): `first` (chưa cảnh nào có giờ), `loading`, `read_only`, `off` (tắt cả hai công tắc: xem được, không gắn được), `many` (3.000 cảnh). `?case=world_only`: lịch tắt, chỉ còn thời gian thế giới. `?case=no_timeline`: Timeline tắt, giờ đã gắn vẫn xem được, không gắn, không suy cuối (`VIEW_STATES` không có giá trị này).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast` (`toast.ts`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Bộ chọn có ô lọc, nhóm, chọn nhiều: `app/src/lib/ui/overlay/Picker.svelte`. Dữ liệu mẫu đợt 4: [P-D07](P-D07-du-lieu-mau-dot-4.md) (đã gộp #986).

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; kéo thả để đổi giờ.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [x] Gắn giờ cho «Đèn tắt bên sông» xong thì cảnh trước nó («Lời hẹn ở bến») cũng hết báo và lấy cuối 400.200.
- [x] Ngày 30 của tháng 29 ngày báo dưới ô; hai cảnh trùng giờ đếm đủ; tỉ lệ thật với bảy cảnh vẫn bấm được từng cảnh sau khi phóng.
- [x] Phút 0, phút −1, phút 1.440 hiện đúng chữ.
- [x] Mọi câu của «Cuối để trống» và cảnh báo cuối trước đầu hiện đúng cảnh.
- [x] `many`: kéo và phóng không giật thấy rõ, chỉ vẽ phần đang thấy; ghi số đo.
- [x] `world_only` không có dấu vết của lịch.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [x] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1060 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1060 đã duyệt Đạt.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Lệnh thật; cách nhập khác hai cách trên; kéo cảnh trên trục; nhánh, lượt lặp, du hành (A25 mục 5).

## Bàn giao

- **Đã đọc** 12/12 mục bước, 1/1 mục TS, 7/7 mục phiếu, báo cáo #1029. Đọc thêm CSS `.lh-*` của A16, các thành phần `ui/` và khuôn `features/timeline`, tên `end_reason` ở P-M89.
- **Đã xong** Màn mẫu `#/p/world-time`: trục, danh sách, hộp Gắn thời gian, đủ tình huống ở Hợp đồng.
- **Kiểm** Bộ kiểm ở AGENTS.md; ca đỏ do môi trường phiên ghi ở PR. 11 ca hàm thuần, 24 ca Playwright. Không có mã cũ để chạy đỏ, nên làm hỏng 14 chỗ của mã, ca tương ứng đều đỏ (bảng ở PR). Số đo `many`: một lượt kéo với 3.000 cảnh tốn trung vị 0,3 ms, p95 khoảng 6 ms script và bố cục, chưa tính vẽ; dưới 60 chấm và 30 hàng trong DOM.
- **Dữ liệu mẫu** Bảy cảnh coi như đã viết, «Chờ nước xuống» là dự kiến, thêm «Sáng trên bến» và «Bên kia sông» trùng giờ; ngưỡng 3 ngày. Giờ ngoài bảng báo «Bản mẫu chỉ có lịch Âm dương năm 1–3».
- **Chỗ lệch bản sao**
  - Hộp (A25 mục 1): Đầu và Cuối nằm cùng lúc thay nút chọn Biên, để thấy ngay giờ cuối và cảnh báo; bỏ Thời lượng, Độ chính xác, Bậc, Phần, các cách nhập khác. Mỗi bậc là ô gõ thay nút − +.
  - Bảng cảnh (A16 mục 3): hộp nổi thay khối mở trong hàng; đứng dưới trục; bỏ «Việc cần làm» và khối đặt ngưỡng.
  - Trục (A16 mục 4): bỏ chọn Trục ngang, dải nền theo ngày (`lh-wtday`), mạch cảnh, nhãn khoảng cách xa, khối chi tiết (bấm chấm là mở hộp); thêm Phóng to, Thu nhỏ, chấm gộp vuông. Cảnh dự kiến ghi «–» vì chưa có thứ tự kể.
- **Còn mở** Nhãn tab là «Thời gian thế giới», tiêu đề trong màn giữ đủ «Timeline theo thời gian thế giới»: menu thêm tab đã có mục «Timeline». Người kiểm xem hình trên Windows; [nợ hình](../phat-trien/no-hinh/P-E23.md). Phiếu nối thay `sample.ts`, `sample-rules.ts`; hai giá trị `planned`, `timeline_off` của `EndReason` là của màn, lõi chưa trả.
- **Sửa vòng 1** (báo cáo trên `3652fbf2`) Bất biến: trục đứng yên từ lúc nhấn tới lúc thả, trừ khi đang kéo; lượt nhấn nào cũng kết thúc khi thả, dù thả ở đâu.
  - C1: đang nhấn thì không dời trục theo focus. Ca bấm một lần: chấm ngoài cùng ở 1.100 px, chấm cách hai mép 20 và 60 px, chấm trên cùng của chồng 12 cảnh, chấm gộp sát mép.
  - Thả ngoài trục: nghe thả chuột ở cửa sổ thay vì xét `buttons`, để cả lượt Tab ngay sau đó cũng đúng.
  - Focus sau Xóa giờ về nút ở «Chưa đặt được lên trục»; thêm dòng dải nền theo ngày ở trên.
  - Sáu ca mới đều đỏ trên mã cũ: `playwright test world-time.spec.js -g "last visible dot|either edge|tall stack|merged dot near|released outside|unplaced scene after"`.
- **Tiêu hao** Hạn mức không hiện. 1 phiên; ngữ cảnh không có số đo, ước lượng đã vượt mốc 150k; làm nốt để phiên khác khỏi đọc lại từ đầu.

**Câu hỏi cho TL**

1. Lõi có trả lý do riêng cho cảnh dự kiến và khi Timeline tắt không, hay màn tự suy từ việc cảnh chưa có bản văn và công tắc? Đang chọn: màn tự biết.
2. Cảnh dự kiến trên trục ghi «–», không đánh số. Muốn hiện thứ tự dự kiến thì cần đổi.

**Đóng phiếu (TL, 29/12):** PR #1060 đã gộp vào `main` qua PR ghép #1143. TL trả lời: lõi trả `not_written` cho cảnh dự kiến, màn đổi sang câu của `planned` ở [P-E40](P-E40-noi-man-lich.md); cảnh dự kiến giữ dấu «–».
