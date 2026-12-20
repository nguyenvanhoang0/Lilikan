# P-A41 · Mở lại kho ngay sau khi đóng không báo vault.locked

- **Tạo lúc** 2026-12-19 10:20 (UTC+07:00)
- **Ảnh hưởng đến** job Lõi Rust (ubuntu-latest) của mọi PR; mọi chỗ đóng rồi mở lại cùng kho trong một tiến trình (phục hồi, dời kho, bộ thử N1).
- **Bản sửa của** Không có. Chủ dự án đồng ý 19/12 10:14. Trên CI Ubuntu của PR TL #406 (chỉ tài liệu và công cụ Python), hai ca N1 khác nhau đỏ cùng kiểu: `Vault::open` ngay sau `drop(vault)` trả `vault.locked`. Sửa 19/12 theo mô phỏng #422, chủ dự án đồng ý 19:40 (mục Chốt 19/12).
  - `storage::tests::assets::breakpoint::stops_before_reusing_a_published_file_without_a_row` (`breakpoint.rs:92`), lượt chạy 50432344373 lần 1;
  - `backup::tests::publication_time::reopening_preserves_publication_times` (`publication_time.rs:56`), cùng lượt chạy lần 2.
  
  Lần thứ ba thì xanh. P-B37 từng ghi main 2a184c3 đỏ một lần ở `initializes_and_reopens_without_reapplying_migrations` cùng kiểu.

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A41`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 100–215 | 100–215 | 395 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 545–595 | 545–595 | 204 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/storage/tests/assets/breakpoint.rs` | dòng 60–100 | 60–100 | 97 |

## Mục tiêu

`drop` handle `Vault` cuối cùng rồi gọi `Vault::open` cùng thư mục ngay trên cùng luồng: luôn mở được, không `vault.locked`, ở cả Linux và Windows. Giả thuyết cần kiểm bằng bằng chứng: khóa tiến trình (`_process_lock`, `lock_workspace`) nằm trong `VaultStorage` dùng chung qua `Arc`, nên còn sống khi một luồng nền (việc nền N1, bộ chạy chỉ mục N5, `JobClaim`) vẫn giữ bản sao lúc handle của bên gọi đã drop.

## Bất biến

1. Khóa tiến trình của một kho được nhả **trước khi** lời `drop` handle `Vault` cuối cùng của bên gọi trả về, hoặc `Vault::open` cùng tiến trình chờ có hạn tới khi khóa được nhả. Hạn chờ lấy từ `tham_so_mac_dinh.toml` (TL thêm khi duyệt kế hoạch nếu cần), không số cứng.
2. Hai tiến trình khác nhau vẫn loại trừ nhau: tiến trình B mở kho A đang mở ở tiến trình A vẫn ra `vault.locked` (hồi quy b17).
3. Không mất việc nền: việc đang chạy khi đóng kho kết thúc hoặc hủy theo quy tắc hiện có, không ghi vào kho sau khi kho đã nhả khóa.
4. Không sửa bộ thử để né lỗi (không thử lại `Vault::open` trong bộ thử, không `sleep`).

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1a | Bằng chứng: vòng lặp mở, ghi, drop, mở lại sau khi N5 thả handle cuối | ghi có lượt `vault.locked` không, luồng nào còn giữ |
| 1b | Bằng chứng: ba ca đỏ chạy lặp dưới tải song song có tiến trình con, so với chạy riêng | tỉ lệ đỏ hai điều kiện |
| 2 | Như ca 1 sau sửa, Linux và Windows | 0 lượt `vault.locked` |
| 3 | Hai ca đỏ ở mục Bản sửa, 30 lượt CI Ubuntu | 30 xanh |
| 4 | Tiến trình khác giữ kho | vẫn `vault.locked` |
| 5 | Đóng kho khi việc nền đang chạy | việc kết thúc hoặc hủy, không ghi sau khi nhả khóa |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/` và bộ thử N1. Chạm `n5_search/` hay việc nền chỉ ở chỗ giữ bản sao `VaultStorage` (ghi lý do trong PR).

## Hợp đồng

Không đổi lệnh, không đổi mã lỗi, không migration.

**Chốt 19/12** (mô phỏng [#422](https://github.com/nguyenvanhoang0/Lilikan/pull/422), chốt TL 16:14, đưa vào phiếu 19/12 19:40):

- **Giả thuyết ở Mục tiêu chưa khớp:** `Writer` nhận kết nối và kênh ghi, `JobClaim` mượn sổ việc; cả hai không giữ `Arc<VaultStorage>` riêng; ba ca đỏ là ca đơn luồng không gắn N5.
- **Ca 1 tách hai hướng, kiểm độc lập:** (a) lần mở thật sự đi qua biên sau khi N5 thả handle cuối (khi `opened.upgrade()` còn trả kho đang sống thì đó là dùng lại kho theo MHT-05, chưa đo được khoảng đóng); (b) lặp ba ca Ubuntu dưới tải chạy song song có tạo tiến trình con (`Command::new`) rồi so với chạy riêng. Ảnh hưởng tiến trình con trên Linux là giả thuyết tới khi có số đo.
- **Chờ có hạn chỉ khi đo được lỗi đóng–mở:** chỉ áp cho cùng đường dẫn chuẩn hóa vừa đóng hoặc đang đóng, dùng đồng hồ đơn điệu, hạn ghi ở danh mục; tiến trình khác giữ kho vẫn `vault.locked` (ca 4), hết hạn vẫn trả lỗi.
- **N5:** dùng lại kho đang sống là hợp lệ khi N5 còn giữ handle; không cần lệnh đóng kho hay chờ N5 ở mọi lần drop; không giữ khóa slot trong lúc đợi luồng nền có thể gọi lại đường mở. Vòng đời worker của phiên thuộc P-B54.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch kèm bằng chứng ca 1 (phiên đầu chỉ nộp kế hoạch)
- [x] Sửa theo bằng chứng
- [x] Ca 2–5, 30 lượt Ubuntu, Bàn giao

## Nghiệm thu

- [x] Năm ca của Bảng ca đạt; ca 1 đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #466, Hà Đạt vòng 1, CI 5/5, gộp 9910ad5 20/12).

## Không làm

Ca Tauri Windows (P-B52), ca B40 (P-B53), hai ca của P-C19.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 tiếp tục, 3/3 phiếu, 1/1 Rust. Đọc thêm mẫu PR, SO_HUU.toml và lệnh CI để kiểm phạm vi và chạy ca 3. Đối chiếu #422, N5 `rebuild.rs`, `tests.rs`, `tests/rebuild_jobs.rs` để đặt đầu đo. Đọc N1 `storage/writer.rs`, các đoạn quản lý slot và bộ thử liên quan để kiểm thứ tự hủy.
- **Đã xong** Slot từng đường dẫn giữ kho đến khi handle cuối đóng. Trong cùng mutex, kết thúc các luồng chỉ chuyển kết nối, nhả khóa tệp rồi mới cho mở mới. Hủy đồng hồ và trạng thái N5 bên ngoài mutex. Không chờ worker N5, không thêm hạn chờ hay đổi hợp đồng.
- **Kiểm** Điều kiện 1 đạt. Ca ép lịch đỏ trên mã cũ, xanh Linux và Windows. Đo riêng hai bộ ghi đã join và khóa thực sự nhả. Việc hoàn tất trước khi nhả, tiến trình bị từ chối ghi 0 dòng. Điều kiện 2 đạt. Debian N5 từ 20/20 lỗi xuống 0/20. Ba ca 1b đều 0/30 lỗi khi chạy riêng và song song trước và sau sửa. Hai ca #406 đạt 30/30 lượt Ubuntu. Chi tiết ở [bình luận PR](https://github.com/nguyenvanhoang0/Lilikan/pull/466#issuecomment-7880593628). Python, pnpm, fmt, Clippy và bộ thử lõi đạt. Máy Debian thiếu GLib/GTK cho Tauri, kiểm toàn workspace bằng CI.
- **Còn mở** Duyệt mã.
- **Tiêu hao** 2 phiên. Không có số liệu % hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Ca 1b chưa tái hiện lỗi Ubuntu cũ. Nếu lỗi đơn luồng tái diễn, có tách phiếu đo vòng đời khóa qua tiến trình con không?
