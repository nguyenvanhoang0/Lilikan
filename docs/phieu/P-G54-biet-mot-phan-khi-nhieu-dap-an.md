# P-G54 · Mệnh đề có hai đáp án cùng đúng: biết một là «Biết một phần»

- **Tạo lúc** 2026-12-31 08:30 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 08:03, câu 32 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). [Đối chiếu mục đích 31/12 4:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0413-menh-de.md), MD-230.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E42](P-E42-noi-man-menh-de.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G54`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 100–388 | 100–388 | 1.019 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 1–140 | 1–140 | 611 |
| 3 | `docs/phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md` | dòng 40–72 | 40–72 | 775 |

## Mục tiêu

«Ai giết ông Bảy?» có hai đáp án cuối: Dì Tư ra tay, Chú Năm tiếp tay. Chương 30 lộ Dì Tư: Lan và Độc giả là «Biết một phần (1 trên 2)», app chưa mời đóng. Chương 40 lộ Chú Năm: cả hai thành «Biết», app mới gợi ý «Sáng tỏ». Nay Chương 30 đã ghi mọi người biết hết, và Lan bênh Chú Năm thì bị gọi là «Nói dối».

## Bất biến

1. Mệnh đề có **một** đáp án cuối cho đúng bảng như nay, từng ô.
2. Biết thêm một đáp án không làm mất đáp án đã biết.
3. Chỉ đọc, luôn tính lại: không cột mới, không migration.
4. «Nói dối» chỉ khi người nói **biết** điều mình nói là sai.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Biết Dì Tư, tin thêm một người không phải đáp án | «Biết một phần», kèm điều tin sai |
| 3 | Biết Dì Tư, thật lòng nói «Không phải Chú Năm» | không là «Nói dối»: là nói sai mà không biết |
| 4 | Biết cả hai, nói «Chỉ có Dì Tư», «Không phải Chú Năm» | «Nói dối» |
| 5 | Chứng kiến, Bằng chứng (thấy sự thật) khi có hai đáp án | hỏi đã thấy đáp án nào, chọn sẵn mọi đáp án như nay |
| 6 | Đổi từ hai đáp án cuối về một, rồi ngược lại | bảng tính lại; lượt đã ghi giữ nguyên |
| 7 | Gợi ý đóng khi Độc giả biết một trên hai | «Sáng tỏ một phần», không gợi ý đóng; tác giả vẫn đóng tay được |
| 8 | Lọc «Biết đúng», «Tin sai» ở danh sách | người biết một phần không vào «Biết đúng»; có mục «Biết một phần» |
| 9 | Mệnh đề ngụ ý từ mệnh đề khác; gộp hồ sơ; gói | theo cùng luật; dữ liệu như cũ |
| 10 | 200 lượt, 20 người, 5 đáp án cuối | không chậm hơn nay, ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `src-tauri/src/` (tệp lệnh Mệnh đề, kiểu trả về); `contracts/` của M6 nếu trạng thái đi qua hợp đồng đọc (phiếu cho phép, kèm schema và bản giả); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `prop_table_get`, `prop_list`); `app/src/lib/features/propositions/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Chữ «Biết một phần» đã có ở lõi cho người biết «Không phải X» ([P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md)): dùng lại trạng thái đó, trả thêm số đáp án đã biết và tổng số.
- Đổi câu 2 trong Bất biến 2 và ca 14 của P-M67; ghi một dòng trỏ sang phiếu này, kể tên ca đổi kỳ vọng ở Bàn giao.
- Ca 5: ô chọn chỉ hiện khi có từ hai đáp án cuối; lượt cũ không ghi đáp án nào thì hiểu là thấy đủ, như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** đáp án có thứ tự hay trọng số.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 7 đỏ trước khi sửa.
- [ ] Bộ thử của P-M41, P-M67, P-K03, P-G09 đạt, trừ ca nêu ở Hợp đồng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi cách nhập đáp án.

## Bàn giao

Điền trước khi mở PR.
