# P-A05 · Phiên bản, bản chính và khôi phục mốc

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A04](P-A04-vong-ghi-ban-van.md) · **Mở khóa** [P-A08](P-A08-don-lich-su-va-so-sanh.md)

## Mục tiêu

Ca dùng N4 cho `ver_list`, `ver_create`, `ver_set_main`, `ver_restore`: tạo phiên bản v2 từ bản đang có, đặt bản chính (tự động hoặc chọn), khôi phục một mốc thành bản làm việc.

## Đọc

- [09 · N4](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#nen-phien-ban)
- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.3
- `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql`
- [A13 · Phiên bản và luồng mở](../thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/`; kiểu Req/Res sinh vào `app/src/lib/types/gen/`.

## Hợp đồng

Tên lệnh theo `lenh_nen_v0.toml`; mutation có `op_id`.

## Dữ liệu

Khôi phục là ghi revision mới trỏ về nội dung mốc cũ; không xóa, không sửa revision cũ.

## Tiến độ

- [x] `ver_list`
- [x] `ver_create`
- [x] `ver_set_main` và bản chính tự động
- [x] `ver_restore`

## Nghiệm thu

- [x] Bản chính tự động theo lần ghi nội dung mới nhất khi `ver.main_auto` bật; tắt thì giữ bản đã chọn
- [x] `ver_create` tạo v2 cùng nội dung, sửa v2 không đổi v1
- [x] Khôi phục một mốc tạo revision mới, lịch sử trước đó còn nguyên
- [x] Gửi lại cùng `op_id` không tạo phiên bản thứ hai
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không dọn lịch sử, không so sánh (P-A08). Không làm nhánh, tuyến.

## Bàn giao

- **Commit thực hiện** `a96d920` cho lõi N4 và kiểu ts-rs, `70afb1d` sinh lại cầu nối TypeScript theo phạm vi bổ sung đã được duyệt.
- **Kiểm Rust** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` trên nền `bfa79bb` đều đạt. Toàn workspace đạt 260 ca, gồm 8 ca dùng N4 của phiếu.
- **Kiểm đặc tả** `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.865 ca. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 ca.
- **Kiểm công cụ** `python3 tools/check_boundaries.py` đạt 143 ca. `python3 tools/check_generated_ts.py` và `git diff --check` đạt.
- **Kiểm app** `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đều đạt.
- **Miền áp dụng** MHT-01/03/04 cho số, lỗi và thời điểm. MHT-02/05 qua kho SQLite và hàng ghi dùng chung. MHT-06 cho gửi lại trước mutation khác cùng đích. Nguồn là revision của cùng Doc và ngữ cảnh.
- **Phiếu kế** [P-A08](P-A08-don-lich-su-va-so-sanh.md) dọn lịch sử theo tham số và so sánh hai mốc.
- **Hạn mức** Chưa có số liệu của phiên.

### Câu hỏi cho chủ dự án

- **Sự kiện của phiên bản và lượt khôi phục cùng nội dung.** Hợp đồng v0 §2 yêu cầu sự kiện theo mutation. Danh mục có `doc.created` cho Doc trắng, `doc.saved` cho lần ghi nội dung và `doc.main_changed` cho đổi bản chính. N4 phát hai sự kiện sau theo thay đổi thực. Tạo phiên bản và khôi phục cùng byte có revision mới để nhận lượt. Có cần phiếu TL bổ sung mã sự kiện cho hai ca này không?
  - **Đã tra** Hợp đồng giao tiếp v0 §2, `danh_muc_ma.toml` mục `event_kind`, 09 · N4 PB‑01–03 và 17 §5.3.
- **Mặc định tự động và lần bật lại.** N4 dùng `doc_heads.main_auto` theo từng Doc, mặc định true theo DDL. Khi bật lại mà chưa có lần ghi nội dung, giữ phiên bản chính hiện tại. Có cần truyền cấu hình `ver.main_auto` theo phạm vi lúc khởi tạo đầu Doc hoặc chốt trường hợp chưa từng ghi nội dung khác đi không?
  - **Đã tra** 09 · N4 PB‑02, quyết định Q‑06, A13 §9, `danh_muc_ma.toml` mục `setting.scope` và DDL `doc_heads`.
- **Điểm nối với Soạn thảo.** Các mutation kiểm `expected_rev` trong giao dịch. Khôi phục cập nhật revision, tip và đầu N4. P‑B05 có cần API N3 riêng để nối quyền sửa của khung và cập nhật `docs.updated_utc_ms` trong cùng giao dịch khi khôi phục nội dung không?
  - **Đã tra** Hợp đồng giao tiếp v0 §2, A13 §6–7, phạm vi P‑A05 và đường ghi của P‑A04.
- **Mốc dùng để chọn lại bản chính sau dọn.** Khi bật lại chế độ tự động, N4 tra lần ghi nội dung theo `last_content_write_utc_ms` và phân biệt các mốc cùng giờ theo thứ tự ghi. P‑A08 cần giữ revision của lần ghi này khi tip đã là một mốc khôi phục cùng byte hay lưu căn cứ tương đương?
  - **Đã tra** 17 §5.3, DDL N4 và `tham_so_mac_dinh.toml` mục `lich_su`.
- **Số phiên bản khi triển khai nhánh.** A13 §9 mô tả số riêng theo Doc và nhánh, còn DDL v0 đặt `UNIQUE (doc_id, version_no)`. P-A05 lấy số kế tiếp theo khóa của DDL. Phiếu Nhánh sẽ chốt lại quan hệ giữa số phiên bản và ngữ cảnh ở đâu?
  - **Đã tra** A13 §9, `0004_n4_phien_ban.sql` và mục Không làm của P-A05.
