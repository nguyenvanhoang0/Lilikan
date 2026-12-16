# P-A21 · Hệ tệp giả lập lỗi cho bộ thử lõi Rust

- **Làn** A · **Bước** S2 · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N4) · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** P-T02 (bảng ca N1, N4 cho biết ô nào cần lỗi hệ tệp); **Mở khóa** P-A16, P-A17, P-C13; P-A15 chỉ khi bảng ca N1 hoặc N4 có ô dùng nó (người viết phiếu A15 quyết)

## Mục lục đọc

**7 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A21`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md` | Bất biến | 23–31 | 138 |
| 2 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Việc làm trước cho mỗi nhóm | 39–55 | 232 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 5.4. Giao dịch an toàn với tệp ảnh | 282–288 | 299 |
| 4 | `crates/lilikan-core/src/common/breakpoint.rs` | toàn tệp | 1–27 | 80 |
| 5 | `crates/lilikan-core/src/common/breakpoint/registry.rs` | toàn tệp | 1–115 | 365 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | toàn tệp | 1–80 | 264 |
| 7 | `docs/quy-trinh/quy-uoc-ma.md` | 3. Rust | 63–74 | 302 |

Ngoài bảng: sau khi P-T02 gộp, đọc mục 7.5 của đặc tả 17 (bảng ca N1, N4) và chỉ làm các loại lỗi mà bảng ca đó gọi tên.

## Mục tiêu

Bộ thử lõi Rust bắt một thao tác tệp của kho trả đúng lỗi mà Windows thật trả (tệp bị khóa, đĩa đầy, ghi chậm, tệp chỉ đọc, đường dẫn quá dài), tại điểm và lần chạm do ca chọn, tái hiện được, không cần máy Windows. Kiểm bằng cách: ca "tệp tạm bị khóa hai lần rồi mở được" chạy xanh trên Linux, và bộ thử hỏng khi điểm lỗi không được chạm.

## Bất biến

1. Hệ tệp giả chỉ có khi `cfg(test)`; bản phát hành không chứa ký hiệu nào của nó. Ví dụ: `cargo build -p lilikan-core` không có ký hiệu của bộ đăng ký lỗi tệp (cùng cách kiểm của P-A14 ca 7).
2. Lỗi giả mang đúng kiểu lỗi hệ điều hành thật (`std::io::Error` với mã lỗi Windows tương ứng), để mã nghiệp vụ không có nhánh dành riêng cho bộ thử. Ví dụ: khóa → `ERROR_SHARING_VIOLATION` (32); đầy đĩa → `ERROR_DISK_FULL` (112); chỉ đọc hoặc từ chối → `ERROR_ACCESS_DENIED` (5); đường dẫn dài → `ERROR_FILENAME_EXCED_RANGE` (206). Người làm xác nhận từng mã với tài liệu Windows trước khi chốt.
3. Lỗi tiêm theo **tên điểm và lần chạm**, cùng cách đặt tên của điểm ngắt P-A14; không ngẫu nhiên. Ví dụ: "khóa ở lần chạm 1 và 2 của `vault.rename_tmp`, lần 3 thành công" cho cùng kết quả mỗi lần chạy.
4. Điểm lỗi đã đặt mà đường chạy không chạm thì bộ thử hỏng (không xanh giả), như P-A14 ca 5.
5. "Chậm" dùng đồng hồ thử của P-A14, không ngủ thật. Ví dụ: ghi chậm 5.000 ms khiến đồng hồ thử tiến 5.000 ms trong tích tắc thật.
6. "Đầy" ghi một phần rồi lỗi: tệp trên đĩa có đúng K byte đã ghi, không rỗng cũng không đủ. Ví dụ: ghi 1.000 byte, đầy ở byte 400 → tệp dài 400 byte, lỗi 112.
7. Thao tác không đặt điểm lỗi chạy y như mã không có lớp giả: cùng kết quả, cùng thứ tự điểm ngắt P-A14.

## Bảng ca

| # | Thao tác trong bộ thử | Kết quả bắt buộc |
|---|---|---|
| 1 | Khóa ở lần chạm 1 của `vault.rename_tmp`, chạy đổi tên tệp tạm | Trả lỗi mã 32; tệp tạm còn nguyên, tệp đích chưa đổi |
| 2 | Khóa ở lần 1 và 2, lần 3 thành công; mã nghiệp vụ có thử lại có hạn | Thao tác thành công ở lần thứ ba; bộ thử đếm đủ ba lần chạm |
| 3 | Khóa mãi (mọi lần chạm) | Thử lại hết hạn rồi trả lỗi `io.*`; không tạo tệp dở ở đích |
| 4 | Đầy ở byte 400 khi ghi 1.000 byte | Lỗi mã 112; tệp tạm dài 400 byte; bản hoàn chỉnh cũ của đích không đổi |
| 5 | Chỉ đọc ở thư mục đích | Lỗi mã 5 từ lần chạm đầu; không thử lại (không phải lỗi tạm thời) |
| 6 | Mở tệp ở đường dẫn 270 đơn vị UTF-16 | Hẹn lỗi 206 thì dừng trước I/O và giữ nguyên byte cũ. Bỏ lịch lỗi thì cùng đường dẫn mở được. |
| 7 | Chậm 5.000 ms ở một lần ghi | Đồng hồ thử tiến 5.000 ms; tổng thời gian chạy thật dưới 1 giây |
| 8 | Đặt điểm lỗi ở lần 2 khi đường chạy chỉ chạm 1 lần | Bộ thử báo hỏng "điểm chưa chạm" |
| 9 | Không đặt điểm lỗi nào | Kết quả và thứ tự điểm ngắt giống mã cũ |
| 10 | Biên dịch không `cfg(test)` | Không có ký hiệu của bộ đăng ký lỗi tệp trong bản dựng |

## Phạm vi sửa

`crates/lilikan-core/src/common/` (mô-đun mới cho lớp thao tác tệp và bộ đăng ký lỗi) và bộ thử của nó. Chuyển **một** đường ghi của N1 (đường đổi tên tệp tạm ở `n1_vault/assets.rs` đã có điểm `vault.after_tmp_write`) sang lớp mới để chứng minh; các đường ghi khác chuyển trong phiếu dùng chúng. Không chạm `src-tauri/`, `app/`.

## Hợp đồng

Không đổi. Không thêm mã lỗi; lỗi hệ điều hành đi qua cách ánh xạ `io.*` đã có (mã mới nếu cần do P-T01 đặt).

## Dữ liệu

Không migration. Bộ thử tạo tệp trong thư mục tạm của ca.

## Miền hỗ trợ

- Trong miền: lỗi tệp mà bảng ca N1, N4 (đặc tả 17 mục 7.5) gọi tên.
- Ngoài miền: giả lập `OneDrive` đang đồng bộ, diệt virus quét theo thời gian, rút USB; các việc này kiểm tay trên Windows (ca **Người kiểm**) hoặc phiếu sau.
- **Đã chốt 11/12 (TL, chủ dự án đồng ý): phương án 2.** Một lớp bọc thao tác tệp chỉ có khi `cfg(test)` (mở, ghi, đổi tên, đồng bộ, đọc kích thước); bộ đăng ký lỗi dùng chung quy ước tên và lần chạm của P-A14. Lý do: "đầy ghi dở K byte" và "đường dẫn dài" cần thay thao tác chứ không chỉ chen điểm; điểm ngắt P-A14 chỉ chen vào đường mã (macro), không thay thao tác tệp. Phương án 1 (mở rộng điểm ngắt P-A14) không dùng. Người làm không cần chọn lại; nếu gặp ô của bảng ca mà lớp bọc không giả lập được thì dừng và báo TL.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [x] Lớp thao tác tệp và bộ đăng ký lỗi (`cfg(test)`)
- [x] Năm loại lỗi: khóa, đầy, chậm, chỉ đọc, đường dẫn dài
- [x] Chuyển một đường ghi N1 làm chứng
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Mỗi bất biến có một bộ thử; bộ thử của bất biến 4 hỏng khi điểm lỗi không được chạm
- [x] Bản phát hành không chứa lớp giả (kiểm bằng biên dịch không `cfg(test)`)
- [x] Mã lỗi hệ điều hành khớp tài liệu Windows (ghi nguồn ở Bàn giao)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).
- **Người kiểm:** một lần chạy thật trên Windows xác nhận lỗi 32 và 112 khớp với lỗi mà lớp giả trả (ca không chặn gộp) (chờ người kiểm)

## Không làm

Không chuyển mọi đường ghi của N1; không đổi hành vi nghiệp vụ khi lỗi (do phiếu N1 làm); không giả lập đồng bộ đám mây hay diệt virus.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 7/7 mục phiếu. Đọc thêm Bảng ca và Bàn giao cũ để áp quyết định TL. Đối chiếu Đặc tả 17 §7.5, mục mã lỗi và đường công bố ảnh N1 để kiểm biên và ánh xạ.
- **Đã xong** N1 kiểm lỗi quyền theo ngữ nghĩa hệ chạy thử và nhận `io.permission` qua một lượt đổi tên, trước khi công bố tên hash hay ghi hàng SQLite. Ca lớp giả vẫn kiểm mã Win32 thô 5. Ca 6 tạo đường dẫn 270 đơn vị UTF-16 từ gốc bản dựng và ca 10 rà ký hiệu của bản biên dịch thường toàn crate. [Bản sửa `120ed97`](https://github.com/nguyenvanhoang0/Lilikan/commit/120ed97)
- **Kiểm** `cargo test --locked -p lilikan-core reports_permission_denied_at_asset_rename` đỏ với lịch cũ trên Linux (`io.unreadable`), xanh với lỗi quyền theo ngữ nghĩa. Ca 6 đỏ do tràn số với `TMPDIR` dài và xanh cùng đầu vào sau sửa. Bộ kiểm AGENTS.md đạt cục bộ. CI xem trên PR. [Mã Win32 5, 32, 112 và 206](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-)
- **Còn mở** Người kiểm đối chiếu mã 32 và 112 trên Windows thật. Phiếu dọn ảnh nối lỗi tại `remove_file` sau khi kiểm tham chiếu và lượt giữ. Ca checkpoint dùng SQLite/WAL thật trên Windows. Phiếu mở/khôi phục kiểm mở kho thật. Gộp hai bộ trợ giúp trùng trong lượt dọn dẹp. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/155#issuecomment-7627139061)
- **Tiêu hao** 3 phiên. Thiếu số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** PR TL trước P-A16/P-A17 cần chốt mã cho khóa chia sẻ kéo dài, tên bị từ chối, mất ổ và trần thời gian/số lượt theo thao tác. Áp dụng MHT-07/10/11. Chỉ tự thử lại khóa chia sẻ thoáng qua. Khi hết hạn, giữ thế hệ và độ phủ trước đó. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/155#issuecomment-7627139061)
