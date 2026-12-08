# P-A14 · Đồng hồ và điểm ngắt điều khiển được cho bộ thử lõi Rust

- **Làn** A · **Bước** S2 · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** — ; chốt dòng **Cần chốt trước `san_sang`** dưới · **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 5.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A14`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 25–35 | 1.308 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.6. Phiên và bộ đếm của tác giả | 405–464 | 3.216 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/mod.rs` | toàn tệp | 1–28 | 79 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/storage/tests/interruption.rs` | toàn tệp | 1–149 | 415 |
| 5 | `crates/lilikan-core/src/common/mod.rs` | toàn tệp | 1–8 | 49 |
| 6 | `docs/quy-trinh/quy-uoc-ma.md` | 3. Rust | 63–74 | 302 |

## Mục tiêu

Mọi bộ thử lõi Rust về thời gian, thứ tự và ngắt giữa chừng dùng chung một đồng hồ và một bộ điểm ngắt điều khiển được, thay cho cách mỗi phần tự dựng. Tổng kết đợt đầu (08/12): các vòng sau của P-B14, P-B15 đạt nhanh nhờ người duyệt đã có đồng hồ và điểm ngắt điều khiển được; các phiếu khác (P-A01, P-B05, P-C03) tốn nhiều vòng vì mỗi lần dựng lại và ca "đỏ" không thật sự chạm điểm ngắt.

## Bất biến

(TL điền trước `san_sang`, sau khi chốt hai dòng Cần chốt dưới.) Bản nháp:

1. Mã nghiệp vụ không gọi thẳng `SystemTime::now()` hay `Instant::now()`; lấy giờ qua đồng hồ được truyền vào. Ví dụ: `utc_now_ms()` ở `n1_vault/mod.rs` đổi thành nhận đồng hồ.
2. Đồng hồ thử có giờ UTC đặt được (kể cả lùi giờ) và giờ đơn điệu chỉ tăng. Ví dụ: đặt UTC 1.000 → 500 (lùi 500 ms) thì giờ đơn điệu vẫn tăng theo bước thử, không về 500.
3. Điểm ngắt có tên ổn định; bộ thử ra lệnh "ngắt tại X ở lần thứ n" và biết chắc điểm đó đã được chạm. Ví dụ: ca "ngắt sau ghi tệp tạm, trước đổi tên" báo lỗi nếu lần chạy không đi qua điểm đó.
4. Bản phát hành không có điểm ngắt nào hoạt động (chỉ biên dịch khi `cfg(test)`).

## Bảng ca

(TL điền trước `san_sang`.)

## Phạm vi sửa

`crates/lilikan-core/src/common/` (đồng hồ, điểm ngắt chỉ khi `cfg(test)`), các chỗ gọi giờ trong `foundation/n1_vault/`. Chuyển bộ thử cũ sang hạ tầng mới là phiếu sau, không làm ở đây.

## Hợp đồng

Không đổi lệnh, DDL, lỗi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: MHT-04 (thời gian).
- Ngoài miền: đồng hồ trước 1970 (MHT-04); đa tiến trình.
- **Cần chốt trước `san_sang`:** đồng hồ truyền vào dạng trait đối tượng hay tham số kiểu; phần nào đã tự tiêm giờ (bộ ghi phiên ở `n6_framework/session_recorder` nhận `now_ms`) có chuyển sang chung trong phiếu này không (thuộc làn C, nên mặc định: không).
- **Cần chốt trước `san_sang`:** điểm ngắt dùng macro tự viết hay thư viện (ví dụ `fail`); thêm phụ thuộc cấp workspace cần chủ dự án duyệt.

## Tiến độ

- [ ] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [ ] Đồng hồ chung và đồng hồ thử
- [ ] Điểm ngắt có tên, chỉ khi `cfg(test)`
- [ ] Đổi `utc_now_ms()` của N1 sang đồng hồ chung
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Mỗi bất biến có một bộ thử; bộ thử của bất biến 3 hỏng khi điểm ngắt không được chạm
- [ ] Bản phát hành không chứa điểm ngắt (kiểm bằng biên dịch không `cfg(test)`)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không chuyển bộ thử cũ; không đổi hành vi nghiệp vụ.

## Bàn giao

(Người làm điền khi xong)
