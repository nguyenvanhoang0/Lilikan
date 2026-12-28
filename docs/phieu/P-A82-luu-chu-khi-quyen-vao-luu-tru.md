# P-A82 · Chữ đang gõ vẫn lưu được khi Quyển chứa nó vào Lưu trữ

- **Tạo lúc** 2026-12-29 03:45 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; Lưu trữ và xóa Quyển ([P-A66](P-A66-xoa-quyen-con-ban-thao.md)).
- **Bản sửa của** Không có. Tách từ mô phỏng [#1049](https://github.com/nguyenvanhoang0/Lilikan/pull/1049), câu 1 (TL 29/12): lỗi sẵn có của `lib_volume_delete`. Ca bản thảo bỏ theo mô phỏng [#1057](https://github.com/nguyenvanhoang0/Lilikan/pull/1057), câu 2.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N4, N6) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A82`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/storage.rs` | dòng 128–154 | 128–154 | 144 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/mod.rs` | dòng 203–240 | 203–240 | 112 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 78–125 | 78–125 | 144 |
| 4 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 256–278 | 256–278 | 59 |

## Mục tiêu

Tác giả đang gõ ở Chương 12 trong tab Soạn thảo. Ở cửa sổ trang Truyện, Quyển chứa Chương 12 vào Lưu trữ. Lần tự lưu kế tiếp vẫn vào đúng Chương 12; khôi phục Quyển thì đủ chữ. Hôm nay lần lưu đó trả `notfound.archived`, chữ không vào kho.

**Nguyên nhân đã thấy trong mã:** lưu nội dung đọc thiết lập `ver.main_auto` theo Quyển (`read_main_auto`), mà đường đọc thiết lập từ chối phạm vi ở Lưu trữ. Doc của Chương vẫn `active`.

## Bất biến

1. **Chữ của Doc còn `active` thì lưu được,** dù Chương hay Quyển chứa nó ở Lưu trữ. Doc của Chương vẫn `active` khi Chương vào Lưu trữ; bản thảo thì chính Doc của nó thành `archived`.
2. **Thiết lập hiệu lực không đổi vì Lưu trữ:** Quyển đặt `ver.main_auto = false` thì khi ở Lưu trữ vẫn đọc ra `false`, không rơi về mặc định của Truyện.
3. **Chỉ nới cho đường đọc nội bộ của N4.** Lệnh đọc, ghi thiết lập của Quyển ở Lưu trữ vẫn trả `notfound.archived` như nay.
4. **Phạm vi đã xóa vĩnh viễn hoặc không có** vẫn là lỗi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, qua `Editor` và `lib_volume_delete` thật | lưu được; khôi phục Quyển thì đủ chữ |
| 2 | Bản thảo trong Quyển, lưu sau khi Quyển vào Lưu trữ | `notfound.archived` như nay |
| 3 | Chương vào Lưu trữ riêng, Quyển còn dùng | như nay |
| 4 | Quyển có `ver.main_auto = false`; Truyện có `true` | bản lưu theo `false` |
| 5 | Hủy, xóa, khôi phục phiên bản khi Quyển ở Lưu trữ | mã lỗi như nay, trừ chỗ bị chặn chỉ vì đọc thiết lập này |
| 6 | Lệnh đọc và đặt thiết lập của Quyển ở Lưu trữ | `notfound.archived` như nay |
| 7 | Truyện chứa Quyển vào Lưu trữ | như ca 1 |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` (đường đọc nội bộ), `n4_versions/storage.rs`, bộ thử của N2, N4, N6. Không migration, không lệnh, không giao diện.

## Hợp đồng

- Tìm mọi chỗ gọi `read_scope_setting` trên đường **lưu nội dung**; ghi danh sách vào kế hoạch. Chỗ khác giữ nguyên.
- Không bỏ phép kiểm Lưu trữ khỏi `scope_path`; thêm một đường đọc riêng, tên nói rõ là đọc cả phạm vi ở Lưu trữ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; một và hai cửa sổ.
- **Ngoài miền:** bản thảo đi cùng Quyển vào Lưu trữ (Doc `archived`, vẫn từ chối; [P-E33](P-E33-luu-tru-tu-trang-truyen.md) lưu chữ đang chờ trước khi gửi lệnh); hiện cho tác giả biết Chương đang mở nằm trong Quyển ở Lưu trữ; xóa vĩnh viễn.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch: danh sách chỗ gọi)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 4, 7 đỏ trên mã cũ (ca nào không đỏ thì ghi ở Bàn giao).
- [ ] Bộ thử thiết lập và Lưu trữ sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút, câu báo ở Soạn thảo; đổi luật Lưu trữ.

## Bàn giao

Điền trước khi mở PR.
