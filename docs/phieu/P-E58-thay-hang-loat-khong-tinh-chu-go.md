# P-E58 · Thay hàng loạt không tính là chữ gõ

- **Tạo lúc** 2026-12-29 10:20 (UTC+07:00)
- **Ảnh hưởng đến** Mục tiêu viết, Sản lượng, nhật ký viết.
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 09:48, từ câu 4 của mô phỏng [#1101](https://github.com/nguyenvanhoang0/Lilikan/pull/1101). [P-B74](P-B74-tim-va-thay-trong-chuong.md) ghi lượt thay là `typing`; 17 §6.6 tách thay thế khỏi gõ trực tiếp. [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1030.md), mục 1, 8. TL sửa theo mô phỏng [#1147](https://github.com/nguyenvanhoang0/Lilikan/pull/1147) 29/12.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thẳng · **Dấu** — · **Mô phỏng** #1147 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B74](P-B74-tim-va-thay-trong-chuong.md) đã gộp) ([P-C31](P-C31-muc-tieu-chi-tinh-chu-go.md) đã gộp #1155); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E58`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/find-replace.ts` | dòng 228–284 | 228–284 | 271 |
| 2 | `app/src/lib/editor/activity-marks.ts` | dòng 1–34 | 1–34 | 287 |
| 3 | `app/src/lib/editor/activity-marks.ts` | dòng 96–114 | 96–114 | 156 |
| 4 | `app/src/lib/editor/word-count.ts` | dòng 50–79 | 50–79 | 195 |
| 5 | `docs/phieu/P-B74-tim-va-thay-trong-chuong.md` | dòng 64–68 | 64–68 | 133 |
| 6 | `app/tests/editor.spec.js` | dòng 1927–1946 | 1927–1946 | 75 |

## Mục tiêu

Tác giả đổi «Hạnh» thành «Bé Hạnh» ở 300 chỗ rồi gõ thêm 50 tiếng. Lượng viết hôm nay tăng 50, không phải 350.

Sản lượng đúng ngay; Mục tiêu viết đúng nhờ [P-C31](P-C31-muc-tieu-chi-tinh-chu-go.md).

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Thay tất cả 300 chỗ «Hạnh» thành «Bé Hạnh» | một dấu `paste`, thêm 300, bỏ 0; không có dấu `typing` |
| 2 | Thay từng chỗ bằng nút «Thay» | mỗi lần một dấu `paste` |
| 3 | «Hạnh» thành «Liên» ở 300 chỗ | dấu `paste`, thêm 0, bỏ 0 |
| 4 | Thay bằng ô trống | dấu `delete`, như nay |
| 5 | Vừa Backspace rồi Thay; thay rồi gõ tiếp ngay | lượt thay là `paste`, chữ gõ tiếp là `typing`, không dính nhau |
| 6 | Ctrl+Z, Ctrl+Y sau khi thay | dấu `undo`, như nay |

## Phạm vi sửa

`app/src/lib/editor/find-replace.ts`, `app/src/lib/editor/activity-marks.ts` và bộ thử, `app/tests/editor.spec.js`. Không sửa lõi, không migration.

## Hợp đồng

- Dùng loại `paste` có sẵn, không thêm loại mới: cột `txn_kind` chỉ nhận năm loại, và mọi số «chữ gõ» lọc theo `typing`: Mục tiêu viết từ [P-C31](P-C31-muc-tieu-chi-tinh-chu-go.md), Sản lượng từ [P-M95](P-M95-so-tieng-theo-ngay.md). Luật ghi ở 17 §6.6, bất biến 2.
- `REPLACE_META` nay mang `InputIntent`; đổi sang mang đúng loại dấu, không đổi nghĩa của `InputIntent` ở chỗ khác.
- Ngày đã ghi không tính lại.
- Lượt thay **không tính phút**, như dán: bộ ghi phiên chỉ tính phút cho `typing` và `delete` (TL 29/12). Bấm «Thay» sáu lần trong hai phút thì hai phút đó không được tính: đúng luật, không phải lỗi.
- Ca 19 của P-B74 đang đòi `typing`: sửa kỳ vọng đó, nêu ở PR. Hai câu của tệp phiếu P-B74 TL đã sửa.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05; Chương 20.000 tiếng.
- **Ngoài miền:** thống kê riêng cho lượt thay; đổi tên hồ sơ có thay chữ trong bản văn (chưa có màn).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết đường: thay 300 chỗ, gõ 50, đọc Mục tiêu viết ra 50; mười phút chỉ bấm Thay không thêm phút.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1224 đã duyệt Đạt).
- [x] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 5 đỏ trước khi sửa.
- [x] Qua cầu thật hoặc cầu mẫu: lô gửi đi có đúng `kind`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1224 đã duyệt Đạt.

## Không làm

Đổi cách đếm tiếng.

## Bàn giao

- **Đã đọc** 6/6 mục phiếu, bước bắt đầu và `ma-ts`, báo cáo mô phỏng #1147. Ngoài mục lục: `sendMarks` của `writing-session.ts`, móc `sample-ipc.js`, bộ thử của N6 và M8.
- **Đã xong** Lượt thay mang dấu `paste`, thay bằng ô trống vẫn là `delete`. `REPLACE_META` mang kiểu mới `ReplaceKind`; `InputIntent` giữ nguyên nghĩa. Không sửa lõi, không migration.
- **Kiểm** Bảng ca 1 đến 6 ở `editor.spec.js`. Trên mã cũ ca 1, 2, 3, 5 đỏ vì ra `typing`; ca 4, 6 là hồi quy, xanh sẵn. Ca 19 của P-B74 đổi kỳ vọng sang `paste` như Hợp đồng nêu.
- **Đường đi hết** Một ca trên màn thật qua cầu mẫu: bấm «Thay», «Thay tất cả» 300 chỗ rồi gõ 50 tiếng; lô `cfg_activity_mark` có hai dấu `paste` và 50 tiếng `typing` (mã cũ đỏ). Phần lõi dựa vào bộ thử có sẵn: mục tiêu không tính chữ dán (`goal_words_tests.rs`, ca 1), dán không thành phút viết (`session_recorder/tests.rs`). Chưa có một ca nối liền từ nút «Thay» tới số của Mục tiêu viết trên app Tauri, nên dòng Nghiệm thu đầu để trống.
- **Điều cần biết** Ngày đã ghi không tính lại, nên ngày thay hàng loạt trước bản này vẫn giữ số cũ.
- **Hình** Không đổi giao diện, không có nợ hình.
- **Tiêu hao** 1 phiên, không có số đo hạn mức.

**Câu hỏi cho TL, chủ dự án:** không có.

**Đóng phiếu (TL, 30/12):** PR #1224 đã gộp vào `main` qua PR ghép #1263.
