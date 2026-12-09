# P-A14 · Đồng hồ và điểm ngắt điều khiển được cho bộ thử lõi Rust

- **Làn** A · **Bước** S2 · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0) · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —  · **Mở khóa** —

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

Chốt 09/12 (TL).

1. Mã nghiệp vụ không gọi thẳng `SystemTime::now()` hay `Instant::now()`; lấy giờ qua đồng hồ được truyền vào. Ví dụ: `utc_now_ms()` ở `n1_vault/mod.rs` đổi thành nhận đồng hồ.
2. Đồng hồ thử có giờ UTC đặt được (kể cả lùi giờ) và giờ đơn điệu chỉ tăng. Ví dụ: đặt UTC 1.000 → 500 (lùi 500 ms) thì giờ đơn điệu vẫn tăng theo bước thử, không về 500.
3. Điểm ngắt có tên ổn định; bộ thử ra lệnh "ngắt tại X ở lần thứ n" và biết chắc điểm đó đã được chạm. Ví dụ: ca "ngắt sau ghi tệp tạm, trước đổi tên" báo lỗi nếu lần chạy không đi qua điểm đó.
4. Bản phát hành không có điểm ngắt nào hoạt động (chỉ biên dịch khi `cfg(test)`).

## Bảng ca

| # | Thao tác trong bộ thử | Kết quả bắt buộc |
|---|---|---|
| 1 | Đồng hồ thử đặt UTC 1.000, đơn điệu 0; tiến 200 ms | UTC 1.200, đơn điệu 200 |
| 2 | Từ ca 1, đặt UTC về 700 (lùi 500) | UTC 700; đơn điệu vẫn 200, lần tiến sau chỉ tăng |
| 3 | Nhảy UTC +3.600.000 trong khi đơn điệu tiến 1.000 | Hai giá trị đọc ra đúng như đặt; không có giá trị "tự sửa" |
| 4 | Đặt điểm ngắt `vault.after_tmp_write` ở lần 1, chạy đường đi qua điểm đó | Hàm trả lỗi ngắt tại đó; bộ thử xác nhận điểm đã chạm; tệp trên đĩa là trạng thái ngay sau bước trước điểm |
| 5 | Đặt cùng điểm ở lần 2 khi đường chỉ đi qua 1 lần | Bộ thử báo hỏng "điểm chưa chạm" (không xanh giả) |
| 6 | Không đặt điểm ngắt nào | Đường chạy như không có điểm; kết quả giống mã cũ |
| 7 | Biên dịch không `cfg(test)` (`cargo build -p lilikan-core`) | Macro điểm ngắt rỗng, không có ký hiệu bộ đăng ký điểm ngắt trong bản dựng |
| 8 | Mở kho N1 với đồng hồ thử UTC X | Mốc ghi bởi N1 bằng X (thay `utc_now_ms()` gọi thẳng giờ máy) |

## Phạm vi sửa

`crates/lilikan-core/src/common/` (đồng hồ, điểm ngắt chỉ khi `cfg(test)`), các chỗ gọi giờ trong `foundation/n1_vault/`. Chuyển bộ thử cũ sang hạ tầng mới là phiếu sau, không làm ở đây.

## Quyết định của TL (09/12, duyệt kế hoạch #112)

- **Lỗi ngắt không có kiểu Rust riêng.** Điểm ngắt trả `AppError` mã `internal.bug` với chuỗi chẩn đoán `breakpoint <tên điểm>` (ví dụ `breakpoint vault.after_tmp_write`); bộ thử nhận diện bằng một hàm trợ giúp trong `common/` (chỉ `cfg(test)`). Hợp đồng lỗi không đổi.
- **Điểm ngắt mô phỏng tiến trình bị giết: không chạy bước dọn.** Khi điểm kích hoạt, đường đi bỏ mọi bước dọn của nó (ví dụ `Drop` của tệp tạm xóa byte), chỉ trong `cfg(test)`, để ca 4 thấy đúng trạng thái đĩa ngay sau bước trước điểm. Ví dụ: `vault.after_tmp_write` lần 1 → lỗi `breakpoint vault.after_tmp_write`, tệp tạm còn đủ byte, tệp đích và hàng SQLite chưa có. Bản dựng thường không có nhánh này (ca 7).
- **Ca 6** (không đặt điểm, kết quả giống mã cũ) là ca hồi quy phần kết quả; phần xác nhận "đã qua điểm" vẫn phải đỏ trên mã cũ.

## Hợp đồng

Không đổi lệnh, DDL, lỗi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

- Trong miền: MHT-04 (thời gian).
- Ngoài miền: đồng hồ trước 1970 (MHT-04); đa tiến trình.
- **Đã chốt 09/12:** đồng hồ truyền vào dạng **trait đối tượng** (`Arc<dyn Clock + Send + Sync>`), không dùng tham số kiểu để khỏi lan generic qua các phần nền. Bộ ghi phiên N6 (đã tự nhận `now_ms`) **không** chuyển trong phiếu này.
- **Đã chốt 09/12:** điểm ngắt là **macro tự viết** trong `common/` (bộ đăng ký theo tên và lần chạm, chỉ khi `cfg(test)`), **không thêm thư viện**. Điểm ngắt trả một lỗi riêng để hàm dừng ngay tại đó (mô phỏng tiến trình chết sau bước trước điểm), không `panic`.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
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

- **Đã đọc** 12/12 mục bước + 6/6 mục phiếu + 1/1 mục Rust. Đọc thêm các mục thao tác của phiếu để lập kế hoạch, `phieu-viec.md` mục Phiếu Cơ chế và khung Bàn giao để chốt mốc dừng, hướng dẫn có liên quan trong `AGENTS.md` và `docs/AGENTS.md` để cập nhật phiếu, mẫu PR để mở PR nháp, các dòng liên quan của `SO_HUU.toml` và `loi.toml` để đối chiếu phạm vi và mã lỗi. Đối chiếu quyết định ở PR #109 và đường ghi giờ, công bố tài nguyên của N1 để chọn ca đỏ.
- **Đã xong** Kế hoạch cho tám ô Bảng ca ở bình luận PR nháp.
- **Kiểm** Bước 0 và `git diff --check` đạt. Ca đỏ và bộ kiểm mã thuộc phiên triển khai.
- **Còn mở** Chờ “Xác nhận kế hoạch” trên PR trước khi triển khai P-A14.
- **Tiêu hao** 1 phiên. Số đo hạn mức 5 giờ trước/sau và ngữ cảnh cao nhất không hiện trong phiên.

**Câu hỏi cho chủ dự án**

Ca 4 cần lỗi ngắt phân biệt được trong bộ thử, trong khi hợp đồng lỗi giữ nguyên. Có cần kiểu lỗi Rust riêng trước khi chuyển sang `AppError` hiện có?
