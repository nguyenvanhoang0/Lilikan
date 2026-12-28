# P-E21 · Màn Mệnh đề: danh sách, bảng ai biết gì, thêm mệnh đề, điểm kết thúc

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** tab Mệnh đề; phiếu nối lệnh 8C-7 về sau.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Hàng 8C-8, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); theo A8 và A23 mục 4.

- **Làn** B · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), [P-D07](P-D07-du-lieu-mau-dot-4.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md) đã gộp); **Mở khóa** nối màn Mệnh đề (dự kiến)

## Mục lục đọc

**9 mục · khoảng 9.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E21`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md` | dòng 35–74 | 35–74 | 631 |
| 2 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 5–131 | 5–131 | 1.286 |
| 3 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 107–113 | 107–113 | 170 |
| 4 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1349–1406 | 1349–1406 | 1.640 |
| 5 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1408–1495 | 1408–1495 | 1.851 |
| 6 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1496–1580 | 1496–1580 | 1.641 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 1–140 | 1–140 | 519 |
| 8 | `docs/phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md` | dòng 44–80 | 44–80 | 1.089 |
| 9 | `docs/phieu/P-M91-dong-menh-de-va-goi-y-dong.md` | dòng 37–66 | 37–66 | 598 |

## Mục tiêu

Mở tab Mệnh đề của «Mùa gió chướng», tác giả thấy «Ai làm vỡ chậu cây?» cùng các mệnh đề khác, lọc «đang mở, có Lan». Mở mệnh đề: mỗi người một hàng, mỗi lượt một cột; ô của ông lão ở 20.4 ghi «Tin sai». Chọn hàng ông lão đọc được vì sao. Thêm mệnh đề mới chỉ cần câu hỏi và đáp án.

## Phạm vi sửa

`app/src/lib/features/propositions/` (mới), `app/tests/propositions.spec.js` (mới), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không chạm `App.svelte`, `router.ts`, `vi.json` chung, các trang đang chạy lệnh thật, `src-tauri/`, `crates/`, `workspace.json`. Chỉ làm phần hình trên dữ liệu mẫu, không hiện trong app thật. Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Thiết kế

`docs/thiet-ke/bang/A8-Menh-de.dc.html` mục 1–5 là gốc cây khối (dòng 1349–1580, kiểu dáng ở phần `<style>`); A23 mục 4 cho vị trí trong Soạn thảo. Bỏ các điều khiển chỉ của bản thử: «Ví dụ», «Đặt lại ví dụ», «Chủ đề». Mục 6–8 của A8 là luật, không phải màn.

## Hợp đồng

- **Đăng ký** ở `register.sample.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md): `propositions` (`tab`), nhận `?proposition=<id>` để mở thẳng một mệnh đề. Chữ ở `vi.json` của thư mục này, khóa bắt đầu bằng `propositions.`.
- **Dữ liệu** dựng ở `sample.ts` từ `SAMPLE_WORKSPACE`, dùng kiểu sinh từ lõi khi đã có. Thiếu thì thêm trong `sample.ts`. Thành phần nhận dữ liệu và hàm xử lý qua props, không tự đọc bộ mẫu, để phiếu nối lệnh chỉ thay nguồn. Thay đổi giữ trong bộ nhớ, tải lại trang thì về như đầu.
- **Không viết luật ở TypeScript.** Bảng câu trả lời, gợi ý đóng là dữ liệu tính sẵn trong `sample.ts`, đúng hình `AnswerTable` của lõi và Hợp đồng của P-M91. Mẫu có đủ mười nhãn, một ô «không biết có câu hỏi», một mâu thuẫn, một thể hiện khác điều tin. Bật tắt lượt thì chọn bảng tính sẵn của trạng thái đó; mẫu chỉ cần cho tắt lượt cuối và lượt trước nó, nút khác mờ và nêu lý do.
- **Danh sách:** câu lọc «Hiện … mà …» gồm trạng thái, người, vai, khoảng Chương; xếp theo giờ tạo hoặc lượt gần nhất; nhóm theo trạng thái hoặc người. Không khớp: «Không có mệnh đề khớp câu lọc.» kèm Xóa lọc.
- **Bảng người × lượt:** ký hiệu ngắn luôn kèm chữ cho trình đọc màn hình, không chỉ dựa vào màu. Hàng đầu và cột tên giữ khi cuộn; bảng cuộn hai chiều trong khung của nó. ↑↓ chọn người, Enter mở lịch sử của người đó, Esc về hàng.
- **Lượt:** hiện được cả tám loại của `turn_kind` với tên theo A8 (nhãn «tin cứng» chỉ sinh từ tuyên truyền); hộp thêm lượt ở phiếu này có ba loại chứng kiến, nói, giả vờ. Loại nói bắt buộc chọn Tin, Nghi hoặc Không tin cho từng người nhận. «Người nói», «Người nhận», «Đáp án» là dropdown hoặc `Picker` có ô lọc; nói thì bắt buộc có người nhận. Ngụ ý là tùy chọn, thu sẵn.
- **Thêm mệnh đề:** hộp ba tầng của A8 mục 4. Phải điền câu hỏi và ít nhất một đáp án; cảnh bắt đầu và người có mặt đoán sẵn từ mẫu; trùng câu hỏi thì chặn và cho mở cái đã có. Mẫu câu hỏi (mục 5) nằm ở tầng ba.
- **Điểm kết thúc:** chọn cảnh, xem gợi ý và danh sách người còn thiếu, chọn một trong bốn kiểu đóng; «sáng tỏ», «sáng tỏ một phần» mờ khi chưa đủ. Mệnh đề cần mở lại hiện dải có Mở lại và Giữ đóng. Hai tùy chọn «tính Độc giả», «đúng mà căn cứ sai» theo A8.
- **Xung đột:** dải «Có đáp án xung đột · Xem lượt 20.4» tô đúng hàng; Quay lại trả focus, vị trí cuộn và bộ lọc.
- **Timeline tắt** (`?case=no_timeline`): cột ghi theo Chương. **Tình huống** (`?state=`): `first`, `loading`, `no_match`, `read_only`, `off` (Wiki hoặc Mệnh đề tắt), `many` (300 mệnh đề; một mệnh đề 40 người, 60 lượt).

## Điểm nối

[P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) (đã gộp) → `app/src/lib/shell/`: `FeatureView` (`registry.ts`), `viewState(params)` (`view-state.ts`), `showToast` (`toast.ts`), `ViewStateNotice.svelte`. Chép `app/src/lib/shell/demo/` làm khuôn rồi đổi id, tiền tố khóa chữ. Bộ chọn có ô lọc, nhóm, chọn nhiều: `app/src/lib/ui/overlay/Picker.svelte`. Dữ liệu mẫu đợt 4: [P-D07](P-D07-du-lieu-mau-dot-4.md) (đã gộp #986).

## Miền hỗ trợ

- Trong miền: cửa sổ 1440 × 900 và 1.100 px; sáu chủ đề; chuột và bàn phím; Telex, VNI (đang ghép chữ thì Enter, Esc, mũi tên thuộc bộ gõ).
- Ngoài miền: lệnh thật và lỗi thật của lõi; giữ trạng thái giữa hai lần mở; cảm ứng; ngụ ý nhiều bậc.

## Tiến độ

- [ ] Bảng khối của bản sao và ca đỏ theo Nghiệm thu
- [ ] Màn và dữ liệu mẫu
- [ ] Các tình huống, bàn phím, focus
- [ ] Ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím.
- [ ] Mười nhãn hiện khác nhau bằng chữ hoặc ký hiệu, đọc đúng bằng trình đọc màn hình.
- [ ] Đóng, mở lại, giữ đóng mỗi thao tác một lần Hoàn tác, về đúng bản ghi đóng trước đó (hình của `restore_closing`, P-M91).
- [ ] 40 người × 60 lượt: cuộn trong khung, hàng đầu và cột tên không trôi.
- [ ] Mỗi tình huống ở Hợp đồng hiện đúng câu; ở `read_only` mọi lệnh ghi mờ đi nhưng vẫn xem và mở được.
- [ ] Đóng hộp, menu bằng Esc thì focus về nút đã mở; Enter khi đang ghép Telex không gửi hộp. Không có nút nào bấm mà không làm gì.
- [ ] Không cuộn ngang trang ở 1.100 px; không đích bấm nào dưới 24 px.
- [ ] Ảnh chụp chủ đề Sáng và Tối đính ở PR, không commit; Bàn giao có mục «Chỗ lệch bản sao».
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Lệnh thật; luật suy đáp án ở giao diện; điểm bắt đầu «Nền»; ô Mệnh đề ở cột công cụ Soạn thảo; gộp cách viết (A8 mục 6).

## Bàn giao

Điền trước khi mở PR.
