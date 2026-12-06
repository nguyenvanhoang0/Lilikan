# P-A11 · Dọn dẹp làn A: mở tệp theo MHT-02, đọc TOML bằng thư viện, mục Nên sửa đợt đầu

- **Làn** A · **Bước** S1 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md), [P-A07](P-A07-hang-ghi-va-kiem-migration.md) · **Mở khóa** [P-A09](P-A09-mo-kho-va-viet-tiep.md)

## Mục tiêu

1. Tệp có `application_id` đúng nhưng không ở chế độ WAL (ví dụ `DELETE` còn giao dịch dở) trả `io.unreadable` và không bị ghi gì: kiểm trước bước đổi `journal_mode` (MHT-02).
2. Mọi chỗ đọc `tham_so_mac_dinh.toml` và danh mục trong N1 dùng crate `toml` đã có trong workspace, không phụ thuộc khoảng trắng hay thứ tự khóa.
3. Các mục **Nên sửa** làn A ghi trên PR #9 (P-A01), #24 (P-A02), #25 (P-A07) mà PR đó chưa làm.

## Đọc

- [Thiết kế SQLite](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md) §3 (MHT-02)
- [Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md) A02-Q5, A07-Q6, N12
- Các báo cáo duyệt của PR #9, #24, #25 (mục Nên sửa)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/`

## Hợp đồng

Không đổi.

## Dữ liệu

Không có migration mới.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05.
- Ngoài miền: tệp không do Lilikan tạo, đúng như MHT-02.

## Tiến độ

- [x] Kiểm chế độ journal trước khi đổi (ca đỏ trước khi sửa)
- [x] Đọc TOML bằng crate `toml`
- [x] Giới hạn chờ khởi tạo kho theo từng đường dẫn để lượt mở kho khác vẫn tra được đối tượng đã mở ([PR #25, duyệt vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/25#pullrequestreview-6201716163))
- [x] Liệt kê các mục Nên sửa đã nhận và đã bỏ (kèm lý do) ở Bàn giao

## Nghiệm thu

- [x] Tệp `usage` hoặc `workspace` có ID đúng ở chế độ `DELETE` có giao dịch dở: `io.unreadable`, SHA-256 tệp và tệp `-journal` không đổi
- [x] Đổi thứ tự khóa `gia_tri`/`don_vi` trong một mục TOML: kết quả không đổi
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi chữ ký API; không thêm phụ thuộc mới.

## Bàn giao

- Các commit mã gồm `cb0104f` (MHT-02), `f3f798d` (TOML và bộ thử payload), `4b7fc23` (MHT-05 và bộ thử hàng ghi), `c291ddc` (kiểm lại bất biến sau khi mở kho lỗi).
- Trước khi sửa, `cargo test -q -p lilikan-core rejects_delete_database` đỏ hai ca. Tệp còn journal trả `vault.read_only` và giữ nguyên hai SHA-256, còn tệp DELETE không có journal được mở thành công. Ca `opening_one_vault_does_not_block_reopening_another` đỏ vì mở lại kho B quá hạn khi kho A còn chờ SQLite. Cả ba ca đạt sau khi sửa.
- Kiểm cục bộ đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (124 ca đạt, một ca P-C03 đã được đánh dấu bỏ qua từ trước), `kiem_tra.py` (1.860 ca), `kiem_hop_dong.py` (211 ca), mọi `tools/check_*.py` và `pnpm run check`, `pnpm run lint`, `pnpm run format:check`. Kiểu TypeScript sinh ra khớp bản commit.
- Phiếu kế là [P-A09](P-A09-mo-kho-va-viet-tiep.md), còn chờ P-A04. Khóa liên tiến trình và phát hiện thư mục kho bị đổi từ bên ngoài thuộc P-A09.
- Không có số liệu về hạn mức đã dùng.

### Các mục Nên sửa

| Nguồn | Xử lý |
|---|---|
| [PR #9 vòng 4](https://github.com/nguyenvanhoang0/Lilikan/pull/9#pullrequestreview-6199462428), A02-Q5, A07-Q6 | Đã làm. Từ chối tệp DELETE có ID đúng trước khi có thể đổi sang WAL. Tệp có journal dở trả `io.unreadable` và giữ nguyên SHA-256 của cả hai tệp. Ca ngắt giữa migration đầu trong WAL vẫn mở lại được. |
| [PR #24 vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/24#pullrequestreview-6201318067), N12 | Đã làm. Sinh danh sách sự kiện và bảng loại–chủ từ TOML lúc biên dịch. Kiểm thứ tự khóa đổi chỗ qua bộ đọc thời hạn thực tế. Đối chiếu bộ kiểm payload với ví dụ, tập `level` của JSON Schema và các ca kiểu dữ liệu, UUID hợp lệ và không hợp lệ. |
| PR #24 vòng 1, ghi lựa chọn vào bàn giao cũ | Ghi lại tại đây vì P-A02 ngoài phạm vi sửa. Bên nhận mới bắt đầu ở `seq` hiện tại. N2 chọn các mục đi cùng, N1 bỏ qua mục đã lưu trữ riêng, và khôi phục chỉ trả mục của cùng lượt. Câu hỏi về `context_id = None` được ghi bên dưới. [Quyết định P-A02](https://github.com/nguyenvanhoang0/Lilikan/pull/24#issuecomment-7434417150) |
| PR #24 vòng 1, mô tả API đọc sổ | Không sửa mô tả PR đã gộp vì ngoài phạm vi. `read_object` nhận ID và trả loại, chủ, phạm vi trong bản ghi. Nhu cầu lọc ghi ở dưới. |
| [PR #25 vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/25#pullrequestreview-6201323102), lượt ghi chờ | Đã làm bộ thử cho cả trả lỗi và panic. Lượt chờ nhận lại kết nối, thấy giao dịch trước đã rollback và commit được. |
| PR #25 vòng 1, ghi lựa chọn vào bàn giao cũ | Ghi lại tại đây vì P-A07 ngoài phạm vi sửa. Một closure đọc dùng một snapshot. Khi sổ vừa có checksum sai vừa có migration lạ, trả `internal.bug` trước `vault.format_newer`. Khóa liên tiến trình chuyển P-A09 theo MHT-05. |
| [PR #25 vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/25#pullrequestreview-6201716163), khóa tra cứu kho | Đã làm. Kho B mở lại được khi kho A đang chờ SQLite, hai lượt mở đồng thời kho A dùng cùng đối tượng và hàng ghi. |
| [PR #25 vòng 3](https://github.com/nguyenvanhoang0/Lilikan/pull/25#pullrequestreview-6202436427), đọc nhầm kho qua liên kết đã đổi đích | Đã sửa ở P-A07 (`9edd13d`). P-A11 giữ đường dẫn chuẩn hóa cho cả mở, đọc và ghi, đồng thời chạy lại bộ thử có sẵn. |

**Câu hỏi cho chủ dự án:**

- Thiết kế SQLite §3 quy định `io.unreadable` cho tệp ngoài WAL, còn mô tả trong `loi.toml` chỉ nêu các ví dụ `application_id`. P-A11 dùng mã theo đặc tả. Có cần bổ sung trường hợp ngoài WAL vào mô tả của danh mục lỗi ở phiếu hợp đồng không?
- Sự kiện vòng đời hiện dùng `context_id = None` cả khi N2 chọn mục đi cùng theo nhánh. Bên nhận nào cần thông tin ngữ cảnh ở cấp sự kiện, và dùng ngữ cảnh nào nếu các mục qua nhiều nhánh?
- Có ca nào cần lọc sổ đối tượng theo loại, chủ hoặc phạm vi? API hiện đọc bằng ID và trả các trường này.
