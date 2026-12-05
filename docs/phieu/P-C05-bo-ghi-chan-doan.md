# P-C05 · Bộ ghi chẩn đoán tối thiểu cho HP-01 và SD-02

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A01](P-A01-khung-luu-tru.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

N6 ghi `diag_runs` (một dòng mỗi tiến trình app, các mốc sẵn sàng, kết quả) và `diag_samples` (lượt Viết tiếp) vào `diagnostics.sqlite3`; lệnh `cfg_diag_mark` cho giao diện báo mốc; giữ theo hạn và trần dung lượng.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.4 dòng Chẩn đoán, §6.5 dòng HP-01/HP-10 và SD-02/SD-09
- [05](../hien-hanh/Lilikan-05-Chi-so-su-dung-va-hieu-nang.md) §2.2 (SD-02), §2.5 (HP-01, HP-10), §3 quy tắc tính
- `docs/phat-trien/sqlite/diagnostics/0001_n6_chan_doan.sql`
- `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` mục `[chan_doan]`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/` (mô-đun con `chan_doan`); kiểu Req/Res sinh vào `app/src/lib/types/gen/`.

## Hợp đồng

`cfg_diag_mark` theo `lenh_nen_v0.toml`. Mã mốc (cửa sổ đầu, Thư viện thao tác được, Doc tiếp tục sửa được), loại khởi chạy (lạnh, ấm, sau ngủ) và kết quả **chưa có** trong `danh_muc_ma.toml`: phiếu này thêm một mục mới vào danh mục (Hợp đồng: **đổi**, bên dùng duy nhất N6 và giao diện qua `cfg_diag_mark`), `sample_kind` dùng mã chỉ số của tài liệu 05 (`HP-01`, `SD-02`).

## Dữ liệu

Ghi theo cụm ngoài giao dịch nghiệp vụ, hàng đợi có giới hạn; đầy hoặc lỗi thì bỏ mẫu và đánh dấu thiếu, không làm chậm luồng viết. Không ghi văn bản, tên, đường dẫn, ID nghiệp vụ. Hạn giữ và trần đọc từ `[chan_doan]`.

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Mở phiên chạy, ghi mốc bằng đồng hồ đơn điệu
- [x] `cfg_diag_mark` và mẫu Viết tiếp
- [x] Hàng đợi ghi theo cụm, dọn theo hạn và trần
- [x] Mục danh mục mới, `kiem_tra.py` đạt

## Nghiệm thu

- [x] Một tiến trình một `diag_runs`; mốc gửi hai lần chỉ giữ lần đầu
- [x] Lượt Viết tiếp mở đúng Doc và sai Doc ghi hai kết quả khác nhau
- [ ] Làm hỏng tệp `diagnostics.sqlite3`: app vẫn mở, viết, lưu bình thường
- [x] Dữ liệu cũ hơn hạn giữ bị dọn ở lần mở kế
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không gửi đi, không `usage.sqlite3`, không màn hình xem chẩn đoán; không đo DL-03/DL-04 (đợt sau).

## Bàn giao

- Commit nhận phiếu `d6da057`, commit triển khai `5b9c901`.
- Đạt `cargo fmt --check`, `cargo clippy -p lilikan-core --all-targets -- -D warnings`, `cargo test -q -p lilikan-core` (55 bộ thử), `kiem_tra.py` (1858), `kiem_hop_dong.py` (211), mọi `tools/check_*.py` và `pnpm run check`, `pnpm run lint`, `pnpm run format:check`.
- Đã chạy Clippy và test toàn workspace. Cả hai dừng khi build Tauri vì môi trường thiếu `glib-2.0.pc`. Ca tệp chẩn đoán hỏng đã kiểm tại lõi bằng giao dịch kho thật ở thư mục riêng. Ca app Windows mở, viết và lưu vẫn cần chạy qua adapter.
- Miền hỗ trợ áp dụng MHT-01, MHT-02, MHT-03. IPC này chỉ nhận UUID và mã, không có số nguyên. Tệp sai định dạng được giữ nguyên. Bộ ghi tùy chọn giữ lỗi cho chẩn đoán nội bộ để luồng viết không phụ thuộc kho chẩn đoán.
- Phiếu kế liên quan là P-B05. Hạn mức phiên chưa có số đo.

### Câu hỏi cho chủ dự án

- **P-C05 — điểm nối và tệp tùy chọn.** N1 hiện bắt buộc cả tệp chẩn đoán trong thư mục bản làm việc, trong khi 17 §6.4 đặt kho chẩn đoán tùy chọn theo máy. Lõi N6 dùng riêng đường dẫn dữ liệu ứng dụng do bên gọi cấp. P-B05 có nên nối vòng đời app, thiết lập bật ghi nhận và `cfg_diag_mark` qua adapter đồng thời tách đường mở tệp chẩn đoán bắt buộc ở N1?
- **P-C05 — biểu diễn mốc.** DDL có một `ready_ms`, còn 17 §6.5 yêu cầu ba mốc. Lõi ghi từng mốc trong `diag_samples` với mã HP-01 và dùng `ready_ms` cho lúc Doc sửa được. Chủ dự án có muốn chốt quy ước này?
- **P-C05 — nguồn quan sát.** Nhánh hiện nhận mã kết quả SD-02 đã đối chiếu, ghi thời lượng từ lúc khởi chạy khi báo Doc đúng có thể sửa. Đường mở tự động/thủ công, mốc yêu cầu và hành động có ích đầu còn cần nguồn từ P-B05. Nhờ chốt điểm phát các tín hiệu, cách phân loại trở lại sau ngủ trong cùng tiến trình và sức chứa hàng đợi mặc định trước khi nối adapter. Lõi nhận sức chứa hữu hạn từ bên gọi.
- **P-C05 — ngân sách tệp.** Lõi chừa chỗ cho WAL theo số trang tối đa và bỏ lô nếu SQLite hết chỗ. Tệp có sẵn vượt giới hạn trang bị ngừng ghi. Có cần chính sách dọn thêm cho trường hợp nâng cấp giảm ngân sách hay đo dung lượng đỉnh trước khi thay cách giới hạn?
