# P-E21 · Màn Mệnh đề: danh sách, bảng ai biết gì, thêm mệnh đề

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** tab Mệnh đề; phiếu nối lệnh 8C-7 về sau.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1027](https://github.com/nguyenvanhoang0/Lilikan/pull/1027), vòng 2 [#1035](https://github.com/nguyenvanhoang0/Lilikan/pull/1035); điểm kết thúc và mẫu câu hỏi tách sang [P-E50](P-E50-diem-ket-thuc-menh-de.md). Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Hàng 8C-8, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); theo A8 và A23 mục 4.

- **Làn** B · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1035 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-D07](P-D07-du-lieu-mau-dot-4.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md) đã gộp); **Mở khóa** [P-E50](P-E50-diem-ket-thuc-menh-de.md), [P-E42](P-E42-noi-man-menh-de.md)

## Mục lục đọc

**12 mục · khoảng 13.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E21`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 5–131 | 5–131 | 1.286 |
| 3 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 107–113 | 107–113 | 170 |
| 4 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1349–1406 | 1349–1406 | 1.640 |
| 5 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1408–1495 | 1408–1495 | 1.851 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 1–85 | 1–85 | 319 |
| 7 | `docs/phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md` | dòng 44–80 | 44–80 | 1.089 |
| 8 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1506–1554 | 1506–1554 | 791 |
| 9 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1618–1618 | 1618–1618 | 4.275 |
| 10 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1735–1750 | 1735–1750 | 301 |
| 11 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1928–1928 | 1928–1928 | 44 |
| 12 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 178–348 | 178–348 | 580 |

## Mục tiêu

Mở tab Mệnh đề của «Mùa gió chướng», tác giả thấy «Ai làm vỡ chậu cây?» cùng các mệnh đề khác, lọc «đang mở, có Lan». Mở mệnh đề: mỗi người một hàng, mỗi lượt một cột; ô của ông lão ở 20.4 ghi «Tin sai». Chọn hàng ông lão đọc được vì sao. Thêm mệnh đề mới chỉ cần câu hỏi và đáp án.

## Phạm vi sửa

`app/src/lib/features/propositions/` (mới), `app/tests/propositions.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A8-Menh-de.dc.html` mục 1, 2 và 4 là gốc cây khối (dòng 1349–1495, 1506–1554, kiểu dáng ở phần `<style>`); A23 mục 4 cho vị trí trong Soạn thảo. Bỏ các điều khiển chỉ của bản thử: «Ví dụ», «Đặt lại ví dụ», «Chủ đề». Mục 3, 5 ở [P-E50](P-E50-diem-ket-thuc-menh-de.md). Mục 6–8 của A8 là luật, không phải màn.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `propositions` (`tab`), nhận `?proposition=<id>` để mở thẳng một mệnh đề. Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `propositions.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm trong `sample.ts`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Ví dụ chậu cây theo A8 dòng 1618: đáp án cuối là **Anh thợ** (P-M91 dùng ví dụ khác, đừng chép), bảy người gồm Độc giả, Chương 20–22; bộ mẫu chung chưa có nên dựng trong `sample.ts`. Dựng bảng một lần bằng lõi rồi chép kết quả, không tính tay. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Không viết luật ở TypeScript.** Bảng câu trả lời là dữ liệu tính sẵn trong `sample.ts`, đúng hình `AnswerTable` của lõi. Mẫu có đủ mười nhãn (tính ba dạng của «nghi»), cộng «không biết có câu hỏi»; cần ít nhất hai mệnh đề, một có và một không có đáp án cuối, vì hai nhãn «chưa xác định» chỉ có khi không có đáp án cuối. Có một thể hiện khác điều tin.
- **Tắt lượt** theo lõi: chỉ mờ cột đang tắt, các cột sau tính lại (A8 thu cả cột sau: ghi Chỗ lệch). Mẫu cho tắt lượt cuối và lượt trước nó, đủ bốn bảng; nút khác mờ và nêu lý do.
- **Thêm lượt, đổi đáp án cuối:** `sample.ts` có sẵn bảng cho đúng một lượt thêm, hộp điền sẵn lượt đó («Lan nói với mẹ Dũng là anh thợ», mẹ nghi), và một lần đổi đáp án cuối, từ Anh thợ sang **Dũng** (đổi sang Minh thì không ô nào đổi, trông như nút hỏng). Tắt lượt, thêm lượt, đổi đáp án dùng chồng lên nhau được: đủ 16 bảng, sinh bằng lõi trong một vòng lặp; đối chiếu với bảng ở mục 4 của mô phỏng vòng 2. Lượt khác thì hiện cột mới ghi «Bản mẫu chưa tính lượt này», không đoán kết quả.
- **Danh sách:** câu lọc «Hiện … mà …» gồm trạng thái, người, vai (bốn vai của A8: bất kỳ, biết đúng, tin sai, người nói; không phải `participant_role`), khoảng Chương; xếp theo giờ tạo hoặc lượt gần nhất; nhóm theo trạng thái hoặc người. Không khớp: «Không có mệnh đề khớp câu lọc.» kèm Xóa lọc.
- **Bảng người × lượt:** cột là lượt; các cột cùng cảnh nằm dưới một ô cảnh chung; bước không có `turn_id` là cột «Ngụ ý từ mệnh đề khác». Chưa có lượt nào thì vẫn hiện người tham gia và Độc giả với một cột «hiện tại», mỗi ô «chưa rõ». ký hiệu ngắn luôn kèm chữ cho trình đọc màn hình, không chỉ dựa vào màu. Hàng đầu và cột tên giữ khi cuộn; bảng cuộn hai chiều trong khung của nó. ↑↓ chọn người, Enter mở lịch sử của người đó, Esc về hàng.
- **Lượt:** hiện được cả tám loại của `turn_kind` với tên theo A8 (nhãn «tin cứng» chỉ sinh từ tuyên truyền); hộp thêm lượt ở phiếu này có ba loại chứng kiến, nói, giả vờ. Loại nói bắt buộc chọn Tin, Nghi hoặc Không tin cho từng người nhận. «Người nói», «Người nhận», «Đáp án» là dropdown hoặc `Picker` có ô lọc; cảnh và Chương dùng `Dropdown`, vì `Picker` tự xếp theo chữ nên 20.10 đứng trước 20.4; loại nào cũng bắt buộc có người nhận, như lõi. Ngụ ý là tùy chọn, thu sẵn.
- **Thêm mệnh đề:** hộp ba tầng của A8 mục 4. Phải điền câu hỏi và ít nhất một đáp án; cảnh bắt đầu và người có mặt đoán sẵn từ mẫu; trùng câu hỏi thì chặn và cho mở cái đã có; so như lõi: không phân biệt hoa thường, bỏ dấu câu cuối và khoảng trắng thừa.
- **Mệnh đề đã đóng** chỉ hiện nhãn trạng thái; đóng, mở lại ở [P-E50](P-E50-diem-ket-thuc-menh-de.md). Mệnh đề đóng kiểu cũ (`author`, không có chỗ đóng) hiện như đã đóng, không báo cần mở lại.
- **Xung đột:** là một cờ kèm ID lượt ghi thẳng trong mẫu, không suy ra (định nghĩa chưa chốt); dải «Có đáp án xung đột · Xem lượt 20.4» tô đúng hàng; Quay lại trả focus, vị trí cuộn và bộ lọc.
- **Timeline tắt** (`?case=no_timeline`): cột ghi theo Chương. **Tình huống** (`?state=`): `first`, `loading`, `no_match`, `read_only`, `off` (Wiki hoặc Mệnh đề tắt), `many` (300 mệnh đề; một mệnh đề 40 người, 60 lượt, sinh bằng hàm lặp chỉ để xem cuộn, không cần đúng luật).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast` (`toast.ts`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Bộ chọn có ô lọc, nhóm, chọn nhiều: `app/src/lib/ui/overlay/Picker.svelte`. Dữ liệu mẫu đợt 4: [P-D07](P-D07-du-lieu-mau-dot-4.md) (đã gộp #986).

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; ngụ ý nhiều bậc.

## Tiến độ

- [x] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [x] Màn và dữ liệu mẫu
- [x] Các tình huống, bàn phím, focus
- [x] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [x] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [x] Mười nhãn hiện khác nhau bằng chữ hoặc ký hiệu, đọc đúng bằng trình đọc màn hình.
- [x] Hai lượt cùng cảnh 22.2 là hai cột; mệnh đề vừa tạo hiện đủ người, không phải bảng trắng.
- [x] Tắt một lượt, thêm lượt điền sẵn, rồi đổi đáp án cuối: bảng theo cả ba, không mất phép nào.
- [x] Mở từ dải xung đột rồi Quay lại: đúng bộ lọc, chỗ cuộn, focus.
- [x] 40 người × 60 lượt: cuộn trong khung, hàng đầu và cột tên không trôi.
- [x] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [x] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [x] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
  Hình vào nợ hình của phiếu, không chặn gộp (khung tạm).
  Bàn giao đã có; ảnh chưa đính được vì phiên làm chỉ có REST, không tải ảnh lên PR được. Người duyệt hoặc Người kiểm chụp ở `#/p/propositions`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1050 đã duyệt Đạt, PR ghép #1084 CI xanh cả tám job.
- [ ] **Người kiểm:** xem hình trên Windows.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Điểm kết thúc và mẫu câu hỏi ([P-E50](P-E50-diem-ket-thuc-menh-de.md)); lệnh thật; luật suy đáp án ở giao diện; điểm bắt đầu «Nền»; ô Mệnh đề ở cột công cụ Soạn thảo; gộp cách viết (A8 mục 6).

## Bàn giao

- **Trạng thái:** chờ duyệt vòng 1, PR #1050. Đã đọc 12/12. Đọc thêm: hai báo cáo mô phỏng; A8 dòng 900–1265, 1700–1926, 2040–2075 (kích thước, chữ của ô); `turn_types.rs`, `validation.rs`, `answers/load.rs` (trường bắt buộc, trùng câu, thứ tự); `features/timeline/` (khuôn).
- **Đã làm:** `#/p/propositions`; tham số `?proposition=`, `?state=`, `?case=no_timeline`.
- **Bảng mẫu:** ca tạm (không commit) gọi `replay` của `answers.rs` trên các lượt ở `sample-story.ts`, chép vào `sample-tables.ts`. 16 bảng khớp mục 4 của mô phỏng vòng 2. Đổi lượt mẫu thì phải sinh lại; `propositions.test.js` đỏ nếu quên.
- **Kiểm:** 34 ca Playwright, 5 ca Node. Màn mới nên trên mã cũ đều đỏ; cài thêm 16 lỗi riêng lẻ, ca tương ứng đều đỏ. Ca thử bắt hai lỗi thật khi làm: Enter không gửi hộp, nút cột ở Gọn hẹp hơn 24 px.
- **Cho P-E42:** bỏ `sample*.ts`; `switchable`, `final_choices`, `draft` chỉ phục vụ bản mẫu.
- **Còn lại:** chưa đính ảnh ở PR, vì phiên chỉ có REST. `Picker` dùng chung cắt nhãn «Người nói» khi giá trị ngắn, ngoài Phạm vi sửa.
- **Tiêu hao:** 1 phiên.

**Chỗ lệch bản sao**

| Khối | Bản sao | Mã | Vì sao |
|---|---|---|---|
| Làn mệnh đề × cảnh, dạng Trục, Mật độ, Bộ lọc nâng cao, Loại câu hỏi | Có | Không có | Hợp đồng; A23 mục 4 rút bộ lọc thành một câu |
| Mệnh đề không khớp | Tô xám | Ẩn, có câu báo và Xóa lọc | Hợp đồng |
| Cột | Mỗi cảnh một cột | Mỗi lượt một cột dưới ô cảnh chung | Hợp đồng |
| Tắt lượt | Thu cả cột sau | Chỉ mờ cột đang tắt | Hợp đồng, theo lõi |
| Ô của bảng | Chỉ tên đáp án, mặc định Gọn | Ký hiệu, nhãn, đáp án; mặc định Chi tiết | Mục tiêu: ô ghi «Tin sai» |
| Thanh Điểm kết thúc, «Dùng mẫu câu hỏi» | Có | Không có | P-E50 |
| «+ Ai biết điều này?», mã luật (R7…) | Có | Không có | Ngoài phiếu; mã luật là chữ của bản thử |
| Người, avatar màu và hình | Có | Chỉ chữ | Bộ mẫu chưa có hình hồ sơ |
| Hộp thêm mệnh đề | 540 px, dải lượt ngoài hộp | 640 px, dải lượt trong hộp | `Dialog` dùng chung |
| Khung thêm lượt | Nằm cuối khung Lượt | Hộp mở từ «Thêm lượt» | Hợp đồng gọi là hộp |

**Câu hỏi cho TL**

1. Lượt chưa tính đứng giữa truyện: các cột sau nó cũng ghi «Bản mẫu chưa tính lượt này», vì phụ thuộc lượt đó. Đồng ý không?
2. Phiếu ghi tô «đúng hàng» của lượt xung đột: tôi tô người nhận. Đúng ý không?

**Đóng phiếu (TL, 29/12):** PR #1050 đã gộp vào `main` qua PR ghép #1084. Bốn mục Nên sửa của lượt duyệt chuyển sang [P-E50](P-E50-diem-ket-thuc-menh-de.md) và [P-E42](P-E42-noi-man-menh-de.md); hình vào nợ hình.
