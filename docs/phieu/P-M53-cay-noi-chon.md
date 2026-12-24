# P-M53 · Cây nơi chốn: nằm trong, giáp, ai và tổ chức nào ở đâu

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** cách xem Nơi chốn của sơ đồ (8A-8), `rel.v1` không đổi.
- **Bản sửa của** Không có. Phần nơi chốn của hàng 8A-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. Cây gia đình và xưng hô để phiếu sau [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md). Sửa 23/12 (TL) theo báo cáo định kì 10:30, chủ dự án đồng ý 14:01: biên ở Chương đã Lưu trữ. Sửa 23/12 (TL) theo mô phỏng #691, chủ dự án đồng ý 22:07: luật chọn nơi chứa và cắt vòng khi xem cả Truyện, biên đã loại trừ, kiểu trả về, hai chỗ không dùng lại.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #691 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md) đã gộp); **Mở khóa** 8A-7, 8A-8 (Kế hoạch đợt 4)

## Mục lục đọc

**10 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M53`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.4. Năm cách xem | 258–271 | 286 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 33–37 | 33–37 | 36 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 21–94 | 21–94 | 263 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 95–111 | 95–111 | 97 |
| 5 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 152–194 | 152–194 | 263 |
| 6 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 85–101 | 85–101 | 71 |
| 7 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 128–139 | 128–139 | 43 |
| 8 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 52–62 | 52–62 | 37 |
| 9 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 174–200 | 174–200 | 139 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 339–397 | 339–397 | 224 |

## Mục tiêu

«Bến Gió» nằm trong «Làng Hạ», «Làng Hạ» nằm trong «Châu Hải Đông». Hạnh đang ở Bến Gió từ Chương 1 tới 9, từ Chương 10 ở Chợ Đêm. Tác giả xem cây tại Chương 5: ba nơi đúng tầng, Hạnh ở Bến Gió; tại Chương 12: Hạnh ở Chợ Đêm. Hỏi ai ở Làng Hạ tại Chương 5 thì có Hạnh, ghi rõ là ở nơi bên trong.

## Bất biến

1. **Chỉ đọc.** Cây tính từ quan hệ loại mẫu `inside`, `adjacent`, `located`, `stay` (theo `builtin_code`, không theo tên). Loại tự đặt không vào cây.
2. **Tại một Chương hoặc cả Truyện.** Cho Chương: lấy quan hệ có khoảng phủ Chương đó, biên cuối theo Chương tính trọn (P-M42). Không cho Chương: lấy mọi quan hệ đang dùng. Khi đó một nơi có thể có nhiều nơi chứa chắc chắn ở các khoảng khác nhau: nút đặt ở nơi chứa có khoảng **bắt đầu muộn nhất** theo mạch kể (trả lời «giờ nơi này ở đâu»), các nơi còn lại vào `other_parents`. Quan hệ không có khoảng coi như bắt đầu từ đầu Truyện; quan hệ nhiều khoảng lấy khoảng bắt đầu muộn nhất; bằng nhau thì theo `(created_utc_ms, relation_id)` lớn hơn.
3. **Không chắc thì nói rõ.** Khoảng có biên `unknown`, `scene` hoặc `world` không so được với Chương: vẫn trả, `certain = false`. Biên ở Chương, cảnh đã Lưu trữ hay đã mất cũng vậy. Có một nơi chứa chắc chắn thì các nơi chứa không chắc nằm ở `other_parents`, không dời nút. Chỉ có nơi chứa không chắc thì đặt nút ở quan hệ tạo sớm nhất theo `(created_utc_ms, relation_id)`, phần còn lại vào `other_parents`; `place_path` của nhân vật có hai «đang ở» không chắc cũng vậy. Biên biết được, ở Chương đang dùng, đã loại trừ Chương đang xem thì **không trả**, dù biên kia chưa biết.
4. **Mọi hồ sơ Nơi chốn đều có trong cây.** Nơi chưa có nơi chứa là gốc. Nơi chứa đang Lưu trữ thì nơi bên trong thành gốc; hồ sơ Lưu trữ không hiện.
5. **Không treo vì dữ liệu lạ.** Gặp vòng thì cắt ở cạnh không chắc; vòng toàn cạnh chắc chắn (chỉ có khi xem cả Truyện, hai khoảng ở hai thời điểm) thì cắt cạnh có khoảng bắt đầu sớm nhất. Mỗi nơi xuất hiện đúng một lần, cạnh bị cắt vào `other_parents`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Bến Gió nằm trong Làng Hạ Chương 1–5, Chợ Đêm từ Chương 6; xem Chương 5 và 6 | hai cây khác nhau, mỗi cây một nơi chứa |
| 3 | «đang ở» bắt đầu `unknown` | có, `certain = false` |
| 4 | Lưu trữ hồ sơ Làng Hạ | Bến Gió thành gốc; khôi phục thì về chỗ cũ |
| 5 | 40 nơi chưa có quan hệ nào | 40 gốc, xếp theo tên bỏ dấu |
| 6 | Hai cạnh không chắc tạo vòng | mỗi nơi một lần, không treo |
| 7 | Hỏi «ở đâu» của Hạnh tại Chương 5 | chuỗi Bến Gió, Làng Hạ, Châu Hải Đông |
| 8 | Đổi tên loại mẫu «nằm trong» (bằng SQL trong bộ thử, chưa có ca dùng) | cây không đổi |
| 9 | Bến Gió nằm trong Làng Hạ từ Chương 3, Chương 3 vào Lưu trữ; xem Chương 5 | có, `certain = false` |
| 10 | 600 nơi, sâu 8 tầng | đủ 600, một lượt đọc hồ sơ mỗi 500 nơi |
| 11 | Như ca 2, xem cả Truyện | Bến Gió ở Chợ Đêm, Làng Hạ trong `other_parents` |
| 12 | A trong B Chương 1–5, B trong A Chương 6–9, xem cả Truyện | B trong A, A là gốc, mỗi nơi một lần |
| 13 | «đang ở» `unknown`–Chương 3, xem Chương 5; xem Chương 2 | không có; có, `certain = false` |
| 14 | Hai nơi chứa đều không chắc | nút ở quan hệ tạo sớm hơn, nơi kia trong `other_parents`; đọc hai lần kết quả như nhau |
| 15 | `at` là Chương đang Lưu trữ, hoặc của Truyện khác | `input.invalid` (`chapter_id`) |
| 16 | `wiki.rel` tắt | ba hàm vẫn đọc được |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (tệp mới và bộ thử). Không migration, không đổi ca dùng ghi, không lệnh Tauri.

## Hợp đồng

- `place_tree(tx, wiki, context, at: Option<ChapterId>) -> Vec<PlaceNode>`, theo thứ tự duyệt cây: `profile_id`, `title`, `parent_id`, `depth`, `relation_id`, `certain`, `other_parents`, `adjacent: Vec<{ profile_id, relation_id, certain }>`.
- `place_path(tx, wiki, context, profile_id, at)`: từ nơi gần nhất ra ngoài; nhận hồ sơ Nơi chốn, Nhân vật, Tổ chức. Đường của một nơi chốn **không** gồm chính nó; của nhân vật, tổ chức thì bắt đầu từ nơi đang ở (ca 7).
- `occupants(tx, wiki, context, place_id, at)`: Nhân vật (`stay`) và Tổ chức (`located`) ở nơi đó hoặc nơi bên trong; mỗi dòng có `at_place_id`.
- Tên và loại hồ sơ đọc qua `wiki.v1.profiles_list`, `resolve`. Đọc không chặn khi `wiki.rel` tắt, như `list_relations`; Wiki tắt thì `contract.provider_off` đi nguyên.
- **Không dùng lại hai chỗ sẵn có:** `scope_for` trả `module.off` khi `wiki.rel` tắt, nên tra `contexts` riêng; thứ tự Chương trong `interval()` của `direct/graph.rs` gồm cả Chương đã Lưu trữ, nên đọc thứ tự riêng, lọc Chương và Quyển đang dùng như `m04_tl/reader.rs` dòng 176–184.

## Miền hỗ trợ

MHT-02, MHT-05. Tới 2.000 nơi. Ngoài miền: cai quản lan xuống, đường đi, số ngày, hướng giáp ranh (Nâng cao); thời gian thế giới.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Ba hàm đọc, Bàn giao

## Nghiệm thu

- [x] Mười sáu ca của Bảng ca đạt.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #724, duyệt vòng 1 Đạt, CI xanh, gộp `ef803f6` 24/12)

## Không làm

Bản đồ; ghi quan hệ (đã có `create_relation`); giao diện.

## Bàn giao

- **Đã đọc 12/12 mục bước + 10/10 mục phiếu**, 1/1 mục Rust. Đọc thêm mục ma-ts khi xác định phạm vi, không sửa ứng dụng. Tra SO_HUU và danh mục để kiểm làn, mã lỗi và giới hạn. Tra chữ ký Wiki, kiểu ID, direct.rs và bộ thử M3 để nối cổng, dựng kho. Đối chiếu khóa ngoại archive_op_id và mẫu shared_stamp/tests.rs để dựng Lưu trữ. Kiểm quyết định #691 và mẫu PR.
- **Đã xong** cả ba hàm chỉ đọc trong giao dịch của bên gọi. Cây chọn nơi chứa theo khoảng, giữ cạnh phụ và cạnh cắt vòng, trả giáp hai chiều. Đường đi bỏ chính nơi được hỏi. Danh sách người và tổ chức ghi nơi trực tiếp, tính cả nhánh con. Giữ nguyên rel.v1 và ca ghi.
- **Kiểm** 16 ca bảng và 2 ca bổ sung (nhiều khoảng, vòng hỗn hợp) đều đỏ với chữ ký tạm trả rỗng vì mã gốc chưa có API, rồi đạt với bản triển khai. 600 nơi đọc đúng hai trang. Đạt fmt, Clippy, cargo test, kiểm SQLite, hợp đồng, mọi check_*.py và ba lệnh pnpm. quick_check quá 900 giây ở cargo test, chạy riêng bộ đầy đủ đạt. Dùng môi trường có sẵn vì setup thiếu sudo.
- **Còn mở** Duyệt PR #724. Không đổi DDL hoặc giao diện.
- **Tiêu hao** Hạn mức 5 giờ không hiển thị trước → sau. 1 phiên. Không có số đo ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Khi xem cả Truyện, occupants trả từng quan hệ phù hợp, còn place_path chỉ chọn một nơi. Giữ cách này chứ? Nếu hồ sơ vừa là nơi vừa là nhân vật hoặc tổ chức, place_path ưu tiên vai trò nơi chốn. Có cần đổi ưu tiên không?
