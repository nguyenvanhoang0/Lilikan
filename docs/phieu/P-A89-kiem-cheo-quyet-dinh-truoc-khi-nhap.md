# P-A89 · Nhập gói: lựa chọn chéo nhau bị từ chối trước khi ghi gì

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói; [P-M86](P-M86-codec-goi-menh-de.md), [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1162](https://github.com/nguyenvanhoang0/Lilikan/pull/1162).

- **Làn** A · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) (cùng chỗ kiểm trước lô đầu); **Mở khóa** ca từ chối của [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md)

## Mục lục đọc

**3 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A89`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 255–307 | 255–307 | 140 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 178–209 | 178–209 | 108 |
| 3 | `docs/phieu/P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md` | dòng 78–125 | 78–125 | 1.073 |

## Mục tiêu

Tác giả Lấy bản gói của Hạnh nhưng Giữ hệ bậc ở máy, trong khi bậc Hạnh đang giữ ở gói không có ở máy. Lượt nhập báo ngay, nêu hệ bậc đó, và **kho chưa đổi gì**. Nay lô phần nền đã ghi xong mới tới codec, nên codec từ chối thì chữ và Chương của gói đã nằm trong kho.

## Bất biến

1. **Từ chối vì hai lựa chọn không đi cùng nhau thì không có byte nào của gói trong kho,** kể cả phần nền và mô-đun chạy trước.
2. Phép kiểm thấy **quyết định của mọi mục**, không chỉ của mục đang xét: phép của P-M88 xét từng mục nên chưa đủ.
3. Kiểm lại y hệt khi chạy tiếp sau khi ngắt: kho đã đổi thì từ chối trước lô kế tiếp.
4. Lượt không có xung đột chéo chạy như nay, không chậm thấy rõ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Codec thử khai «bản ghi A đang Lấy cần B ở bản gói», B đang Giữ và ở máy thiếu phần đó | `conflict.state`, `detail` là ID của B; kho không đổi một byte |
| 2 | Như ca 1 nhưng B ở máy đã có đủ | nhập được |
| 3 | Cả A và B cùng Lấy; cùng Giữ | nhập được |
| 4 | Sao chép cả Truyện | không kiểm chéo, vì mọi thứ đi theo gói |
| 5 | Ngắt sau lô phần nền, kho đổi, chạy tiếp | từ chối trước lô kế; phần đã ghi còn, đúng luật Hủy hôm nay |
| 6 | 5.000 mục | ghi thời gian thêm |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `n1_vault/package/codecs.rs` (một hàm mới ở codec, mặc định «không có gì để kiểm») và bộ thử. Không sửa codec của mô-đun nào.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Codec nhận tập quyết định theo loại và ID, bản ghi của gói, và đường đọc kho; trả ID mục chặn hoặc không.
- [P-M86](P-M86-codec-goi-menh-de.md) (ca 13) và P-M96 (ca 8, 9) tự nối vào: phiếu nào gộp sau thì nối. Chưa có phiếu này thì hai phiếu đó chỉ bảo đảm không ghi hàng nào **của mô-đun mình**.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** tự sửa lựa chọn thay tác giả; nêu trước ở bước xem trước.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 5 đỏ trước khi sửa.
- [ ] Bộ thử nhập gói sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; phục hồi.

## Bàn giao

Điền trước khi mở PR.
