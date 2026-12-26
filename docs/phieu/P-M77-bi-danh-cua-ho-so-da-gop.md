# P-M77 · Tên khác của hồ sơ gồm cả bí danh của hồ sơ đã gộp vào

- **Tạo lúc** 2026-12-25 15:02 (UTC+07:00)
- **Ảnh hưởng đến** `m02_wiki`; danh sách và trang hồ sơ của [P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md) khi nối (P-B47, dự kiến).
- **Bản sửa của** Không có. Câu 1 của lượt duyệt #835 ([P-M73](P-M73-lenh-doc-wiki-day-du.md)). Chủ dự án đồng ý 25/12 14:56. Sửa 25/12 (TL) theo mô phỏng #876, chủ dự án đồng ý 21:22: ca 6 đặt thẳng trạng thái đã xóa vĩnh viễn để bắt đúng điều kiện mới.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Mô phỏng** #876 đã duyệt 25/12 · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M73](P-M73-lenh-doc-wiki-day-du.md) đã gộp #835); **Mở khóa** P-B47 (dự kiến)

## Mục lục đọc

**6 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M77`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 22–31 | 22–31 | 46 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/read_model.rs` | dòng 195–235 | 195–235 | 203 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/tests/read_model.rs` | dòng 243–315 | 243–315 | 253 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/lifecycle/purge.rs` | dòng 60–95 | 60–95 | 194 |
| 5 | `app/src/lib/features/wiki-browse/sample.ts` | dòng 192–210 | 192–210 | 69 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/tests/read_model.rs` | dòng 693–716 | 693–716 | 108 |


## Mục tiêu

«Sáu lái đò» có bí danh «Tư Đò». Tác giả gộp hồ sơ này vào «Ông Sáu». Mở danh sách Wiki, gõ «Tư Đò»: ra Ông Sáu, và dòng tên khác của Ông Sáu có cả «Sáu lái đò (đã gộp)» lẫn «Tư Đò (đã gộp)», nên tác giả hiểu vì sao tìm ra. Hoàn tác gộp thì cả hai tên biến khỏi Ông Sáu.

Hiện nay lõi chỉ trả tên chính của hồ sơ đã gộp, trong khi dữ liệu mẫu của màn P-B65 đã hiện cả hai.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho trước khi đọc, rồi hoàn tác gộp | như Mục tiêu; hai tên `merged = true` |
| 2 | A có bí danh «a», gộp vào B có bí danh «b», rồi B gộp vào C | C có A, a, B, b, đều `merged = true` |
| 3 | Bí danh của hồ sơ đã gộp trùng từng ký tự với bí danh của Ông Sáu | một dòng, `merged = true` |
| 4 | Bí danh của hồ sơ đã gộp trùng tên chính của Ông Sáu | không có trong danh sách |
| 5 | Hồ sơ đã gộp có tên chờ duyệt và tên bị bỏ | hai tên này không có |
| 6 | Hồ sơ đã gộp bị xóa vĩnh viễn: qua hàm xóa, và đặt thẳng `lifecycle = 'purged_stub'` mà còn dòng `wiki_names` | không còn tên nào của nó |
| 7 | Hai hồ sơ đã gộp cùng có bí danh «Tư Đò» | một dòng |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/read_model.rs` và `tests/read_model.rs`; `app/src/lib/types/gen/WikiOtherName.ts` do bộ thử sinh lại vì đổi chú thích. Không migration, không lệnh mới, không đổi hình dạng Res.

## Hợp đồng

- `read_other_names`: thêm một nhánh vào `names`, lấy `wiki_names` đã xác nhận (`review_code = 'confirmed'`) của mọi hồ sơ trong `merged`, `merged = 1`, cùng điều kiện `lifecycle <> 'purged_stub'` với tên chính. TL đã thử trên `a97054c`: mọi ca cũ của `m02_wiki` vẫn đạt.
- `merged` nay có nghĩa «tên đến từ một hồ sơ đã gộp vào», là tên chính hoặc bí danh. Sửa chú thích của trường. Quy tắc trùng giữ như P-M73: một dòng, `merged = true` thắng.
- Vẫn một câu đọc cho cả lô hồ sơ.
- Không lọc hồ sơ trung gian ở Lưu trữ trong chuỗi gộp, giữ như P-M73; `wiki_profile_find` lọc chặt hơn, là chủ ý, không sửa ở phiếu này.
- [P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) cũng sửa `read_model.rs`; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: như P-M73; phạm vi tới 5.000 hồ sơ.
- Ngoài miền: nêu bí danh đến từ hồ sơ nào.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Câu đọc và chú thích
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bảy ca của Bảng ca đạt; ca 1, 2, 3, 7 đỏ trước khi sửa.
- [ ] Bộ thử của P-M73 đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tên loại tự đặt của Thư viện trong danh sách theo Truyện (làm cùng phiếu tạo loại); đổi `wiki.v1`; giao diện.

## Bàn giao
