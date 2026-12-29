# P-A83 · Đọc trước số bản thảo, ghi chú đi cùng khi lưu trữ Chương, Quyển

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** hộp Lưu trữ ở trang Truyện ([P-E33](P-E33-luu-tru-tu-trang-truyen.md)).
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 5 (TL 29/12). TL chốt theo mô phỏng [#1068](https://github.com/nguyenvanhoang0/Lilikan/pull/1068) và [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 6, 7. 

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #1068 đã duyệt 29/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md) đã gộp); **Mở khóa** [P-E33](P-E33-luu-tru-tu-trang-truyen.md)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A83`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 20–190 | 20–190 | 758 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 28–80 | 28–80 | 188 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 417–480 | 417–480 | 278 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 84–128 | 84–128 | 169 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 102–122 | 102–122 | 79 |

## Mục tiêu

Cửa sổ thật hỏi trước khi lưu trữ Chương 12: «2 bản thảo cấu thành Chương, 3 ghi chú đi cùng» (bộ thử chèn Doc thứ hai và ghi chú bằng SQL, chưa có lệnh tạo). Lưu trữ xong, trang Lưu trữ hiện đúng hai số đó.

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`, `main.rs`, bộ thử adapter; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng hai tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`. Không migration.

## Hợp đồng

- Lệnh đọc `vault_archive_preview { object_id }`, cho Chương, bản thảo, Quyển. Trả loại, tên và số sẽ đi cùng. Chương: `docs`, `notes`, `versions` như `ArchiveAttached`, kèm số thứ tự hiện tại. `docs` gồm cả bài chính nên Chương thường là 1; thêm `extra`: có ghi chú hoặc hơn một Doc (nhiều phiên bản không tính). Quyển: thêm `chapters`, `drafts` và tổng ba số trên của các Chương. Bản thảo: `versions`, đếm riêng vì danh sách không có số này.
- Dùng **chung** cách đếm với `attached` của `vault_archive_list`: tách hàm, không viết truy vấn thứ hai.
- Quyển: đếm đúng tập mà `lib_volume_delete` sẽ đưa đi; lấy từ `archive_children`, bỏ mục đã ở Lưu trữ riêng (hàm đó vẫn trả chúng). Có Chương, bản thảo đặt ở nhánh khác: `conflict.state` như chính lượt lưu trữ.
- Quyển trả thêm `outcome`: `archive` hoặc `delete_empty`, tính bằng đúng phép xét của `lib_volume_delete`: Quyển trống bị **xóa hẳn**, còn Quyển chỉ có Chương ở Lưu trữ riêng hoặc cảnh dự kiến thì vào Lưu trữ.
- Lệnh ghi `lib_volume_delete_undo { op_id, undo_of_op_id }` gọi `undo_volume_delete` có sẵn, cùng danh sách điểm nối như lượt xóa, để Quyển trống xóa xong vẫn Hoàn tác được (P-B80).
- Loại khác, ID lạ: `input.invalid`, `notfound.object` như `vault_archive`. Đã ở Lưu trữ: `notfound.archived`. Kho chỉ đọc vẫn đọc được.
- Chỉ là số để báo trước: lượt lưu trữ không so lại số này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện 3.000 Chương, Quyển 300 Chương.
- **Ngoài miền:** hồ sơ Wiki, ý tưởng, cảnh; ảnh hưởng lên mô-đun khác.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu qua IPC thật.
- [ ] Chương mới: `docs` 1, `notes` 0, `versions` 1, `extra` sai; Quyển có Chương, bản thảo, một Chương đã ở Lưu trữ riêng; bản thảo độc lập.
- [ ] Chương: số xem trước bằng `attached` của `vault_archive_list` sau khi lưu trữ. Quyển: số Chương, bản thảo bằng số mục của lượt đó ở danh sách.
- [ ] Ba loại Quyển số 0: trống; chỉ có Chương ở Lưu trữ riêng; chỉ có cảnh dự kiến. `outcome` đúng điều xảy ra; xóa Quyển trống rồi hoàn tác.
- [ ] Doc của ý tưởng, bản thảo thuộc Chương: `input.invalid`.
- [ ] Số câu SQL không tăng theo số Chương.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; đổi đường lưu trữ.

## Bàn giao

Điền trước khi mở PR.
