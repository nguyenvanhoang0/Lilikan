# P-G17 · Sao lưu không chụp lại khi không có chữ mới (lõi)

- **Tạo lúc** 2026-12-30 06:05 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu.
- **Bản sửa của** Không có. Các mục Nên sửa của lượt duyệt [#484](https://github.com/nguyenvanhoang0/Lilikan/pull/484) (P-B54) và [#1273](https://github.com/nguyenvanhoang0/Lilikan/pull/1273) (P-A92). TL gom 30/12 vào một phiếu để chỉ chạy CI một lần. TL sửa 30/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0630.md), mục 2, 8. TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 2. TL sửa 30/12 theo mô phỏng [#1372](https://github.com/nguyenvanhoang0/Lilikan/pull/1372). Phần chỉ mục tách sang P-G26.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N7) · **Mô phỏng** #1372 đã duyệt 30/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G17`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/backup/automatic.rs` | dòng 96–120 | 96–120 | 122 |
| 2 | `src-tauri/src/backup/automatic.rs` | dòng 347–375 | 347–375 | 91 |
| 3 | `src-tauri/src/tests/package_jobs/automatic/library.rs` | dòng 310–336 | 310–336 | 85 |
| 4 | `src-tauri/src/tests/wiki_volumes.rs` | dòng 10–40 | 10–40 | 89 |

## Mục tiêu

Thư viện có gói sao lưu 25 giờ tuổi, tác giả mở app rồi đi qua ba Chương mà không gõ gì: app chụp kho để so đúng một lần rồi thôi. Nay mỗi lần rời một Chương là một lần chụp lại, bốn lần cho không có chữ mới nào; kho lớn thì máy chậm hẳn mỗi lần.

## Bất biến

1. Toàn Thư viện quá hạn mà không có revision mới: chụp để so nhiều nhất một lần.
2. Có chữ mới thì không bao giờ bỏ qua lượt sao lưu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Gói quá hạn 25 giờ; mở Chương, gõ rồi xóa đúng chỗ đó trước khi tự lưu, rời trang; làm ba lần | chụp đúng một lần; nay bốn lần |
| 2 | Như ca 1 nhưng lần ba có chữ mới | lần ba chụp và có gói mới |
| 3 | Doc lưu xen giữa lúc đang chụp | lượt sau vẫn chụp, như nay |
| 4 | Tạo, đổi, xóa phiên bản (`version.rs`) | vẫn xóa dấu đã so như nay: ba nơi này luôn có thay đổi thật |

## Phạm vi sửa

`src-tauri/src/backup/automatic.rs`, `src-tauri/src/backup/automatic/library.rs`, chỗ gọi `note_saved` ở `src-tauri/src/editor.rs`, `src-tauri/src/tests/` (`package_jobs`, `wiki_volumes.rs`). Không lệnh mới, không bảng mới.

## Hợp đồng

- Chỉ xóa `compared_at` khi lượt lưu ra revision mới. [P-F44](P-F44-khep-phien-luon-co-moc.md) có thể cho lượt khép phiên tạo mốc mà không có chữ mới: mốc đó cũng không xóa dấu, nên xét theo nội dung, không theo loại lượt `session_end`.
- Ở ca `an_overdue_library_without_changes_is_compared_at_most_once`, đưa `ed_doc_open` vào vòng lặp để ca đỏ được khi bỏ `compared_at` (mô phỏng: nay bỏ phép kiểm mà ca vẫn xanh). Ca này cũng từng hết hạn chờ trên Windows ở đợt gộp 30/12: đừng tăng số lượt chờ.
- `Shelf` ở `wiki_volumes.rs` khai `app` trước `root`, để kho đóng trước khi xóa thư mục.
- [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) cũng sửa `automatic.rs`; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06.
- **Ngoài miền:** nhịp và số bản giữ lại của sao lưu.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Chạy trọn bộ thử Tauri không còn dòng `Search index update failed: io.unreadable` lạc ở `wiki_volumes`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Luồng chỉ mục tìm (P-G26).

## Bàn giao

Điền trước khi mở PR.
