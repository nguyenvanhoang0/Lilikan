# P-M03 · Quan hệ: họ 17 «Khác» cho loại quan hệ tự đặt

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N8) · **Trạng thái** dang_lam · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-T04](P-T04-thao-luan-du-lieu-wiki-linh-hoat.md) (chủ dự án chốt 12/12); **Mở khóa** phiếu khung M03 và mọi phiếu có loại quan hệ tự đặt

## Mục lục đọc

**4 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M03`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.2. Ba tầng và 16 họ | 203–229 | 662 |
| 2 | `docs/phat-trien/sqlite/workspace/m03_rel/0001_khoi_tao.sql` | toàn tệp | 1–286 | 1.827 |
| 3 | `docs/phat-trien/Lilikan-Phan-tich-Wiki-linh-hoat-va-goi-2026-12-10.md` | Đã chốt 12/12 (P-T04) | 9–24 | 309 |
| 4 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Hiệu chỉnh so với bản tổng hợp gốc | 32–38 | 177 |

Ngoài bảng: `docs/phat-trien/sqlite/README.md` (quy tắc migration, khoảng số); `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` (migration chạy trong **một giao dịch**, kiểm sổ trước); `docs/phat-trien/sqlite/danh_muc_ma.toml` mục `[m03.relation]` (TL thêm 12/12).

## Mục tiêu

Tác giả tự đặt được loại quan hệ thuộc họ 17 «Khác» (chỉ hiển thị và tra cứu); kho đã có dữ liệu nâng lên được mà **không mất cạnh nào, không đổi ID loại nào**. Kiểm bằng: kho ở `0001` có 2 cạnh và 1 mục tiêu cùng trỏ một `type_id` → sau `0002` vẫn 2 cạnh, 1 mục tiêu cùng trỏ đúng `type_id` đó, `PRAGMA foreign_key_check` rỗng.

## Đã chốt (12/12, thảo luận P-T04, chủ dự án đồng ý)

- Thêm họ 17 «Khác». DDL `rel_types.family_no` đổi từ `CHECK (BETWEEN 1 AND 16)` sang `CHECK (family_no >= 1)`; tập họ hợp lệ nằm ở `danh_muc_ma.toml` `[m03.relation] family_no` (1 đến 17), app kiểm theo đó. **Không** thêm bảng danh mục họ.
- Họ 17: chỉ hiển thị và tra cứu. Loại quan hệ họ 17 phải có `transitive = 0`, `acyclic = 0`, `must_coexist = 0`, `min_age_gap` rỗng, `half_edge = 0`; ca dùng từ chối khác đi.
- Migration `workspace/m03_rel/0002_ho_17_khac.sql` (không sửa `0001`) dựng lại `rel_types`. Hai bảng khác trỏ vào nó: `rel_relations.type_id` (dòng 35 của `0001`) và `wanted_type_id` (dòng 206). Bộ chạy migration chạy trong **một giao dịch**, nên `PRAGMA foreign_keys = OFF` không dùng được; người làm dùng cách dựng lại bảng của SQLite trong giao dịch (`PRAGMA defer_foreign_keys = ON`, tạo bảng mới, chép, bỏ bảng cũ, đổi tên, tạo lại chỉ mục) và **chứng minh bằng ca đỏ trước**. Nếu cách này không chạy được dưới bộ chạy hiện tại thì dừng ở kế hoạch và ghi **Cần chốt**, không sửa bộ chạy.
- Gói dùng mã họ và ID loại; bộ đọc cũ gặp mã họ 17 báo thiếu hỗ trợ (phiếu gói, ngoài phiếu này).

## Bất biến

1. **Nâng cấp không mất dữ liệu.** Ví dụ: kho `0001` có 5 loại, 2 cạnh, 1 mục tiêu → sau `0002` vẫn 5 loại, 2 cạnh, 1 mục tiêu, cùng ID.
2. **Khóa ngoại nguyên vẹn sau dựng lại.** Ví dụ: `PRAGMA foreign_key_check` rỗng trước và sau; `rel_relations.type_id` và `wanted_type_id` vẫn trỏ đúng hàng.
3. **Kho nâng cấp và kho mới cùng lược đồ.** Ví dụ: so `sqlite_schema` của hai đường (bỏ thứ tự) → giống nhau, kể cả chỉ mục.
4. **Họ 17 không suy luận.** Ví dụ: tạo loại họ 17 có `transitive = 1` → từ chối; họ 18 → từ chối (ngoài `[m03.relation]`).
5. **Lỗi giữa migration không để nửa chừng.** Migration chạy một giao dịch: lỗi ở bước nào thì kho còn ở `0001`, mở lại không lỗi. Ví dụ: ngắt sau khi chép, trước đổi tên → mở lại ở `0001`, dữ liệu đủ.
6. **Bản cũ mở kho mới thì từ chối.** Kho ở `0002` mở bằng bản chỉ biết `0001` → `vault.format_newer`, không ghi.

## Bảng ca

| # | Ca | Kết quả bắt buộc |
|---|---|---|
| 1 | Nâng kho `0001` (5 loại, 2 cạnh, 1 mục tiêu cùng trỏ một `type_id`) | Số hàng và ID giữ nguyên; `foreign_key_check` rỗng |
| 2 | Dựng kho mới thẳng ra `0002` | Lược đồ khớp ca 1 |
| 3 | Nâng kho `0001` rỗng | Thành công; lược đồ khớp ca 2 |
| 4 | Ngắt giữa migration (điểm ngắt P-A14 hoặc lỗi giả) | Kho còn ở `0001`; mở lại nâng được |
| 5 | Tạo loại họ 17 hợp lệ | Thành công |
| 6 | Tạo loại họ 17 có `transitive = 1`, `acyclic = 1`, `must_coexist = 1`, `min_age_gap`, hoặc `half_edge = 1` | Từ chối từng trường hợp |
| 7 | Tạo loại họ 0 hoặc 18 | Từ chối (ngoài `[m03.relation]`) |
| 8 | Mở kho `0002` bằng bản chỉ biết `0001` | `vault.format_newer`; không ghi |
| 9 | Chỉ mục của `rel_types` sau dựng lại | Đủ như `0001` (so `sqlite_schema`) |
| 10 | Nâng kho có hàng `rel_types` họ 1 đến 16 | Mọi `family_no` giữ nguyên |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m03_rel/0002_ho_17_khac.sql` (mới); `docs/phat-trien/sqlite/so_chu_so_huu.toml`, `cot_json.toml` nếu cần (chỉ thêm); `crates/lilikan-core/src/modules/m03_rel/` (kiểm họ theo `[m03.relation]` khi tạo loại, bộ thử nâng cấp). Không chạm `migration.rs` và `n1_vault/` (chỉ đọc), `app/`, `src-tauri/`.

## Hợp đồng

Không đổi. Mã họ theo `[m03.relation] family_no` (TL thêm 12/12).

## Dữ liệu

Migration `m03_rel/0002` dựng lại `rel_types`. Phục hồi khi lỗi: bất biến 5.

## Miền hỗ trợ

- Trong miền: kho `0001` do chính app tạo (MHT-02), nâng cấp trên NTFS cục bộ.
- **Ngoài miền:** kho `0001` bị sửa tay ngoài app; suy luận trên họ 17; bảng danh mục họ; nhập gói có họ 17 vào bản app cũ (báo thiếu hỗ trợ, không ghi).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế N8: ca đỏ cho 10 ô, cách dựng lại trong giao dịch)
- [ ] Migration `0002` và ca 1 đến 4, 8 đến 10
- [ ] Kiểm họ khi tạo loại: ca 5 đến 7
- [ ] Ghi Bàn giao (nêu cách dựng lại bảng đã dùng)

## Nghiệm thu

- [ ] 10 ca có bộ thử, đỏ trước khi sửa
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt, `kiem_tra.py` đạt, CI xanh

## Không làm

Bảng danh mục họ; suy luận trên họ 17; giao diện tạo loại; gói Wiki; sửa bộ chạy migration.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 4/4 mục phiếu và 1/1 mục Rust. Đọc thêm các mục nghiệp vụ của phiếu để lập kế hoạch, mẫu PR và khung Bàn giao/Phiếu Cơ chế trong `phieu-viec.md` để ghi trạng thái, Thiết kế SQLite §3 để đối chiếu giao dịch, mục Q3 ở #162 và PR #170 để đối chiếu quyết định, các dòng danh mục và hợp đồng liên quan để xác định đầu vào và mã lỗi.
- **Đã xong** Kế hoạch cho 6 bất biến và 10 ô Bảng ca trên PR nháp. Phiếu đang ở `dang_lam`.
- **Kiểm** `quick_check.py` đạt 2/2. Thăm dò trong bộ nhớ bằng SQLite nhúng 3.51.3 và DDL `0001` của M3. Hai lần `foreign_key_check` đều rỗng, trước và sau dựng lại. `COMMIT` báo `SQLITE_CONSTRAINT_FOREIGNKEY` (787). Rollback giữ lược đồ `0001` và đủ 5 loại, 2 cạnh, 1 mục tiêu.
- **Còn mở** Chờ xác nhận kế hoạch và lựa chọn cách dựng lại bảng. Các ca nghiệm thu sẽ chạy trong phiên viết mã.
- **Tiêu hao** 1 phiên. Chưa có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án · Cần chốt**

Với 2 cạnh và 1 mục tiêu còn trỏ cùng `type_id`, chuỗi `defer_foreign_keys = ON` → tạo bảng → chép → bỏ bảng cũ → đổi tên → tạo chỉ mục vẫn lỗi ở `COMMIT`. Xin chốt cách dựng lại trong giao dịch hiện hành, giữ cả hai khóa ngoại và đủ dữ liệu theo bất biến 1–3, 5.
