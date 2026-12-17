# P-M18 · Wiki: tạo hồ sơ, tên và bí danh, nhãn loại, Lưu trữ và tìm qua bí danh

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** phiếu hợp đồng đọc Wiki v1 thật (P-M19, dự kiến), phiếu Wiki theo phạm vi (P-M27, dự kiến), lệnh Tauri Wiki (P-B42, dự kiến).
- **Bản sửa của** Không có. Phần còn lại của bước 7B §1 sau [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md), [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md); danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Nam349256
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

- **Đã đọc** 12/12 mục bước + 5/5 mục phiếu, Rust 1/1. Đọc thêm 17 §6.9 để đối chiếu đổi tên, mẫu Bàn giao và danh sách duyệt. Tra danh mục lỗi, thiết lập, hợp đồng Wiki, lược đồ sự kiện và DDL N1/N2/Wiki để nối đúng phạm vi, ngôn ngữ, khóa ngoại và sự kiện. Đọc `lifecycle.rs` của P-M12 để phân giải trong giao dịch và cập nhật khi hoàn tác gộp. Tra `archive.rs`, `core_events.rs`, `object_registry.rs` (N1), `chapter.rs` (N2), `configuration/scope.rs` (N6) và `query.rs`/`index.rs` (N5) để dùng lại vòng đời, ngôn ngữ và chỉ mục.
- **Đã xong** Tạo hồ sơ trống, đổi tên giữ ID, quản lý bí danh và nhãn, Lưu trữ/khôi phục qua N1. Ghi theo ID đã gộp đi tới đích. Sự kiện Wiki commit cùng dữ liệu. N5 trả một kết quả mỗi hồ sơ, giữ đủ ứng viên trùng tên. Mã và bộ thử ở `d066a7d`.
- **Kiểm** 10 ca đỏ trên đường cũ, 10 ca xanh trên đường mới. Bộ Rust, SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đều đạt. CI 5/5 trên commit mã. Lượt kiểm đầu nhánh hiện trên PR #320.
- **Còn mở** P-M19 cung cấp hợp đồng đọc thật, P-M27 xử lý phạm vi liên truyện, P-B42 đăng ký bộ chiếu và nối lệnh.
- **Tiêu hao** 1 phiên. Môi trường không có số đo hạn mức 5 giờ trước/sau và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- P-M18 giữ tên cũ ở lượt đổi tên hồ sơ. 17 §6.9 cho tác giả chọn khi thay văn bản. Với đổi tên chỉ khác hoa thường hoặc dấu, hiện lưu một tên chính. P-B42 có cần lựa chọn giữ tên cũ riêng cho thao tác đổi tên hồ sơ không?
- Hiện chiếu vào ngữ cảnh gốc của phạm vi. Một đoạn cho mỗi hồ sơ giữ một kết quả nhưng FTS5 có thể khớp cụm từ qua hai tên. Khi đăng ký ở P-B42, có cần chiếu ở nhánh và chốt ranh giới cụm từ ở N5 không?
- Gỡ bí danh đã gắn neo giữ liên kết tới hồ sơ và đặt `name_id` về NULL theo DDL. Có cần giữ thêm dấu tên lịch sử ở phiếu neo không?
