# P-M53 · Cây nơi chốn: nằm trong, giáp, ai và tổ chức nào ở đâu

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** cách xem Nơi chốn của sơ đồ (8A-8), `rel.v1` không đổi.
- **Bản sửa của** Không có. Phần nơi chốn của hàng 8A-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. Cây gia đình và xưng hô để phiếu sau [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md). Sửa 23/12 (TL) theo báo cáo định kì 10:30, chủ dự án đồng ý 14:01: biên ở Chương đã Lưu trữ.

- **Làn** D · **Bước** Đợt 4 (8A) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M42](P-M42-quan-he-truc-tiep.md) đã gộp); **Mở khóa** 8A-7, 8A-8 (Kế hoạch đợt 4)

## Mục lục đọc

**5 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M53`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.4. Năm cách xem | 258–271 | 286 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 44–66 | 44–66 | 38 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 21–94 | 21–94 | 263 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/graph.rs` | dòng 95–111 | 95–111 | 97 |
| 5 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 152–194 | 152–194 | 263 |

## Mục tiêu

«Bến Gió» nằm trong «Làng Hạ», «Làng Hạ» nằm trong «Châu Hải Đông». Hạnh đang ở Bến Gió từ Chương 1 tới 9, từ Chương 10 ở Chợ Đêm. Tác giả xem cây tại Chương 5: ba nơi đúng tầng, Hạnh ở Bến Gió; tại Chương 12: Hạnh ở Chợ Đêm. Hỏi ai ở Làng Hạ tại Chương 5 thì có Hạnh, ghi rõ là ở nơi bên trong.

## Bất biến

1. **Chỉ đọc.** Cây tính từ quan hệ loại mẫu `inside`, `adjacent`, `located`, `stay` (theo `builtin_code`, không theo tên). Loại tự đặt không vào cây.
2. **Tại một Chương hoặc cả Truyện.** Cho Chương: lấy quan hệ có khoảng phủ Chương đó, biên cuối theo Chương tính trọn (P-M42). Không cho Chương: lấy mọi quan hệ đang dùng.
3. **Không chắc thì nói rõ.** Khoảng có biên `unknown`, `scene` hoặc `world` không so được với Chương: vẫn trả, `certain = false`. Biên ở Chương, cảnh đã Lưu trữ hay đã mất cũng vậy. Có một nơi chứa chắc chắn thì các nơi chứa không chắc nằm ở `other_parents`, không dời nút.
4. **Mọi hồ sơ Nơi chốn đều có trong cây.** Nơi chưa có nơi chứa là gốc. Nơi chứa đang Lưu trữ thì nơi bên trong thành gốc; hồ sơ Lưu trữ không hiện.
5. **Không treo vì dữ liệu lạ.** Gặp vòng (do hai khoảng không chắc) thì cắt ở cạnh không chắc, mỗi nơi xuất hiện đúng một lần.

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
| 8 | Đổi tên loại mẫu «nằm trong» | cây không đổi |
| 9 | Bến Gió nằm trong Làng Hạ từ Chương 3, Chương 3 vào Lưu trữ; xem Chương 5 | có, `certain = false` |
| 10 | 600 nơi, sâu 8 tầng | đủ 600, một lượt đọc hồ sơ mỗi 500 nơi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m03_rel/` (tệp mới và bộ thử). Không migration, không đổi ca dùng ghi, không lệnh Tauri.

## Hợp đồng

- `place_tree(tx, wiki, context, at: Option<ChapterId>) -> Vec<PlaceNode>`, theo thứ tự duyệt cây: `profile_id`, `title`, `parent_id`, `depth`, `relation_id`, `certain`, `other_parents`, `adjacent`.
- `place_path(tx, wiki, context, profile_id, at)`: từ nơi gần nhất ra ngoài; nhận hồ sơ Nơi chốn, Nhân vật, Tổ chức.
- `occupants(tx, wiki, context, place_id, at)`: Nhân vật (`stay`) và Tổ chức (`located`) ở nơi đó hoặc nơi bên trong; mỗi dòng có `at_place_id`.
- Tên và loại hồ sơ đọc qua `wiki.v1.profiles_list`, `resolve`. Đọc không chặn khi `wiki.rel` tắt, như `list_relations`; Wiki tắt thì `contract.provider_off` đi nguyên.

## Miền hỗ trợ

MHT-02, MHT-05. Tới 2.000 nơi. Ngoài miền: cai quản lan xuống, đường đi, số ngày, hướng giáp ranh (Nâng cao); thời gian thế giới.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Ba hàm đọc, Bàn giao

## Nghiệm thu

- [ ] Mười ca của Bảng ca đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bản đồ; ghi quan hệ (đã có `create_relation`); giao diện.

## Bàn giao
