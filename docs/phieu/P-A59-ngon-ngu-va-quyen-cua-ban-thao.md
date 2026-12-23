# P-A59 · Bản thảo mới lấy ngôn ngữ của chỗ chứa, phiên viết theo thiết lập của Quyển (lõi)

- **Tạo lúc** 2026-12-22 22:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md) (nút Tạo nháp), bộ ghi phiên ở adapter (`src-tauri/src/journal.rs`).
- **Bản sửa của** Không có. Tách từ câu 1 và câu 6 của mô phỏng P-B59 ([#591](https://github.com/nguyenvanhoang0/Lilikan/pull/591)), chốt trên PR đó 22/12 20:25: hai sửa nhỏ ở N3, phiếu riêng. Sửa 23/12 theo mô phỏng [#612](https://github.com/nguyenvanhoang0/Lilikan/pull/612) (chủ dự án đồng ý 08:51).

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #612 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-A30](P-A30-them-ban-thao-trong-quyen.md), [P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md) đã gộp); **Mở khóa** [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md)

## Mục lục đọc

**9 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A59`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 101–122 | 101–122 | 96 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 209–218 | 209–218 | 80 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 272–300 | 272–300 | 124 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 572–690 | 572–690 | 390 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 256–277 | 256–277 | 75 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 248–327 | 248–327 | 264 |
| 7 | `crates/lilikan-core/src/foundation/n4_versions/storage.rs` | dòng 130–153 | 130–153 | 142 |
| 8 | `crates/lilikan-core/src/foundation/n3_editor/empty_drafts.rs` | dòng 37–66 | 37–66 | 114 |
| 9 | `src-tauri/src/tests/journal.rs` | dòng 198–233 | 198–233 | 113 |

## Mục tiêu

Thư viện đặt ngôn ngữ mặc định `fr`, Truyện «Bến Gió» đặt `en`, Quyển 2 của nó đặt `vi`. Tạo bản thảo mà không nói ngôn ngữ: ở Thư viện ra `fr`, ở «Bến Gió» ra `en`, ở Quyển 2 ra `vi`. Quyển 2 tắt ghi phiên thì viết bản thảo đặt trong Quyển 2 không được ghi, như Chương của Quyển đó.

## Nguyên nhân

- `EdDocCreateReq.language_tag` bắt buộc, trong khi giao diện không có đường đọc `lang.default` và adapter không làm nghiệp vụ. Chương mới đã tự lấy qua `chapter_doc_language`; bản thảo thì chưa.
- `Editor::doc_scope` chỉ tra Quyển qua `chapter_docs`, nên bản thảo đặt thẳng trong Quyển (`doc_placements`) ra Quyển trống và bộ ghi phiên dùng thiết lập của Truyện.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/`, `crates/lilikan-core/src/foundation/n2_library/chapter.rs` (chỉ đổi lời gọi sang hàm đọc `lang.default` dùng chung), bộ thử của hai thư mục và một ca ở `src-tauri/src/tests/` cho bộ ghi phiên (ngoại lệ làn B, ghi lý do trong PR). Không lệnh mới, không migration.

## Hợp đồng

- **Ngôn ngữ:** `ed_doc_create` nhận `language_tag` là chuỗi trống thì lấy giá trị hiệu lực của `lang.default` ở chỗ chứa: Quyển khi có `volume_id`, không thì Truyện, không thì Thư viện. Có thẻ thì giữ nguyên như hiện nay. Kho cũ chưa có phạm vi Thư viện: `vi`, như `chapter_doc_language`. Không lưu chuỗi trống vào `docs`.
- **«Theo Thư viện» là theo bản chụp lúc tạo Truyện.** N6 chụp mặc định Thư viện vào `story_received_defaults` khi tạo Truyện. Thư viện đặt `fr` rồi mới tạo Truyện không đặt riêng thì ra `fr`; đổi Thư viện sang `en` sau đó không đổi Truyện này. Không sửa N6.
- **Một hàm dùng chung với Chương**, đặt ở N3 (chủ `lang.default`), nhận ngữ cảnh và `volume_id`, đọc ngay trong giao dịch bằng `read_scope_setting` theo khuôn chọn đích của `read_main_auto` ở N4. `chapter.rs` gọi hàm này; ngoài ca chuỗi trống dưới đây, kết quả của Chương không đổi.
- **Giá trị hiệu lực là chuỗi trống** (thiết lập lưu `""`): dùng mặc định của danh mục, `vi`, không báo lỗi. Một thiết lập hỏng không được chặn tác giả tạo Chương hay bản thảo. Giá trị không phải chuỗi vẫn trả `db.integrity`. Không cắt khoảng trắng, không kiểm thẻ.
- `create_doc` (Chương, thân Ý tưởng gọi trong giao dịch) cũng lấy mặc định khi nhận thẻ trống; chữ ký và hành vi với thẻ có sẵn không đổi.
- **Thứ tự:** gửi lại và mở lại bản trống trả về trước khi đọc thiết lập; lỗi `volume_id` báo trước lỗi thiết lập.
- **Mở lại bản trống:** `reused = true` thì giữ ngôn ngữ của bản đã có, kể cả khi mặc định vừa đổi hoặc bên gọi gửi thẻ khác (17 §6.10: mỗi chỗ chứa một bản trống).
- **Phạm vi của Doc:** `doc_scope` trả `volume_id` cho bản thảo đặt trong Quyển. Doc của Chương lấy Quyển của Chương như cũ; bản thảo ở gốc Truyện hoặc ở Thư viện trả `None`.
- Kiểu TS không đổi hình dạng. Sửa chú thích `///` của `EdDocCreateReq` thì tệp `app/src/lib/types/gen/EdDocCreateReq.ts` sinh lại, commit cùng PR.

## Miền hỗ trợ

MHT-05, MHT-06 (gửi lại).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Ngôn ngữ của bản thảo mới
- [x] Quyển của bản thảo trong `doc_scope`
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu cho cả ba chỗ chứa.
- [x] Thư viện đặt `fr` rồi tạo Truyện không đặt riêng: bản thảo ra `fr`. Đổi Thư viện sau đó: vẫn `fr`.
- [x] Quyển lưu `lang.default = ""`: bản thảo và Chương mới ra `vi`, không lỗi.
- [x] Ngữ cảnh Thư viện kèm `volume_id`, thẻ trống: `input.invalid` tại `volume_id`.
- [x] Gửi thẻ `en` ở nơi mặc định `vi`: lưu `en`.
- [x] Tạo, đổi mặc định ở đúng lớp Doc đang đọc (Truyện hoặc Quyển), gửi lại cùng `op_id`: cùng Doc, ngôn ngữ của lượt đầu.
- [x] Bản trống đang có mở lại (`reused`): ngôn ngữ không đổi.
- [x] Kho cũ chưa có phạm vi Thư viện: `vi`.
- [x] `doc_scope` của bản thảo ở Quyển 2, ở gốc Truyện, ở Thư viện và của Doc thuộc Chương trong Quyển 2.
- [x] Quyển 2 tắt ghi phiên, Truyện bật: viết bản thảo trong Quyển 2 không tạo phiên viết; bản thảo ở gốc Truyện vẫn ghi.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #622, duyệt vòng 1 Đạt, CI 5/5, gộp `0a0d42a` 23/12. Một mục Nên sửa để phiếu dọn dẹp: ca bản thảo ở Quyển đặt ngôn ngữ khác `vi`)

## Không làm

Thân Ý tưởng tự đọc `lang.default` ở `m01_idea` (làn D, phiếu riêng nếu cần); đổi ngôn ngữ của Doc đã có; kiểm thẻ BCP 47; giao diện ([P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md)).

## Bàn giao

- **Đã đọc 12/12 mục bước + 9/9 mục phiếu**, ma-rust 1/1, ma-ts 1/1. Đọc thêm quyết định TL ở #612 để chốt chuỗi trống, SO_HUU và các dòng danh mục, hợp đồng để đối chiếu phạm vi và mã. Tra bộ thử N2, N3 để dựng kho, journal.rs và tests/activity.rs để gửi đúng dấu gõ, scope.rs để kiểm kiểu thiết lập, mẫu PR để bàn giao.
- **Đã xong** N3 đọc lang.default trong giao dịch tạo mới, dùng chung với Chương. Thẻ rỗng lấy giá trị hiệu lực, thiết lập rỗng hoặc kho thiếu Thư viện lấy mặc định danh mục. Gửi lại và mở lại giữ ngôn ngữ cũ. doc_scope xét vị trí trực tiếp trước Quyển của Chương. Kiểu TS chỉ đổi chú thích.
- **Kiểm** 7/7 ca P-A59 đạt. Trên mã cũ 6 ca đỏ, 1 ca hồi quy xanh. Đạt fmt, Clippy, cargo test (1.834 đạt, 4 bỏ qua), SQLite, hợp đồng, mọi tools/check_*.py, pnpm check, lint và format:check chạy riêng. quick_check đạt 6/10 do giới hạn 900 giây và pnpm yêu cầu cài lại gói. Chạy riêng dùng gói có sẵn.
- **Còn mở** Theo dõi CI trên PR #622. P-B59 phụ trách giao diện.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo. Một phiên.
- **Câu hỏi cho chủ dự án** Không có.
