# P-M18 · Wiki: tạo hồ sơ, tên và bí danh, nhãn loại, Lưu trữ và tìm qua bí danh

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** phiếu hợp đồng đọc Wiki v1 thật (P-M19, dự kiến), phiếu Wiki theo phạm vi (P-M27, dự kiến), lệnh Tauri Wiki (P-B42, dự kiến).
- **Bản sửa của** Không có. Phần còn lại của bước 7B §1 sau [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md), [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md); danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md) (đã xong); **Mở khóa** P-M19, P-M27, P-B42 (dự kiến)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M18`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 709–738 | 709–738 | 796 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 765–770 | 765–770 | 137 |
| 3 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 28–72 | 28–72 | 234 |
| 4 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 131–140 | 131–140 | 40 |
| 5 | `crates/lilikan-core/src/foundation/n5_search/projectors.rs` | dòng 20–75 | 20–75 | 341 |

Ngoài bảng: `modules/m02_wiki/mod.rs` và `lifecycle.rs` (kiểu mô-đun, `resolve_profile` cho hồ sơ đã gộp), `foundation/n1_vault/object_registry.rs`, `archive.rs`, `core_events.rs`.

## Mục tiêu

Tác giả tạo hồ sơ ngay khi Truyện chưa có Chương hay Timeline, đặt tên chính và bí danh, gắn nhãn loại, đổi tên, Lưu trữ rồi khôi phục, và tìm hồ sơ qua tên hoặc bí danh không dấu. Kiểm bằng: tạo «Ông Bảy» với bí danh «Bảy Chậu», đổi tên thành «Lê Văn Bảy», tìm «bay chau» ra đúng hồ sơ cũ cùng `profile_id`.

## Điểm nối

- `P-M02` → kiểm phạm vi và tính năng bằng `require_scope`, `available_wiki_features` ở `m02_wiki/mod.rs`; bộ thử ở `m02_wiki/tests.rs`.
- `P-M12` → `resolve_profile` ở `m02_wiki/lifecycle.rs`: hồ sơ đã gộp trả đích; ca dùng sửa hồ sơ nhận ID đã gộp thì sửa trên đích.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (tệp mới `profile.rs`, `search.rs` và bộ thử). Không sửa phần nền, DDL, migration, lệnh Tauri; không đăng ký bộ chiếu vào ứng dụng (P-B42).

## Hợp đồng

- **Tạo hồ sơ:** `objects` kind `wiki_profile` với `owner_scope_id` là Truyện hoặc Thư viện, hàng `wiki_profiles` (`title` = tên chính), một hàng `wiki_names` `name_role = primary` cùng ngôn ngữ của Truyện. Không tạo Doc thân ở phiếu này (`body_doc_id` NULL). Nhãn loại tùy chọn, mã theo `[wiki_type]` hoặc nhãn tự đặt đã có ở `wiki_type_catalog` của phạm vi.
- **Đổi tên:** đổi `wiki_profiles.title` và hàng `primary`; tên cũ thành hàng `alias` (17 §6.9: tên cũ thành bí danh). `profile_id` không đổi.
- **Bí danh:** thêm, sửa, gỡ hàng `alias`; trùng chuỗi đã có trên cùng hồ sơ (so sau bỏ dấu và hoa thường bằng bộ bỏ dấu v1 của N5) thì không thêm lần hai.
- **Tên trùng:** tìm theo tên trả mọi ứng viên, không chọn hộ.
- **Lưu trữ và khôi phục** qua `archive.rs`; Lưu trữ giữ tên, bí danh, mục, giá trị.
- **Tìm:** bộ chiếu của mô-đun (`source_part = "m02_wiki"`, `source_kind = "wiki_profile"`) chiếu tên chính và bí danh; một hồ sơ một kết quả.
- **Sự kiện:** dùng mã đã có `wiki.profile_changed` (sự kiện của hợp đồng đọc Wiki ở `danh_muc_ma.toml`; payload theo `docs/phat-trien/hop-dong/doc/wiki.v1.toml`) khi tạo, đổi tên, thêm hoặc gỡ bí danh, đổi nhãn loại, Lưu trữ và khôi phục; bộ chiếu tìm kiếm nghe mã này.
- Ghi kiểm `wiki.prof` bật ở phạm vi; tắt thì `conflict.state`, đọc vẫn chạy.
- Dấu Dùng chung (P-M15) chưa băm `wiki_names` (quyết định TL 17/12): không đổi ở phiếu này.

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: vài nghìn hồ sơ mỗi kho, mỗi hồ sơ vài chục bí danh. **Ngoài miền:** tham chiếu và sao chép hồ sơ giữa Truyện và Thư viện (P-M27), tên đa ngôn ngữ `translated` (P-M30), Doc thân hồ sơ và soạn trong Soạn thảo (A15, phiếu giao diện).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Tạo, đổi tên, bí danh, nhãn loại
- [x] Lưu trữ và khôi phục
- [x] Bộ chiếu tìm kiếm
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Tạo hồ sơ ở Truyện chưa có Chương, chưa có Timeline: thành công, có hàng `primary`.
- [x] Đổi «Ông Bảy» thành «Lê Văn Bảy»: cùng `profile_id`, «Ông Bảy» thành bí danh.
- [x] Tìm «bay chau» và «le van bay» ra cùng một hồ sơ, mỗi lần một kết quả.
- [x] Hai hồ sơ cùng tên «Alex»: tìm «alex» trả 2 ứng viên.
- [x] Thêm bí danh «Bảy Chậu» rồi «bảy chậu»: một hàng.
- [x] Lưu trữ rồi khôi phục: tên, bí danh, nhãn, giá trị trường giữ nguyên.
- [x] Sửa hồ sơ đã gộp (P-M12) bằng ID cũ: thay đổi ghi vào hồ sơ đích.
- [x] `wiki.prof` tắt: ghi bị từ chối, đọc vẫn được; bật lại dữ liệu giữ nguyên.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hợp đồng đọc `wiki.v1` thật (P-M19); phạm vi, tham chiếu, sao chép (P-M27); gợi ý tên, neo tự động (17 §6.9, đợt sau); lệnh Tauri, giao diện.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 5/5 mục phiếu. Tra đặc tả 02/12 §4 và mục Không làm của P-M12 để xác định phần chiếu tên sau gộp. Đọc N5 `query.rs`, `analyzer.rs`, `projectors.rs` và DDL Index để kiểm cách FTS5 tách từ và trả kết quả. Tra DDL Wiki và `lifecycle.rs` để dùng lại chuỗi chuyển hướng và cập nhật hai phía khi hoàn tác.
- **Đã xong** Tạo, đổi tên, sửa bí danh và nhãn, Lưu trữ/khôi phục. Đổi tên giữ cách viết cũ kể cả khi khóa bỏ dấu bằng nhau. Mỗi kết quả là một hồ sơ, cụm từ khớp trong một tên. Bộ chiếu dùng U+3164 làm từ đệm giữa tên trong chỉ mục Việt/Latin (MHT-12). Tên nguồn gộp được chiếu vào đích, hoàn tác trả về ID nguồn. Sửa bí danh thành tên đã có trả `conflict.state` và giữ hai tên cùng liên kết. Gỡ bí danh giữ liên kết tới hồ sơ và đặt `name_id` rỗng.
- **Kiểm** `cargo test -p lilikan-core modules::m02_wiki::tests::profile::` đỏ đúng B1–B3 trước khi sửa, sau sửa 14 ca xanh, gồm Thư viện NFC/NFD, từng lượt Lưu trữ/khôi phục và chuỗi gộp/hoàn tác. Bộ Rust, SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt. Kết quả CI hiện trên PR #320.
- **Đã gộp** PR #320 (`941faf5`), lethihaha Đạt vòng 2 trên `c9d672d`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/49976530659). Câu hỏi bí danh của hồ sơ nguồn khi gộp chờ chủ dự án.
- **Còn mở** P-M19 cung cấp hợp đồng đọc thật, P-M27 xử lý phạm vi liên truyện, P-B42 đăng ký bộ chiếu và nối lệnh. Dấu tên lịch sử thuộc phiếu neo.
- **Tiêu hao** 2 phiên. Môi trường thiếu số đo hạn mức 5 giờ trước/sau và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Bộ chiếu hiện lập chỉ mục ở ngữ cảnh gốc. Khi P-B42 đăng ký, có cần lập chỉ mục Wiki ở các nhánh của truyện không?
