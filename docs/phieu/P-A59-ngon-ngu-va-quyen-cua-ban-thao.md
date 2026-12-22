# P-A59 · Bản thảo mới lấy ngôn ngữ của chỗ chứa, phiên viết theo thiết lập của Quyển (lõi)

- **Tạo lúc** 2026-12-22 22:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md) (nút Tạo nháp), bộ ghi phiên ở adapter (`src-tauri/src/journal.rs`).
- **Bản sửa của** Không có. Tách từ câu 1 và câu 6 của mô phỏng P-B59 ([#591](https://github.com/nguyenvanhoang0/Lilikan/pull/591)), chốt trên PR đó 22/12 20:25: hai sửa nhỏ ở N3, phiếu riêng.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A30](P-A30-them-ban-thao-trong-quyen.md), [P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md) đã gộp); **Mở khóa** [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md)

## Mục lục đọc

**5 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A59`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 101–122 | 101–122 | 96 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 209–218 | 209–218 | 80 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 272–300 | 272–300 | 124 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 572–690 | 572–690 | 390 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 256–277 | 256–277 | 75 |

## Mục tiêu

Thư viện đặt ngôn ngữ mặc định `vi`, Truyện «Bến Gió» đặt `en`, Quyển 2 của nó đặt lại `vi`. Tạo bản thảo mà không nói ngôn ngữ: ở Thư viện ra `vi`, ở «Bến Gió» ra `en`, ở Quyển 2 ra `vi`. Quyển 2 tắt ghi phiên thì viết bản thảo đặt trong Quyển 2 không được ghi, như Chương của Quyển đó.

## Nguyên nhân

- `EdDocCreateReq.language_tag` bắt buộc, trong khi giao diện không có đường đọc `lang.default` và adapter không làm nghiệp vụ. Chương mới đã tự lấy qua `chapter_doc_language`; bản thảo thì chưa.
- `Editor::doc_scope` chỉ tra Quyển qua `chapter_docs`, nên bản thảo đặt thẳng trong Quyển (`doc_placements`) ra Quyển trống và bộ ghi phiên dùng thiết lập của Truyện.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/`, `crates/lilikan-core/src/foundation/n2_library/chapter.rs` (chỉ để tách hàm đọc `lang.default` dùng chung), bộ thử của hai thư mục và một ca ở `src-tauri/src/tests/` cho bộ ghi phiên (ngoại lệ làn B, ghi lý do trong PR). Không lệnh mới, không migration.

## Hợp đồng

- **Ngôn ngữ:** `ed_doc_create` nhận `language_tag` là chuỗi trống thì lấy giá trị hiệu lực của `lang.default` ở chỗ chứa: Quyển khi có `volume_id`, không thì Truyện, không thì Thư viện. Có thẻ thì giữ nguyên như hiện nay. Kho cũ chưa có phạm vi Thư viện: `vi`, như `chapter_doc_language`. Không lưu chuỗi trống vào `docs`.
- Dùng chung một hàm với Chương, không chép lần hai. Hàm lõi `create_doc` (Chương, thân Ý tưởng, thân Wiki gọi trong giao dịch) không đổi.
- **Mở lại bản trống:** `reused = true` thì giữ ngôn ngữ của bản đã có, kể cả khi mặc định vừa đổi.
- **Phạm vi của Doc:** `doc_scope` trả `volume_id` cho bản thảo đặt trong Quyển. Doc của Chương lấy Quyển của Chương như cũ; bản thảo ở gốc Truyện hoặc ở Thư viện trả `None`.
- Kiểu TS không đổi; sửa chú thích `///` của `EdDocCreateReq`.

## Miền hỗ trợ

MHT-05, MHT-06 (gửi lại).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Ngôn ngữ của bản thảo mới
- [ ] Quyển của bản thảo trong `doc_scope`
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu cho cả ba chỗ chứa; Truyện không đặt riêng thì theo Thư viện.
- [ ] Gửi thẻ `en` ở nơi mặc định `vi`: lưu `en`.
- [ ] Tạo, đổi mặc định, gửi lại cùng `op_id`: cùng Doc, ngôn ngữ của lượt đầu.
- [ ] Bản trống đang có mở lại (`reused`): ngôn ngữ không đổi.
- [ ] Kho cũ chưa có phạm vi Thư viện: `vi`.
- [ ] `doc_scope` của bản thảo ở Quyển 2, ở gốc Truyện, ở Thư viện và của Doc thuộc Chương trong Quyển 2.
- [ ] Quyển 2 tắt ghi phiên, Truyện bật: viết bản thảo trong Quyển 2 không tạo phiên viết; bản thảo ở gốc Truyện vẫn ghi.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi ngôn ngữ của Doc đã có; kiểm thẻ BCP 47; giao diện ([P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md)).

## Bàn giao
