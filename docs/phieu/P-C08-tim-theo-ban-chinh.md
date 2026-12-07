# P-C08 · Tìm kiếm theo bản chính sau khi đổi bản chính

- **Làn** C · **Bước** S3 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A05](P-A05-phien-ban-va-lich-su.md), [P-C04](P-C04-tim-kiem-co-ban.md) · **Mở khóa** —

## Mục tiêu

Sau khi tác giả đổi bản chính của một Doc, tìm kiếm trả nội dung của tip bản chính mới. Hiện N5 (P-C04, đã gộp) bỏ qua sự kiện `doc.main_changed`: đổi sang v1 thì tìm chữ của v2 vẫn ra, chữ của v1 không ra ([duyệt lại PR #64](https://github.com/nguyenvanhoang0/Lilikan/pull/64), mục 4). Lỗi ở mã đã gộp nên mở phiếu mới theo [duyet-pr.md](../quy-trinh/duyet-pr.md) §7.

## Đọc

- [Xử lý duyệt đợt 4](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md) mục 5
- [17 §6.2](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) (tính ngoài giao dịch ghi; con trỏ bên nhận)
- [A13 · Phiên bản và luồng mở](../thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md) phần tìm kiếm đọc bản chính
- `crates/lilikan-core/src/foundation/n5_search/index.rs` (bên nhận sự kiện)

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/`

## Hợp đồng

Không đổi lệnh.

## Dữ liệu

Bên nhận N5 xử lý `doc.main_changed`: lập lại chỉ mục của Doc theo tip bản chính mới, cùng quy tắc với `doc.saved`. Không ghi bảng ngoài N5.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; đổi bản chính qua `ver_set_main`, bản chính tự động khi lưu (`main_auto`).
- Ngoài miền: như P-C04.

## Tiến độ

- [x] Xử lý `doc.main_changed` ở bên nhận N5
- [x] Ca thử ghép N4 và N5 (đã viết, chưa chạy)

## Nghiệm thu

- [x] Lưu "hải đăng" ở v1, tạo v2 và lưu "mưa ngâu", đặt v1 làm bản chính: tìm "hải đăng" ra Doc, tìm "mưa ngâu" không ra
- [x] Đổi lại v2: kết quả đảo theo
- [x] Lỗi ghi Index giữ nguyên con trỏ và thử lại được, như P-C04
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi xếp hạng, không đổi bộ bỏ dấu.

## Bàn giao

- Rebase lên `main` tại `0f7c014`. Giải xung đột bảng phiếu bằng cách giữ dòng P-C09 từ `main` và trạng thái nhận P-C08.
- Commit xử lý `ce8a10d`, commit bộ thử `1e8d857`, cả hai giữ nguyên nội dung sau rebase.
- Ca `follows_main_version_changes_and_retries_failed_index_write` xác nhận bản chính tự động khi lưu, đổi tay v2 → v1 → v2 và giữ con trỏ khi ghi Index lỗi. Chạy riêng ca này trên `0f7c014` với bộ thử P-C08 thất bại tại bước ghi Index vì N5 bỏ qua sự kiện. Ca đạt trên nhánh P-C08.
- Cục bộ đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (303 ca). Cũng đạt `python3 docs/phat-trien/sqlite/kiem_tra.py`, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` và cả hai `tools/check_*.py`. Kiểu TypeScript sinh lại khớp bản đã commit.
- Trong `app/`, `pnpm run check`, `pnpm run lint`, `pnpm run format:check` đều đạt.
- [CI của PR #70 trên nhánh đã rebase ở commit `59654b5`](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47745935167) đạt 5/5 job, gồm Rust và giao diện trên Linux và Windows.
- Câu hỏi cho chủ dự án: Không có.
- Phiếu kế: —. Hạn mức đã dùng: không biết.
