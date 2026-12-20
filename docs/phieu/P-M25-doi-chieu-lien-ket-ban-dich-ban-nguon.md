# P-M25 · Đối chiếu bản dịch: liên kết phiên bản dịch với mốc nguồn và báo Cần rà

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** phiếu thuật ngữ và gói ngữ cảnh (P-M30, dự kiến), lệnh Tauri Đối chiếu (P-B45, dự kiến).
- **Bản sửa của** Không có. Bước 7F §1 của [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md), danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7F) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** không; **Mở khóa** P-M30, P-B45 (dự kiến)

## Mục lục đọc

**5 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M25`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1218–1254 | 1218–1254 | 770 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1288–1305 | 1288–1305 | 329 |
| 3 | `docs/phat-trien/sqlite/workspace/m10_tr/0001_khoi_tao.sql` | dòng 1–22 | 1–22 | 184 |
| 4 | `docs/phat-trien/sqlite/workspace/nen/0004_n4_phien_ban.sql` | dòng 1–60 | 1–60 | 369 |
| 5 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 20–33 | 20–33 | 94 |

Ngoài bảng: `foundation/n4_versions/list.rs` (`ver_list`), `create.rs` (`ver_create`), `modules/m02_wiki/mod.rs` (kiểu mô-đun và kiểm tính năng).

## Mục tiêu

Tác giả đánh dấu một phiên bản của Doc là bản dịch của một mốc nguồn (Doc, revision) hoặc của nguồn ngoài, đổi liên kết có xác nhận, và đọc trạng thái **Cần rà** khi bản nguồn đã có nội dung mới sau mốc đã dịch. Kiểm bằng ca 7F bước 1: tạo VI v1/v2 và EN v1/v2, gắn EN v2 với VI v1; đổi tên phiên bản và chuyển Chương vẫn giữ liên kết; sửa VI v1 mà không tạo v2 thì EN v2 báo Cần rà.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` (tệp mới theo ca dùng và bộ thử). Đọc `docs`, `doc_versions`, `doc_revisions`, `doc_heads` bằng SQL chỉ đọc hoặc qua ca đọc của N4. Không sửa phần nền, DDL, migration, lệnh Tauri; không đổi ngôn ngữ Doc (N3).

## Hợp đồng

- **Gắn nguồn** thêm hàng `tr_sources` cho `(translated_doc_id, translated_version_id)` và đặt `confirmed_utc_ms = now`. Nguồn nội bộ lưu `source_doc_id` và `source_revision_id`, với SQL `NULL` ở `external_source_ref`. Nguồn ngoài lưu đối tượng JSON có `label` bắt buộc kiểu chuỗi và `url` tùy chọn kiểu chuỗi. Schema của cột từ chối `url: null` và trường dư. Mỗi phiên bản dịch có tối đa một hàng `active = 1`.
- **Đổi nguồn:** đặt hàng cũ `active = 0` rồi thêm hàng mới cùng giao dịch; lịch sử giữ. Đổi nguồn là thao tác có xác nhận ở giao diện; ca dùng nhận cờ `confirmed`, thiếu thì `input.invalid`.
- **Kiểm:** Doc dịch và Doc nguồn khác nhau; Doc nguồn cùng ngôn ngữ với Doc dịch → `input.invalid`; revision không thuộc Doc nguồn → `input.invalid`; Doc hoặc phiên bản không có → `notfound.object`; Doc đã Lưu trữ → `notfound.archived` (đính chính 20/12, khớp mã).
- **Đọc** với một Doc dịch, trả nguồn hiện hành (Doc, phiên bản chứa revision, số phiên bản và tên hiện tại) cho từng phiên bản. Trạng thái là `current`, `needs_review` (revision đầu của phiên bản nguồn đó khác `source_revision_id`) hoặc `source_missing` (Doc hoặc phiên bản nguồn đang Lưu trữ, hoặc revision đã dọn). Nguồn ngoài có liên kết và `status = None`. Phiên bản chưa gắn nguồn có `source = None`.
- Liên kết theo ID: đổi tên phiên bản, dời Chương, đổi Quyển không chạm `tr_sources`.
- Kiểm `lang.pair` tại vị trí Doc dịch trong ngữ cảnh liên kết khi ghi. Nếu tắt, lượt ghi trả `module.off` với `detail = "lang.pair"` và lượt đọc vẫn chạy. Không phát sự kiện mới.

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: Việt–Anh, một nhánh chính, mỗi Doc vài chục phiên bản. **Ngoài miền:** ánh xạ cảnh và đoạn (`tr_alignment_*`), lần rà (`tr_reviews`), gói ngữ cảnh, thuật ngữ (P-M30), mở hai khung (giao diện), ngôn ngữ theo đoạn.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Gắn và đổi nguồn
- [x] Đọc trạng thái Cần rà, Thiếu bản nguồn
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] VI v1, v2 và EN v1, v2; gắn EN v2 với VI v1 tại revision r1: đọc ra nguồn VI v1, trạng thái `current`.
- [x] Sửa VI v1 (revision mới r2 trong cùng v1, không tạo v2): EN v2 thành `needs_review`.
- [x] Đổi tên VI v1 thành «Bản đầu», dời Chương sang Quyển khác: liên kết giữ nguyên, tên đọc ra là tên mới.
- [x] Đổi nguồn EN v2 sang VI v2 không có `confirmed`: `input.invalid`; có `confirmed`: một hàng `active = 1`, hàng cũ còn trong lịch sử.
- [x] Gắn nguồn cùng ngôn ngữ: `input.invalid`.
- [x] Lưu trữ Doc nguồn: EN v2 `source_missing`, bản dịch vẫn mở được.
- [x] JSON lưu trong SQLite đạt schema đã đăng ký cho dạng chỉ có `label` và dạng có thêm `url`. Schema từ chối thiếu nhãn, `url: null` và trường dư. Nguồn nội bộ lưu SQL `NULL`.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Ánh xạ cảnh, lần rà, thuật ngữ, gói ngữ cảnh (P-M30); đổi ngôn ngữ Doc; mở hai khung; lệnh Tauri, giao diện.

## Bàn giao

- **Đã đọc 5/5 mục bước tiếp tục** và dùng lại 5/5 mục phiếu đã đọc ở lượt trước. Đã đối chiếu quyết định của TL và đăng ký cột trên `main`. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/318#issuecomment-7798859325)
- **Đã xong** Kiểm `lang.pair` tại vị trí Doc dịch trong giao dịch ghi. Giữ liên kết khi phiên bản nguồn đang Lưu trữ và so lại đầu phiên bản khi Khôi phục. Nguồn ngoài có liên kết và `status = None`. B3 dùng schema đã vào `main` qua #326. Bộ thử đọc giá trị thật từ SQLite và tra schema theo `cot_json.toml`. [PR TL #326](https://github.com/nguyenvanhoang0/Lilikan/pull/326)
- **Kiểm** Ca lưu nguồn ngoài đỏ với `$defs/doi_tuong` vì thiếu `id`. Bộ thử kiểm nhãn đơn, nhãn kèm URL, các dạng JSON sai và SQL `NULL` cho mốc nội bộ. Đạt 15/15 ca M10 trên nhánh đã rebase. Bộ kiểm Rust toàn kho đạt 950 ca, có 3 ca được đánh dấu bỏ qua. Định dạng, Clippy, kiểm SQLite/hợp đồng, mọi `tools/check_*.py` và ba lệnh `pnpm` đều đạt. Kiểu TypeScript sinh ra khớp.
- **Đã gộp** PR #318 (`d07b85c`), lethihaha Đạt vòng 2 trên `22d395f`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50017756017).
- **Còn mở** P-M30 và P-B45 nối tiếp. [PR #318](https://github.com/nguyenvanhoang0/Lilikan/pull/318)
- **Tiêu hao** 4 phiên. Môi trường không cung cấp số đo % hạn mức 5 giờ hoặc ngữ cảnh cao nhất.
