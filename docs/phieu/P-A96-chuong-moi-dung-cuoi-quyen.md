# P-A96 · «+ Chương cuối Quyển 1» đặt Chương ngay sau Chương cuối của Quyển 1

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, số Chương.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-16; TL đã đọc mã, đúng. **Làm sớm:** Chương mới đang nằm sau cả Quyển 2.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A29](P-A29-tao-hoac-mo-lai-muc-trong.md) đã gộp); **Mở khóa** [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md)

## Mục lục đọc

**3 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A96`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 120–200 | 120–200 | 247 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 272–289 | 272–289 | 78 |
| 3 | `docs/phieu/P-A29-tao-hoac-mo-lai-muc-trong.md` | dòng 28–70 | 28–70 | 1.397 |

## Mục tiêu

Quyển 1 có Chương 1, 2; Quyển 2 có Chương 3, 4. Thêm Chương cuối Quyển 1: ra **Chương 3**, hai Chương của Quyển 2 thành 4 và 5. Thông báo «Đã tạo Chương 3. 2 chương sau đổi số.» Nay ra Chương 5, được hiểu là kể sau Quyển 2.

## Bất biến

1. Khóa thứ tự của các Chương đã có không đổi; chỉ số hiển thị tính lại.
2. Thứ tự kể là của cả Truyện; Chương mới đứng liền sau Chương cuối của Quyển nhận.
3. Gửi lại cùng `op_id` không tạo thêm, không đổi chỗ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Quyển cuối của Truyện; Truyện không có Quyển | như nay, sau Chương cuối |
| 3 | Quyển chưa có Chương nào | như nay, sau Chương cuối của Truyện |
| 4 | Không chọn Quyển, Truyện có Quyển | như nay, sau Chương cuối của Truyện |
| 5 | Chương cuối **của Quyển đó** còn trống | mở lại Chương ấy, không tạo thêm |
| 6 | Quyển có Chương xen kẽ với Chương ngoài Quyển | sau Chương cuối của Quyển theo thứ tự kể |
| 7 | Chương kế đang ở Lưu trữ | khóa thứ tự không trùng; khôi phục về đúng chỗ |
| 8 | Bấm hai lần, gửi lại cùng `op_id` | một Chương |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; mô tả `lib_chapter_create` ở `lenh_nen_v0.toml` (phiếu cho phép); `app/src/lib/bridge/` (bộ lệnh mẫu), `app/src/lib/features/library/` (thông báo), `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh.

## Hợp đồng

- Dùng chung cách tính khóa với `placement_key` ở `drafts.rs`, không viết bản thứ hai.
- Chèn vào giữa mạch là đổi mạch kể: gọi cùng điểm nối mà lượt dời Chương gọi ([P-A84](P-A84-diem-noi-chung-cua-lenh.md) đang nối cho mọi mô-đun).
- `P-A29` ca 8, 9, 23 kiểm theo cách cũ: chỉ đổi kỳ vọng ở ca có Quyển nằm sau.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương.
- **Ngoài miền:** chọn chỗ chèn khi tạo.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách đánh số.

## Bàn giao

Điền trước khi mở PR.
