# P-K15 · Ngày tắt ghi nhật ký mà không có số nào là «Chưa đo»

- **Tạo lúc** 2026-12-29 16:10 (UTC+07:00)
- **Ảnh hưởng đến** mục Sản lượng ([P-E34](P-E34-noi-san-luong.md)).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 16:04, câu 1 ở Bàn giao của [P-M95](P-M95-so-tieng-theo-ngay.md) (PR [#1125](https://github.com/nguyenvanhoang0/Lilikan/pull/1125)). [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 5 (TL 29/12).

- **Làn** D · **Bước** Đợt 3 (7D) · **Cỡ** S · **Hạng** Thẳng · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M95](P-M95-so-tieng-theo-ngay.md) đã gộp #1125); **Mở khóa** [P-E34](P-E34-noi-san-luong.md)

## Mục lục đọc

**4 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K15`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M95-so-tieng-theo-ngay.md` | dòng 28–70 | 28–70 | 697 |
| 2 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 44–56 | 44–56 | 76 |
| 3 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 110–178 | 110–178 | 191 |
| 4 | `crates/lilikan-core/src/modules/m08_journey/output.rs` | dòng 415–468 | 415–468 | 204 |

## Mục tiêu

Tác giả tắt ghi nhật ký cả ngày 19/11, tối chỉ mở app từ 21 đến 22 giờ. Sản lượng ghi ngày đó «Chưa đo». Nay ra «Đo một phần, 0 tiếng», vì khoảng tắt được khép lúc đóng kho nên không phủ hết ngày.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | chưa đo, mọi số trống |
| 2 | Tắt ghi một phần ngày, trước đó đã gõ 300 tiếng | đo một phần, 300 tiếng |
| 3 | Tắt ghi một phần ngày; không gõ nhưng có bản ghi tay 20 phút | đo một phần, 20 phút |
| 4 | Không tắt ghi, không viết | đo đủ, 0 |
| 5 | Chỉ một phạm vi **con** tắt ghi (Quyển 2), đang xem cả Truyện, không có số | đo một phần, 0 |
| 6 | Hôm nay, tắt ghi từ 9 giờ, chưa có số | chưa đo |
| 7 | Tổng của bảy ngày có ngày ca 1 | bỏ qua ngày đó, tổng không trống vì nó |
| 8 | Tắt ghi **trọn** ngày, ghi tay 60 phút | đo một phần, 60 phút, tổng có cộng |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/output.rs` và bộ thử; mô tả của `jour_output_get` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` nếu có nói về trạng thái ngày (phiếu cho phép). Không migration, không lệnh mới.

## Hợp đồng

- Ngày có khoảng tắt ở phạm vi đang đọc hoặc phạm vi cha **và** không có tiếng, phút, phiên, bản ghi tay nào: `Unmeasured`, mọi số trống. Có bất kỳ số nào: `PartiallyMeasured`.
- Câu này **thay** câu của P-M95 «chỉ ngày tắt trọn mới là chưa đo và số rỗng»: ngày tắt trọn mà có bản ghi tay thì vẫn là đo một phần.
- Phút trống vì thiếu căn cứ mà có tiếng thì vẫn là có số.
- Mục tiêu viết không đổi (`tracking_status` giữ nguyên).

## Miền hỗ trợ

- Trong miền: MHT-02; 366 ngày.
- **Ngoài miền:** đổi cách ghi khoảng tắt ở N6.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca 8 đỏ trước khi sửa: mã hiện xóa mọi số của ngày tắt trọn.
- [ ] Mọi ca của Bảng ca đạt; ca 1, 6, 7 đỏ trước khi sửa.
- [ ] Bộ thử của P-M95 đạt; chỉ sửa ca nào đang đòi «đo một phần» cho ngày không có số, nêu ở PR.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
