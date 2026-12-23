# P-M62 · Thu hồi được nhãn đăng không đích sau khi bật lại Đăng kỳ

- **Tạo lúc** 2026-12-23 14:05 (UTC+07:00)
- **Ảnh hưởng đến** `lib_progress_revoke` ([P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md)); [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md), [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md) khi nối lệnh.
- **Bản sửa của** Không có. Báo cáo định kì 23/12 09:30 mục 1 và 11:30 mục 5; chủ dự án đồng ý mở phiếu 23/12 14:01.

- **Làn** D · **Bước** Đợt 3 (7F) · **Cỡ** S · **Hạng** Thường · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md) đã gộp 23/12 #629); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M62`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-B88-lenh-xac-nhan-moc-tien-do.md` | Hợp đồng | 31–40 | 374 |
| 2 | `crates/lilikan-core/src/modules/m09_pub/progress.rs` | dòng 38–113 | 38–113 | 245 |
| 3 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 60–84 | 60–84 | 67 |
| 4 | `crates/lilikan-core/src/modules/m09_pub/tests/b88.rs` | dòng 124–164 | 124–164 | 109 |

## Mục tiêu

Tác giả tắt Đăng kỳ, đặt Chương 12 là Đã đăng ở bản r7, rồi bật lại. Nhãn đặt nhầm: thu hồi được ngay, tổng Đã đăng của đích mặc định giảm 1. Không phải tắt Đăng kỳ lần nữa.

## Nguyên nhân

`lib_progress_revoke` từ chối mọi mốc `ready`, `published` khi `lib.pub` bật, không xét mốc đó có đích hay không. `revoke_readiness` của M9 lại chỉ tìm mốc có hàng `pub_readiness`. Mốc không đích vì vậy không lối nào gỡ được, trong khi tổng hợp vẫn đếm nó.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m09_pub/progress.rs` và `m09_pub/tests/`; `src-tauri/src/tests/b88.rs` nếu ca cũ khẳng định điều ngược lại. Không migration, không đổi lệnh, kiểu hay mã lỗi, không sửa `n2_library/`.

## Hợp đồng

Chỉ đổi **thu hồi**; đặt mốc giữ nguyên như P-B88.

| Mốc | `lib.pub` bật | `lib.pub` tắt |
|---|---|---|
| `ready`, `published` **không đích** | thu hồi được (mới) | thu hồi được |
| `ready` có hàng `pub_readiness` của chính nó | `input.invalid` (`progress_id`) | `conflict.state` |
| `published` khi Chương, ngôn ngữ đó có hàng `pub_records` | `input.invalid` (`progress_id`) | `conflict.state` |

`planned`, `writing`, `draft_done`, `edited` không phụ thuộc `lib.pub`, như nay. Kiểm và ghi trong một giao dịch.

## Miền hỗ trợ

MHT-02, MHT-06 (gửi lại).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [ ] Sửa điều kiện, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, mở lại kho rồi đọc tổng hợp; làm lại với `ready`: `lib_progress_get` không còn mốc.
- [ ] Đủ sáu ô của bảng cho `ready`, `published`, đi qua hàm công khai của lõi.
- [ ] Đặt `published` không đích, bật lại, ghi một lần đăng thật cho Chương đó, rồi thu hồi mốc: `input.invalid`, lần đăng còn nguyên.
- [ ] Thu hồi lần hai: `conflict.state`, như nay.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tổng hợp đếm mốc không đích; gỡ lần đăng đã ghi; tự gắn đích cho mốc cũ; giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu, 1/1 mục Rust. Đọc thêm dòng `lib_progress_revoke` trong `lenh_nen_v0.toml` để đối chiếu hợp đồng, phần đầu `progress.rs` và các ca P-B88 để phân biệt đường đặt với thu hồi, mẫu PR để bàn giao.
- **Đã xong** Nhận phiếu trên PR nháp #687. Chủ dự án yêu cầu giữ đặc tả hiện hành, chờ TL chốt. Chưa đổi mã hay bộ thử.
- **Kiểm** Cổng đạt, kiểm tay tệp của 29 PR mở do gh thiếu --slurp. Dựng môi trường thiếu sudo. Đã cài Rust tạm và phụ thuộc app, chưa có kết quả thử lõi, chưa chạy bộ kiểm đầy đủ.
- **Còn mở** Toàn bộ Tiến độ. Tự kiểm đã rà quyết định trên phiếu và PR. Chưa chạy ca đỏ, chưa sửa điều kiện gốc. Mã và ca P-B88 hiện giữ hành vi đã chốt trong danh mục lệnh.
- **Tiêu hao** Hạn mức 5 giờ trước → sau không hiển thị, 1 phiên, ngữ cảnh cao nhất không có số đo.
- **Câu hỏi cho chủ dự án** TL có thay quy định trả `input.invalid` khi bật `lib.pub` bằng bảng P-M62, cho thu hồi riêng mốc không đích không? Nếu có, TL cần đồng bộ mô tả lệnh ngoài phạm vi phiếu.
