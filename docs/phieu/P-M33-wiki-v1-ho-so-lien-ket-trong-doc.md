# P-M33 · Hợp đồng đọc Wiki v1: hồ sơ có liên kết trong một Doc

- **Tạo lúc** 2026-12-18 14:53 (UTC+07:00)
- **Ảnh hưởng đến** [P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md) (gợi ý hồ sơ đã gắn của Chương), bên đọc Wiki đợt 4.
- **Bản sửa của** Không có. Tách 18/12 từ lượt kiểm 13:30 (🔴 P-M30): `WikiProvider` chỉ có `profile_get`, `find_by_name`, `profiles_list`, `resolve`, không hỏi được một Doc đang gắn những hồ sơ nào.

- **Làn** D · **Bước** Đợt 3 (7F) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** — ([P-M19](P-M19-hop-dong-doc-wiki-v1-that.md), [P-A33](P-A33-neo-van-ban-tao-doc-gan-lai.md) đã gộp); **Mở khóa** P-M30

## Mục lục đọc

**4 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M33`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/wiki.v1.toml` | dòng 6–52 | 6–52 | 399 |
| 2 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 152–211 | 152–211 | 348 |
| 3 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 115–126 | 115–126 | 65 |
| 4 | `docs/phat-trien/sqlite/workspace/nen/0003_n3_soan_thao.sql` | dòng 30–62 | 30–62 | 177 |

## Mục tiêu

Chương 3 (Doc D, revision r7) có liên kết xác nhận tới Hạnh (hai chỗ) và Lão Lục, một liên kết bị từ chối tới Hồ Tâm. `wiki.v1.linked_profiles(D, r7)` trả Hạnh (2 liên kết) và Lão Lục (1), không có Hồ Tâm. Hồ sơ X đã gộp vào Hạnh thì liên kết tới X tính cho Hạnh.

## Điểm nối

- `modules/m02_wiki/wiki_reader.rs` `WikiReadProvider` (cài `WikiProvider` cho `Transaction` và `Connection`, P-M19).
- `modules/m02_wiki/lifecycle.rs` `resolve_profile_in` cho chuyển hướng gộp.
- `contracts/fixture.rs` `FixtureProvider` là bản giả của bên đọc.

## Phạm vi sửa

`crates/lilikan-core/src/contracts/wiki.rs` (thêm phương thức và kiểu), `contracts/fixture.rs` (bản giả), `docs/phat-trien/hop-dong/doc/wiki.v1.toml`, `json/wiki.v1.schema.json`, `gia/wiki.v1.json`, `modules/m02_wiki/wiki_reader.rs` và bộ thử. Ngoại lệ hợp đồng có tên: chỉ thêm, không đổi phương thức đã có (TL 18/12).

## Hợp đồng

- Phương thức `linked_profiles` (tên TL đặt 18/12): tham số `doc_id`, `revision_id` tùy chọn; kết quả là danh sách `{ profile_id, link_count }`, xếp theo `link_count` giảm dần rồi `profile_id`.
- Chỉ xét lần gắn hiện hành của neo (`text_anchors.current_binding_no`) trong `doc_id`. Bỏ lần `lost`. Có `revision_id` thì lần gắn hiện hành phải ở đúng revision này.
- [Quyết định TL trên PR #395](https://github.com/nguyenvanhoang0/Lilikan/pull/395#issuecomment-7843368907). Với mỗi `anchor_id` và ngữ cảnh của neo, lấy quyết định Wiki gần nhất có `binding_no` không vượt lần hiện hành rồi kiểm `confirm_code = 'confirmed'`. Từ chối mới hơn che xác nhận cũ. Tính tối đa một liên kết mỗi neo. `wiki_text_links.binding_no` giữ căn cứ xác nhận. Gắn lại qua P-A33 giữ liên kết mà không cần thêm hàng Wiki. Lần `fuzzy` đã ghi cho một vị trí duy nhất được tính. Ứng viên mơ hồ còn ở «Cần gắn lại» không được tính.
- `profile_id` là ID hiện hành sau gộp; hai ID cùng đích gộp thành một dòng, cộng số liên kết. Đích là `purged_stub` thì bỏ. Hồ sơ đã Lưu trữ vẫn trả; bên đọc tự lọc theo `lifecycle` của `profile_get`.
- Wiki tắt: `contract.provider_off` như các phương thức khác.
- Doc không tồn tại hoặc không xác định được phạm vi trả `notfound.object`. Doc hợp lệ không có liên kết phù hợp trả `[]`. [Quyết định TL trên PR #395](https://github.com/nguyenvanhoang0/Lilikan/pull/395#issuecomment-7844886636)
- `nguon` trong `wiki.v1.toml` ghi đủ cột đọc; `kiem_hop_dong.py` phải đạt.
- Dữ liệu thật trái với hợp đồng này (ví dụ liên kết không đi theo lần gắn hiện hành) thì dừng và hỏi TL.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Hợp đồng, bản giả, schema
- [x] Cài ở M2
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu trên kho thật và trên bản giả cho cùng kết quả.
- [x] Neo của một liên kết tới Hạnh bị đánh dấu `lost`: Hạnh còn 1 liên kết.
- [x] Gọi với revision r6 khi chỉ neo Hạnh đang gắn ở r6: chỉ có Hạnh.
- [x] Neo 17 gắn lại từ revision `0x16` sang `0x100`, liên kết F5 giữ lần 1. Tra revision `0x100` hoặc bỏ revision trả Ông Sáu (1); tra `0x16` không còn tính neo đó. Bản giả trả cùng kết quả.
- [x] Quyết định từ chối mới hơn che xác nhận cũ. Xác nhận hai lần trên cùng neo chỉ tính một liên kết, kể cả khi lần gắn hiện hành là `fuzzy` đã ghi.
- [x] Hồ sơ đích bị xóa vĩnh viễn: không có dòng.
- [x] Wiki tắt: `contract.provider_off`.
- [x] Doc không tồn tại hoặc thiếu phạm vi trả `notfound.object`.
- [x] Doc hợp lệ chưa có liên kết trả `[]`, kể cả khi Doc khác cùng ngữ cảnh có liên kết xác nhận.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  - Bộ kiểm tại máy đạt. Kết quả CI theo commit hiện hành trên [PR #395](https://github.com/nguyenvanhoang0/Lilikan/pull/395/checks).

## Không làm

Gợi ý tên chưa liên kết (bí danh xuất hiện trong chữ); liên kết của cảnh hay Chương qua Timeline (P-M28); lệnh Tauri.

## Bàn giao

- **Đã đọc 12/12 mục bước + 4/4 mục phiếu**, `tiep-tuc` 5/5 và `ma-rust` 1/1. Đọc thêm Hợp đồng P-A33, 17 §6.1 và hàng neo Wiki trong §6.9 để đối chiếu lần gắn. Xem `anchor.rs` (`append_binding`), `lifecycle.rs` (`resolve_profile_in`), `wiki_reader.rs`, `fixture.rs` và dữ liệu mẫu để tái hiện và dựng ca. Đọc nhận xét vòng 1, quyết định TL, `phien-code.md` §6 và chữ ký `create_doc` để xử lý góp ý và dựng hai Doc thật cùng ngữ cảnh. Tra sở hữu, danh mục, mã lỗi, bộ kiểm hợp đồng và khung Bàn giao để xác định phạm vi.
- **Đã xong** `wiki.v1.linked_profiles` theo quyết định mỗi neo ở vị trí hiện hành và gộp theo hồ sơ đích. `5f28f5e` chốt `notfound.object` cho Doc không tồn tại hoặc thiếu phạm vi. Doc hợp lệ chưa có liên kết trả `[]` trên kho thật và bản giả. Mục lục trỏ tới phương thức và hai kiểu Rust.
- **Kiểm** 10/10 ca `cargo test -p lilikan-core --lib linked_profiles`. Hai ca lỗi Doc đỏ trên mã cũ vì trả `[]`. Ca Doc hợp lệ rỗng là hồi quy xanh ngay trên mã cũ và kiểm cách ly hai Doc cùng ngữ cảnh. `fmt`, Clippy, DDL (2.319), hợp đồng (279), mọi `tools/check_*.py` và ba lệnh `pnpm` đạt. Ca Tauri ghi hoạt động khi chuyển Doc đỏ ở `quick_check.py`, rồi xanh khi chạy riêng và chạy lại `cargo test` toàn repo. Bộ kiểm mục lục cảnh báo cột tham khảo của P-B24 và P-M30.
- **Còn mở** Hà xác nhận phần đổi trên PR #395. P-M30 dùng hợp đồng sau khi gộp.
- **Tiêu hao** 3 phiên. Môi trường không có số đo % hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án** Không còn.

**Tự kiểm** Đã đọc các quyết định trên phiếu, PR TL #384 và PR #395. Hai ca mới chạm đúng nhánh xác định phạm vi và đỏ trên mã trước sửa. Nhánh chung xử lý cả Doc lạ và Doc thiếu phạm vi. Ca hồi quy giữ kết quả `[]` cho Doc hợp lệ. Các hành vi TL đã chốt đều có ca kiểm.
