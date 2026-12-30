# P-G12 · Dời Chương làm đổi ai biết, ai nói dối thì có một việc ở Cần xử lý (lõi)

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề, Cần xử lý.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 3:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0314-menh-de.md), MD-80. TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 9.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E42](P-E42-noi-man-menh-de.md), [P-E41](P-E41-lenh-tauri-menh-de.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G12`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M69-doi-moc-anh-huong-du-kien.md` | dòng 30–75 | 30–75 | 949 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 1–145 | 1–145 | 405 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 100–140 | 100–140 | 184 |

## Mục tiêu

Lan thấy hung thủ ở Chương 22, nói dối ở Chương 24. Tác giả kéo Chương 24 lên trước Chương 22 để dồn nhịp: Cần xử lý có một dòng «Dời Chương làm đổi 2 mệnh đề», bấm thì mở đúng cột. Nay bảng tự đổi «Nói dối» thành «Nói bừa mà sai», Lan từ «Biết» thành «Tin sai», mà không có gì dẫn tác giả tới xem.

## Bất biến

1. Không chặn lượt dời, không sửa lượt nào.
2. Chỉ xét mệnh đề có lượt ở Chương hay cảnh bị động tới; không có thì không đọc mạch kể.
3. Chỉ báo khi **nhãn đổi**: câu trả lời cuối của một người, hoặc loại lời nói. Đổi thứ tự mà nhãn như cũ thì im.
4. Một lượt dời tối đa **một** việc mỗi Truyện, gộp các mệnh đề. Dời về chỗ cũ thì việc tự đóng; đã bỏ qua thì không mở lại khi lý do như cũ.
5. Cùng giao dịch với lượt dời.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; rồi Hoàn tác lượt dời | một việc; việc đóng |
| 2 | Đảo hai cảnh trong một Chương | như ca 1 |
| 3 | Dời Chương không có lượt nào; dời mà nhãn không đổi | không việc |
| 4 | Dời hai lần liền, lần hai đổi thêm một mệnh đề | một việc, danh sách mới |
| 5 | Tác giả bỏ qua, dời thêm một chỗ mà nhãn như lần trước | vẫn bỏ qua |
| 6 | Mệnh đề đã đóng, ở Lưu trữ; `wiki.prop` tắt | đã đóng vẫn xét; hai ca kia không |
| 7 | Lượt mất cảnh vì Lưu trữ Chương | theo P-M70 như nay, không báo hai lần |
| 8 | 1.000 mệnh đề, 200 bị động tới | số câu SQL không theo số Chương; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `crates/lilikan-core/src/foundation/n2_library/review.rs` (hàm mở, đóng loại việc mới, ghi lý do trong PR); `danh_muc_ma.toml` (một loại việc, phiếu cho phép); `app/src/lib/features/review-queue/` (`kinds.ts`, câu dịch). Không migration.

## Hợp đồng

- Theo khuôn P-M69. Bảng trước khi dời phải đọc **trước** khi N2 ghi: nêu ở kế hoạch cách lấy, và lưu nhãn gốc ở `payload`. **So với nhãn nào:** việc đang mở hay đã bỏ qua thì so với nhãn gốc ở `payload`; việc đã xong thì so với nhãn ngay trước lượt dời mới. Tác giả sửa lượt hay đáp án của mệnh đề nào thì mệnh đề đó rời khỏi việc.
- Mở từ Cần xử lý thì tới mệnh đề đầu tiên trong danh sách, cột có nhãn đổi, bằng lối mở `prop_proposition` của [P-E42](P-E42-noi-man-menh-de.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương.
- **Ngoài miền:** xem trước khi đang kéo.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa trừ ca 3, 7.
- [ ] Bộ thử của P-M69, P-M70 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn Mệnh đề.

## Bàn giao

Điền trước khi mở PR.
