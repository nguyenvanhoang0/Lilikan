# P-C05 · Bộ ghi chẩn đoán tối thiểu cho HP-01 và SD-02

- **Làn** C · **Bước** S3 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- [ ] Mở phiên chạy, ghi mốc bằng đồng hồ đơn điệu
- [ ] `cfg_diag_mark` và mẫu Viết tiếp
- [ ] Hàng đợi ghi theo cụm, dọn theo hạn và trần
- [ ] Mục danh mục mới, `kiem_tra.py` đạt

## Nghiệm thu

- [ ] Một tiến trình một `diag_runs`; mốc gửi hai lần chỉ giữ lần đầu
- [ ] Lượt Viết tiếp mở đúng Doc và sai Doc ghi hai kết quả khác nhau
- [ ] Làm hỏng tệp `diagnostics.sqlite3`: app vẫn mở, viết, lưu bình thường
- [ ] Dữ liệu cũ hơn hạn giữ bị dọn ở lần mở kế
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không gửi đi, không `usage.sqlite3`, không màn hình xem chẩn đoán; không đo DL-03/DL-04 (đợt sau).

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
