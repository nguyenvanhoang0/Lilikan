# P-D08 · Dữ liệu mẫu đợt 4: nơi chốn, cấp bậc, kỹ năng và giới tính

- **Tạo lúc** 2026-12-24 08:50 (UTC+07:00)
- **Ảnh hưởng đến** mẫu «Mùa gió chướng» ở `app/src/lib/samples/`, giao diện tab Quan hệ (8A-8 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md)).
- **Bản sửa của** Không có. Phần M3 mà [P-D07](P-D07-du-lieu-mau-dot-4.md) chưa có, vì các phiếu nơi chốn, cấp bậc, kỹ năng, giới tính viết sau. Báo cáo định kì 24/12 03:30 mục 1; chủ dự án đồng ý 08:26 tách phiếu riêng để P-D07 không phải chờ thêm. Sửa 24/12 (TL) theo mô phỏng #749, chủ dự án đồng ý 14:18: phạm vi hai tệp bộ thử giao diện, bảy ca phải sửa, loại quan hệ «nằm trong», ba bảng của giới tính. Khi mở phiếu, thay hàng 6 của Mục lục bằng migration mới của P-M54, P-M55.

- **Làn** D · **Bước** Đợt 4 (4-D) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #749 đã duyệt 24/12 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-D07](P-D07-du-lieu-mau-dot-4.md) (loại quan hệ, Lưu trữ trong mẫu), [P-M53](P-M53-cay-noi-chon.md), [P-M54](P-M54-thang-cap-bac.md), [P-M55](P-M55-cay-ky-nang.md), [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md); **Mở khóa** 8A-8 (Kế hoạch đợt 4)

## Mục lục đọc

**7 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D08`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-D07-du-lieu-mau-dot-4.md` | dòng 44–51 | 44–51 | 173 |
| 2 | `docs/phieu/P-M53-cay-noi-chon.md` | dòng 31–37 | 31–37 | 331 |
| 3 | `docs/phieu/P-M54-thang-cap-bac.md` | dòng 32–40 | 32–40 | 387 |
| 4 | `docs/phieu/P-M55-cay-ky-nang.md` | dòng 29–39 | 29–39 | 370 |
| 5 | `docs/phieu/P-M60-gioi-tinh-cua-nhan-vat.md` | dòng 32–40 | 32–40 | 300 |
| 6 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 105–198 | 105–198 | 509 |
| 7 | `app/src/lib/samples/workspace-round-three.test.js` | dòng 32–198 | 32–198 | 473 |

## Mục tiêu

Giao diện tab Quan hệ dựng trên mẫu «Mùa gió chướng» mà không phải tự bịa dữ liệu. Mẫu có hai Chương, nên mọi mốc nằm ở «Bên kia mùa nước lớn» (Chương thứ nhất) và «Cầu Bến Gió» (Chương thứ hai).

- **Nơi chốn (P-M53):** thêm hai hồ sơ Nơi chốn «Làng Hạ» và «Châu Hải Đông»; Bến Gió nằm trong Làng Hạ, Làng Hạ nằm trong Châu Hải Đông. Hạnh ở Bến Gió đã có từ P-D07. Mở cây thấy ba tầng.
- **Cấp bậc (P-M54):** hệ «Tay nghề sông nước» cho Nhân vật, ba bậc Phụ chèo, Tay lái, Lái cả. Ông Sáu giữ bậc Lái cả từ Chương thứ nhất và **rời hệ** ở Chương thứ hai (`rank_id` trống); Hạnh lên Phụ chèo ở Chương thứ hai.
- **Kỹ năng (P-M55):** cây «Nghề sông» bốn kỹ năng, theo hình ca Mục tiêu của P-M55: hai gốc Chèo xuồng và Bơi; Đọc con nước cần Chèo xuồng; Vượt nước lớn cần cả Đọc con nước lẫn Bơi. Hạnh học Chèo xuồng ở Chương thứ nhất, học Vượt nước lớn ở Chương thứ hai khi còn thiếu Đọc con nước và Bơi. Ông Sáu có Đọc con nước ở Chương thứ nhất, mất ở Chương thứ hai.
- **Giới tính (P-M60):** Hạnh `female`, Ông Sáu `male`; «Sáu lái đò» đã gộp để trống. Ba bảng `wiki_attribute_defs`, `wiki_attribute_options`, `wiki_attributes`, chỉ cho Truyện «Mùa gió chướng» và chỉ trường `gender`; giá trị là **ID của lựa chọn** mang mã `female`, `male`, không phải chữ đó.

## Phạm vi sửa

`app/src/lib/samples/` (dữ liệu và bộ thử dữ liệu); `app/tests/wiki-browse.spec.js`, `app/tests/wiki-edit.spec.js`, chỉ sửa con số và danh sách tên của sáu ca nêu ở Hợp đồng. Thư mục thuộc làn B: ngoại lệ như P-D06, P-D07, chỉ dữ liệu mẫu, ghi lý do trong PR. Không sửa thành phần, cầu hay `types/gen`.

## Hợp đồng

- Giữ mọi quy tắc của P-D07: hình dạng theo cột DDL sau các migration ở Cần có trước, mã từ `danh_muc_ma.toml`, nối đuôi, giữ dữ liệu cũ, mọi ID tham chiếu có trong mẫu, gọi Chương bằng tên.
- `objects` cho hồ sơ mới (`wiki_profile`), hệ (`rel_rank_system`), cây (`rel_skill_tree`), loại quan hệ «nằm trong» (`rel_type`, mã `inside`), hai quan hệ «nằm trong» (`rel_relation`, **không có khoảng**, tức suốt Truyện). Bậc và kỹ năng không có dòng `objects`.
- Số hồ sơ của mẫu tăng từ 6 lên 8. Mô phỏng đã thêm thử hai hồ sơ và thấy đúng bảy ca đỏ; sửa số và danh sách tên của bảy ca này, nêu trong PR, không sửa ca nào khác:
  - `workspace-round-three.test.js`: «P-D06 provides six wiki profiles…» (6 thành 8).
  - `wiki-browse.spec.js`: «finds a merged name…», «filters by source and by an author-made type» (danh sách tên), «each situation shows its own sentence» (5 thành 7).
  - `wiki-edit.spec.js`: «leaving the name box lists the profile…», «splits a written item into its own profile…» (danh sách tên), «Enter while composing neither names the page…» (3 thành 5).
  - [P-B84](P-B84-bo-cong-cu-cua-truyen.md) đã gộp trước thì số hồ sơ ở dòng Giữ của nó cũng thành 7; bộ thử đó đếm từ mẫu thì không phải sửa.
- Kết quả suy ra (tầng của cây, bậc tại mốc, điều kiện còn thiếu) không lưu thành trường; bộ thử dữ liệu chỉ kiểm hàng gốc.

## Miền hỗ trợ

MHT-02. Ngoài miền: nhiều hệ, luật nối hệ, nhánh ngữ cảnh.

## Tiến độ

- [ ] Dữ liệu bốn phần
- [ ] Bộ thử dữ liệu, Bàn giao

## Nghiệm thu

- [ ] Đủ các mục ở Mục tiêu, tên hồ sơ, hệ, bậc, kỹ năng đúng như ghi.
- [ ] Bộ thử dữ liệu đỏ khi đổi một ID tham chiếu thành ID không có, thử ở từng bảng mới; khi hai lần giữ bậc trùng mốc; khi điều kiện học khép vòng qua ba kỹ năng; khi «nằm trong» khép vòng; khi `rank_id` thuộc hệ khác; khi giá trị `gender` là chữ thay vì ID lựa chọn.
- [ ] Tên cột từng bảng mới khớp DDL sau migration, kiểm bằng cách **chạy các migration** trong SQLite của Node, không tách câu `CREATE TABLE` (cách đó bỏ sót cột thêm sau).
- [ ] `pnpm` lint, check, test và các lệnh kiểm ở `AGENTS.md` đạt, CI xanh.

## Không làm

Cây gia đình và xưng hô (phiếu suy ra quan hệ chưa viết); cầu mẫu cho lệnh; giao diện.

## Bàn giao
