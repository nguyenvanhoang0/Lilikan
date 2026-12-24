# P-D08 · Dữ liệu mẫu đợt 4: nơi chốn, cấp bậc, kỹ năng và giới tính

- **Tạo lúc** 2026-12-24 08:50 (UTC+07:00)
- **Ảnh hưởng đến** mẫu «Mùa gió chướng» ở `app/src/lib/samples/`, giao diện tab Quan hệ (8A-8 của [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md)).
- **Bản sửa của** Không có. Phần M3 mà [P-D07](P-D07-du-lieu-mau-dot-4.md) chưa có, vì các phiếu nơi chốn, cấp bậc, kỹ năng, giới tính viết sau. Báo cáo định kì 24/12 03:30 mục 1; chủ dự án đồng ý 08:26 tách phiếu riêng để P-D07 không phải chờ thêm.

- **Làn** D · **Bước** Đợt 4 (4-D) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-D07](P-D07-du-lieu-mau-dot-4.md) (loại quan hệ, Lưu trữ trong mẫu), [P-M53](P-M53-cay-noi-chon.md), [P-M54](P-M54-thang-cap-bac.md), [P-M55](P-M55-cay-ky-nang.md), [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md); **Mở khóa** 8A-8 (Kế hoạch đợt 4)

## Mục lục đọc

**6 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D08`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-D07-du-lieu-mau-dot-4.md` | dòng 44–51 | 44–51 | 173 |
| 2 | `docs/phieu/P-M53-cay-noi-chon.md` | dòng 31–37 | 31–37 | 331 |
| 3 | `docs/phieu/P-M54-thang-cap-bac.md` | dòng 32–40 | 32–40 | 387 |
| 4 | `docs/phieu/P-M55-cay-ky-nang.md` | dòng 29–39 | 29–39 | 370 |
| 5 | `docs/phieu/P-M60-gioi-tinh-cua-nhan-vat.md` | dòng 32–40 | 32–40 | 300 |
| 6 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | dòng 105–198 | 105–198 | 509 |

## Mục tiêu

Giao diện tab Quan hệ dựng trên mẫu «Mùa gió chướng» mà không phải tự bịa dữ liệu. Mẫu có hai Chương, nên mọi mốc nằm ở «Bên kia mùa nước lớn» (Chương thứ nhất) và «Cầu Bến Gió» (Chương thứ hai).

- **Nơi chốn (P-M53):** thêm hai hồ sơ Nơi chốn «Làng Hạ» và «Châu Hải Đông»; Bến Gió nằm trong Làng Hạ, Làng Hạ nằm trong Châu Hải Đông. Hạnh ở Bến Gió đã có từ P-D07. Mở cây thấy ba tầng.
- **Cấp bậc (P-M54):** hệ «Tay nghề sông nước» cho Nhân vật, ba bậc Phụ chèo, Tay lái, Lái cả. Ông Sáu giữ bậc Lái cả từ Chương thứ nhất và **rời hệ** ở Chương thứ hai (`rank_id` trống); Hạnh lên Phụ chèo ở Chương thứ hai.
- **Kỹ năng (P-M55):** cây «Nghề sông» theo hình ca Mục tiêu của P-M55: gốc Chèo xuồng; Đọc con nước cần Chèo xuồng; Vượt nước lớn cần cả Đọc con nước lẫn Bơi. Hạnh học Chèo xuồng ở Chương thứ nhất, học Vượt nước lớn ở Chương thứ hai khi còn thiếu Đọc con nước và Bơi. Ông Sáu có Đọc con nước ở Chương thứ nhất, mất ở Chương thứ hai.
- **Giới tính (P-M60):** Hạnh `female`, Ông Sáu `male`; «Sáu lái đò» đã gộp để trống.

## Phạm vi sửa

`app/src/lib/samples/` (dữ liệu và bộ thử dữ liệu). Thư mục thuộc làn B: ngoại lệ như P-D06, P-D07, chỉ dữ liệu mẫu, ghi lý do trong PR. Không sửa thành phần, cầu hay `types/gen`.

## Hợp đồng

- Giữ mọi quy tắc của P-D07: hình dạng theo cột DDL sau các migration ở Cần có trước, mã từ `danh_muc_ma.toml`, nối đuôi, giữ dữ liệu cũ, mọi ID tham chiếu có trong mẫu, gọi Chương bằng tên.
- `objects` cho hồ sơ mới (`wiki_profile`), hệ (`rel_rank_system`), cây (`rel_skill_tree`), quan hệ «nằm trong» (`rel_relation`). Bậc và kỹ năng không có dòng `objects`.
- Số hồ sơ của mẫu tăng từ 6 lên 8: bộ thử của P-D06 hay ca giao diện nào ghi cứng số 6 thì sửa đúng con số đó, nêu trong PR.
- Kết quả suy ra (tầng của cây, bậc tại mốc, điều kiện còn thiếu) không lưu thành trường; bộ thử dữ liệu chỉ kiểm hàng gốc.

## Miền hỗ trợ

MHT-02. Ngoài miền: nhiều hệ, luật nối hệ, nhánh ngữ cảnh.

## Tiến độ

- [ ] Dữ liệu bốn phần
- [ ] Bộ thử dữ liệu, Bàn giao

## Nghiệm thu

- [ ] Đủ các mục ở Mục tiêu, tên hồ sơ, hệ, bậc, kỹ năng đúng như ghi.
- [ ] Bộ thử dữ liệu đỏ khi đổi một ID tham chiếu thành ID không có, thử ở từng bảng mới; khi hai lần giữ bậc trùng mốc; khi điều kiện học khép vòng.
- [ ] Tên cột từng bảng mới khớp DDL sau migration.
- [ ] `pnpm` lint, check, test và các lệnh kiểm ở `AGENTS.md` đạt, CI xanh.

## Không làm

Cây gia đình và xưng hô (phiếu suy ra quan hệ chưa viết); cầu mẫu cho lệnh; giao diện.

## Bàn giao
