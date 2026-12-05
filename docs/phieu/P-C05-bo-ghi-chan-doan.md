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

`crates/lilikan-core/src/foundation/n6_framework/` (mô-đun con `diagnostics`); kiểu Req/Res sinh vào `app/src/lib/types/gen/`.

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

- Sau rebase lên `5163a8e`, commit nhận phiếu là `fbd92b3`, triển khai ban đầu là `cdc25f6`, bản sửa vòng 1 là `4c90127`.
- Bất biến đã liệt kê trước khi sửa: wrapper nhận Req chuẩn và trả `accepted` kiểu boolean; một mã lượt giữ một mẫu SD-02 đã ghép và gửi lại không thay kết quả đầu; tuổi mẫu quyết định hạn giữ, phiên cũ còn mẫu tham chiếu được giữ.
- C05-2: ca `tsc --ignoreConfig --noEmit --strict --skipLibCheck --module esnext --moduleResolution bundler <probe.ts>` đọc `(await cfgDiagMark(req)).accepted` đỏ với TS2571 trước sửa, xanh sau khi đổi tên Req/Res và chạy `python3 tools/gen_ts.py`.
- C05-3, C05-4: `cargo test -q -p lilikan-core foundation::n6_framework::diagnostics` đỏ hai ca `resume_persists_the_complete_observation_once` (thiếu trường) và `keeps_fresh_sample_when_its_run_is_old` (mất mẫu còn hạn). Cả hai xanh sau sửa. SD-02 v2 dùng `recorded_utc_ms` cho lúc yêu cầu, `value_ms` cho thời lượng tới lúc sửa được, `value_num` cho thời lượng tới việc có ích đầu, và `result_code` ghép mã đường mở và kết quả theo danh mục. Thời lượng thiếu giữ NULL.
- Q1–Q6 đã chốt theo 17 §6.4. P-A10 tách kho theo máy khỏi N1. P-B05 nối adapter, cấp mốc đơn điệu lúc khởi động, ghép tín hiệu SD-02 trong bộ nhớ và xử lý nhóm trở lại sau ngủ. SD-09 thuộc phiếu đo sau. Ba mốc HP-01 và `ready_ms` giữ theo DDL v0. Tùy chọn có hiệu lực với yêu cầu mới, `accepted` chỉ có nghĩa yêu cầu đó đã vào hàng đợi. Khi SQLite hết chỗ, bộ ghi ngừng nhận trong phiên và dọn lô hết hạn trên luồng nền.
- Kiểm cục bộ đạt `cargo fmt --check`, Clippy riêng lõi, `cargo test -q -p lilikan-core --locked` (58 ca), `kiem_tra.py` (1859), `kiem_hop_dong.py` (211), mọi `tools/check_*.py`, `pnpm run check`, `pnpm run lint`, `pnpm run format:check`. Clippy và test toàn workspace đã chạy, dừng khi build Tauri vì thiếu `glib-2.0.pc`.
- [CI của commit trước khi sửa `001a6d7`](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47476993307) đạt 5/5 trên Linux và Windows. Ca app mở, viết và lưu khi tệp hỏng còn phụ thuộc P-A10/P-B05.
- Miền áp dụng MHT-01, MHT-02, MHT-03 và MHT-04. Phiếu kế liên quan là P-A10 và P-B05. Hạn mức phiên chưa có số đo.

### Câu hỏi cho chủ dự án

- **P-C05 — độ lệch múi giờ.** MHT-04 yêu cầu mốc lịch kèm độ lệch múi giờ. DDL v0 hiện chưa có cột cho độ lệch của mốc khởi động, lúc báo mốc hoặc thời điểm yêu cầu SD-02. Bản sửa giữ UTC mili giây và thời lượng đơn điệu. Xin chốt phiếu đổi DDL để lưu độ lệch riêng.
- **P-C05 — việc đưa sang TL.** Dùng chung đường mở và helper bộ thử với N1, cùng Việt hóa tiêu đề ts-rs ở nguồn sinh, theo hướng phiếu TL của người duyệt.
