# P-K18 · Hồ sơ Wiki: ghi được dòng tóm tắt, và mỗi mục gợi ý sẵn trường hay dùng (lõi)

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-31, MD-32. TL sửa 30/12 theo mô phỏng [#1282](https://github.com/nguyenvanhoang0/Lilikan/pull/1282). Vòng 2 [#1289](https://github.com/nguyenvanhoang0/Lilikan/pull/1289): TL chốt nốt. TL sửa 30/12 theo [đối chiếu mục đích 4:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0415-du-kien-theo-moc.md), MD-92.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, Schema · **Mô phỏng** #1289 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) đã gộp); **Mở khóa** [P-E31](P-E31-noi-trang-soan-ho-so.md)

## Mục lục đọc

**10 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K18`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | dòng 40–75 | 40–75 | 645 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 1–215 | 1–215 | 813 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 60–260 | 60–260 | 671 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/content.rs` | dòng 55–112 | 55–112 | 201 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/edit.rs` | dòng 16–41 | 16–41 | 78 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 95–150 | 95–150 | 183 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/commands/fields.rs` | dòng 332–419 | 332–419 | 245 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 275–317 | 275–317 | 97 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 179–208 | 179–208 | 131 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/section/body.rs` | dòng 122–136 | 122–136 | 59 |

## Mục tiêu

Lập 60 hồ sơ, danh sách phân biệt được hai người cùng tên Sáu nhờ một dòng tóm tắt. Muốn ghi giọng nói của Ông Sáu thì chọn «Giọng nói» trong gợi ý của mục Tính cách, không phải nghĩ tên trường rồi chọn kiểu.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ghi, sửa, xóa tóm tắt; tới 200 ký tự nhìn thấy, một dòng; dài hơn hoặc có xuống dòng | đọc lại đúng ở danh sách, trang hồ sơ và `wiki.v1`; xóa thì trống; `input.invalid` |
| 2 | Chưa ghi tóm tắt, mục Tổng quan có bài | `wiki_profile_list` và `wiki_profile_get` trả dòng đầu của bài, có dấu cho biết là lấy từ bài; `wiki.v1` giữ trống; bài rỗng thì không có dấu. Bỏ qua khối trống ở đầu bài, lấy khối đầu tiên có chữ. **Bài hỏng, không đọc được:** hồ sơ đó như không có bài, cả danh sách vẫn trả |
| 3 | Sửa từ bản cũ (`expected` lệch) | `conflict.stale`, không ghi |
| 4 | Đọc trường gợi ý | đúng 29 trường ở bảng dưới, theo mã mục; mục có tính năng đang tắt thì không có gợi ý |
| 5 | Chọn một gợi ý | tạo định nghĩa ở phạm vi sở hữu hồ sơ (Truyện hoặc Thư viện) rồi đặt giá trị; chọn lần hai dùng lại định nghĩa đó |
| 6 | Tác giả đã tự tạo trường cùng tên | dùng lại trường đó, kể cả khác dấu («Giong noi») hoặc khác kiểu; gợi ý không hiện hai lần; trường đó đang ẩn thì không gợi ý, không tự hiện lại; vẫn gửi lệnh thì `conflict.state` kèm mã trường |
| 7 | Truyện cũ, Truyện nhập từ gói | có gợi ý như Truyện mới; không ghi gì khi chỉ mở |
| 8 | Gửi lại cùng `op_id`; kho chỉ đọc; Wiki tắt | không ghi lần hai; `vault.read_only`; hai lệnh ghi trả `module.off`, còn `wiki_definition_list` vẫn trả trường, không có gợi ý |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` và bộ thử; `foundation/n4_versions/`, `n2_library/drafts.rs` (chỉ dời hàm dòng đầu); `src-tauri/src/wiki.rs`, `main.rs`; `docs/phat-trien/sqlite/danh_muc_ma.toml` (bảng trường gợi ý), `kiem_tra.py` (kiểm mục có thật, tên không trùng), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (lệnh ghi tóm tắt, mô tả `wiki_definition_create`, `wiki_definition_list`; phiếu cho phép); `app/src/lib/bridge/`; tệp sinh. Không migration: cột `summary` đã có.

## Hợp đồng

- Gợi ý nằm trong **danh mục**, chỉ thành dữ liệu khi tác giả chọn; không dựng sẵn ô trống ở hồ sơ mới.
- Mọi trường gợi ý là kiểu Chữ. Tên lấy ở danh mục, ghi vào kho lúc chọn, tác giả đổi được sau đó:

| Mục | Trường gợi ý (mã, tên) |
|---|---|
| `overview` Tổng quan | `birth_date` Ngày sinh, `age` Tuổi (kiểu Chữ, chưa tính gì; đợt 6 đọc theo mã này) |
| `sources` Nguồn và ghi chú | `open_question` Vấn đề mở |
| `status` Tình trạng | `appearance` Ngoại hình, `health` Sức khỏe, `existence` Tồn tại |
| `abilities` Chỉ số và năng lực | `occupation` Nghề, `limits` Giới hạn, `skills` Năng lực và kỹ năng, `belongings` Đồ mang theo |
| `personality` Tính cách và động cơ | `traits` Tính cách, `voice` Giọng nói, `desire` Ham muốn, `fear` Nỗi sợ |
| `habitat` Tập tính và môi trường | `habitat` Môi trường sống, `behavior` Tập tính, `diet` Thức ăn |
| `properties` Đặc tính và công dụng | `material` Chất liệu và hình dạng, `purpose` Công dụng, `usage_condition` Điều kiện dùng |
| `geography` Vị trí và địa lý | `terrain` Địa hình và khí hậu |
| `governance` Dân cư và cai quản | `population` Dân cư |
| `goals_rules` Mục tiêu và quy tắc | `goal` Mục tiêu, `internal_rule` Quy tắc nội bộ |
| `definition` Định nghĩa và cách dùng | `meaning` Định nghĩa, `example` Ví dụ trong truyện |
| `system_rules` Quy tắc và giới hạn | `rule` Quy tắc, `cost` Giới hạn và cái giá, `exception` Ngoại lệ |

- Bỏ 12 trường của bảng 30/11 §1.2 vì thuộc Quan hệ, Cấp bậc hoặc tự tính: Đang ở, Nằm trong, Giáp, Trụ sở, Chủ hiện tại, Các đời chủ, Cai quản, Người đứng đầu, Chức vụ, Từ liên quan, Hệ bậc, Các bậc. «Vai trong dàn» đã có sẵn.
- **Chọn gợi ý:** `wiki_definition_create` nhận thêm `suggestion` (mã trên), khi có thì lõi lấy tên và kiểu từ danh mục, ghi `builtin = 1` và đúng mã đó. Đã có trường cùng mã, hoặc cùng tên sau bỏ dấu, thì trả mã trường đó, không báo lỗi (so mã trước, tên sau; trường dùng lại có thể khác kiểu, bên gọi đọc kiểu ở `wiki_definition_list`). `name`, `kind` thành tùy chọn: thiếu cả ba thì `input.invalid`; có `suggestion` mà gửi kèm `name`, `kind`, `unit`, `options`, hoặc mã gợi ý lạ, cũng `input.invalid`. Đặt giá trị vẫn là `wiki_attribute_set`. `suggested_section` tra cả bảng này.
- Bảng gợi ý **tách khỏi** `DEFAULT_DEFINITIONS`: thêm vào đó thì mở kho là ghi vào mọi Truyện.
- `wiki_profile_summary_set` theo khuôn `edit` (`m02_wiki/edit.rs`), nhận `expected_summary` có thể trống. Đã bằng nội dung gửi lên thì xong, không ghi; sau đó mới so `expected`. Chỉ có khoảng trắng thì coi như xóa. Tóm tắt dài đã có từ lượt đưa ý vào Wiki hay nhập gói thì vẫn đọc.
- **Dòng đầu của bài:** chỉ đọc bài của hồ sơ trong trang đang trả mà tóm tắt trống (bài nén nguyên khối, không đọc một đoạn được). `first_text` của `drafts.rs` thành hàm dùng chung ở N4, cạnh `revision_content`.
- `wiki_definition_list` trả thêm phần gợi ý chưa tạo, kèm mã mục.
- [P-K13](P-K13-doc-tu-dien-truong-qua-wiki-v1.md) (#1260) và [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) cùng sửa: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; 5.000 hồ sơ.
- **Ngoài miền:** gợi ý riêng của tác giả dùng cho mọi Truyện; thẻ của hồ sơ ([P-F17](P-F17-tag-cua-ho-so-wiki.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 2: hồ sơ đã có tóm tắt thì không đọc bài; ghi số đo khi 5.000 hồ sơ đều trống tóm tắt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1345 đã duyệt Đạt.

## Không làm

Màn ([P-E31](P-E31-noi-trang-soan-ho-so.md)).

## Bàn giao

- **Đã đọc** 10/10. Đọc thêm: báo cáo mô phỏng #1289; `ideas.rs` 204–250 (cách nhận ra lượt gửi lại qua `core_events`); `copy/fields.rs`, `package/load/fields.rs` (trường có sẵn đi qua sao chép và gói).
- **Đã xong** `wiki_profile_summary_set`; `suggestion` ở `wiki_definition_create`; `suggestions` ở `wiki_definition_list`; `body_line` ở danh sách và trang hồ sơ; bảng `[wiki_field_suggestion]` 29 trường, có phép kiểm mục và tên trùng.
- **`body_line`** là trường riêng, có mặt nghĩa là lấy từ bài. `summary` luôn đúng chữ tác giả ghi, nên màn gửi lại làm `expected_summary` được ngay.
- **Đỏ trước** Mã cũ chưa có lệnh để gọi, nên đo bằng gài lỗi: 15 lỗi gài vào mã đúng, chia hai lượt chạy, làm 15 trong 16 ca của `tests/summary.rs` và `tests/field_suggestions.rs` đỏ. Ca còn lại (Lưu trữ, Wiki tắt, kho chỉ đọc) là hồi quy của khuôn `edit`.
- **Số đo** 5.000 hồ sơ của một Truyện, mỗi bài khoảng 1.500 tiếng, bản release trên Linux, đọc hết 26 trang cỡ 200: đều trống tóm tắt 1.139 ms (trang chậm nhất 48 ms); đều có tóm tắt 498 ms (20 ms).
- **Kiểm** fmt, clippy, kiểu TS, mọi `check_*.py` đạt; `kiem_tra.py` 2523, `kiem_hop_dong.py` 771. Lõi 3711 ca đạt, Tauri 470 ca đạt. Ba ca `p_c13` về tệp chỉ đọc hỏng do chạy bằng root; người dùng thường thì đạt 21/21. App `check`, `lint`, `format:check` đạt; chưa chạy Playwright (app chỉ đổi tệp sinh). Chưa thử trên Windows.
- **Khác phiếu** Chưa dời `first_text` khỏi `drafts.rs`: tệp ngắn đi 26 dòng thì mục 5 Mục lục đọc của P-A96 (đang mở #1296) trỏ ra ngoài tệp và CI đỏ, mà PR này không được sửa phiếu khác. N4 có `first_written_line` cho Wiki; Bản thảo giữ hàm cũ.
- **Cần biết khi gộp** Chạm #1314 (P-K08) ở `fields.rs`, `read_model.rs`, `wiki.rs`, `main.rs`, `lenh_nen_v0.toml`: bên gộp sau lấy `main`.
- **Tiêu hao** Một phiên, không đo được % hạn mức.

**Câu hỏi cho TL:**

1. Dời `first_text` sau khi #1296 gộp, hay cho PR này sửa ô đó của P-A96?
2. Mục Tổng quan đã bỏ khỏi trang thì `body_line` trống. Đúng ý không?
3. Gửi lại một lượt đã ghi mà tóm tắt nay đã khác: trả `conflict.stale`, không ghi. Đúng ý không?
4. Số 200 của tóm tắt đang là hằng trong `summary.rs`, vì Phạm vi không có `tham_so_mac_dinh.toml`. Có đưa vào đó không?

**Đóng phiếu (TL, 30/12):** PR #1345 đã gộp vào `main` qua PR ghép #1377. (1) dời `first_text` sau khi #1296 gộp; (2), (3) đúng ý; (4) số 200 vào `tham_so_mac_dinh.toml` ở PR danh mục gom sau.
