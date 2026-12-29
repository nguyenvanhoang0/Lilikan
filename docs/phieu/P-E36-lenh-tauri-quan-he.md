# P-E36 · Lệnh Tauri của Quan hệ, cây gia đình, nơi chốn và cấp bậc

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** giao diện Quan hệ.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 8, 9. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Mã lý do `not_learned` nhận từ PR #1071 (TL 29/12).

- **Làn** B · **Bước** Đợt 4 (8A) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M84](P-M84-codec-goi-quan-he.md), [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md) ([P-M42](P-M42-quan-he-truc-tiep.md), [P-M52](P-M52-go-quan-he-va-loai-quan-he.md), [P-M71](P-M71-cay-gia-dinh-va-xung-ho.md), [P-M54](P-M54-thang-cap-bac.md) đã gộp); **Mở khóa** [P-E38](P-E38-noi-man-quan-he.md)

## Mục lục đọc

**5 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E36`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/wiki.rs` | dòng 1–90 | 1–90 | 211 |
| 2 | `crates/lilikan-core/src/modules/m03_rel/direct.rs` | dòng 120–319 | 120–319 | 674 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/data.rs` | dòng 55–110 | 55–110 | 234 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/ranks/mod.rs` | dòng 110–300 | 110–300 | 626 |
| 5 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 89–111 | 89–111 | 786 |

## Mục tiêu

Cửa sổ thật gọi lệnh thêm «Lão Lục là sư phụ của Hạnh», đọc lại từ phía Hạnh thấy «đệ tử của Lão Lục», gỡ cặp rồi lấy lại; đọc cây gia đình và xưng hô của Hạnh.

## Phạm vi sửa

`src-tauri/src/relation.rs` (mới), `main.rs`, bộ thử adapter; `crates/lilikan-core/src/modules/m03_rel/`: kiểu Req, Res; `list_relations`, `relations_of` đọc theo lô; `seen` cho `edit_relation`, `replace_spans`; hàm liệt kê quan hệ, loại đã gỡ (phiếu cho phép); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`.

## Hợp đồng

- Theo khuôn [P-B42](P-B42-lenh-tauri-wiki.md): adapter chỉ mở giao dịch, đổi kiểu, gọi hàm lõi; không SQL, không nghiệp vụ. Mutation có `op_id`, gửi lại cùng `op_id` trả kết quả cũ, khác nội dung `conflict.state`. Tính năng tắt: lệnh ghi `module.off`; lệnh đọc theo lõi. Kho chỉ đọc: `vault.read_only`.
- Loại quan hệ: `rel_type_list`, `rel_type_create`, `rel_type_removal_preview`, `rel_type_remove`, `rel_type_restore`.
- Quan hệ: `rel_list`, `rel_create`, `rel_update`, `rel_spans_set`, `rel_removal_preview`, `rel_remove`, `rel_restore`, `rel_removed_list` (theo hồ sơ).
- `rel_type_list` trả được cả loại đã bỏ khi hỏi.
- `rel_update`, `rel_spans_set` nhận `seen`; khác hiện trạng thì `conflict.stale`.
- Đọc dựng sẵn: `rel_family_get`, `rel_kinship_get`, `rel_place_tree`, `rel_occupants_list`.
- Cấp bậc và kỹ năng: `rel_rank_*`, `rel_skill_*` theo tên hàm của [P-M54](P-M54-thang-cap-bac.md), [P-M55](P-M55-cay-ky-nang.md); TL ghi đủ tên khi mở phiếu.
- Thêm lý do `not_learned` vào mô tả `input.invalid` ở `docs/phat-trien/hop-dong/loi.toml` (phiếu cho phép): P-M55 đã dùng mà danh mục chưa có.
- Tên hai đầu trả kèm ID hiện hành sau gộp, để màn không phải gọi thêm.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; hồ sơ 500 quan hệ.
- **Ngoài miền:** chạy hàng loạt.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi lệnh một ca qua IPC thật; ca gửi lại `op_id`; ca tính năng tắt.
- [ ] Đọc 500 quan hệ: số câu SQL không tăng theo số quan hệ.
- [ ] Hai lần sửa cùng một quan hệ từ hai màn: lần sau `conflict.stale`.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; luật mới của lõi.

## Bàn giao

Điền trước khi mở PR.
