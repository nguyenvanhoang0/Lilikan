# P-A08 · Dọn lịch sử tự động theo tham số và so sánh hai mốc

- **Làn** A · **Bước** S2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A05](P-A05-phien-ban-va-lich-su.md), [P-A09](P-A09-mo-kho-va-viet-tiep.md) · **Mở khóa** —

## Mục tiêu

Việc dọn mốc kỹ thuật theo `tham_so [lich_su]` giữ mốc được bảo vệ, và `ver_compare` trả khác biệt theo đoạn giữa hai mốc.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.3
- `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` mục `[lich_su]`
- `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql`
- `docs/phat-trien/sqlite/json/noi_dung.schema.json` (đơn vị đoạn)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/`

## Hợp đồng

`ver_compare` theo `lenh_nen_v0.toml`. Dọn lịch sử là hàm lõi gọi được từ việc nền (P-A06), không phải lệnh Tauri.

## Dữ liệu

Giữ theo `tham_so [lich_su]`: `moc_ky_thuat_so_luong` trong `moc_ky_thuat_cua_so`, một phiên mỗi ngày đến `moc_phien_hang_ngay`, một phiên mỗi tuần đến `moc_phien_hang_tuan_den`, tổng không quá `ngan_sach_tu_dong`. Đọc giá trị từ tệp tham số, không chép số vào mã. Blob không còn ai trỏ tới mới được xóa.

## Tiến độ

- [x] Chọn mốc giữ theo từng tầng
- [x] Ngân sách byte và xóa blob mồ côi
- [x] `ver_compare` theo đoạn
- [x] Thêm 06/12 (duyệt P-A05, [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 4): `ver_create` phát `version.created`; khôi phục đổi nội dung phát `doc.saved`
- [x] Thêm 06/12: dọn không xóa revision mới nhất có `is_content_write = 1` của mỗi Doc và nhánh
- [x] Thêm 06/12: khôi phục gọi ca dùng của N3 trong cùng giao dịch để cập nhật quyền sửa khung và `docs.updated_utc_ms`
- [x] Thêm 07/12 (A05-B1): `ver_set_main` gọi ca dùng điểm Viết tiếp của N3 (P-A09) trong cùng giao dịch: điểm của Doc chuyển sang tip bản được chọn, điểm không gian cập nhật nếu đang trỏ đúng Doc và nhánh (09 "Mở tài liệu và Viết tiếp", 17 §5.1). Kiểm cả hai phạm vi qua `ed_resume_get`

## Nghiệm thu

- [x] Dọn không xóa mốc ghim, tip của phiên bản, mốc là căn cứ neo
- [x] Bộ thử dựng lịch sử 200 ngày giả lập: số mốc còn lại đúng từng tầng
- [x] Vượt ngân sách: xóa mốc tự động cũ nhất trước, không đụng mốc bảo vệ
- [x] So sánh hai mốc trả đoạn thêm, bỏ, sửa; hai mốc giống nhau trả rỗng
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện Phiên bản; không lên lịch việc nền (chỉ đưa hàm).

## Bàn giao

- Commit triển khai `ee20deb` trên nhánh `lam/P-A08-don-lich-su-va-so-sanh`.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` (304 ca trên Linux).
- Đạt `python3 docs/phat-trien/sqlite/kiem_tra.py` (1.866 kiểm), `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 kiểm) và mọi `tools/check_*.py` (`check_boundaries.py`, `check_generated_ts.py`).
- Đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` trong `app/`.
- Phạm vi bổ sung đã được chủ dự án đồng ý: hai tệp N3 cho giao dịch khôi phục và cập nhật điểm Viết tiếp.
- Mã miền hỗ trợ áp dụng gồm MHT-01, MHT-02, MHT-03, MHT-04, MHT-05 và MHT-06.
- Phiếu kế: — (mục Mở khóa của P-A08).
- Hạn mức đã dùng: chưa có số đo.

### Bất biến khi sửa sau duyệt vòng 1

Ghi trước khi sửa trên `7fb6156`, sau rebase lên `513e5c6`. [Duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/71#pullrequestreview-6215206406)

- **A08-B1.** Hai phạm vi Viết tiếp cùng trả tip vừa được chọn. Mở Doc trả nội dung và vị trí trên đúng tip đó, và lần lưu kế tiếp kiểm `expected_rev` trên cùng mốc. Điểm không gian khác Doc hoặc nhánh giữ nguyên đích.
- **A08-B2.** Chốt phiên đã có ghi bền giữ đúng revision cuối theo tầng ngày, kể cả khi byte lượt chốt bằng lần tự lưu trước. Gửi lại lượt chốt dùng cùng checkpoint, revision và blob; chỉ lần đổi nội dung mới phát `doc.saved`.
- **A08-B3.** Gửi lại khôi phục trong MHT-06 vẫn trả đúng revision sau khi dọn. Lượt gửi lại giữ quyền sửa mới và số sự kiện, và yêu cầu xung đột vẫn bị từ chối.
- **A08-B4.** So sánh khớp ID có ở cả hai phía trước, rồi khớp theo vị trí khi một phía thiếu ID. Cấp ID và sửa một đoạn mẫu cũ được tính là một đoạn sửa.

### Câu hỏi cho chủ dự án

- Phiên đại diện: tạm chọn phiên mới nhất theo UTC cho từng ngữ cảnh/Doc/phiên bản, tuần bắt đầu thứ Hai. DDL chưa có ID phiên, nên ghép mốc đầu với mốc cuối kế tiếp cùng đích, và xem lần lưu `session_end` không có checkpoint là một mốc cuối. Có cần quy tắc lịch hoặc ID phiên khác không?
- `ver_compare`: danh mục mới định tên query. Lõi trả `added`, `removed`, `changed` gồm các nút đoạn; khớp theo ID, dùng thứ tự cho đoạn cũ thiếu ID. Có cần trả riêng thay đổi thứ tự đoạn hoặc chốt DTO khi nối adapter Tauri không?
- A05-B1: `ed_resume_get` trả tip đã chọn, còn `ed_doc_open` mở đầu làm việc theo hành vi hiện hành. Khi nối luồng sử dụng điểm Viết tiếp, ở bước nào cần chuyển đầu làm việc sang tip đã chọn để lưu với đúng `expected_rev`?
- Khôi phục thu quyền sửa cũ khi tạo revision thành công, kể cả cùng byte. `docs.updated_utc_ms` và `doc.saved` chỉ đổi khi nội dung khác. Khung đang mở nên tự xin lại quyền hay yêu cầu tác giả xác nhận?
