# P-B82 · Cột Phiên bản, so sánh và đặt bản chính

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) (bảng Phiên bản)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): tạo phiên bản chuyển chỗ viết sang bản mới, như lõi. Sửa 23/12 (TL) theo mô phỏng #661, chủ dự án đồng ý 14:01: bộ thử của P-B64 được sửa id, bề rộng cột, đặt bản chính dời chỗ viết, đơn vị «chỗ» khi so sánh, sửa hai dòng mục lục. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: Hoàn tác «Đặt làm bản chính» theo lõi. Sửa 24/12 (TL) theo mô phỏng #742, chủ dự án đồng ý 14:18: chiều so sánh và tham số tuyến, ghim bản chính tự động, nghĩa của Hoàn tác về tự động, bỏ phần sửa `tool-rail.spec.js`, số dòng HTML. Sửa 24/12 (TL) theo mô phỏng #780, chủ dự án đồng ý 24/12 22:13: `?case=written` cho ca Mục tiêu, gộp chỗ khác theo cặp vị trí, đoạn chỉ đổi định dạng, bản mới trên đầu.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #780 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B82`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 28–65 | 28–65 | 286 |
| 3 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | 9 · Bảng tương tác | 248–263 | 295 |
| 4 | `docs/thiet-ke/van-ban/A3-Form-thiet-ke-lai.md` | dòng 357–370 | 357–370 | 72 |
| 5 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | dòng 114–126 | 114–126 | 142 |
| 6 | `docs/phieu/P-B64-cot-cong-cu-va-bang-ghi-chu.md` | dòng 35–45 | 35–45 | 403 |
| 7 | `app/src/lib/features/tool-rail/rail.ts` | dòng 1–8 | 1–8 | 54 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 44–90 | 44–90 | 181 |
| 9 | `app/src/lib/features/tool-rail/context.ts` | dòng 1–13 | 1–13 | 141 |
| 10 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 190–216 | 190–216 | 130 |
| 11 | `crates/lilikan-core/src/foundation/n4_versions/compare.rs` | dòng 124–184 | 124–184 | 211 |

## Mục tiêu

Tác giả đã tự chọn v1 làm bản chính. Trước khi viết lại cảnh cầu, bấm «Tạo phiên bản…», đặt tên «Viết lại cảnh cầu»: chỗ viết chuyển sang bản mới, v1 giữ nguyên. Viết xong thì So sánh: đi từng chỗ khác bằng ← →. Ưng bản mới, bấm «Đặt làm bản chính…», thấy 3 ghi chú và 1 cảnh sẽ dò lại chỗ gắn, rồi đồng ý.

## Phạm vi sửa

`app/src/lib/features/versions/` (mới), `app/tests/versions.spec.js` (mới), `docs/phat-trien/no-hinh/P-B82.md` (mới). **Không** sửa `app/tests/tool-rail.spec.js`: từ #673 bộ thử đó đã bỏ màn mẫu của thư mục khác. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html` (mục 2 và mục 6). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Số đo và hàng «Đổi» của hộp xem trước chỉ có ở tệp HTML, dòng 270–295 và 408–426 (tính lại 24/12).

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `versions` (`tool`, `order` 60); `version-compare` (`page`). Thứ tự trên ray theo bảng `order` ở [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `versions.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ ở **mức mô-đun** (cửa sổ lớn chạy hai bản của bảng cùng lúc, xem `tool-rail/context.ts`), tải lại trang thì về như đầu.
- **Cột** lấp đầy cha, không tự đặt bề rộng: ray của P-B64 cho 240–420 px, `#/p/versions` là 320 px (bản sao 330 px, ghi Chỗ lệch). Danh sách phiên bản xếp `version_no` **giảm dần**, bản mới trên đầu, so theo số (v10 trên v9); nhãn trùng với «v» cộng số bản thì không lặp lại; dấu «Bản chính» và «Đang viết», nút theo hàng: Mở ở khung Phụ, So sánh, Đặt làm bản chính…. «Mở ở khung Phụ» mở `#/p/version-compare?version=<id>` một khung «Chỉ đọc»; mở ở khung Phụ thật để phiếu nối lệnh, vì màn `studio` chưa nhận phiên bản từ ngoài.
- **Tham số thử** (gõ trên địa chỉ, không thêm khối nào trên màn): `?case=written` gọi hàm ghi chữ của `sample.ts` một lần cho bản đang viết, với đoạn mẫu có đủ thêm, bớt, sửa, dời; `?case=missing` cho một mốc không còn.
- **Tạo phiên bản…:** chỉ có tên, không bắt buộc: để trống thì gửi `label = null`, hàng hiện số bản và giờ tạo; nút Lưu luôn bật. Lõi chưa có ô ghi chú (`VerCreateReq`). Tạo xong thì dấu «Đang viết» sang bản mới.
- **Bản chính tự động** (`main_auto`): dấu ghi «Bản chính (tự động)» và theo bản viết gần nhất. Tác giả tự chọn thì ghi «Bản chính». Bản đang là chính **tự động** vẫn có nút «Đặt làm bản chính…» để ghim (lõi cho ghim; bản sao ẩn, ghi Chỗ lệch); đã tự chọn thì ẩn. Lối về tự động ngoài Hoàn tác để phiếu nối lệnh.
- **So sánh:** bản của hàng với bản đang viết, `version_no` **nhỏ hơn ở bên trái**, tuyến `#/p/version-compare?before=<id>&after=<id>` (`<id>` là `version_id`, màn tự đổi ra `tip_revision_id` khi so) (lõi đảo Thêm với Bớt khi đổi chỗ hai bản). Hàng đang viết thì nút So sánh mờ. Hai bản cạnh nhau; đoạn thêm, bớt, sửa, dời theo bốn nhóm của lõi, có chữ và dấu, không chỉ có màu; «Chỗ trước», «Chỗ kế tiếp» mờ ở hai đầu. **Một chỗ là một đoạn**: gộp theo cặp `before_position`, `after_position`, không theo `paragraph_id` (ID được phép trống và có thể trùng); xếp theo vị trí ở bản sau (đoạn bớt theo bản trước); đoạn vừa dời vừa sửa mang hai nhãn. Tới một chỗ thì khung trái cuộn tới `before_position`, khung phải tới `after_position`; đoạn thêm hay bớt chỉ có một vị trí, khung kia cuộn tới đoạn khớp gần nhất đứng trước, không có thì đứng yên. Vị trí chỉ đếm đoạn và tiêu đề.
- **Đoạn lõi báo «sửa» mà chữ y hệt:** giao diện bỏ `attrs.id` rồi so lại. Giống hết thì không tính là một chỗ (đoạn cũ vừa được cấp ID); chữ giống mà định dạng khác thì nhãn «Đổi định dạng». Không còn chỗ nào thì «Hai bản giống nhau». Ghi vào Bàn giao cho phiếu nối lệnh: nên sửa ở lõi để bỏ qua việc cấp ID.
- **Đóng trang so sánh** thì focus về nút So sánh của hàng đã mở (nhớ hàng ở mức mô-đun).
- **Đặt làm bản chính…** xem trước ba hàng Đổi («Thư viện, tìm kiếm mặc định và số chữ đọc theo …»), Giữ, Dò lại; số là dữ liệu mẫu, lõi chưa có lệnh xem trước. Đặt xong thì dấu «Đang viết» cũng sang bản đó, như lõi (`ver_set_main`). Hoàn tác gọi lại đúng việc đó với bản chính cũ (hoặc `null` khi trước đó là tự động): chỗ đang viết sang tip của bản chính cũ, như mọi lần đặt bản chính. Lõi không có lệnh dời riêng chỗ đang viết. `null` nghĩa là chọn bản có lần ghi nội dung cuối: đã có chữ mới ở bản vừa đặt thì bản chính ở lại đó, dấu thành «(tự động)». Câu: «Đã đặt v2 làm bản chính.»; sau Hoàn tác: «Bản chính và chỗ đang viết đã về v1.» (hoặc «Bản chính theo bản viết gần nhất: v2.» khi bản chính ở lại).
- «Đổi tên», «Lưu trữ» phiên bản chưa có lệnh ở lõi nên không hiện.
- **Tình huống** (`?state=`): `first` (chưa có mốc), `loading`, `read_only`, `busy`, `many` (60 phiên bản). Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).
- **Câu của từng tình huống.** `read_only`, `busy`: câu của `ViewStateNotice` (câu riêng của A24 ghi Chỗ lệch). `loading`: `LoadingState`. `first`: «Chưa có mốc để so sánh. Lưu một phiên bản để giữ lại bản đang viết.» Mốc không còn: «Không còn mốc này.» tại hàng.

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

- [x] Ca ở Mục tiêu, bước viết bằng `?case=written`; Hoàn tác thì bản chính về v1 và dấu «Đang viết» **cũng về v1**. Trước đó là tự động và chưa có chữ mới thì về v1 «(tự động)»; đã có chữ mới ở v2 thì v2 «(tự động)».
- [x] Tạo phiên bản khi bản chính đang tự động: dấu «(tự động)» chưa sang bản mới cho tới khi có chữ mới được lưu ở đó (kiểm hàm thuần ghi chữ của `sample.ts` bằng bộ thử Node; màn không có vùng gõ). Quay lại từ trang so sánh vẫn còn bản vừa tạo.
- [x] So sánh từ hàng v1 khi đang viết v2, và từ hàng v3: bản số nhỏ luôn ở bên trái, Thêm và Bớt đúng chiều.
- [x] So hai bản giống hệt: nêu «Hai bản giống nhau», không có nút chuyển chỗ.
- [x] Đoạn dời chỗ mà không sửa chữ thì ghi là dời, không ghi là bớt rồi thêm.
- [x] Đoạn vừa dời vừa sửa: một chỗ, hai nhãn.
- [x] Hai đoạn không có ID đều sửa: hai chỗ. Đoạn chỉ đổi chữ đậm: «Đổi định dạng»; đoạn chỉ được cấp ID: không tính.
- [x] Chỗ đầu là đoạn thêm, chỗ cuối là đoạn bớt: khung không có đoạn đó không nhảy về đầu trang.
- [x] Đóng trang so sánh: focus về nút So sánh của hàng. Bản có nhãn «v1» không hiện «v1 · v1».
- [x] Mốc không còn (`?case=missing`): báo tại hàng, các hàng khác vẫn dùng được.
- [x] Mỗi tình huống hiện đúng câu ghi ở mục Tình huống của Hợp đồng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: cột đứng vừa ở 240 px không cắt nút, đo ở `#/p/tool-rail` với cột kéo về mức nhỏ nhất; hai khung so sánh rộng bằng nhau, cuộn cùng đoạn; không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #816, duyệt vòng 2 Đạt, CI xanh ở `a78cbc9`, gộp `b7d1ed5` 25/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Bản đồ phiên bản; nhánh, điểm gộp; khung Phụ thật ([P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md)). Nối lệnh thật (phiếu nối dây sau P-B56, dự kiến).

## Bàn giao

- **Đã đọc** 11/11 và #780. Đọc thêm `compare.rs` 50–230 (phần đọc đoạn và dãy tăng dài nhất) và `create.rs` 50–124 để bản mẫu cho cùng kết quả với lõi; `NotesPanel.svelte`, `ToolRail.svelte`, `modal.ts`, `Toast.svelte`, `App.svelte` 455–600 để theo cách dựng cột, trả focus và quay lại.
- **Đã xong:** `version-book.ts` (tạo, ghi chữ, đặt bản chính), `compare.ts` (so theo đoạn, gom chỗ), `VersionsPanel`, hai hộp, `VersionCompare`; `*Sample.svelte` nối với `sample.ts`. Thành phần chỉ nhận props, nên phiếu nối lệnh thay hai tệp `*Sample` và bỏ `compareContents`, `version-book.ts` phần ghi.
- **Kiểm:** 14 ca Node, 29 ca Playwright (sau vòng 1). Màn mới nên trên mã cũ không có gì để chạy; thay vào đó đã thử 9 đột biến (gộp theo ID, đếm việc cấp ID, bản đang viết không dời, tự động nhảy sai, khung về đầu trang, hàng luôn bên trái, Hoàn tác còn khi chỉ đọc, lỗi lan sang hàng khác, Enter khi ghép Telex), ca tương ứng đều đỏ. Ảnh ở `app/screenshots/P-B82/`.
- **Bộ đầy đủ ở máy này:** `cargo test` đạt, riêng ba ca `rebuild_faults` chỉ đọc đỏ khi chạy bằng root và đạt bằng tài khoản thường. Playwright còn đỏ một ca `editor.spec.js:379`, đỏ cả khi bỏ thư mục `versions`, xanh trên CI.
- **Ngoài Phạm vi sửa:** `app/tests/feature-views.spec.js` lấy nguyên đoạn sửa của #796 (tải trước máy chủ thử). Ca này đỏ trên Windows CI vì lần tải đầu quá 5 giây; có hay không có thư mục `versions` đều đạt khi máy rảnh.
- **Cho phiếu nối lệnh:** nên sửa `ver_compare` để bỏ qua việc cấp ID; hiện giao diện tự lọc. Lõi không trả đoạn không đổi, nên giao diện ghép chúng theo thứ tự để biết chỗ cuộn. Lối về tự động ngoài Hoàn tác chưa có.
- **Đã chọn:** câu «Chưa có mốc để so sánh» hiện khi chỉ có một phiên bản, kể cả ở Bình thường. Chỗ khác xếp đúng số vị trí, nên một đoạn bớt có thể đứng trước đoạn thêm nằm phía trên nó. Từ ray công cụ sang trang so sánh rồi quay lại thì cột đóng (trạng thái ray của P-B64), focus chỉ về hàng ở `#/p/versions`.

**Chỗ lệch bản sao** (A24 mục 2, canvas `1798123671-83e7`)

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Cột | 330 px, có tiêu đề «Phiên bản» | theo ray, màn riêng 320 px; không lặp tiêu đề | Hợp đồng; ray đã có đầu bảng |
| Dấu «Bản chính», «Đang viết» | chữ nối vào tên | thẻ nhỏ dưới tên | Hợp đồng gọi là dấu; tên dài không đẩy mất dấu |
| Nút của hàng | cao 28 px | 32 px | `Button` dùng chung |
| Bản chính tự động | ẩn nút đặt | còn nút để ghim | Hợp đồng |
| Hộp Lưu phiên bản | có Ghi chú, tên trống thì mờ nút | chỉ có tên, nút luôn bật | Hợp đồng, lõi chưa có ghi chú |
| Dòng dẫn trong hai hộp | «Cầu Bến Gió › A3 F12» | tên Doc, đứng dưới tiêu đề | Mã bảng không dành cho tác giả; đầu hộp là của `Dialog` |
| Chữ «neo» trong hộp Đặt | «neo ghi chú», «neo lịch sử» | «chỗ gắn» | Theo chữ ở Mục tiêu |
| So sánh | mở ngay trong vùng viết, bản đang viết bên trái | trang riêng, bản số nhỏ bên trái, hai khung có đầu ghi tên bản | Hợp đồng |
| Khung Phụ | cạnh vùng viết | trang một khung | Hợp đồng, khung thật ở phiếu nối lệnh |
| Nền chữ chỉ đọc | `--bg2` | `--color-bg`, như nền trang | Chưa có token cho `--bg2` (như P-B68); vẫn khác trang viết |
| Dòng nguồn ở hộp Lưu phiên bản | «bản đang thao tác» | «bản đang viết» | Cùng chữ với dấu «Đang viết» và câu «Chưa có mốc để so sánh…» của Hợp đồng |
| Đoạn khác | chỉ nền màu | nền màu, dấu và chữ | Hợp đồng |
| Kho chỉ đọc | câu riêng | câu của `ViewStateNotice` | Hợp đồng |
| Chip nhánh, điểm gộp, Bản đồ phiên bản | có | không | Mục Không làm |

**Câu hỏi cho TL:** không có.

- **Sửa vòng 1:** (1) mỗi lần sang chỗ khác đều cuộn lại, kể cả khi hai chỗ cùng trỏ một đoạn; (2) hai hộp không gửi được khi kho chuyển sang chỉ đọc hay bận lúc hộp đang mở, hộp ở lại để không mất tên đã gõ; (3) nút «Đóng so sánh», «Đóng khung Phụ» không viền, không nền; (4) nền chữ chỉ đọc khác trang viết; (5) theo gợi ý, đoạn không đổi được ghép theo ID, không có ID thì theo vị trí, như lõi. Một ca Node và bốn ca Playwright mới đều đỏ trên mã vòng 1 (`node --test src/lib/features/versions/versions.test.js`; `playwright test versions.spec.js -g "each step scrolls|left open|flat"`), nay đạt. Chụp lại ba ảnh so sánh, thêm hai ảnh khung Phụ.
- **Bước kế:** duyệt vòng 2; Người kiểm xem hình trên Windows.
- **Tiêu hao:** 2 phiên; không đọc được % hạn mức.
