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

- **Commit thực hiện** `f499699` cho lõi N4 và kiểu ts-rs, `ca0c8be` sinh cầu nối TypeScript. Commit sửa sau duyệt lại `0c3ef90`, trên nền `main` tại `7a2457e`.
- **Kiểm Rust** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` đều đạt. Toàn workspace đạt 272 ca, gồm hai ca hồi quy của lượt duyệt lại.
- **Kiểm đặc tả** `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.866 mục. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 mục.
- **Kiểm công cụ** Mọi `tools/check_*.py` đạt, gồm 147 mục ranh giới và kiểm TypeScript sinh. `git diff --check` đạt.
- **Kiểm app** `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đều đạt.
- **Miền áp dụng** MHT-01/03/04 cho số, lỗi và thời điểm. MHT-02/05 qua kho SQLite và hàng ghi dùng chung. MHT-06 cho gửi lại trước mutation khác cùng đích. Nguồn là revision của cùng Doc và ngữ cảnh.
- **Phiếu kế** [P-A08](P-A08-don-lich-su-va-so-sanh.md), phụ thuộc P-A05 và P-A09.
- **Hạn mức** Chưa có số liệu của phiên.

### Quyết định của chủ dự án

- **A05-Q1.** Khôi phục đổi nội dung phát `doc.saved`. Lượt cùng byte chỉ ghi mốc lịch sử. Phát `version.created` đã giao P-A08.
- **A05-Q2.** Giữ bản chính hiện tại khi bật lại mà chưa từng ghi nội dung. Khi ghi, N4 đọc `ver.main_auto` hiệu lực qua N6 trong cùng giao dịch. N6 thêm điểm đọc nội bộ trên kết nối của bên gọi theo quyết định duyệt lại. Kho cũ chưa có phạm vi Thư viện dùng mặc định của danh mục.
- **A05-Q3.** P-A08 giữ revision mới nhất có `is_content_write = 1` của mỗi Doc và nhánh khi dọn.
- **A05-B1 và điểm nối N3.** P-A08 nhận việc chuyển điểm Viết tiếp khi đổi bản chính, cùng quyền sửa khung và `docs.updated_utc_ms` khi khôi phục. Màn Lịch sử thuộc đợt sau.
- **Số phiên bản.** Số theo nhánh thuộc phiếu Nhánh. P-A05 dùng khóa số phiên bản theo Doc của DDL v0.
- **Chỉ mục bản chính.** Bên nhận `doc.main_changed` thuộc [P-C08](P-C08-tim-theo-ban-chinh.md).
- **Dọn mã.** Bốn mục Nên sửa ban đầu thuộc TL theo quyết định #65, gồm helper đọc ID, kiểu loại lưu, ca `expected_rev` cũ của hai lệnh và chú thích API nội bộ.

[Quyết định sau duyệt lần đầu](https://github.com/nguyenvanhoang0/Lilikan/pull/64#issuecomment-7460174743) · [Quyết định sau duyệt lại](https://github.com/nguyenvanhoang0/Lilikan/pull/64#issuecomment-7468860826)

### Bất biến khi sửa sau duyệt lại vòng 1

- **A05-B2.** Khôi phục hợp lệ ghi một revision mới vào tip và đầu làm việc của phiên bản đang dùng, giữ mốc nguồn và lịch sử. Gửi lại trong MHT-06 trả mốc đã ghi.
- **A05-B2.** Phiên bản đích phải hiện diện và hoạt động. Phiên bản đã Lưu trữ trả `notfound.archived` và giữ nguyên đầu, tip, số revision và sự kiện. Đích thiếu trả `notfound.object`.
- **A05-Q1.** Khôi phục đổi nội dung phát `doc.saved`. Khôi phục cùng byte ghi mốc lịch sử mà không tính là lần ghi nội dung.
- **A05-Q2.** Khi ghi nội dung, chỉ đổi bản chính tự động nếu chế độ trên Doc và `ver.main_auto` hiệu lực cùng bật. Đọc cấu hình trong giao dịch ghi mốc. Lựa chọn bản chính tay tiếp tục giữ bản đã chọn.

### Kiểm trước và sau bản sửa

Trên mã trước sửa `1f52969` cùng hai ca mới, `cargo test -q -p lilikan-core review_a05` đỏ 2/2 (mã thoát 101).

- `review_a05_b2_refuses_to_restore_into_an_archived_version` thấy `ver_restore` trả `Ok` và sinh revision ở phiên bản đã Lưu trữ.
- `review_a05_reads_effective_main_auto_in_the_save_transaction` thấy bản chính đổi sang v2 dù trong cùng giao dịch đã đặt `ver.main_auto=false` cho Truyện.

Sau sửa tại `0c3ef90`, cả hai ca đạt qua `cargo test -q`. Ca A05-B2 so lại đầu, tip, số revision và sự kiện. Ca A05-Q2 kiểm cấu hình tắt, bật lại và lựa chọn bản chính tay.
