# P-A17 · Dựng lại SQLite trống và thư mục kho

- **Làn** A · **Bước** Đợt 2 (2b) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N8) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md) (bộ đọc gói), [P-D03](P-D03-mau-vong-sqlite-bo-tep.md) (gói mẫu và đáp án độc lập), [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md), [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md); **Mở khóa** P-A18, P-C13, P-B22 (nút Chỉ chỗ mới), P-B24

## Mục lục đọc

**7 mục · khoảng 6.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A17`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 602–619 | 725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 624–667 | 2.398 |
| 3 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 4 | `docs/phieu/P-D03-mau-vong-sqlite-bo-tep.md` | Nội dung cần làm | 32–39 | 262 |
| 5 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 6 | `docs/phieu/P-B22-man-chua-mo-kho-theo-a19.md` | Đã chốt (11/12 chiều, sửa 12/12 theo duyệt vòng 1 của #154, TL) | 33–41 | 392 |
| 7 | `src-tauri/src/vault.rs` | toàn tệp | 1–539 | 2.214 |

Ngoài bảng: sau khi P-A15, P-D03, P-A21 gộp, đọc Bàn giao của ba phiếu đó; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` dòng `vault_rebuild_folder`, `vault_folder_relink`, `vault_backup_restore`; mã lỗi `vault.id_mismatch`, `vault.format_newer`, `io.unreadable`.

## Mục tiêu

Từ một bộ tệp đã chụp, lõi dựng lại `workspace.sqlite3` **trống** thành kho đầy đủ ở vùng tạm, xác thực, rồi mới đăng ký kho; và khi thư mục kho bị dời ngoài app, nối lại hoặc dựng lại thư mục từ bản làm việc. Vòng SQLite → bộ tệp → SQLite trống giữ nguyên nội dung, ID, revision, mốc, quan hệ và byte ảnh. Kiểm bằng: dựng từ gói mẫu của P-D03 ra đúng các ID, `content_key` và hash trong ví dụ round-trip.

## Bất biến

1. **Dựng ở vùng tạm, xác thực, rồi đăng ký.** Kho chỉ vào sổ đăng ký kho (MHT-05) sau khi bản dựng qua kiểm ID, đối soát hash, cấu hình, đầu và mốc, quyền đọc. Ví dụ: lỗi ở bước kiểm → không có mục mới trong sổ, vùng tạm được dọn.
2. **Đủ hoặc không.** Thiếu căn cứ hay byte bắt buộc trong phạm vi thì cả lượt thất bại (`io.unreadable`, `detail` ghi hash thiếu), không dựng nửa kho. Ví dụ: gói thiếu 1 ảnh → không kho mới.
3. **Giữ ID và mốc theo manifest.** Dùng đúng ID và mốc của gói; mỗi ID và mỗi byte theo hash vào một lần. Ví dụ: gói có 4 revision, 3 khóa nội dung → SQLite có đúng 4 revision, 3 blob.
4. **Phiên bản chưa hiểu thì dừng, không ghi.** Gói hoặc kho có dữ liệu bắt buộc ở phiên bản chưa hiểu → `vault.format_newer`, không ghi gì. Ví dụ: `format_version` 3 → từ chối.
5. **Chỗ kho: kiểm mã kho trước khi nối.** Thư mục được chọn có mã kho trong kê khai khác kho đang mở → `vault.id_mismatch`, không nối, không ghi. Ví dụ: chọn thư mục của kho B cho kho A → từ chối.
6. **Nối lại rồi lập lại chỉ mục.** Chỉ chỗ mới đúng kho: nối, ghi đích mới, lập lại chỉ mục qua con trỏ N5; thư mục cũ không bị xóa. Ví dụ: kho dời từ `D:\Viết` sang `E:\Viết` → sau khi chỉ chỗ mới, mở kho đọc mốc cũ và Index bắt kịp.
7. **Dựng lại thư mục kho từ bản làm việc không mất dữ liệu.** Từ SQLite tạo lại bộ tệp kho ở thư mục mới; thư mục mới đã có nội dung thì từ chối. Ví dụ: thư mục `E:\Viết` còn rỗng → dựng đủ; đã có tệp lạ → `conflict.state`, không ghi.
8. **Gửi lại cùng `job_id` không nhân đôi.** Ví dụ: ngắt sau khi đăng ký kho → chạy lại nhận ra kho đã đăng ký, không tạo kho thứ hai.

## Bảng ca

| # | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|
| 1 | Dựng từ gói mẫu P-D03 `goi-truyen` | không ngắt | Kho mới có đúng các ID, `content_key`, hash của ví dụ round-trip |
| 2 | Như 1 | Ngắt giữa lúc nạp nội dung | Không mục sổ mới; vùng tạm dọn; chạy lại ra kho đúng |
| 3 | Như 1 | Ngắt sau xác thực, trước đăng ký | Chạy lại đăng ký đúng một lần |
| 4 | Như 1 | Ngắt sau đăng ký, trước báo kết quả | Chạy lại cùng `job_id` nhận kho đã có, không kho thứ hai |
| 5 | Gói thiếu 1 ảnh (`hong/thieu-1-anh`) | không ngắt | `io.unreadable`; không kho |
| 6 | Gói `format_version` 3 (`hong/format-version-3`) | không ngắt | `vault.format_newer`; không ghi |
| 7 | Gói có codec lạ `xyz` | không ngắt | Dựng phần hiểu được; giữ nguồn codec lạ nguyên vẹn; báo `xyz` chưa hỗ trợ |
| 8 | Chỉ chỗ mới đúng kho | không ngắt | Nối, ghi đích mới, Index bắt kịp; thư mục cũ nguyên |
| 9 | Chỉ chỗ mới sai kho | không ngắt | `vault.id_mismatch`; không ghi |
| 10 | Dựng lại thư mục kho vào thư mục rỗng | không ngắt | Bộ tệp đủ; đối soát hash khớp |
| 11 | Dựng lại thư mục vào thư mục có tệp lạ | không ngắt | `conflict.state`; không ghi |
| 12 | Đích đầy hoặc khóa (**P-A21**) | giữa lúc ghi | Đầy: `io.disk_full`; khóa hết ngân sách: `op.timeout` (`share_violation`) theo P-A23; không mục sổ; kho nguồn nguyên |
| 13 | Tiến trình B cố dựng vào cùng thư mục khi A đang dựng | lúc bắt đầu | B nhận `vault.locked` |
| 14 | Toàn Thư viện: gói 2 Truyện + 1 bản thảo | không ngắt | Kho có đủ ba; liên kết nội bộ hợp lệ hai đầu |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/rebuild/` (mô-đun mới: dựng SQLite từ gói, nối lại, dựng lại thư mục) và bộ thử; `src-tauri/src/vault.rs` **không** sửa ở phiếu này (đăng ký kho đi qua hàm lõi do P-A17 cung cấp, adapter nối ở P-B24 theo MHT-05). Không chạm `package/` ngoài việc gọi, migration, `app/`.

## Hợp đồng

Không đổi: lệnh `vault_rebuild_folder`, `vault_folder_relink`, `vault_backup_restore` đã có; mã `vault.id_mismatch`, `vault.format_newer`, `io.unreadable`, `conflict.state` đã có.

## Dữ liệu

Không migration; dùng migration có sẵn để dựng SQLite trống rồi nạp. Phục hồi khi lỗi: bất biến 1, 8.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 do P-A15 tạo; N8: dựng lại SQLite trống cùng phiên bản schema; thư mục kho bị dời trên ổ cục bộ.
- **Ngoài miền:** gói phiên bản cũ hơn hoặc mới hơn (báo không đọc được, không ghi gì); đích dời trong lúc mở (MHT-05); ổ mạng; OneDrive, Dropbox (MHT-09); nhập vào kho đã có (P-A18).
- **Đã chốt (12/12, TL, chủ dự án xác nhận):** P-A17 sở hữu hàm lõi dựng kho (một hàm cho cả khôi phục Toàn Thư viện và dựng từ gói); P-B24 nối adapter `vault_backup_restore`; P-C13 chỉ gọi hàm lập lại chỉ mục sau khi kho được đăng ký (đã sửa chú thích ở `lenh_nen_v0.toml`). Ánh xạ lỗi tệp và thử lại khóa dùng hàm của [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md).

## Tiến độ

- [ ] Kế hoạch (phiếu Cơ chế, phien-code.md §2)
- [ ] Dựng SQLite từ gói ở vùng tạm, xác thực, đăng ký (ca 1–7, 14)
- [ ] Chỉ chỗ mới và id_mismatch (ca 8, 9)
- [ ] Dựng lại thư mục kho (ca 10, 11)
- [ ] Lỗi hệ tệp, khóa, gửi lại (ca 12, 13, 4)
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] 14 ca có bộ thử; ca 1 so với đáp án của P-D03, không dùng mã Rust tự tạo đáp án
- [ ] Vòng SQLite → bộ tệp (P-A15) → SQLite trống (phiếu này) giữ nội dung, ID, revision, mốc, quan hệ, ảnh
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Lệnh Tauri (P-B24); nhập vào kho đang có và xem trước (P-A18); sao lưu (P-A16); chỉ mục (P-C13); giao diện nút Chỉ chỗ mới (phiếu UI sau).

## Bàn giao

(Người làm điền khi xong)
