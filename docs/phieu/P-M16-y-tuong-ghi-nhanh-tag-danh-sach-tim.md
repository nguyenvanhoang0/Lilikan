# P-M16 · Ý tưởng: ghi nhanh, sửa, gắn tag, xem danh sách và tìm lại

- **Tạo lúc** 2026-12-17 10:10 (UTC+07:00)
- **Ảnh hưởng đến** [P-M17](../phieu/README.md) (phạm vi sở hữu, đích dùng, vòng đời; viết sau khi phiếu này gộp), phiếu lệnh Tauri Ý tưởng (P-B41, dự kiến).
- **Bản sửa của** Không có. Bước 7A §1 của [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md), danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0 (Codex)
- **Cần có trước** không; **Mở khóa** P-M17, P-B41 (dự kiến)

## Mục lục đọc

**5 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M16`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 582–600 | 582–600 | 402 |
| 2 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 641–647 | 641–647 | 240 |
| 3 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 685–692 | 685–692 | 261 |
| 4 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | toàn tệp | 1–81 | 474 |
| 5 | `crates/lilikan-core/src/foundation/n5_search/projectors.rs` | dòng 20–75 | 20–75 | 341 |

Ngoài bảng: `foundation/n1_vault/object_registry.rs` (`create_object`), `foundation/n1_vault/archive.rs` (`archive`, `restore`), `foundation/n3_editor/mod.rs` (`create_doc` nhận giao dịch), `foundation/n1_vault/core_events.rs` (`append_core_event`), `modules/m02_wiki/mod.rs` (kiểu mô-đun đã có: kiểm phạm vi, kiểm tính năng bằng `read_scope_features`).

## Mục tiêu

Tác giả ghi một ý chỉ bằng nội dung, sửa lại, gắn nhiều tag tự đặt, xem danh sách theo phạm vi và tìm lại bằng chữ trong tiêu đề, nội dung hoặc tên tag. Kiểm bằng: ghi «Ông Bảy giấu chìa khóa dưới chậu mai» với tag «Manh mối», đóng và mở lại kho, tìm «chau mai» (không dấu) ra đúng một ý.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (tệp mới theo ca dùng và `tests/`). Bộ chiếu dùng mã mới `idea.changed` do TL đặt và các sự kiện vòng đời hiện có của N1. Không sửa phần nền, DDL, migration, lệnh Tauri; không đăng ký bộ chiếu vào ứng dụng (P-B41 làm).

## Hợp đồng

- **Ca dùng** (tên cuối người làm chọn theo kiểu `m02_wiki`): tạo ý (`scope_id` là Thư viện hoặc Truyện, `body` chữ thuần, `title` tùy chọn) → tạo `objects` kind `idea`, Doc `doc_kind = body` qua `create_doc` cùng giao dịch, hàng `ideas`; sửa tiêu đề và nội dung qua Doc. Kiểm `expected_title` và `expected_rev` trong cùng giao dịch; tiêu đề đã đổi trả `conflict.state`, mốc Doc cũ trả `conflict.stale`. Đoạn giữ ID khi chèn hoặc xóa đoạn khác; tạo, đổi tên, gỡ tag khỏi danh mục; gắn và gỡ tag khỏi một ý; Lưu trữ và khôi phục qua `archive.rs`; danh sách theo phạm vi; đọc một ý.
- Tiêu đề trống thì danh sách hiện dòng đầu của nội dung (cắt 80 ký tự), không ghi vào `ideas.title`; `ideas.title` giữ chuỗi rỗng.
- **Tag:** `UNIQUE (scope_id, name)` theo chuỗi tác giả gõ; tạo tag mà tên chỉ khác hoa thường (Unicode full case folding) hoặc khoảng trắng thừa với tag có sẵn → trả ID và cách viết gốc. Ý và tag dùng cùng phạm vi ở v0. Gỡ tag khỏi danh mục xóa mọi `idea_tag_links` của tag đó trong cùng giao dịch.
- **Danh sách:** lọc theo phạm vi (Thư viện = ý `owner_scope_id` là Thư viện; Truyện = ý của Truyện đó), tag, có hay không Lưu trữ; thứ tự `updated_utc_ms` giảm dần; phân trang nhận `limit` và con trỏ từ bên gọi (adapter dùng thiết lập `lib.page_size` của `danh_muc_ma.toml`, mặc định 24).
- **Tìm:** một bộ chiếu `SearchProjector` của mô-đun (`source_part = "m01_idea"`, `source_kind = "idea"`) chiếu tiêu đề và tên tag; nội dung đã được chiếu qua Doc. Kết quả gộp theo `idea_id`, mỗi ý một lần. Tìm chữ áp dụng cho ý đang hoạt động, kể cả khi tắt `idea.quick`. Ý Lưu trữ có lối lọc và mở riêng.
- **Sự kiện mới** (TL đã thêm vào `danh_muc_ma.toml` mục `[event_kind]` ở PR tạo phiếu; kiểu TS sinh lại cùng PR): `idea.changed` phát khi tạo ý, đổi tiêu đề, gắn hoặc gỡ tag, đổi tên tag (một sự kiện mỗi ý bị chạm). Lưu trữ và khôi phục dùng `object.archived`, `object.restored` của N1.
- `status_code` của `ideas` giữ mặc định `unused`; vòng đời và trạng thái dùng thuộc P-M17.
- Tính năng: ca dùng ghi kiểm `idea.quick` bật ở phạm vi; tắt thì `conflict.state`. Đọc vẫn chạy khi tắt (dữ liệu giữ).

## Miền hỗ trợ

Chỉ các mã MHT. Trong miền: kho tới 5.475 ý (ca 7A bước 3), nội dung vài nghìn chữ, tag tới vài trăm mỗi phạm vi. **Ngoài miền:** ý thuộc Quyển (`idea_placements`, P-M17), đích dùng (`idea_uses`, P-M17), nội dung định dạng giàu (chữ thuần ở phiếu này).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Tạo, sửa, Lưu trữ, khôi phục ý
- [x] Tag: danh mục và gắn gỡ
- [x] Danh sách và bộ chiếu tìm kiếm
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ghi ý chỉ có nội dung: danh sách hiện dòng đầu làm tên; `ideas.title` rỗng; có Doc `body`.
- [x] Đóng và mở lại kho: ý, tag, liên kết tag còn nguyên.
- [x] Tạo tag «Manh mối» rồi « manh MỐI »: cùng một `tag_id`.
- [x] Đổi tên tag dùng ở 3 ý: 3 ý vẫn gắn cùng `tag_id`, tìm theo tên mới ra 3 ý.
- [x] Tìm «chau mai» ra ý chứa «chậu mai» một lần dù khớp cả tiêu đề và nội dung.
- [x] Lưu trữ ý: không ở danh sách mặc định, có ở bộ lọc Lưu trữ; khôi phục giữ ID và tag.
- [x] `idea.quick` tắt ở Truyện: ghi bị từ chối `conflict.state`; đọc, tìm tiêu đề, nội dung và tag vẫn chạy trong M1.
- [x] Lưu dựa trên tiêu đề cũ cùng mốc Doc trả `conflict.state`, giữ tiêu đề và nội dung hiện hành.
- [x] Chèn rồi xóa một dòng trước hai đoạn: so sánh mốc giữ ID của hai đoạn.
- [x] Tạo «Straße» rồi «STRASSE» trong cùng phạm vi: giữ cùng ID và cách viết «Straße».
- [x] Dựng lại chỉ mục từ đầu (bộ chiếu chạy `snapshot_targets`) cho cùng kết quả tìm.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đích dùng, vòng đời Mới/Giữ/Để sau, sao chép, ý thuộc Quyển (P-M17); duyệt thẻ (P-M26); lệnh Tauri, giao diện, đăng ký bộ chiếu vào ứng dụng.

## Bàn giao

- Đã đọc 6/6 mục bước + 5/5 mục phiếu. Đọc thêm Hợp đồng và Nghiệm thu P-M16, đặc tả 17 §5.3 cho ID đoạn, danh mục lỗi và tham số bộ phân tích. Đọc các điểm nối N1 ở `storage/mod.rs`, N3 ở `mod.rs` và `body.rs`, N4 ở `compare.rs`, N5 ở `query.rs`, `index.rs` và `analyzer.rs` để giữ quy tắc đọc, revision và chỉ mục. Đối chiếu CaseFolding.txt và UnicodeData.txt của Unicode 18 cho tag.
- Đã xong · M1 tìm đủ tiêu đề, thân và tag khi tắt ghi nhanh, vẫn dùng FTS hiện có. Đoạn giữ ID khi chèn, xóa hoặc sửa đoạn. Tag dùng full case folding trong cùng phạm vi, giữ chữ gốc. Lưu ý dùng cả `expected_title` và `expected_rev` để kiểm xung đột. Lưu trữ có lối lọc và mở riêng.
- Kiểm · `cargo test -p lilikan-core modules::m01_idea --lib` trên `056ceb9` với bộ thử bổ sung ghi 11 xanh, 4 đỏ tại kết quả tìm, vị trí đoạn thêm, ID tag và mã lỗi tiêu đề. Ca `archives_and_restores_idea_and_body` đỏ khi FTS còn tag của ý vừa Lưu trữ. Sau sửa 15 ca M1 đạt. Bộ lõi 800 ca đạt, 1 ca bỏ qua theo bộ thử. Bảng fold khớp dữ liệu chuẩn trên 1.112.039 mã Unicode ngoài khoảng trắng. Định dạng, Clippy lõi, DDL, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm đạt. Lượt workspace cục bộ thiếu GLib/GTK, xem CI #322.
- Tự kiểm L2 · Đã đọc báo cáo vòng 1 và các quyết định TL. Đã tái hiện lỗi bằng ca chạy được. Bản sửa giữ các bất biến tại điểm ghi, so tên tag và đọc kết quả. Các quyết định cùng phạm vi tag, Lưu trữ và xung đột tiêu đề đã có ca kiểm.
- Còn mở · P-M17, P-B41.
- Tiêu hao · 2 phiên P-M16. Phiên hiện tại không cung cấp số đo hạn mức 5 giờ hoặc đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án**

- Gửi lại lần chỉ đổi tiêu đề dựa trên sự kiện `idea.changed` còn giữ. Sau khi sự kiện đã được dọn, lượt gửi lại có tiêu đề gốc báo `conflict.state` và giữ dữ liệu. Có cần biên nhận vượt thời hạn giữ sự kiện ở P-B41?
