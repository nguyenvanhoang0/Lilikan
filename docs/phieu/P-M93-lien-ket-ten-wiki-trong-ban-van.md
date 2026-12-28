# P-M93 · Xác nhận tên trong bản văn trỏ tới hồ sơ Wiki, liên kết đi theo khi sửa chữ

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** vùng viết (gạch dưới tên, đợt 5); số chỗ dùng ở [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md); gói ngữ cảnh của M10 ([P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md)).
- **Bản sửa của** Không có. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phiếu lõi của đợt 5, bước «xác nhận liên kết» ([Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)). `wiki.v1.linked_profiles` đã đọc `wiki_text_links` từ P-M33 nhưng chưa có mã nào ghi bảng này.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M33](P-M33-wiki-v1-ho-so-lien-ket-trong-doc.md) đã gộp); **Mở khóa** codec và lệnh liên kết tên Wiki (dự kiến)

## Mục lục đọc

**9 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M93`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 20–200 | 20–200 | 553 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 1–130 | 1–130 | 425 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 195–252 | 195–252 | 205 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/scope.rs` | dòng 19–99 | 19–99 | 379 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle/purge.rs` | dòng 60–96 | 60–96 | 195 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 144–225 | 144–225 | 250 |
| 7 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 112–127 | 112–127 | 82 |
| 8 | `crates/lilikan-core/src/modules/m04_tl/parts.rs` | dòng 100–130 | 100–130 | 72 |
| 9 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 9–56 | 9–56 | 543 |

## Mục tiêu

Ở Chương 12, tác giả xác nhận «Ông Sáu» trong câu đầu là hồ sơ Ông Sáu. Gõ thêm nửa câu phía trước rồi lưu: liên kết vẫn nằm đúng ở chữ «Ông Sáu». Đổi đích sang «Sáu lái đò» rồi hoàn tác. Từ chối «Bà Tư» thì chỗ đó không bị hỏi lại.

## Bất biến

1. **Chữ thuộc bản văn, liên kết thuộc Wiki.** Xác nhận không sửa Doc, không tạo revision.
2. **Mỗi chỗ một neo.** Neo do N3 tạo trên revision đang xem, chủ `m02_wiki`, vai `wiki_name`. Bản văn đã sang revision khác: `conflict.stale`, không ghi.
3. **Quyết định theo lần gắn của neo.** Có hai loại: xác nhận, từ chối. Đọc lấy quyết định mới nhất có số lần gắn không vượt lần hiện hành, đúng như `linked_profiles`.
4. **Đổi quyết định** ở cùng lần gắn thì sửa hàng đang có (bảng chỉ cho một hàng mỗi lần gắn); đã sang lần gắn mới thì thêm hàng. Ví dụ: xác nhận ở lần 1, chữ dời làm neo sang lần 2, đổi đích → hàng mới ở lần 2.
5. **Đi theo khi sửa chữ.** Lưu bản văn thì neo tìm lại chỗ theo N3. Neo mất thì liên kết không tính và không hiện. Neo được gắn lại (qua `relink`) thì quyết định cũ dùng tiếp.
6. **Không chồng nhau.** Vùng mới giao với một liên kết đang xác nhận: `conflict.state`. Trùng khít với vùng đã từ chối: dùng lại neo đó.
7. **Vùng hợp lệ** nằm trong một đoạn, có ít nhất một chữ hoặc số sau khi bỏ khoảng trắng hai đầu. Không đòi chữ phải trùng tên hồ sơ: «ông lão chèo đò» trỏ tới Ông Sáu được. Trùng tên hoặc bí danh thì lưu thêm `name_id`.
8. **Hồ sơ đích** thuộc Truyện đó hoặc Thư viện, đang dùng; lưu ID hiện hành sau gộp. Hồ sơ vào Lưu trữ sau đó: liên kết giữ nguyên.
9. **Gửi lại** cùng `op_id`: cùng nội dung trả kết quả cũ, khác nội dung `conflict.state`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho | như Mục tiêu; `linked_profiles` đếm đúng |
| 2 | Xác nhận trên revision cũ | `conflict.stale`, không có neo mồ côi |
| 3 | Gõ thêm trước, sau, ngay trong tên rồi lưu | hai ca đầu theo; ca sau theo kết quả của N3 (`fuzzy` hoặc `lost`) |
| 4 | Xóa cả câu, lưu; gắn lại neo vào câu viết lại | không tính; tính lại, cùng quyết định |
| 5 | Đổi đích trước và sau khi neo sang lần gắn mới | một hàng được sửa; hai hàng, đọc hàng mới |
| 6 | Từ chối rồi xác nhận lại cùng vùng | cùng neo, một liên kết |
| 7 | Vùng giao một phần với liên kết khác | `conflict.state`, không ghi |
| 8 | Vùng qua hai đoạn; vùng toàn khoảng trắng | `input.invalid` |
| 9 | Hai chỗ «Sáu» trong một đoạn, tên có dấu chồng dạng NFC và NFD | mỗi chỗ một neo, offset đúng theo N3 |
| 10 | Hồ sơ của Truyện khác; đang Lưu trữ; đã gộp | `input.invalid`; `notfound.archived`; lưu ID hiện hành |
| 11 | Gộp hồ sơ đích, hoàn tác gộp | đọc theo chuyển hướng; về như cũ |
| 12 | Gỡ bí danh mà liên kết đang ghi `name_id` | liên kết còn, `name_id` theo luật sẵn có của M2 |
| 13 | Xóa vĩnh viễn hồ sơ (bộ thử) | liên kết đi theo, bản văn nguyên |
| 14 | Tắt `wiki.prof`: xác nhận; đọc; lưu bản văn | `module.off`; `contract.provider_off`; lưu được, neo vẫn dời |
| 15 | Hết hạn chờ rồi gửi lại cùng `op_id` | một neo, một liên kết |
| 16 | Chương 20.000 chữ, 500 liên kết: lưu, đọc | ghi số đo; số câu SQL khi đọc không tăng theo số liên kết |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (tệp mới cho liên kết) và bộ thử. Neo chỉ gọi qua API công khai của `n3_editor::anchor`; cần sửa N3 thì dừng, nêu ở kế hoạch. Không migration, không lệnh Tauri.

## Hợp đồng

- `decide_text_link(vault, req, now)`: `req { op_id, target, expected_rev, place, decision }`; `place` là vùng mới hoặc `anchor_id` có sẵn; `decision` là `confirm { profile_id }` hoặc `reject`. Trả `anchor_id`, `link_id` và quyết định trước đó để màn làm Hoàn tác.
- `list_text_links(tx, target)`: neo, vùng hiện hành, trạng thái gắn, quyết định, hồ sơ hiện hành và tên; xếp theo vị trí trong bản văn. Gồm cả chỗ đã từ chối, để màn không hỏi lại.
- `WikiAnchorSave` cài `AnchorSaveHook` với chủ `m02_wiki`. Luôn nhận bản văn có neo của Wiki, kể cả khi Wiki tắt, để neo không cũ. Phiếu lệnh đăng ký nó cạnh `TimelineAnchorSave` ở adapter; phiếu này chỉ dùng trong bộ thử.
- `link_id` là `op_id` khi tạo hàng mới.
- **Sao lưu chưa mang `wiki_text_links`** ([P-M34](P-M34-codec-goi-wiki.md) để lại), nên phiếu lệnh phải chờ phiếu codec.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12; Chương 20.000 chữ, 500 liên kết.
- **Ngoài miền:** gợi ý tên tự động và chấm điểm; liên kết trong bản dịch; một chỗ trỏ hai hồ sơ.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch: bảng quyết định × lần gắn)
- [ ] Ca đỏ theo Bảng ca
- [ ] Quyết định, đọc danh sách, điểm nối khi lưu
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười sáu ca của Bảng ca đạt, đỏ trước khi sửa; ca 3, 4, 9 đi qua đường lưu thật của N3.
- [ ] Các ca `linked_profiles` của P-M33 và ca neo của Timeline vẫn đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec và lệnh Tauri; vẽ gạch dưới trong vùng viết; ứng viên tên (`wiki_candidate`), Duyệt Wiki sau Chương; thay chữ khi đổi tên hồ sơ.

## Bàn giao

Điền trước khi mở PR.
