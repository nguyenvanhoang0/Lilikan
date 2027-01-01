# P-K38 · Nhập gói: Chương của Quyển đã xóa và Chương mang nhãn «Sẵn sàng» không làm hỏng cả lượt

- **Tạo lúc** 2027-01-02 00:44 (UTC+07:00)
- **Ảnh hưởng đến** Người viết trên hai máy.
- **Bản sửa của** Không có. [#1866](https://github.com/nguyenvanhoang0/Lilikan/pull/1866): câu 1, 2 của báo cáo duyệt và mục Nên sửa thứ nhất.

- **Làn** A · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N2) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C46](P-C46-nhap-goi-khong-quet-ca-kho.md), [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md); **Mở khóa** —

## Mục lục đọc

**1 mục · khoảng 300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K38`; không mở cả tệp. Đọc đủ 1/1 mục trước khi sửa, ghi "Đã đọc 1/1" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 740–830 | 740–830 | 309 |

## Mục tiêu

Ở nhà xóa Quyển 2 và đưa các Chương lên Truyện. Trên máy xách tay viết thêm Chương 31 trong chính Quyển 2. Mang gói về nhập: Chương 31 vào Truyện, đứng cuối, có câu «Quyển 2 không còn ở máy này nên Chương 31 đứng ngoài Quyển». Nay cả lượt nhập báo `io.unreadable`, không nhập được gì và không có mục nào để chọn cho qua.

## Bất biến

1. Một Chương không nhập được thì không kéo hỏng cả lượt; điều gì bị bỏ hay đổi chỗ đều có tên trong kết quả.
2. Không dựng lại Quyển tác giả đã xóa.
3. Nhãn tiến độ đang có ở máy này không bị gói thay ([P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md), Bất biến 1).

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | như Mục tiêu |
| 2 | Quyển đang ở Lưu trữ, không phải xóa | — | như nay |
| 3 | Chương từ bản thảo, chọn Nhận, Quyển đã xóa | — | nhận được, như ca 1; nay xem trước nói được mà bấm thì hỏng |
| 4 | Bản thảo ở nhà đã thành Chương, sửa và đánh dấu «Sẵn sàng» ở máy kia; Nhận | — | nhãn đi theo: máy này chưa có Chương đó nên không có gì để giữ |
| 5 | Như 4, nhãn có nơi đăng (`pub_readiness`) | — | đi theo cùng; nay làm gãy lượt nhập |
| 6 | Hoàn tác lượt nhập; nhập lại cùng gói | giữa lượt ghi | như trước; không nhân đôi |
| 7 | Xem trước | — | nêu Chương sẽ đứng ngoài Quyển trước khi bấm |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử; `src-tauri/src/tests/`; `app/src/lib/features/transfer/`, `app/src/lib/i18n/vi.json` (một câu), `app/tests/`; tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Cùng cách P-M87 đã chọn cho hồ sơ của Quyển đã xóa.
- TL trả lời hai câu còn lại của #1866: bản ghi mô-đun gắn vào Chương mà tác giả Giữ thì vẫn từ chối và nêu tên Chương như nay; kho hỏng sẵn từ trước thì chấp nhận giới hạn đã ghi.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** gộp hai Quyển trùng tên.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 5 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi màn xem trước ngoài câu ở ca 7.

## Bàn giao

Điền trước khi mở PR.
