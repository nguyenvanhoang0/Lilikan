# P-M03 · Quan hệ: họ 17 «Khác» cho loại quan hệ tự đặt

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N8) · **Trạng thái** xong · **Nhận** Codex (@nguyenvanhoang0)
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
- Migration `workspace/m03_rel/0002_ho_17_khac.sql` (không sửa `0001`) **đổi cột `family_no`, không dựng lại bảng `rel_types`**: `ALTER TABLE rel_types ADD COLUMN family_no_new INTEGER NOT NULL DEFAULT 1 CHECK (family_no_new >= 1)`, `UPDATE rel_types SET family_no_new = family_no`, `ALTER TABLE rel_types DROP COLUMN family_no` (cột này mang `CHECK` của chính nó nên bỏ được), `ALTER TABLE rel_types RENAME COLUMN family_no_new TO family_no`. Hai bảng trỏ vào `rel_types` (`rel_relations.type_id`, `rel_goals.wanted_type_id`) không bị chạm.
- **TL đã chạy thử cả hai cách** (12/12, SQLite 3.53.1, dữ liệu mẫu cộng thêm 1 cạnh và 1 mục tiêu cùng trỏ một `type_id`, trong giao dịch `BEGIN IMMEDIATE`, `foreign_keys = ON`):
  - **Dựng lại bảng bằng `DROP TABLE` và `RENAME` với `PRAGMA defer_foreign_keys = ON` không chạy được.** `PRAGMA foreign_key_check` rỗng trong giao dịch nhưng `COMMIT` báo `FOREIGN KEY constraint failed`, vì bộ đếm vi phạm hoãn của SQLite không giảm khi bảng cha được tạo lại bằng đổi tên. Cách chuẩn của SQLite cần `PRAGMA foreign_keys = OFF` ngoài giao dịch, mà bộ chạy hiện tại không cho; phiếu này không sửa bộ chạy.
  - **Đổi cột chạy được**: `COMMIT` thành công, số hàng, ID và `foreign_key_check` giữ nguyên, họ 17 chèn được, họ 0 và -1 bị chặn, `ix_rel_types_scope` còn; bản sao `kiem_tra.py` đạt 2.287 ca. SQLite đóng gói theo `rusqlite` 0.39 (`libsqlite3-sys` 0.37) hỗ trợ `DROP COLUMN` (từ 3.35); người làm xác nhận phiên bản thật bằng một ca.
  - **Hai hệ quả phải nêu ở Bàn giao**: (1) `family_no` dời xuống cuối bảng, nên mọi `INSERT` và `SELECT` phải nêu tên cột, không theo vị trí; (2) `DEFAULT 1` còn trong lược đồ (cột `NOT NULL` thêm bằng `ALTER` bắt buộc có mặc định), nên ca dùng luôn truyền `family_no` và có ca kiểm (ca 11).
- Gói dùng mã họ và ID loại; bộ đọc cũ gặp mã họ 17 báo thiếu hỗ trợ (phiếu gói, ngoài phiếu này).

## Bất biến

1. **Nâng cấp không mất dữ liệu.** Ví dụ: kho `0001` có 5 loại, 2 cạnh, 1 mục tiêu → sau `0002` vẫn 5 loại, 2 cạnh, 1 mục tiêu, cùng ID.
2. **Khóa ngoại nguyên vẹn sau đổi cột.** Ví dụ: `PRAGMA foreign_key_check` rỗng trước và sau; `rel_relations.type_id` và `wanted_type_id` vẫn trỏ đúng hàng.
3. **Kho nâng cấp và kho mới cùng lược đồ.** Ví dụ: so `sqlite_schema` của hai đường (bỏ thứ tự) → giống nhau, kể cả chỉ mục.
4. **Họ 17 không suy luận.** Ví dụ: tạo loại họ 17 có `transitive = 1` → `input.invalid`; họ 18 → `input.invalid` (ngoài `[m03.relation]`).
5. **Lỗi giữa migration không để nửa chừng.** Migration chạy một giao dịch: lỗi ở bước nào thì kho còn ở `0001`, mở lại không lỗi. Ví dụ: ngắt sau khi `UPDATE`, trước khi bỏ cột cũ → mở lại ở `0001`, dữ liệu đủ.
6. **Bản cũ mở kho mới thì từ chối.** Kho ở `0002` mở bằng bản chỉ biết `0001` → `vault.format_newer`, không ghi.

## Bảng ca

| # | Ca | Kết quả bắt buộc |
|---|---|---|
| 1 | Nâng kho `0001` (5 loại, 2 cạnh, 1 mục tiêu cùng trỏ một `type_id`) | Số hàng và ID giữ nguyên; `foreign_key_check` rỗng |
| 2 | Dựng kho mới thẳng ra `0002` | Lược đồ khớp ca 1 |
| 3 | Nâng kho `0001` rỗng | Thành công; lược đồ khớp ca 2 |
| 4 | Ngắt giữa migration (điểm ngắt P-A14 hoặc lỗi giả) | Kho còn ở `0001`; mở lại nâng được |
| 5 | Tạo loại họ 17 hợp lệ | Thành công |
| 6 | Tạo loại họ 17 có `transitive = 1`, `acyclic = 1`, `must_coexist = 1`, `min_age_gap`, hoặc `half_edge = 1` | `input.invalid` từng trường hợp |
| 7 | Tạo loại họ 0 hoặc 18 | `input.invalid` (ngoài `[m03.relation]`) |
| 8 | Mở kho `0002` bằng bản chỉ biết `0001` | `vault.format_newer`; không ghi |
| 9 | Chỉ mục của `rel_types` sau đổi cột | Đủ như `0001` (so `sqlite_schema`) |
| 10 | Nâng kho có hàng `rel_types` họ 1 đến 16 | Mọi `family_no` giữ nguyên |
| 11 | Tạo loại quan hệ bằng ca dùng mà thiếu `family_no` | `input.invalid`; không dựa vào `DEFAULT 1` của cột |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m03_rel/0002_ho_17_khac.sql` (mới); `docs/phat-trien/sqlite/so_chu_so_huu.toml`, `cot_json.toml` nếu cần (chỉ thêm); `crates/lilikan-core/src/modules/m03_rel/` (kiểm họ theo `[m03.relation]` khi tạo loại, bộ thử nâng cấp). **Ngoại lệ hẹp ở N1 (13/12, TL, theo #199):** `crates/lilikan-core/src/foundation/n1_vault/storage/migration.rs` và `storage/mod.rs`, chỉ trong `#[cfg(test)]`: một điểm cấp danh mục migration Workspace của một chủ tới mốc đã chọn, hàm mở kho dùng đúng đường `Vault::open`, và dòng xuất hàm này cho bộ thử. Không đổi danh mục nhúng, thứ tự, tổng kiểm, hành vi mở của bản dựng thường. Ngoài ra không chạm `n1_vault/` (chỉ đọc), `app/`, `src-tauri/`. M02 dùng lại hàm này cho ca 17, không thêm tệp N1 nào khác.

## Hợp đồng

Không đổi. Mã họ theo `[m03.relation] family_no` (TL thêm 12/12).

## Đã chốt (13/12, TL sau duyệt vòng 1 #175)

- **Ca 8, dùng chung với P-M02 ca 17.** Mở và nâng một Workspace Lilikan thật bằng migration `0002`. Đóng các handle rồi mở lại qua `Vault::open` của bản chỉ biết `0001` của đúng chủ. Ví dụ: `m03_rel/0002` đã chạy → reader M3 `0001` trả `vault.format_newer` ghi rõ `m03_rel/2`. Byte tệp chính, sổ và dữ liệu giữ nguyên. Dòng sổ giả `future.sql` vẫn dùng cho ca hồi quy riêng.
- **Phạm vi thử.** Chấp nhận hai bản dựng, hoặc dùng danh mục migration thật của bản cũ trong một ca chỉ biên dịch khi thử, rồi gọi lại đường mở N1 dùng trong sản phẩm. Trường hợp dùng cùng crate, giới hạn thay đổi N1 ở điểm cấp danh mục thử cho đúng chủ, không đổi danh mục nhúng và hành vi mở của bản thường. M03 đặt hạ tầng dùng chung nếu cần, M02 dùng lại khi cập nhật nhánh. Bộ thử áp dụng lần lượt cho `m03_rel/2` và `m02_wiki/2`.

## Dữ liệu

Migration `m03_rel/0002` đổi cột `family_no` của `rel_types`. Phục hồi khi lỗi: bất biến 5.

## Miền hỗ trợ

- Trong miền: kho `0001` do chính app tạo (MHT-02), nâng cấp trên NTFS cục bộ.
- **Ngoài miền:** kho `0001` bị sửa tay ngoài app; suy luận trên họ 17; bảng danh mục họ; nhập gói có họ 17 vào bản app cũ (báo thiếu hỗ trợ, không ghi).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế N8: ca đỏ cho 11 ô; nếu đổi cột không chạy trên SQLite thật của bản dựng thì dừng và hỏi)
- [x] Migration `0002` và ca 1 đến 4, 8 đến 10
- [x] Kiểm họ khi tạo loại: ca 5 đến 7 và 11
- [x] Ghi Bàn giao (nêu phiên bản SQLite đã kiểm và hai hệ quả của đổi cột)

## Nghiệm thu

- [x] 11 ca có bộ thử, đỏ trước khi sửa (ca 8 là hồi quy, xanh trên mã cũ)
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt, `kiem_tra.py` đạt, CI xanh
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Bảng danh mục họ; suy luận trên họ 17; giao diện tạo loại; gói Wiki; sửa bộ chạy migration; dựng lại bảng `rel_types`.

## Bàn giao

- **Đã đọc** 6/6 mục bước sửa góp ý và 4/4 mục phiếu. Đọc thêm báo cáo vòng 2, quyết định mới nhất trên #175 và mục Đã chốt 13/12 trong phiếu trên `main` để đối chiếu ngoại lệ phạm vi.
- **Đã xong** `0002` đổi cột trong giao dịch N1 với khóa ngoại bật. `family_no` nằm cuối bảng và các truy vấn nêu tên cột. DDL giữ `DEFAULT 1` và ca dùng yêu cầu truyền họ theo danh mục. Ca 8 tạo và mở kho `0001`, nâng qua `0002` thật rồi mở lại với danh mục SQL giới hạn theo chủ `m03_rel`. Sau khi rebase lên `main` `6c0f500`, phần sửa trong hai tệp N1 chỉ gồm điểm cấp danh mục biên dịch khi thử và dòng xuất hàm cho M02 dùng lại. [Ngoại lệ đã gộp ở #199](https://github.com/nguyenvanhoang0/Lilikan/pull/199)
- **Kiểm** Ca `upgraded_workspace_refuses_m3_0001_opener_without_writing` chạy lại sau rebase với SQLite nhúng 3.51.3. Ca kiểm `vault.format_newer` cho đúng `m03_rel/2` và giữ byte tệp đã checkpoint, lược đồ, sổ, dữ liệu. Nhóm M03 đạt 12/12, gồm hồi quy `future.sql` riêng. `quick_check.py` đạt 7/7, gồm bộ Rust, kiểm SQLite và mọi `tools/check_*.py`. Kiểm hợp đồng và ba lệnh `pnpm` đạt.
- **Còn mở** Xác nhận lại mục phạm vi trong báo cáo duyệt vòng 2. Kết quả CI hiển thị trên [PR #175](https://github.com/nguyenvanhoang0/Lilikan/pull/175/checks).
- **Tiêu hao** 7 phiên, gồm một lượt dừng ở Bước 0. Chưa có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

Không có.
