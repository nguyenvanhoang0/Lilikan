# P-M73 · Lệnh đọc Wiki trả đủ dữ liệu cho danh sách và trang hồ sơ

- **Tạo lúc** 2026-12-24 21:53 (UTC+07:00)
- **Ảnh hưởng đến** `wiki_profile_list`, `wiki_profile_get`; phiếu nối màn Wiki (P-B47, dự kiến); màn [P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md), [P-B66](P-B66-wiki-tao-va-soan-ho-so.md).
- **Bản sửa của** Không có. Danh sách kiểu còn thiếu ở Bàn giao của [P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md). Chủ dự án đồng ý 24/12 21:45. App chưa gọi lệnh nào của Ý tưởng, Wiki, Timeline, Hành trình viết, Đối chiếu bản dịch; đây là một trong các phiếu nối màn đợt 3 với lệnh thật. Sửa 25/12 (TL) theo mô phỏng #801, chủ dự án đồng ý 08:26: bảy loại mặc định khi kho mới chưa có hàng, hình dạng JSON của giá trị, tên khác, bỏ đọc từng dòng, hai tệp mẫu bị vỡ kiểu.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Mô phỏng** #801 đã duyệt 25/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-B42](P-B42-lenh-tauri-wiki.md), [P-M48](P-M48-codec-wiki-ho-so-khong-nhan.md) đã gộp); **Mở khóa** P-B47 (dự kiến)

## Mục lục đọc

**13 mục · khoảng 2.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M73`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 14–40 | 14–40 | 84 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 116–222 | 116–222 | 293 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/wiki_reader.rs` | dòng 273–405 | 273–405 | 500 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 16–68 | 16–68 | 249 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/section.rs` | dòng 185–212 | 185–212 | 138 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 55–82 | 55–82 | 140 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/value.rs` | dòng 170–255 | 170–255 | 285 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/definition.rs` | dòng 76–110 | 76–110 | 115 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle.rs` | dòng 290–312 | 290–312 | 114 |
| 10 | `app/src/lib/features/wiki-browse/sample.ts` | dòng 1–55 | 1–55 | 215 |
| 11 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 226–246 | 226–246 | 40 |
| 12 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 1–75 | 1–75 | 469 |
| 13 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle/purge.rs` | dòng 80–100 | 80–100 | 127 |


## Mục tiêu

Hồ sơ «Ông Sáu» có loại Nhân vật, tóm tắt, bí danh «chú Sáu», đã nhận gộp «Sáu lái đò», có trường Tính cách «Ít nói» trong mục Tính cách. `wiki_profile_list` trả một dòng có tóm tắt, lần sửa cuối, Riêng hay Dùng chung, và hai tên khác, trong đó «Sáu lái đò» mang dấu đã gộp. `wiki_profile_get` trả thêm từng mục kèm trường, nhãn trường và giá trị đã đọc ra chữ. Mở bằng ID cũ của «Sáu lái đò»: trả hồ sơ Ông Sáu kèm dòng «được chuyển từ Sáu lái đò».

Hiện hai lệnh chỉ trả tên, loại, bí danh, nên màn Wiki chưa nối được.

## Bất biến

1. **Thêm, không đổi.** Trường cũ của hai Res giữ tên và nghĩa. Thứ tự, trang, bộ lọc của danh sách giữ nguyên.
2. **Chuyển hướng như `wiki.v1`.** ID đã gộp trả hồ sơ cuối cùng của chuỗi, kèm ID và tên của ID được hỏi.
3. **Không giấu dữ liệu.** Giá trị có mà mục chưa thêm vào trang, mục đang ẩn, trường đã ẩn khỏi từ điển: vẫn trả, kèm cờ ẩn. Giao diện quyết định hiện hay không.
4. **Giá trị kèm chữ để hiện:** lựa chọn kèm tên lựa chọn; tham chiếu kèm tên và loại của đích, đích đã xóa vĩnh viễn thì `purged` và không có tên.
5. **Một giá trị hỏng không làm mất hồ sơ.** Trường không giải mã được trả `value` trống kèm `unreadable = true`; các trường khác vẫn đủ. `wiki_profile_get` không trả `db.integrity` vì một trường.
6. **Lần sửa cuối** là lần mới nhất giữa hồ sơ và các trường của nó.
7. **Đọc một ảnh chụp.** Mỗi lệnh đọc trong một giao dịch, không truy vấn theo từng hồ sơ của trang. `list_profiles` hiện gọi `read_types` cho từng dòng: đổi thành đọc cả lô, giữ chữ ký và kết quả của `wiki.v1`.
8. **Tắt Wiki** như hiện nay: danh sách trả lỗi của bên cung cấp, đọc một hồ sơ vẫn được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Hồ sơ mới, chưa có gì | tóm tắt trống, không mục, không tên khác |
| 3 | Gộp A vào B rồi B vào C; đọc A; liệt kê | C kèm chuyển từ A; dòng C có tên A, B mang dấu gộp |
| 4 | Hoàn tác gộp | hết dấu gộp, hai dòng riêng |
| 5 | Tên đã gộp trùng một bí danh đang có | một tên, có dấu gộp; trùng **tên chính** của hồ sơ thì bỏ |
| 6 | Hồ sơ Dùng chung được Truyện tham chiếu, liệt kê theo Truyện và theo Thư viện | `shared = true` ở cả hai |
| 7 | Mục con, mục đang ẩn, giá trị ở mục chưa thêm | đủ, đúng cha, đúng cờ |
| 8 | Mỗi kiểu: chữ, số kèm đơn vị, ngày, lựa chọn, tham chiếu nhiều đích | đúng giá trị và chữ |
| 9 | Đổi tên lựa chọn, ẩn lựa chọn | tên mới; vẫn trả |
| 10 | Đích tham chiếu ở Lưu trữ; đã gộp; đã xóa vĩnh viễn | tên kèm cờ; ID, tên, loại của hồ sơ giữ lại; `purged` |
| 11 | JSON của một trường hỏng (chèn thẳng ở bộ thử) | như Bất biến 5 |
| 12 | Sửa một trường | lần sửa của danh sách đổi theo |
| 13 | Kho mới chưa có hàng nào ở `wiki_type_catalog`; đổi tên một loại mặc định; loại tự đặt; loại đang ẩn | đủ bảy loại mặc định; tên mới; có trong danh mục, kèm cờ |
| 14 | Lọc theo loại, sang trang hai | như trước phiếu; danh mục chỉ có ở trang đầu |
| 15 | 300 hồ sơ một phạm vi, trang 200 | số câu lệnh SQL không tăng theo số hồ sơ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` (`commands.rs` và phép đọc mới) và bộ thử; `wiki_reader.rs` chỉ đọc loại theo lô; kiểu TS sinh lại; `app/src/lib/features/command-palette/sample.ts`, `wiki-browse/sample.ts` (ngoài làn D, phiếu cho phép): thêm trường mới vào dữ liệu mẫu vì hai kiểu ở đó kế thừa `WikiProfileListItem`; bộ thử adapter của Wiki. Không migration, không lệnh mới, không đổi `wiki.v1`, không đổi ca dùng ghi.

## Hợp đồng

- `WikiProfileListItem` thêm `summary: Option<String>`, `updated_utc_ms`, `shared`, `other_names: [{ text, merged }]`. `shared` là hồ sơ do Thư viện sở hữu. `other_names` là mọi tên đã xác nhận (`review_code = 'confirmed'`) trừ tên chính, và tên chính của các hồ sơ đã gộp vào; so trùng theo chuỗi đúng từng ký tự, trùng thì giữ một và `merged = true` thắng.
- `WikiProfileListRes` thêm `types: [{ code, name, builtin, hidden }]` của phạm vi, chỉ có ở trang đầu (`after` trống): bảy loại ở `[wiki_type]` của danh mục mã ghép với hàng ở `wiki_type_catalog`, hàng trong bảng thắng. Lõi không nạp sẵn bảy loại vào bảng.
- `WikiProfileGetRes` thêm `summary`, `updated_utc_ms`, `shared`, `redirected_from: { id, title }` hoặc trống, `types`, `sections`, `suggestions`.
- `sections`: `{ code, name, parent_code, position, collapsed, hidden, on_page, fields }`; `on_page = false` là mục chỉ có vì có giá trị. `fields`: `{ attribute_id, code, name, kind, unit, hidden, position, updated_utc_ms, unreadable, value }`; `value` là `null` khi trống hoặc `unreadable`, còn lại gắn thẻ `kind`: lựa chọn `{ id, name, hidden }`, tham chiếu `{ targets: [{ id, title, types, archived, purged }] }`; đích đã gộp thì trả ID của hồ sơ giữ lại. Mục xếp theo `position` rồi mã, mục không có trên trang đứng sau; trường xếp theo `position` rồi mã.
- `suggestions`: mục gợi ý theo loại từ `suggest_sections`, gồm cả mục đã có trên trang (giao diện tự lọc); Wiki tắt thì trống.
- `name` trống được khi danh mục của phạm vi không có mã đó; giao diện hiện mã. `redirected_from.title` trống khi hồ sơ đó đã xóa vĩnh viễn.
- Lõi chưa có ca dùng ghi `summary`: bộ thử chèn bằng SQL.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; phạm vi tới 5.000 hồ sơ, hồ sơ tới 200 trường.
- Ngoài miền: trích dẫn và nguồn (lõi chưa có ca dùng); quan hệ, giá trị theo mốc; thẻ của hồ sơ; ảnh bìa.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Danh sách và danh mục loại
- [x] Trang hồ sơ: mục, trường, chuyển hướng
- [x] Bộ thử adapter, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười lăm ca của Bảng ca đạt; ca 1, 3, 5–13, 15 đỏ trước khi sửa.
- [x] Bộ thử của P-B42 đạt, chỉ thêm trường ở chỗ so cả Res.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #835, duyệt vòng 1 Đạt, CI xanh ở `e80b9f0`, gộp `7a9dde7` 25/12)

## Không làm

Lệnh ghi mục và trường, gộp, xem trước chỗ dùng (phiếu lệnh Wiki sau); nối màn (P-B47).

## Bàn giao

- **Đã đọc** 13/13. Đọc thêm vì phiếu sửa hoặc gọi vào: phần còn lại của `m02_wiki/{commands,section,value,definition,catalog,profile}.rs`, `profile/names.rs`; `src-tauri/src/tests/wiki.rs`; mô phỏng #801.
- **Đã xong** `wiki_profile_list` và `wiki_profile_get` trả đủ phần ở mục Hợp đồng, mỗi lệnh một ảnh chụp. Phép đọc mới ở `m02_wiki/read_model.rs`; `list_profiles` đọc loại theo lô. Một trường hỏng (sai JSON, mất lựa chọn, mất định nghĩa, kiểu lạ, tham chiếu thành vòng) chỉ đánh dấu trường đó.
- **Kiểm** 16 bộ thử lõi ở `tests/read_model.rs` (15 đỏ trên hành vi cũ, ca 14 là hồi quy) và 1 bộ thử IPC. `fmt`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `tools/check_*.py`, kiểm và build app đạt; 72 ca Playwright của Wiki và Bảng lệnh đạt. `cargo test`: 3 ca `p_c13_round_*` đỏ vì máy phiên chạy bằng root, chạy dưới `nobody` thì đạt; còn lại đạt. Chờ CI.
- **Chọn hẹp khi phiếu không ghi rõ**
  - Khóa của ba kiểu đơn: `{ kind: "text", text }`, `{ kind: "number", number }`, `{ kind: "date", date }`. Chữ rỗng và tham chiếu không có đích tính là trống (`value = null`).
  - `types` của danh sách vắng hẳn từ trang hai, như `next`. Loại tự đặt xếp sau bảy loại mặc định, theo mã. `other_names` xếp theo chuỗi.
  - Trường mất định nghĩa hoặc kiểu lạ: `kind = null`, `unreadable = true`.
- **Ngoài làn** `wiki-browse/sample.ts`: `WikiOtherName` lấy từ kiểu sinh thay bản khai tay, vì mảng `readonly` của bản cũ không khớp kiểu sinh.
- **Còn mở** Nối màn: P-B47.
- **Tiêu hao** 1 phiên; không đo được % hạn mức trong phiên chạy theo lịch.

**Câu hỏi cho TL:**

1. Bí danh của hồ sơ **đã gộp vào** có vào `other_names` không? Phiếu chỉ nêu tên chính của hồ sơ đó, nên hiện không trả. Ví dụ «Sáu lái đò» có bí danh «Tư Đò»: gộp vào Ông Sáu thì tìm «Tư Đò» vẫn ra Ông Sáu, nhưng danh sách không hiện tên này. Đã tra: Hợp đồng của phiếu, #801, `find_by_name`; dữ liệu mẫu của P-B65 thì có hiện.
2. `types` của `wiki_profile_get` là cả danh mục của phạm vi sở hữu, hay chỉ các loại hồ sơ đang mang? Đã chọn cả danh mục, cùng hình dạng với danh sách. Đã tra: Hợp đồng của phiếu, #801.

**Trả lời (chủ dự án 25/12 14:56).** Bí danh của hồ sơ đã gộp có vào `other_names`, làm ở [P-M77](P-M77-bi-danh-cua-ho-so-da-gop.md). `types` trả cả danh mục: giữ. Tên loại tự đặt của Thư viện trong danh sách theo Truyện: thêm khi viết phiếu tạo loại, tới lúc đó giao diện hiện mã.
