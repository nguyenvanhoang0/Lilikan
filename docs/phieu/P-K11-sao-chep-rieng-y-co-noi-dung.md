# P-K11 · Nhập gói, chọn Sao chép riêng một ý: bản sao có nội dung riêng

- **Tạo lúc** 2026-12-29 07:50 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói ([P-E28](P-E28-noi-man-nhap-goi.md)).
- **Bản sửa của** Không có. Lỗi sẵn có trên `main`, mô phỏng [#1087](https://github.com/nguyenvanhoang0/Lilikan/pull/1087) chạy thử thấy (TL 29/12): hai ý trỏ chung một Doc, sửa bản sao thì bản gốc đổi theo. TL sửa 29/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0830.md), mục 4.

- **Làn** D · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) (cùng codec Ý tưởng); **Mở khóa** [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md)

## Mục lục đọc

**4 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K11`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/copy.rs` | dòng 80–112 | 80–112 | 97 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 15–75 | 15–75 | 234 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 180–264 | 180–264 | 258 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1205–1230 | 1205–1230 | 88 |

## Mục tiêu

Kho đã có ý «Lá thư gấp tư» 200 chữ. Tác giả nhập một gói cũng có ý đó, chọn **Sao chép** riêng ý này. Thêm 50 chữ vào bản sao: bản gốc vẫn 200 chữ.

## Bất biến

1. **Hai ý không bao giờ chung một Doc nội dung.**
2. Bản sao đủ chữ như trong gói, có revision riêng.
3. Ngắt giữa chừng rồi chạy tiếp cùng `job_id` cho cùng ID.
4. Giữ, Lấy, Sao chép cả Truyện, phục hồi không đổi hành vi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Kho chưa có ý đó, chọn Sao chép | một ý, một Doc |
| 3 | Ý không có nội dung | bản sao không có Doc |
| 4 | Ngắt sau lô lõi, chạy tiếp | như ca 1, không Doc thừa của bản sao |
| 5 | Chữ ở gói khác chữ ở máy; Sao chép | bản sao theo gói, bản gốc theo máy |
| 6 | Sao chép ý hai lần từ cùng gói | mỗi lượt một bản sao, nội dung riêng |
| 7 | Sao chép cả Truyện có ý đó | như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (codec, `copy.rs`) và bộ thử; bộ thử nhập của N1. Ở N1 chỉ thêm **một hàm đọc** vào `ImportLoadContext`: trả nội dung đầu của một Doc trong gói (phiếu cho phép). Cần sửa N1 hơn thế thì dừng, nêu ở kế hoạch.

## Hợp đồng

- Codec Ý tưởng tạo Doc mới cho bản sao, dùng lại khuôn chép Doc của `copy.rs`; ID suy cố định từ ID ý mới. **Chữ lấy từ gói** qua hàm đọc mới, không đọc từ kho: chọn Giữ thì N1 không ghi revision của gói, `copy.rs` sẽ chép nhầm chữ của máy (ca 5).
- Hậu kiểm: từ chối nếu Doc nội dung của bản sao đang thuộc ý khác.
- Kho đã lỡ có hai ý chung Doc: không tự tách ở phiếu này; ghi cách nhận ra vào Còn mở. App chưa có màn nhập gói thật nên trường hợp này chỉ có ở kho thử.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** hồ sơ Wiki ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) tự làm); Doc của gói nằm lại khi chọn Giữ.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 5, 6 đỏ trước khi sửa.
- [ ] Bộ thử gói của M1, bộ thử nhập của N1 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
