# P-M02 · Wiki: từ điển trường trong cơ sở dữ liệu, mục con của hồ sơ, giá trị trỏ hồ sơ khác

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Đầu nhóm · **Dấu** Cơ chế (N10, N8) · **Trạng thái** cho_duyet · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-T04](P-T04-thao-luan-du-lieu-wiki-linh-hoat.md) (đã thảo luận, chủ dự án chốt 12/12); **Mở khóa** [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md), phiếu hợp đồng đọc `wiki.v1`, phiếu chiếu tìm kiếm Wiki, phiếu M7 dùng đích `ref`, phiếu gói Wiki

## Mục lục đọc

**5 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M02`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 1.2. Mục Wiki | 40–70 | 591 |
| 2 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 6. Quyết định của tác giả ghi nhận 26–30/11 | 373–394 | 832 |
| 3 | `docs/phat-trien/Lilikan-Phan-tich-Wiki-linh-hoat-va-goi-2026-12-10.md` | 3.1. Ba cách nối | 43–54 | 173 |
| 4 | `docs/phat-trien/Lilikan-Phan-tich-Wiki-linh-hoat-va-goi-2026-12-10.md` | 4. Mục và trường: cứng hay linh hoạt | 70–87 | 304 |
| 5 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | toàn tệp | 1–216 | 1.226 |

Ngoài bảng: `docs/phat-trien/sqlite/README.md` (quy tắc migration, khoảng số); `docs/phat-trien/sqlite/so_chu_so_huu.toml` và `cot_json.toml` (mẫu khai báo bảng mới); `docs/phat-trien/sqlite/danh_muc_ma.toml` mục `[m02.attribute]` và `[wiki_section]`; `docs/phat-trien/hop-dong/doc/wiki.v1.toml` (chỉ đọc, không sửa ở phiếu này); `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` (cách chạy migration).

## Mục tiêu

Wiki lưu **định nghĩa trường** trong cơ sở dữ liệu thay vì trong mã: tác giả đổi tên trường và tùy chọn mà mã, ID và mọi giá trị đã gắn không đổi, ẩn thay cho xóa; hồ sơ có **mục con riêng** (tên, mục cha, cờ ẩn); giá trị kiểu «trỏ hồ sơ khác» giữ đích bằng khóa ngoại. Kiểm bằng: đổi tên tùy chọn «Lam» thành «Chàm» khi 3 hồ sơ dùng, 1 hồ sơ đang ẩn mục chứa nó → cả 3 giá trị vẫn trỏ cùng ID tùy chọn và đọc ra «Chàm».

## Đã chốt (12/12, thảo luận P-T04, chủ dự án đồng ý)

- Ba cách nối: quan hệ, mang theo thời gian (M7), trường thông tin (M2). Đặc điểm gắn nền ở M2; Wiki cơ bản chạy khi M7 tắt.
- **Bảng mới** (TL đặt tên): `wiki_attribute_defs` (định nghĩa trường), `wiki_attribute_options` (tùy chọn), `wiki_attribute_refs` (đích của giá trị kiểu `ref`). `wiki_attributes` giữ nguyên, vẫn là bảng **giá trị**; không dựng lại bảng này.
- `wiki_attribute_defs`: khóa `(scope_id, attribute_code)`; cột `name`, `value_kind` (mã `[m02.attribute] value_kind`: `text`, `number`, `date`, `option`, `ref`), `ref_kind` (chỉ khi `value_kind = ref`, loại đối tượng đích; v0 chỉ `wiki_profile`), `unit`, `function_key` (tùy chọn, chưa dùng ở v0), `time_varying` (0 hoặc 1), `hidden`, `builtin`, `sort`, `created_utc_ms`. `attribute_code` bất biến; `value_kind` không đổi sau khi có giá trị; không xóa, chỉ ẩn.
- `wiki_attribute_options`: `option_id` (16 byte, ID riêng, không phải đối tượng), `(scope_id, attribute_code)` khóa ngoại tới định nghĩa, `name`, `sort`, `hidden`, `builtin`. Giá trị kiểu `option` lưu `option_id`.
- `wiki_attribute_refs`: `(attribute_id, position)` khóa chính, `attribute_id` khóa ngoại tới `wiki_attributes`, `target_id` và `target_kind` là khóa ngoại ghép tới `objects (object_id, kind)` (khóa ngoại có kiểu); `target_kind` phải bằng `ref_kind` của định nghĩa (ca dùng kiểm). Với trường `ref`, cột `value` của `wiki_attributes` lưu `[]` và đích thật nằm ở bảng này (giữ `value NOT NULL`).
- `wiki_attributes.attribute_code` **không** có khóa ngoại tới định nghĩa (bảng giá trị không có `scope_id`): ca dùng kiểm mã tồn tại trong phạm vi hiệu lực; vì định nghĩa không bao giờ bị xóa nên mã không mồ côi.
- `wiki_sections` thêm cột `name TEXT`, `parent_section_code TEXT CHECK (parent_section_code IS NULL OR parent_section_code <> section_code)`, `hidden INTEGER NOT NULL DEFAULT 0` (thêm bằng `ALTER TABLE ... ADD COLUMN`, không dựng lại bảng). Mục con riêng có `section_code` dạng `u_` kèm 12 ký tự hex, không trùng mã ở `[wiki_section]`; **một mức** cha–con (cha là mục không có cha). Cùng `profile_id` cho cha và con; ca dùng kiểm. «Ẩn» khác `collapsed`: ẩn thì mục không hiện nhưng giữ giá trị. **Cha–con không có khóa ngoại trong cơ sở dữ liệu**: `ALTER TABLE` không thêm được khóa ngoại ghép `(profile_id, parent_section_code)` và DDL mô-đun không dùng trigger, nên «một mức, cùng hồ sơ» do ca dùng giữ (bất biến 7); cơ sở dữ liệu chỉ chặn mục tự làm cha của chính nó.
- Lưu **18 mục theo nhãn** ở `wiki_section_catalog`; tám nhóm A9 chỉ để gom khi đọc, không thuộc phiếu này.
- Migration: `workspace/m02_wiki/0002_dinh_nghia_truong.sql` (không sửa `0001`).
- **TL đã chạy thử lược đồ này** (12/12, bản sao `kiem_tra.py`, không commit): ba bảng mới, ba cột `ALTER TABLE ... ADD COLUMN` và ba mục sổ chủ trong `so_chu_so_huu.toml` đạt 2.305 ca, 0 lỗi. Hai điều bộ kiểm đòi: (1) sổ chủ có đủ ba bảng mới (`chu = "m02_wiki"`, `dong_goi = "pham_vi"`, `migration = ...0002...`); (2) chỉ mục cho khóa ngoại ghép phải mở đầu bằng đúng các cột đó, tức `wiki_attribute_refs (target_id, target_kind)`, không phải `(target_id)`. Người làm vẫn viết SQL của mình; đây chỉ là bằng chứng lược đồ làm được.

## Bất biến

**Thuật ngữ:** *định nghĩa trường* = một hàng `wiki_attribute_defs`; *mục con riêng* = hàng `wiki_sections` có `parent_section_code`; *ẩn* = `hidden = 1`, dữ liệu còn nguyên.

1. **Mã trường bất biến.** Không ca dùng nào đổi `attribute_code`. Ví dụ: đổi tên «Sắc» thành «Màu» → `name` đổi, `attribute_code` giữ nguyên, 12 giá trị đang dùng vẫn 12 hàng cùng mã.
2. **Kiểu không đổi khi đã có giá trị.** Ví dụ: trường `option` có 3 giá trị → đổi sang `text` bị từ chối bằng `conflict.state`; chưa có giá trị thì đổi được.
3. **Ẩn thay cho xóa, với trường, tùy chọn và mục con.** Ví dụ: ẩn tùy chọn «Lam» đã dùng ở 3 hồ sơ → 3 giá trị vẫn đọc ra «Lam» (chỉ ẩn khỏi danh sách chọn cho lần gắn mới); hiện lại → chọn lại được.
4. **Đổi tên tùy chọn không đổi ID.** Ví dụ: «Lam» → «Chàm», 3 hồ sơ dùng → 3 giá trị giữ cùng `option_id`, đọc ra «Chàm».
5. **Đích `ref` có khóa ngoại có kiểu.** Mỗi đích là một hàng `wiki_attribute_refs` với `(target_id, target_kind)` trỏ `objects (object_id, kind)`; không có đích chỉ nằm trong JSON, và loại đích phải khớp `ref_kind` của trường. Ví dụ: trường «Kẻ thù» (`ref_kind = wiki_profile`) có 2 đích → 2 hàng; đặt một đích là Chương → `input.invalid`; xóa hàng `objects` của đích bị cơ sở dữ liệu chặn.
6. **Hai thay đổi liên quan trong một giao dịch.** Đặt giá trị `ref` ghi `wiki_attributes` và `wiki_attribute_refs` cùng giao dịch. Ví dụ: ngắt giữa hai bước → hoặc cả hai, hoặc không bước nào.
7. **Mục con một mức, cùng hồ sơ.** Ví dụ: tạo «Túi đồ» dưới «Chỉ số và năng lực» → được; tạo mục con của «Túi đồ» hoặc dưới mục của hồ sơ khác → bị từ chối bằng `input.invalid` (ca dùng giữ, không phải cơ sở dữ liệu).
8. **Dời, ẩn mục con giữ giá trị và ranh giới hồ sơ.** Hai hồ sơ cùng có «Túi đồ», mỗi mục 2 giá trị; dời mục của hồ sơ A sang cha khác → A giữ 2 giá trị, B giữ 2 giá trị của B, không lẫn.
9. **Migration chạy đúng trên kho cũ và kho mới.** Kho đã ở `0001` nâng cấp lên `0002` và kho mới dựng thẳng ra cùng lược đồ; mở lại bằng bản cũ thì `vault.format_newer`.

## Bảng ca

| # | Ca | Kết quả bắt buộc |
|---|---|---|
| 1 | Tạo định nghĩa trường kiểu `option` có 3 tùy chọn | 1 hàng định nghĩa, 3 hàng tùy chọn, mỗi tùy chọn một ID |
| 2 | Đổi tên trường có 12 giá trị | 12 giá trị giữ nguyên, mã không đổi |
| 3 | Đổi kiểu trường đã có giá trị | `conflict.state`; không ghi |
| 4 | Đổi tên tùy chọn dùng ở 3 hồ sơ | 3 giá trị đọc ra tên mới, cùng `option_id` |
| 5 | Ẩn tùy chọn đã dùng ở 3 hồ sơ, rồi hiện lại | 3 giá trị còn đọc được suốt; danh sách chọn bỏ rồi có lại mục đó |
| 6 | Xóa định nghĩa trường | Không có ca dùng xóa; ẩn là cách duy nhất |
| 7 | Đặt giá trị `ref` có 2 đích, rồi bỏ 1 đích | 2 hàng, rồi 1 hàng; `wiki_attributes` còn 1 hàng giá trị |
| 8 | Đặt giá trị `ref` trỏ đích không tồn tại | `notfound.object`; không ghi |
| 9 | Ngắt giữa giá trị và đích `ref` (điểm ngắt của P-A14) | Không để nửa chừng: không giá trị, hoặc giá trị đủ đích |
| 10 | Tạo mục con dưới mục cha cùng hồ sơ | Thành công; mã dạng `u_` kèm 12 hex |
| 11 | Tạo mục con của mục con, hoặc dưới mục của hồ sơ khác | `input.invalid`; không ghi |
| 12 | Hai hồ sơ cùng có «Túi đồ», dời mục của một hồ sơ | Giá trị hai hồ sơ không lẫn |
| 13 | Ẩn mục con có 2 giá trị, hiện lại | Giá trị còn nguyên; khác `collapsed` |
| 14 | Chọn nhãn Nhân vật và Sinh vật | 9 mục gợi ý; «Tình trạng» chỉ một lần (so với `[wiki_section]`) |
| 15 | Nâng kho `0001` có dữ liệu lên `0002` | Số hàng, ID, giá trị giữ nguyên; `foreign_key_check` rỗng |
| 16 | Dựng kho mới | Lược đồ khớp ca 15 (so `sqlite_schema` bỏ thứ tự) |
| 17 | Mở kho `0002` bằng bản chỉ biết `0001` | `vault.format_newer`; không ghi |
| 18 | Mô-đun Wiki tắt rồi bật lại | Định nghĩa, tùy chọn, mục con, giá trị giữ nguyên (N11) |
| 19 | Đặt giá trị `ref` mà đích sai loại (Chương cho trường `ref_kind = wiki_profile`) | `input.invalid`; không ghi |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m02_wiki/0002_dinh_nghia_truong.sql` (mới); khai báo bảng mới ở `docs/phat-trien/sqlite/so_chu_so_huu.toml` (ba mục mới bắt buộc, `kiem_tra.py` đòi) và `cot_json.toml` (không cần, ba bảng mới không có cột `json_valid`); `docs/phat-trien/sqlite/du_lieu_mau/` nếu bộ kiểm cần; `crates/lilikan-core/src/modules/m02_wiki/` (ca dùng ghi và đọc cho các bảng trên, bộ thử). Không chạm `wiki.v1` (hợp đồng đọc), `m07_moc`, chiếu tìm kiếm, `app/`, `src-tauri/`, `n1_vault/`. Ngoại lệ: ca 17 dùng lại hàm mở kho theo mốc migration của chủ (`open_with_workspace_migrations_through`, `cfg(test)`) do P-M03 đặt ở `n1_vault/storage/` (13/12, TL, theo #199); chưa có trên `main` thì chờ #175 gộp, không tự thêm bản thứ hai vào N1.

## Hợp đồng

Không đổi hợp đồng đọc `wiki.v1` (phiếu riêng thêm đọc chi tiết, tùy chọn). Mã mới đã có ở `danh_muc_ma.toml`: `[m02.attribute] value_kind`, `[review_item] wiki_ref_purged` (TL thêm 12/12). Không thêm mã lỗi: dùng mã có sẵn ở `loi.toml`; cần mã mới thì dừng ở kế hoạch và ghi **Cần chốt**.

## Đã chốt (13/12, TL sau duyệt vòng 1 #174)

- **Từ điển.** Tra theo khóa của phạm vi sở hữu hồ sơ. Ví dụ: Thư viện có `role` kiểu tùy chọn, Truyện A có `role` kiểu chữ. Hồ sơ Dùng chung của Thư viện đọc tùy chọn qua cả A và B. Hồ sơ riêng của A dùng chữ, hồ sơ riêng của B thiếu định nghĩa thì từ chối đặt giá trị. Kế thừa hoặc sao chép định nghĩa giữa phạm vi là việc riêng.
- **Ngày.** `date` là chuỗi JSON giữ nguyên chữ tác giả trong Wiki v0, ví dụ «mồng 3 Trăng Lá, năm 12». Hai lần đọc/ghi giữ cùng chuỗi. M2 v0 dùng để lưu và hiển thị. Giải ngày, so ngày giữa các lịch, tính tuổi và sinh sự kiện lặp thuộc phần Lịch. Giữ cùng quy tắc đổi kiểu ở §6 của đặc tả 30/11: chỉ khi trường có 0 giá trị.
- **Tắt Wiki.** Tại ca dùng ghi của tác giả, kiểm khả dụng hiệu lực N6 theo phạm vi chỉnh sửa trong cùng giao dịch ghi. Khi Off, tạo mục con hoặc đổi đích tham chiếu trả `module.off`. Ví dụ: trước tắt có 2 mục và 1 đích → thử tạo và thêm đích khi tắt → bật lại vẫn 2 và 1. Đường khởi tạo và nạp phục hồi P-M13 giữ vai trò dữ liệu riêng. Cho phép xuất hẹp hàm đọc khả dụng hiện có qua `n6_framework/configuration/` nhận kết nối của bên gọi. Quyết định mức hiệu lực vẫn do N6.
- **Ca 17.** Dùng Workspace đã chạy migration M2 `0002` thật. Chạy biên mở N1 với danh mục của bản chỉ biết M2 `0001`, kiểm lỗi `vault.format_newer` chỉ đúng `m02_wiki/2` và đối chiếu byte Workspace, sổ và dữ liệu. Dùng cùng hạ tầng thử ghi ở P-M03.

## Dữ liệu

Migration `m02_wiki/0002`: tạo `wiki_attribute_defs`, `wiki_attribute_options`, `wiki_attribute_refs` (kèm chỉ mục FK ghép `(target_id, target_kind)`); thêm 3 cột vào `wiki_sections`. Nạp sẵn định nghĩa mặc định của app (những trường đang nằm trong mã) bằng ca dùng khi tạo phạm vi, không bằng dữ liệu cố định trong migration (không sửa migration đã có). Phục hồi khi lỗi: bất biến 6, 9.

## Miền hỗ trợ

- Trong miền: Unicode hợp lệ ở tên trường, tên tùy chọn, tên mục con (N3: giữ byte, không chuẩn hóa tên); kho cục bộ ở NTFS (MHT-07 đến 11 áp dụng cho bản làm việc).
- **Ngoài miền:** trang giải thích tùy chọn, bảng tra, dự kiến, hồ sơ con theo mẫu (để sau); gom 8 nhóm A9 khi đọc; đổi kiểu trường đã có giá trị; xóa định nghĩa; nhập gói Wiki (phiếu gói); chiếu tìm kiếm khi đổi tên (phiếu chiếu Wiki); phần theo mốc của M7.

## Tiến độ

- [x] Kế hoạch (phiếu Đầu nhóm: bất biến nói lại kèm ví dụ số, ca đỏ cho từng ô Bảng ca; phiên đầu chỉ nộp kế hoạch)
- [x] Migration `0002` và khai báo bảng; ca 15 đến 17
- [x] Định nghĩa, tùy chọn: ca 1 đến 6
- [x] Giá trị `ref` và đích: ca 7 đến 9, 19
- [x] Mục con: ca 10 đến 14, 18
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] 19 ca có bộ thử, đỏ trước khi sửa (ca hồi quy ghi trong bộ thử)
- [x] Các lệnh kiểm ở `AGENTS.md` và `kiem_tra.py` đạt
- Điều kiện chuyển PR sang duyệt là CI 5/5, xem [kết quả CI trên PR #174](https://github.com/nguyenvanhoang0/Lilikan/pull/174/checks).
- [x] Bàn giao nêu tên các bảng, cột, ca dùng và ghi chú cho phiếu hợp đồng đọc, chiếu tìm kiếm, M7

## Không làm

Gộp hồ sơ và xóa vĩnh viễn đích `ref` (P-M12); hợp đồng đọc `wiki.v1` mới; chiếu tìm kiếm; giao diện; M7 và nhận diện phần tử theo nhánh; codec gói Wiki.

## Bàn giao

- **Đã đọc 12/12 mục bước + 5/5 mục phiếu**, thêm 1/1 Rust và 5/5 mục Tiếp tục. Đọc thêm `duyet-pr.md` §1–6, bảng độ sâu §7, `docs/AGENTS.md` phần đầu tài liệu, DDL `objects` và dữ liệu mẫu để tự duyệt. Đối chiếu quyết định P-T04, #174, #177 và #187. Đọc các dòng đổi về CI ngày 13/12 để áp dụng khi theo dõi PR.
- **Đã xong** · Migration `0002` thêm `wiki_attribute_defs.ref_kind`, `wiki_attribute_options.option_id`, `wiki_attribute_refs.(target_id, target_kind)` và `wiki_sections.{name,parent_section_code,hidden}`. Ca dùng `initialize_scope`, `create_definition`, `set_attribute`, `get_attribute`, `create_subsection`, `suggest_sections` giữ các bất biến khi đổi tên, ẩn, dời mục hoặc ngắt lượt ghi. Nạp lại giữ `role` của Hạnh và mọi định nghĩa đã sửa. #177 chốt `conflict.state` khi đổi kiểu đã dùng, thay `input.invalid` trong bình luận xác nhận. Đích thiếu trả `notfound.object`, đích sai loại trả `input.invalid`.
- **Kiểm** · 19 ca M2 gồm đối chứng `0001` và điểm P-A14 khi tạo hoặc thay đích. Lõi cũ từ chối kho thật `0002` mà không ghi. Bốn ca N1 dùng bộ kiểm sổ migration và sổ chủ sở hữu đã gộp qua #187. Rust 592 đạt, 3 bỏ qua theo cấu hình. DDL 2.312 đạt, hợp đồng 222 đạt, mọi bộ kiểm trong `tools/` và ba lệnh kiểm app đều đạt. Xem [CI của PR #174](https://github.com/nguyenvanhoang0/Lilikan/pull/174/checks).
- **Còn mở** · Duyệt mã vòng 1. Phiếu nối gọi `initialize_scope` lúc mở kho ghi được và tạo Truyện. `wiki.v1` dùng ID tùy chọn và nhãn hiện hành, chiếu Wiki tra ngược ID kể cả mục ẩn, M7 dùng quy tắc đích có kiểu. P-M12 xử lý vòng đời đích.
- **Tiêu hao** · 4 phiên. Thiếu số đo hạn mức 5 giờ và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

- Nếu Truyện tham chiếu định nghĩa ở Thư viện, áp dụng qua cơ chế chia sẻ nào? Hiện giá trị tra từ điển theo phạm vi sở hữu của hồ sơ.
