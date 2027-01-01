# P-K33 · Bản dịch cần rà hay không: danh sách và khung đọc trả lời như nhau

- **Tạo lúc** 2027-01-01 22:55 (UTC+07:00)
- **Ảnh hưởng đến** Đối chiếu bản dịch.
- **Bản sửa của** Không có. [kiểm định mã nguồn 1/1 21:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/2148.md), mục 1. TL sửa 2/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2330.md).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-F59](P-F59-noi-ra-ban-dich.md)

## Mục lục đọc

**3 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K33`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m10_tr/story_status.rs` | dòng 1–179 | 1–179 | 852 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 1–80 | 1–80 | 433 |
| 3 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 185–234 | 185–234 | 157 |

## Mục tiêu

Bản dịch Chương 12 rà theo v1. Tác giả tạo v2 và viết tiếp ở đó. Danh sách của Truyện ghi «Cần rà», mở bản dịch ra đầu khung cũng ghi «Cần rà · nguồn đã có v2». Nay khung ghi «Đã rà với VI v1».

## Luật (TL chốt)

Bản dịch gắn phiên bản **cũ hơn** bản chính thì so với bản chính; không thì so với chính phiên bản đã gắn. Chữ khác mốc đã rà thì cần rà, giống thì không, dù đã đổi phiên bản.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | hai lệnh cùng trả «cần rà» |
| 2 | Tạo v2 từ v1, chưa sửa gì | hai lệnh cùng trả «đã rà» |
| 3 | v2 có chữ khác nhưng bản chính vẫn là v1 | «đã rà»; gợi ý «Nguồn đã có v2» như nay |
| 3b | Bản chính là v1, đang viết ở v2, bản dịch gắn và đã rà theo v2 | «đã rà»; sửa tiếp ở v2 thì «cần rà» |
| 4 | Gõ rồi xóa ở bản gốc, chữ về như cũ | «đã rà» |
| 5 | Ở ca 1, đổi nguồn sang v2 (`tr_source_set`) rồi xác nhận (`tr_review_record`) | cả hai trả «đã rà». `record_review` vẫn từ chối mốc của phiên bản khác |
| 5b | Bản dịch còn trống, bản gốc sửa tiếp | cả hai trả «chưa rà»; nay khung ghi «Cần rà» |
| 6 | Bản nguồn mất, chưa có nguồn, chưa rà lần nào | như nay, hai lệnh như nhau |
| 7 | Mọi tình huống trên | một ca thử so hai lệnh với nhau |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu, nếu lệch); tệp sinh. Không migration.

## Hợp đồng

- Trả kèm phiên bản đang đem ra so, để «Xem chỗ đã đổi» của [P-F59](P-F59-noi-ra-ban-dich.md) so đúng bản đó.
- Một hàm chung tính trạng thái, hai lệnh cùng gọi. `a_newer_source_version_does_not_ask_for_a_review` đổi kỳ vọng theo ca 1 và 3.

## Miền hỗ trợ

- Trong miền: MHT-05.
- **Ngoài miền:** chữ trên màn ([P-F59](P-F59-noi-ra-ban-dich.md), [P-F60](P-F60-dich-ca-truyen.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Rà theo từng đoạn.

## Bàn giao

Điền trước khi mở PR.
