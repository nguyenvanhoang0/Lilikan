# P-M17 · Ý tưởng: vòng đời, lượt dùng có trạng thái riêng, đặt theo Quyển, Dùng chung và sao chép

- **Tạo lúc** 2026-12-17 20:20 (UTC+07:00)
- **Ảnh hưởng đến** phiếu duyệt thẻ (P-M26, dự kiến), lệnh Tauri Ý tưởng (P-B41, dự kiến).
- **Bản sửa của** Không có. Bước 7A §2 của [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md), danh sách đợt 3 ngày 17/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`.

- **Làn** D · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Codex (nguyenvanhoang0)
- **Cần có trước** [P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md) (đã xong), [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md); **Mở khóa** P-M26, P-B41 (dự kiến)

## Mục lục đọc

**5 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M17`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 600–640 | 600–640 | 975 |
| 2 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | toàn tệp | 1–81 | 474 |
| 3 | `docs/phat-trien/sqlite/README.md` | dòng 1–48 | 1–48 | 769 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 76–82 | 76–82 | 259 |
| 5 | `docs/phieu/P-A34-dung-chung-va-ban-sao-co-nguon.md` | Hợp đồng | 29–34 | 115 |

## Mục tiêu

Tác giả đặt vòng đời Mới / Giữ / Để sau cho ý, gắn một ý vào nhiều đích với trạng thái riêng (Tham khảo → Dự định dùng → Đã dùng), đặt ý của Truyện vào Quyển, dùng ý ở Thư viện trong nhiều Truyện bằng tham chiếu, và sao chép thành bản riêng có nguồn. Kiểm bằng: ý ở Thư viện gắn vào hai bản thảo rời, một «Đã dùng», một «Dự định dùng»; tóm tắt đọc ra «Đã dùng ở 1 nơi · Dự định dùng ở 1 nơi».

## Điểm nối

- `P-M16` (#322) → `modules/m01_idea/ideas.rs` (`create_idea`, `edit_idea`, `read_idea`, `list_ideas`), `lifecycle.rs` (Lưu trữ qua N1), `search.rs` (bộ chiếu), `tests.rs`.
- `P-A34` (#354, `10e6e15`) → `foundation/n2_library/shared_refs.rs` (`add_shared_ref`, `remove_shared_ref`, `list_shared_refs`, `list_using_scopes`), `foundation/n1_vault/provenance.rs` (`record_provenance`, `list_provenance`); gói đã chọn đối tượng được tham chiếu ở `n1_vault/package/snapshot.rs`, nạp lại ở `n2_library/rebuild_rows.rs`, `n1_vault/import/records.rs`.
- **Cổng Dùng chung (quyết định TL 18/12 trên #354):** phiếu này làm đủ ca dùng lõi cho tham chiếu Dùng chung; lối cho tác giả (lệnh Tauri P-B41, giao diện) chỉ mở khi [P-M32](P-M32-codec-y-tuong-trong-goi.md) và [P-A37](P-A37-dau-nguon-va-tham-chieu-dung-chung-qua-goi.md) đã gộp, để sao lưu không hỏng.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` và migration mới `docs/phat-trien/sqlite/workspace/m01_idea/0002_<mô-tả>.sql` kèm bản nhúng theo `docs/phat-trien/sqlite/README.md`. Không sửa 0001.

## Quyết định TL 17/12 (chủ dự án đồng ý)

DDL 0001 lệch 09 M1 §3 ở hai chỗ; migration 0002 sửa:

- **Vòng đời:** thêm cột `ideas.lifecycle_code TEXT NOT NULL DEFAULT 'new'`, mã ở `[m01.idea] lifecycle_code` của `danh_muc_ma.toml` (`new`, `keep`, `later`); **không** `CHECK IN` (tập còn có thể tăng), ca dùng kiểm theo danh mục. Lưu trữ vẫn qua `objects`.
- **Lượt dùng (sửa 18/12, TL):** bỏ `CHECK (use_code IN ('planned', 'used'))` bằng cách **đổi cột** như P-M03, không dựng lại bảng: `idea_use_milestones.use_id REFERENCES idea_uses` làm cách dựng lại báo `FOREIGN KEY constraint failed` lúc COMMIT kể cả với `defer_foreign_keys` (P-M03 mục «TL đã chạy thử cả hai cách»; lượt kiểm 21:30 17/12 chạy lại trên SQLite 3.45). Các bước trong một giao dịch: `ALTER TABLE idea_uses ADD COLUMN use_code_new TEXT NOT NULL DEFAULT 'reference'`, `UPDATE idea_uses SET use_code_new = use_code`, `ALTER TABLE idea_uses DROP COLUMN use_code`, `ALTER TABLE idea_uses RENAME COLUMN use_code_new TO use_code`. `use_code` không nằm trong chỉ mục nào nên chỉ mục giữ nguyên. Mã ở `[m01.idea] use_code` (`reference`, `planned`, `used`), ca dùng kiểm theo danh mục. Hệ quả như P-M03: cột `use_code` dời xuống cuối bảng; `DEFAULT` còn trong lược đồ nên ca dùng luôn truyền `use_code`. Cột mới khác nếu cần thì thêm bằng `ADD COLUMN` trong cùng migration.
- `ideas.status_code` giữ nguyên, không ghi ở phiếu này; trạng thái dùng tổng đọc dẫn xuất từ `idea_uses` (09 M1 §3 «Trạng thái sử dụng theo nhánh»).

## Hợp đồng

- **Vòng đời:** đổi Mới → Giữ hoặc Để sau và ngược lại; ý Lưu trữ không đổi được (`conflict.state`).
- **Lượt dùng:** gắn ý vào đích (`objects` có thật: bản thảo, Chương, cảnh) với `use_code = reference` mặc định; đổi trạng thái lượt; gỡ lượt (giữ lịch sử theo 09 M1 §3, cách giữ ghi ở Bàn giao); đích Lưu trữ hoặc mất vẫn đọc được lượt kèm tình trạng đích. Neo (`anchor_id`) để trống ở phiếu này.
- **Đặt theo Quyển:** `idea_placements` cho ý của Truyện, Quyển cùng Truyện (17 dòng 76–82); khác Truyện → `input.invalid`.
- **Dùng chung:** ý ở Thư viện dùng trong Truyện bằng tham chiếu của P-A34; danh sách Ý tưởng của Truyện hiện ý tham chiếu kèm nguồn «Dùng chung».
- **Sao chép:** chép ý (tiêu đề, nội dung Doc, tag) sang phạm vi khác thành ID mới, ghi dấu nguồn `copy` qua P-A34; lượt dùng cũ giữ đích cũ.
- **Tóm tắt dùng:** theo ý: số nơi Đã dùng, Dự định dùng, Tham khảo.
- Ghi kiểm `idea.review` cho vòng đời, `idea.quick` cho lượt dùng, đặt chỗ, sao chép.

## Miền hỗ trợ

Chỉ các mã MHT. **Ngoài miền:** neo đoạn của lượt dùng (sau P-A33), nhánh phụ, đưa ý vào Wiki (P-M26 và sau).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
  - Có hai ca đỏ khi chạy trên main. Ca gọi API mới dừng ở lỗi biên dịch.
- [x] Migration 0002 và bộ kiểm DDL
- [x] Vòng đời, lượt dùng, đặt theo Quyển
- [x] Dùng chung và sao chép
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Kho có `idea_uses` cũ (`planned`, `used`) kèm một hàng `idea_use_milestones` trỏ tới lượt đó, nâng cấp lên 0002: COMMIT thành công, hàng và khóa ngoại giữ nguyên (`pragma_foreign_key_check` rỗng); thêm lượt `reference` được.
- [x] Câu lệnh `INSERT` của ca dùng thêm lượt ghi `use_code` tường minh (đọc mã), không dựa vào `DEFAULT` của lược đồ.
- [x] Ý gắn hai bản thảo rời, một Đã dùng, một Dự định dùng: tóm tắt «Đã dùng 1 · Dự định dùng 1».
- [x] Đổi vòng đời Mới → Để sau → Giữ; mã ngoài danh mục: `input.invalid`.
- [x] Đặt ý của Truyện A vào Quyển của Truyện B: `input.invalid`.
- [x] Ý ở Thư viện tham chiếu từ Truyện A: hiện trong danh sách của A với nguồn Dùng chung, cùng ID.
- [x] Sao chép ý sang Truyện C: ID mới, tag và nội dung giống, dấu nguồn trỏ ý gốc; sửa bản sao không đổi bản gốc.
- [x] Bản thảo đích Lưu trữ: lượt dùng còn đọc được kèm tình trạng; khôi phục bản thảo thì lượt hoạt động lại.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Duyệt thẻ, hàng đợi (P-M26); neo đoạn; đưa vào Wiki; lệnh Tauri, giao diện.

## Bàn giao

- **Đã đọc 12/12 mục bước + 5/5 mục phiếu**, thêm 1/1 mục Rust. Đọc thêm `SO_HUU.toml`, danh mục, DDL nền và chữ ký ca dùng N1–N3 để đối chiếu quyền ghi, mã và khóa ngoại. Xem thân hàm tạo/đọc Ý tưởng, tag, Doc body, cấu hình và bộ chạy migration để dùng lại giao dịch và dựng kho 0001. Đọc quy trình Bàn giao, danh sách tự duyệt L2, mẫu PR và quyết định ở #354 để xác nhận cổng Dùng chung.
- **Đã xong.** Migration 0002 đổi cột tại chỗ, giữ lượt và mốc cũ. Bản sao chép cây Doc, tag và ghi dấu nguồn cùng giao dịch. Gỡ lượt giữ hàng, thời điểm gỡ và dấu từng Đã dùng. Lượt đã gỡ được đọc trong lịch sử và bỏ khỏi tóm tắt hiện hành. Chủ dự án cho phép khai rõ cột ở đúng câu INSERT mẫu. Mã và dữ liệu mẫu ở `1069e7e`, `76cabbb`.
- **Kiểm.** Rust lõi 948 ca đạt, 1 ca bỏ qua sẵn, gồm 7/7 ca P-M17. Clippy lõi và fmt đạt. Cloud thiếu GLib cho Tauri. Xem các job Rust và giao diện Linux/Windows trên PR #396. DDL 2.319/2.319, hợp đồng 225/225, các `tools/check_*.py` đạt. App đạt `check`, `lint` và `format:check`.
- **Tự kiểm.** Đã đọc quyết định trong phiếu và #354. Hai ca chạy đỏ thật trên main: CHECK cũ chặn `reference` và danh sách Truyện thiếu ý Dùng chung. Các ca gọi API mới dừng ở lỗi biên dịch trên main. Đã sửa ở migration và ca dùng sở hữu dữ liệu. Hành vi lõi đã chốt có ca nghiệm thu. Lối cho tác giả thuộc P-B41 sau P-M32/P-A37.
- **Còn mở.** Cổng P-M32/P-A37 trước khi P-B41 nối Dùng chung cho tác giả.
- **Tiêu hao.** 1 phiên. Môi trường không có số đo % hạn mức 5 giờ hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Ý Thư viện gắn mới vào đích thuộc Truyện hiện cần tham chiếu Dùng chung có sẵn. Có cần hỗ trợ gắn trực tiếp trong một lượt ở P-B41?
- Khi Truyện đích đã có tag trùng tên chuẩn hóa nhưng khác cách viết hoặc màu, bản sao dùng tag đích. Có cần giữ cả cách viết hoặc màu ở nguồn?
