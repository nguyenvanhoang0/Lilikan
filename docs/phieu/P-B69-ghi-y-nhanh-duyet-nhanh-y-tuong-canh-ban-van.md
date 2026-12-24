# P-B69 · Ghi ý nhanh, Duyệt nhanh và Ý tưởng cạnh bản văn

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) (bảng Ý tưởng)
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52. Sửa 23/12 (TL, chủ dự án đồng ý 09:08): phạm vi của lượt duyệt và lượt dở. Sửa 23/12 (TL) theo mô phỏng #627, chủ dự án đồng ý 10:05.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #627 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) đã gộp 22/12 #569); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B69`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | Hợp đồng | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 82–93 | 82–93 | 58 |
| 3 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 157–187 | 157–187 | 171 |
| 4 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 287–287 | 287–287 | 68 |
| 5 | `docs/phieu/P-M26-y-tuong-duyet-the.md` | dòng 30–35 | 30–35 | 412 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | Ý tưởng: bộ lọc | 316–325 | 142 |
| 7 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 143–148 | 143–148 | 25 |
| 8 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | 7 · Bảng tương tác | 440–455 | 293 |

## Mục tiêu

Đang viết giữa câu, tác giả nhấn Ctrl+Shift+I, gõ «Đèn tắt đúng lúc triều lên», Enter: ô đóng, con trỏ về đúng chỗ, số Ý tưởng tăng một. Tối đến mở Duyệt nhanh, đi qua 12 ý «Mới» của «Mùa gió chướng» bằng G, S, →, A, lỡ tay thì Ctrl+Z.

## Phạm vi sửa

`app/src/lib/features/idea-capture/` (mới), `app/tests/idea-capture.spec.js` (mới), một dòng ở `docs/phat-trien/Lilikan-No-hinh.md`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A26-Theo-doi-quanh-Truyen.dc.html` (mục 1 (Duyệt nhanh) và mục 2). Mở tệp HTML, tìm theo tên mục để lấy cây khối, kích thước và token; mục lục đọc ở trên chỉ là phần chữ. Cây khối: Duyệt nhanh ở dòng 505–509, vùng viết và ô ghi ý ở 555–561, bảng Ý tưởng ở 562–566; hành vi ở khối script, dòng 723–727, 789–794, 911–914.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `idea-triage` (`page`); `idea-panel` (`tool`, `order` 50); `idea-quick` (`page`). Thứ tự trên ray theo bảng `order` ở [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md). Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `idea_capture.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm ngay trong `sample.ts`, không sửa `workspace.json`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Đủ 12 ý «Mới».** Bộ mẫu chỉ có ba ý «Mới» thuộc «Mùa gió chướng». `sample.ts` thêm chín ý. Ý của Thư viện không vào lượt duyệt của Truyện, như lõi.
- **Ghi ý nhanh:** ô một dòng neo ở con trỏ, đổi phía khi sát mép, không che dòng đang gõ. Enter lưu, Esc bỏ; ô trống thì báo «Nhập ít nhất một chữ.» tại ô. Màn `idea-quick` là vùng viết mẫu để thử ô này. Neo theo **dòng chứa con trỏ**, dùng `Floating` có sẵn; bản sao đặt ở chỗ cố định, ghi lệch. Lưu hay bỏ đều trả đúng vùng chọn cũ, không chỉ trả focus. Ô chỉ nhận chữ trơn: `#`, `@` lưu như chữ thường, chữ gợi ý trong ô là «Ghi một dòng».
- **Duyệt nhanh:** một thẻ mỗi lần; G Giữ, S Để sau, → Bỏ qua, A Lưu trữ, Ctrl+Z hoàn tác từng bước. **Một lượt gồm một phạm vi và một vòng đời** (như lõi P-M26), dùng danh sách chốt lúc bắt đầu. Đang lọc «Tất cả» hay theo Nơi dùng thì hỏi chọn phạm vi trước khi mở. Có lượt dở thì hỏi «Tiếp tục» hoặc «Bắt đầu lại». Hoàn tác một ý đã đổi ở nơi khác thì bị từ chối: nêu lý do tại thẻ, giữ nguyên ý. «Dừng và lưu vị trí» trả về nơi mở.
  - Lưu trữ là trạng thái riêng, không phải vòng đời. Hoàn tác trả ý về trạng thái cũ: vòng đời cũ, hoặc ra khỏi Lưu trữ.
  - Bỏ qua cũng là một bước, hoàn tác được. Hết thẻ vẫn hoàn tác được lần chấm cuối.
- Ý ghi nhanh thuộc phạm vi Truyện đang mở; ở bản thảo độc lập thì thuộc Thư viện.
- **Bảng Ý tưởng** (`tool`): dropdown Phạm vi bốn lựa chọn như bảng «Ý tưởng: bộ lọc», mặc định «Gắn với bản thảo này»; ghi nhanh ở đầu bảng bằng cùng thành phần với Ghi ý nhanh; gắn ý vào Chương từ ⋯ của thẻ, mở hộp «Gắn nơi dùng» chọn sẵn Chương đang mở, thông báo có Hoàn tác. Hai phần ghi nhanh và gắn ý không có ở bản sao, ghi vào «Chỗ lệch bản sao»; «Mở trong Thư viện» gọi hàm truyền vào.
- **Quyết định TL 23/12 19:47:**
  - Hoàn tác bị từ chối vì ý đã đổi: dưới câu báo có câu «Ý sẽ về «{lifecycle}» như trước khi bạn chấm; thay đổi ở nơi khác bị bỏ.» và nút «Vẫn hoàn tác» (`force` của lõi). Ý không còn trong kho: nút «Bỏ bước này», chỉ lùi vị trí. Không tự làm thay tác giả; sau đó Ctrl+Z hoàn tác tiếp các bước trước.
  - Ý ghi ở đầu bảng không tự gắn vào Chương; thông báo có nút xem, chuyển bộ lọc sang cả Truyện và đưa focus tới thẻ vừa ghi.
  - Bấm ra ngoài ô ghi ý thì đóng và giữ chữ trong phiên đang mở; Esc là bỏ.
  - Hết thẻ rồi rời màn, mở lại là lượt mới.
- Phím G, S, A, → chỉ nhận khi focus ở thẻ, không nhận khi đang gõ ở ô nào, không nhận khi giữ Ctrl, Alt. **Ctrl+Z nhận ở cả màn** Duyệt nhanh, trừ khi focus ở ô nhập.
- **Tình huống** (`?state=`): `first`, `read_only`, `busy`, `off`.
  - `off`: «Ý tưởng đang tắt ở phạm vi này. Ý đã ghi vẫn nằm trong kho. Bật lại ở Bộ công cụ.», không vẽ ô ghi và thẻ.
  - `first`: Duyệt nhanh dùng «Chưa có ý tưởng nào.»; bảng dùng «Chưa có ý gắn với Chương này.» kèm «Xem ý của cả Truyện».
  - `read_only`: G, S, A, → và Ctrl+Shift+I đều mờ, có lý do; thẻ vẫn xem được; Ctrl+Z không chạy. Bỏ qua cũng là một lượt ghi ở lõi (sửa theo Quyết định TL 24/12 08:46).
  - `busy`: ô ghi ý giữ chữ đang gõ, không đóng.
  - Dải báo dùng `ViewStateNotice`, thông báo có Hoàn tác dùng `Toast` của [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp, `3af419ee`) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast({ message, onundo?, onview? })` (`toast.ts`, không tự vẽ `Toast.svelte`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Màn `library` khi nằm trong dải tab của Thư viện nhận `params` rỗng.

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; năm chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu; sau khi lưu ý, gõ tiếp thì chữ vào đúng chỗ cũ.
- [x] Ô ghi ý ở dòng cuối và ở mép phải màn hình: nằm trọn trong cửa sổ, không che dòng đang gõ.
- [x] Đang ghép Telex «triều», Enter lần đầu chốt chữ, lần hai mới lưu.
- [x] Duyệt 12 ý rồi Ctrl+Z ba lần: ba ý cuối về trạng thái cũ, trong đó có một ý vừa Lưu trữ và một ý vừa Bỏ qua; thẻ quay lại đúng ý. Bấm Ctrl+Z ngay ở màn «Đã duyệt hết lượt này.».
- [x] Dừng ở ý 5, mở lại: Tiếp tục vào ý 5; Bắt đầu lại vào ý 1.
- [x] Hoàn tác bị từ chối: câu lý do hiện, ý không đổi.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu của bảng; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Ca đo hình học: ô ghi ý cách dòng đang gõ ít nhất 4 px; bảng đứng vừa ở cột 240 px (bộ thử đặt bề rộng khung `tool` là 240 px; khi [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) gộp thì đo ở cột thật); không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp.
- [x] Ảnh chụp chủ đề Sáng và Tối đính ở PR; Bàn giao có mục «Chỗ lệch bản sao».
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #673, duyệt vòng 3, chỉ dừng vì lỗi `Dialog` đã sửa ở #737, CI xanh, gộp `0ab93fa` 24/12)
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Trang Ý tưởng đầy đủ ([P-B68](P-B68-trang-y-tuong.md)); đăng ký phím ở Soạn thảo thật; nhận `#` thành tag, `@` thành tên, nút «Ghi tiếp». Nối lệnh thật (P-B46, dự kiến).

## Bàn giao

- **Đã đọc:** 8/8, cộng HTML, CSS và script của A26 (canvas `1797939879-0320`), `Floating`, `placement`, `Dialog`, `Dropdown`, `ToolRail`, báo cáo mô phỏng #627.
- **Đã xong:** `#/p/idea-quick` (`?doc=draft` là bản thảo độc lập), `#/p/idea-triage` (`?scope=`, `?lifecycle=`, `?use=` giả bộ lọc của trang Ý tưởng; `?case=undo_conflict`), `#/p/idea-panel` và cùng bảng đó trên ray của `#/p/tool-rail`. Ảnh ở `app/screenshots/P-B69/`.
- **Sửa vòng 1:** nút «Vẫn hoàn tác», «Bỏ bước này» (`?case=undo_conflict`: ý vừa Lưu trữ thành ý đã mất); trong cửa sổ lớn, kết quả ghi ý và gắn ý hiện ngay trong bảng kèm nút, vì thông báo chung bị hộp che; chữ gợi ý dùng `--color-text-muted`; bốn chỗ hình A26. Trả lời từng mục ở bình luận PR.
- **Kiểm:** `app/tests/idea-capture.spec.js` 45 ca, `triage.test.js` 9 ca. Ngoài phạm vi: `app/tests/tool-rail.spec.js` (P-B64) giả định ray chỉ có Ghi chú; ca Tab nay nhắm nút cuối ray, nhóm «other registered tools» bỏ màn mẫu của phiếu khác trong bản chép app, và `open` chờ phông tải xong. Ca «caret line» đỏ trên CI Windows khớp với việc phông tới sau lúc đo làm chữ xuống dòng lại: giả phông chậm 400 ms thì ca cũ đỏ 3/10 (lệch 32 px), ca mới xanh 10/10. Ngưỡng 2 px giữ nguyên. Chờ CI và Người kiểm.
- **Sửa vòng 2** (duyệt 24/12 09:03, Quyết định TL 24/12 08:46): ô Phạm vi co theo cột 240 px khi phông rộng hơn; kho chỉ đọc thì Bỏ qua cũng mờ; `Toast` nhận `viewLabel`, thông báo ghi ý ở cột có nút «Xem ý vừa ghi». Đỏ trên mã cũ: «a wider interface font still fits 240 px» (hai ca, tràn 10 và 33 px), «read-only, busy, first and off», «capturing in the panel…», «the view button takes its own label…» (`feature-views.spec.js`). Ngoài phạm vi: `app/src/lib/shell/toast.ts`, `Toast.svelte`, `app/tests/feature-views.spec.js`, theo Quyết định TL. Đã lấy `main` mới.
- **Khi nối vào Soạn thảo thật:** editor đang hiểu Ctrl+Shift+I là In nghiêng khi có chữ bôi. Phải nhận phím ở lượt đi xuống (capture) và chặn tiếp, như `IdeaQuickSample.svelte`; ca «restore a selected range» giữ điều này.
- **Còn mở:** nối lệnh thật (P-B46, dự kiến): thay `sample.ts`, giữ props của `IdeaPanel`, `IdeaTriage`, `QuickIdea`. «Mở ý đầy đủ» chưa mở gì, chờ trang của P-B68; «Mở trong Thư viện» mới về Thư viện.
- **Câu mới cần TL xem:** `idea_capture.panel.view` («Xem ý vừa ghi»).
- **Tiêu hao:** 3 phiên; không đo được % hạn mức và ngữ cảnh.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Ô ghi ý | Chỗ cố định | Neo dưới dòng có con trỏ, lật lên khi thiếu chỗ | Hợp đồng |
| Chữ gợi ý trong ô | «Một dòng; # tag, @ tên» | «Ghi một dòng» | Hợp đồng |
| Menu «Thêm công cụ» | Năm lệnh | Chỉ «Ghi ý nhanh» | Các lệnh khác thuộc phiếu khác; bảng Ý tưởng mở từ ray |
| ⋯ tài liệu, dải tab | Có | Không vẽ | Ngoài phiếu |
| Đầu bảng: ghi nhanh; ⋯ của thẻ và hộp gắn | Không có | Có | Hợp đồng |
| Tên bảng, «Khung Tài liệu», nút × | Trong bảng | Cột công cụ vẽ tên và × | Theo P-B64 |
| Kết quả ghi ý, gắn ý trong cửa sổ lớn | Không có | Dòng chữ kèm nút dưới ô ghi | Thông báo chung nằm dưới hộp thoại, không bấm được |
| Màn hết lượt | Không có Hoàn tác | Có nút Hoàn tác | Hết thẻ vẫn hoàn tác được, cả bằng chuột |
| Chọn phạm vi, hỏi lượt dở, câu từ chối hoàn tác kèm nút | Không có | Khung cùng kiểu thẻ | Hợp đồng, Quyết định TL 23/12 19:47 |
| Tên ý trên thẻ | 20 px | 15 px (`--font-size-heading`) | Không có token 20 px |
| Đường dẫn trong hộp gắn | Trên tiêu đề | Dưới tiêu đề | `Dialog` chung |

**Câu hỏi cho TL**

Không còn. Câu về nhãn nút xem của `Toast` đã có Quyết định TL 24/12 08:46 (chọn b) và đã làm.
