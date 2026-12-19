# P-A41 · Mở lại kho ngay sau khi đóng không báo vault.locked

- **Tạo lúc** 2026-12-19 10:20 (UTC+07:00)
- **Ảnh hưởng đến** job Lõi Rust (ubuntu-latest) của mọi PR; mọi chỗ đóng rồi mở lại cùng kho trong một tiến trình (phục hồi, dời kho, bộ thử N1).
- **Bản sửa của** Không có. Chủ dự án đồng ý 19/12 10:14. Trên CI Ubuntu của PR TL #406 (chỉ tài liệu và công cụ Python), hai ca N1 khác nhau đỏ cùng kiểu: `Vault::open` ngay sau `drop(vault)` trả `vault.locked`.
  - `storage::tests::assets::breakpoint::stops_before_reusing_a_published_file_without_a_row` (`breakpoint.rs:92`), lượt chạy 50432344373 lần 1;
  - `backup::tests::publication_time::reopening_preserves_publication_times` (`publication_time.rs:56`), cùng lượt chạy lần 2.
  
  Lần thứ ba thì xanh. P-B37 từng ghi main 2a184c3 đỏ một lần ở `initializes_and_reopens_without_reapplying_migrations` cùng kiểu.

- **Làn** A · **Bước** Đợt 2 (2c) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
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
| 1 | Bằng chứng: vòng lặp 1.000 lần mở, ghi, drop, mở lại, có việc nền N5 đang chạy | trước sửa có lượt `vault.locked`; ghi luồng nào còn giữ `VaultStorage` |
| 2 | Như ca 1 sau sửa, Linux và Windows | 0 lượt `vault.locked` |
| 3 | Hai ca đỏ ở mục Bản sửa, 30 lượt CI Ubuntu | 30 xanh |
| 4 | Tiến trình khác giữ kho | vẫn `vault.locked` |
| 5 | Đóng kho khi việc nền đang chạy | việc kết thúc hoặc hủy, không ghi sau khi nhả khóa |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/` và bộ thử N1. Chạm `n5_search/` hay việc nền chỉ ở chỗ giữ bản sao `VaultStorage` (ghi lý do trong PR).

## Hợp đồng

Không đổi lệnh, không đổi mã lỗi, không migration.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch kèm bằng chứng ca 1 (phiên đầu chỉ nộp kế hoạch)
- [ ] Sửa theo bằng chứng
- [ ] Ca 2–5, 30 lượt Ubuntu, Bàn giao

## Nghiệm thu

- [ ] Năm ca của Bảng ca đạt; ca 1 đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ca Tauri Windows (P-B52), ca B40 (P-B53), hai ca của P-C19.

## Bàn giao
