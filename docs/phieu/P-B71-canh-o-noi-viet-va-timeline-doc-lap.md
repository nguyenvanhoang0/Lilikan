# P-B71 · Cảnh ở nơi đang viết và Timeline độc lập

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) (bảng Timeline); Thư viện (nhóm Timeline)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): mỗi Truyện một Timeline. Sửa 23/12 (TL) theo mô phỏng #640, chủ dự án đồng ý 14:01: cách vẽ Truyện đã có Timeline, dữ liệu mẫu, tên lấy sẵn, câu từng tình huống.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #640 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B71`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 85–121 | 85–121 | 276 |
| 3 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 122–150 | 122–150 | 178 |
| 4 | `docs/thiet-ke/van-ban/T4-Quy-tac-cot-cong-cu.md` | 3 · Timeline dạng cột | 28–34 | 160 |
| 5 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 266–312 | 266–312 | 300 |
| 6 | `docs/thiet-ke/van-ban/A25-Timeline-va-thoi-gian.md` | dòng 215–227 | 215–227 | 186 |
| 7 | `docs/phieu/P-B64-cot-cong-cu-va-bang-ghi-chu.md` | dòng 38–41 | 38–41 | 195 |
| 8 | `app/src/lib/ui/overlay/choice.ts` | dòng 5–33 | 5–33 | 177 |
| 9 | `app/src/lib/ui/overlay/placement.ts` | dòng 35–74 | 35–74 | 268 |

## Mục tiêu

Đang đọc lại Chương 12, tác giả bôi đoạn hai, chọn «Tạo cảnh từ vùng chọn…»: tên lấy sẵn từ chữ đầu, nơi gắn điền sẵn «Chương 12, đoạn 2». Cảnh mới hiện ở cột Timeline. Ở Thư viện › Timeline, tạo Timeline độc lập «Biên niên làng Bến Gió» không thuộc Truyện nào.

## Phạm vi sửa

`app/src/lib/features/scene-forms/` (mới), `app/tests/scene-forms.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A25-Timeline-va-thoi-gian.dc.html` (mục 2 và mục 3). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `scene-panel` (`tool`, `order` 30); `scene-from-text` (`page`); `timelines` (`library`). Thứ tự trên ray theo bảng `order` ở [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `scene_forms.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Dữ liệu thêm trong `sample.ts`:** một Chương 12 có ít nhất bốn đoạn, một Chương kề, bảng nối cảnh với (Chương, đoạn đầu, đoạn cuối), vài Timeline độc lập. Bộ mẫu chung chỉ có hai Chương, Doc chính hai đoạn. Ca Bản thảo độc lập dùng Doc «Ghi chép về Bến Gió».
- **Tên lấy sẵn** của cảnh: từ chữ đầu tiên của vùng chọn (bỏ khoảng trắng, dấu gạch, dấu ngoặc đứng trước) tới hết mệnh đề đầu, dừng ở `.`, `,`, `;`, `:`, `?`, `!`, `…`; không cắt theo số chữ, tác giả sửa được. Vùng chọn không có chữ nào thì «Cảnh mới». Loại cảnh lấy theo cảnh trước, không thêm ô vào hộp.
- **Thanh nổi** khi bôi chữ, neo theo khung vùng chọn bằng `Floating`, không chèn vào dòng chảy: «Tạo cảnh từ vùng chọn…». Các lệnh khác của thanh nổi để phiếu của chúng. Hủy thì giữ vùng chọn.
- **Cột Timeline** (`tool`): cảnh của Chương đang mở theo thứ tự đoạn, ‹ › sang Chương kề, thêm cảnh dự kiến, bấm cảnh thì tô đoạn, «Bỏ tô».
- **Thư viện › Timeline:** danh sách Timeline, cột ghi tên Truyện hoặc «Độc lập». Hộp «Timeline mới» có Phạm vi Thuộc Truyện hoặc Độc lập; chọn Độc lập thì ẩn ô Truyện. **Mỗi Truyện chỉ có một Timeline** (P-M20): Ô Truyện là `Dropdown`; Truyện đã có Timeline vẫn chọn được, mang dòng mô tả «Đã có Timeline» (`description` của `ChoiceOption`). Chọn vào thì dưới ô hiện dòng báo kèm nút «Mở Timeline», nút Tạo mờ. Nút gọi `onopentimeline(timelineId)`: màn mẫu mở `#/p/timeline?timeline=<id>` khi `findFeatureView("timeline")` có, chưa có thì đóng hộp và tô dòng đó trong danh sách.
- Màn `scene-from-text` là vùng viết mẫu ghép thanh nổi với cột. Chưa hiện «Điền giờ…», dấu Thiếu giờ và các vế «chưa có giờ», «vào Cần xử lý» ở hộp và thông báo (cần Lịch, đợt 4): thông báo chỉ là «Đã tạo cảnh «…».» kèm Hoàn tác. Ghi vào Chỗ lệch bản sao.
- **Tình huống** (`?state=`): `first` (chưa có Chương), `loading`, `read_only`, `off`. Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`: câu của `ViewStateNotice`. `loading`: `LoadingState`. `first` ở cột và vùng viết: «Truyện chưa có Chương. Thêm cảnh dự kiến để lập kế hoạch trước.»; ở danh sách: «Chưa có Timeline nào.» kèm nút «+ Timeline». Bản thảo độc lập: «Bản thảo độc lập không thuộc Truyện nào nên chưa có Timeline.» `off`: ẩn mọi lệnh Timeline, hiện `loi.module.off`, không vẽ nút «Công cụ và kiểm tra» vì app chưa có trang đó (ghi Chỗ lệch).
- **Quyết định TL 23/12 19:47** (#674): chưa có cảnh trước vùng chọn thì loại lấy theo cảnh đầu Chương, không có nữa thì «Hành động»; bấm dòng Timeline thì mở Timeline đó, tên truy cập của nút là tên Timeline; nhãn loại cảnh theo `danh_muc_ma.toml`; duyệt câu `scene_forms.timelines.new.taken`.

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; thời gian thế giới.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao (dòng nối: ray của P-B64 đã gộp; «Mở Timeline» sang tab khi P-B70 gộp)

## Nghiệm thu

- [x] Ca ở Mục tiêu.
- [x] Vùng chọn qua ba đoạn: nơi gắn ghi «đoạn 2–4», tô đủ ba đoạn.
- [x] Hộp «Timeline mới»: chọn Truyện đã có Timeline không được, nút Mở Timeline tới đúng Timeline đó; Timeline độc lập tạo được nhiều.
- [x] Vùng chọn trống hoặc chỉ có khoảng trắng (cả U+00A0, U+202F, U+2007; MHT-12): không có thanh nổi. «– Ông Sáu ơi, trời sắp mưa.» lấy tên «Ông Sáu ơi».
- [x] Bản thảo độc lập: cột nêu lý do chưa có Timeline, không có nút chết.
- [x] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: thanh nổi không che vùng chọn; cột lấp đầy cha, đo ở 240 và 420 px trong màn `scene-from-text` (khung `tool` của vỏ cố định 320 px); không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #674, duyệt vòng 2 Đạt, CI xanh sau một lần chạy lại Giao diện Windows, gộp `e8a16b5` 24/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Tab Timeline, Arc ([P-B70](P-B70-tab-timeline-va-cot-arc.md)); giờ của cảnh, đổi lịch của Truyện; neo cảnh vào Doc thật. Nối lệnh thật (P-B48, dự kiến).

## Bàn giao

- **Đã đọc:** 9/9, cộng HTML, CSS và script của A25 (canvas `1797939879-0320`), `Floating`, `Dialog`, `Dropdown`, báo cáo mô phỏng #640, mã màn mẫu của P-B69 (#673, để theo cùng cách dựng màn mẫu).
- **Đã xong:** `#/p/scene-from-text` (`?doc=draft` là bản thảo độc lập, `?width=240…420` đổi bề rộng cột), `#/p/scene-panel` và cùng cột đó trên ray của `#/p/tool-rail`, `#/p/timelines`. Ảnh ở `app/screenshots/P-B71/`.
- **Kiểm:** `app/tests/scene-forms.spec.js` 35 ca, đỏ khi chưa đăng ký màn; `scenes.test.js` 8 ca phép tính. Ngoài phạm vi: `app/tests/tool-rail.spec.js` (P-B64) giả định ray chỉ có Ghi chú; sửa **đúng như #673**, bên gộp sau lấy `main`. Kết quả bộ đầy đủ ở thân PR. Chờ CI và Người kiểm.
- **Còn mở:** nối lệnh thật (P-B48, dự kiến): thay `sample.ts`, giữ props của `ScenePanel`, `CreateSceneDialog`, `TimelineList`, `NewTimelineDialog`. P-B70 gộp thì «Mở Timeline» tự sang `#/p/timeline`; chưa có thì tô dòng trong danh sách.
- **Giới hạn của mẫu:** nơi gắn là số đoạn, nên thêm hay bớt đoạn phía trên thì phần tô không dời theo (neo thật ngoài phiếu).
- **Tiêu hao:** 1 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Thanh nổi | Chèn dưới đoạn; có Tạo hồ sơ, Liên kết | Lớp nổi cạnh vùng chọn; chỉ «Tạo cảnh từ vùng chọn…» | Hợp đồng |
| «Điền giờ…», Thiếu giờ, dải Cần xử lý, câu về giờ ở hộp và thông báo | Có | Không vẽ | Hợp đồng (cần Lịch) |
| Đầu cột | «Cột Timeline · Chương 12» | «Chương 12» giữa ‹ › | Hợp đồng; tên bảng do ray vẽ |
| Dòng phụ của cảnh | Chương và giờ | Đoạn và loại cảnh | Chưa có giờ; T4 đòi loại có nhãn |
| Cảnh dự kiến | Viền liền | Viền đứt, không bấm được | T4 §3; chưa có đoạn để tô |
| Thanh trạng thái | Số cảnh | Không vẽ | Ngoài phiếu |
| Ô Truyện | Ba nút đoạn | `Dropdown`, dòng báo và «Mở Timeline» | Hợp đồng |
| Nhãn cuối dòng Timeline | «Thuộc Truyện» | Tên Truyện | Hợp đồng |
| Dòng Timeline | Không bấm được | Nút mở Timeline | Kho chỉ đọc vẫn phải mở được |
| Nhãn loại cảnh | T4: «Hội thoại», «Nghỉ ngơi», «Chuyển tiếp» | «Đối thoại», «Lắng, nghỉ», «Chuyển cảnh» | Quyết định TL 23/12: theo `danh_muc_ma.toml` |
| Đầu cột ở 240 px | Một hàng (cột 280 px) | «Cảnh dự kiến» xuống hàng hai | Có thêm ‹ › nên không đủ chỗ; từ 280 px là một hàng |
| Tình huống `off` | Nút «Công cụ và kiểm tra» | Chỉ có câu báo | Hợp đồng: app chưa có trang đó |
| Hai hộp | 520 px, đường dẫn trên tiêu đề, gợi ý trong ô Tên | 480 px, đường dẫn dưới tiêu đề, gợi ý dưới ô | `Dialog`, `TextField` chung |

**Câu hỏi cho TL:** không còn; bốn câu vòng 1 đã trả lời ở Quyết định TL 23/12 19:47 (mục Hợp đồng).

**Sửa sau vòng 1** (23/12): tạo Timeline đầu tiên thì focus sang «+ Timeline» ở đầu trang; «Bỏ tô» trả focus về cảnh vừa tô; ‹ › tới Chương đầu hoặc cuối thì focus sang nút còn lại; «Bỏ tô» chỉ hiện khi cảnh được tô có trong cột. Nút đầu cột cao 26 px, nhãn cuối dòng Timeline là viên đặc không viền, theo A25. Năm ca mới ở `scene-forms.spec.js` đỏ trên mã cũ.
