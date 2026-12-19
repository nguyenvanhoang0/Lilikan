# P-M17 · Ý tưởng: vòng đời, lượt dùng có trạng thái riêng, đặt theo Quyển, Dùng chung và sao chép

- **Tạo lúc** 2026-12-17 20:20 (UTC+07:00)
- **Ảnh hưởng đến** phiếu duyệt thẻ (P-M26, dự kiến), lệnh Tauri Ý tưởng (P-B41, dự kiến).
- **Bản sửa của** Không có. Bước 7A §2 của [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md), danh sách đợt 3 ngày 17/12. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`.

- **Làn** D · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** Codex (nguyenvanhoang0)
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
- [P-A32](P-A32-diem-noi-vong-doi-quyen.md) → điểm nối vòng đời Quyển do N2 gọi trong giao dịch xóa, Lưu trữ và hoàn tác xóa.
- **Cổng cho tác giả (TL 18/12, #396 và #398):** P-B41 chờ [P-M32](P-M32-codec-y-tuong-trong-goi.md) cho mọi thao tác tạo dữ liệu Ý tưởng, kể cả tạo, sao chép và đặt theo Quyển. Luồng Dùng chung còn chờ [P-A37](P-A37-dau-nguon-va-tham-chieu-dung-chung-qua-goi.md) theo #354.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` và migration mới `docs/phat-trien/sqlite/workspace/m01_idea/0002_<mô-tả>.sql` kèm bản nhúng theo `docs/phat-trien/sqlite/README.md`. Không sửa 0001. Chủ dự án cho phép sửa đúng câu INSERT mẫu và đăng ký điểm nối của M1 trong lệnh Quyển hiện có ở `src-tauri/src/library.rs`, kèm ca kiểm qua IPC.

## Quyết định TL 17/12 (chủ dự án đồng ý)

DDL 0001 lệch 09 M1 §3 ở hai chỗ; migration 0002 sửa:

- **Vòng đời:** thêm cột `ideas.lifecycle_code TEXT NOT NULL DEFAULT 'new'`, mã ở `[m01.idea] lifecycle_code` của `danh_muc_ma.toml` (`new`, `keep`, `later`); **không** `CHECK IN` (tập còn có thể tăng), ca dùng kiểm theo danh mục. Lưu trữ vẫn qua `objects`.
- **Lượt dùng (sửa 18/12, TL):** bỏ `CHECK (use_code IN ('planned', 'used'))` bằng cách **đổi cột** như P-M03, không dựng lại bảng: `idea_use_milestones.use_id REFERENCES idea_uses` làm cách dựng lại báo `FOREIGN KEY constraint failed` lúc COMMIT kể cả với `defer_foreign_keys` (P-M03 mục «TL đã chạy thử cả hai cách»; lượt kiểm 21:30 17/12 chạy lại trên SQLite 3.45). Các bước trong một giao dịch: `ALTER TABLE idea_uses ADD COLUMN use_code_new TEXT NOT NULL DEFAULT 'reference'`, `UPDATE idea_uses SET use_code_new = use_code`, `ALTER TABLE idea_uses DROP COLUMN use_code`, `ALTER TABLE idea_uses RENAME COLUMN use_code_new TO use_code`. `use_code` không nằm trong chỉ mục nào nên chỉ mục giữ nguyên. Mã ở `[m01.idea] use_code` (`reference`, `planned`, `used`), ca dùng kiểm theo danh mục. Hệ quả như P-M03: cột `use_code` dời xuống cuối bảng; `DEFAULT` còn trong lược đồ nên ca dùng luôn truyền `use_code`. Cột mới khác nếu cần thì thêm bằng `ADD COLUMN` trong cùng migration.
- `ideas.status_code` giữ nguyên, không ghi ở phiếu này; trạng thái dùng tổng đọc dẫn xuất từ `idea_uses` (09 M1 §3 «Trạng thái sử dụng theo nhánh»).

## Hợp đồng

- **Vòng đời:** đổi Mới → Giữ hoặc Để sau và ngược lại; ý Lưu trữ không đổi được (`conflict.state`).
- **Lượt dùng:** gắn ý vào đích (`objects` có thật: bản thảo, Chương, cảnh) với `use_code = reference` mặc định; đổi trạng thái lượt; gỡ lượt (giữ lịch sử theo 09 M1 §3, cách giữ ghi ở Bàn giao); đích Lưu trữ hoặc mất vẫn đọc được lượt kèm tình trạng đích. Neo (`anchor_id`) để trống ở phiếu này.
- **Đặt theo Quyển:** `idea_placements` cho ý của Truyện, Quyển cùng Truyện (17 dòng 76–82). Khác Truyện trả `input.invalid`. Xóa hoặc Lưu trữ Quyển dời ý về Truyện trong giao dịch Quyển. Hoàn tác xóa chỉ trả lại vị trí của các ý chưa dời tiếp.
- **Dùng chung:** ý ở Thư viện dùng trong Truyện bằng tham chiếu của P-A34. Danh sách Ý tưởng của Truyện hiện cùng ID kèm nguồn «Dùng chung». Theo TL 18/12 trên #396, khi gắn ý Thư viện vào đích của Truyện, tạo tham chiếu còn thiếu trong cùng giao dịch với lượt dùng.
- **Sao chép:** chép ý (tiêu đề, nội dung Doc, tag) sang phạm vi khác thành ID mới, ghi dấu nguồn `copy` qua P-A34; lượt dùng cũ giữ đích cũ.
- **Tóm tắt dùng:** theo ý: số nơi Đã dùng, Dự định dùng, Tham khảo.
- Ghi kiểm `idea.review` cho vòng đời, `idea.quick` cho lượt dùng, đặt chỗ, sao chép.

## Miền hỗ trợ

Chỉ các mã MHT. **Ngoài miền:** neo đoạn của lượt dùng (sau P-A33), nhánh phụ, đưa ý vào Wiki (P-M26 và sau).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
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
- [x] Gắn ý Thư viện lần đầu vào bản thảo thuộc Truyện tạo đúng một tham chiếu Dùng chung. Lỗi ghi lượt dùng quay lui cả tham chiếu.
- [x] Xóa Quyển có ý dời ý về Truyện. Hoàn tác xóa giữ vị trí mới của ý đã dời tiếp. Lưu trữ Quyển có ý cũng dời ý về Truyện, có hoặc không có Chương.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #396, CI 5/5, gộp b45341c 19/12).
  - Kết quả bộ kiểm toàn workspace và quy tắc tạm Windows xem ở PR #396.

## Không làm

Duyệt thẻ và hàng đợi (P-M26), neo đoạn, đưa vào Wiki, lệnh Tauri Ý tưởng và giao diện.

## Bàn giao

- **Đã đọc 6/6 mục bước sửa góp ý + 5/5 mục phiếu**, thêm 1/1 mục Rust. Đọc thêm P-A32 phần Hợp đồng và Bảng ca, đặc tả 02/12 §§3.1–3.2, quy tắc codec ở #398 và các điểm gọi N1/N2/M4/Tauri cần để nối giao dịch Quyển, hoàn tác và tham chiếu.
- **Đã xong.** 0002 giữ lượt và mốc cũ. Gỡ lượt giữ giờ gỡ và dấu từng Đã dùng. Gắn ý Thư viện lấy tham chiếu Dùng chung qua N2 trong cùng giao dịch. M1 đăng ký điểm nối Quyển để dời vị trí, hoàn tác theo lịch sử P-A32 và giữ ID, Doc, tag. Chủ dự án cho phép sửa câu INSERT mẫu và đăng ký điểm nối trong lệnh Quyển hiện có.
- **Kiểm.** 26/26 ca M1 đạt, gồm 10/10 ca P-M17. Fmt, DDL (2.319), hợp đồng (225), `tools/check_*.py` và app đạt. Cloud thiếu GLib cho bộ kiểm Tauri. Ba ca mới chạy đỏ trên `ba12315` với `cargo test --locked -p lilikan-core --lib modules::m01_idea::tests::m17`. Lượt gắn trả `input.invalid` trước khi chạm điểm lỗi ghi lượt. Xóa và Lưu trữ trả `db.integrity` vì khóa ngoại.
- **Tự kiểm.** Đã đọc quyết định TL và báo cáo vòng 1 trên #396. Ca đỏ chạm đúng đường gắn và giao dịch Quyển. Bản sửa nằm ở ca dùng gắn và điểm nối vòng đời dùng chung của N2. Các hành vi đã chốt thuộc lõi có ca kiểm. Cổng cho tác giả ghi tại Điểm nối.
- **Còn mở.** P-B41 chờ P-M32. Dùng chung còn chờ P-A37. CI Windows theo quyết định TL và quy tắc tạm P-B52, xem log ở PR.
- **Tiêu hao.** 2 phiên. Không có số đo % hạn mức 5 giờ hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Khi tag đích trùng tên chuẩn hóa nhưng khác cách viết hoặc màu, bản sao dùng tag đích. Có cần giữ thuộc tính của tag nguồn?
- Khi gỡ tham chiếu Dùng chung mà Truyện còn lịch sử lượt dùng, quy tắc đưa bản gốc vào gói thuộc P-M32/P-A37 nên xử lý thế nào?
