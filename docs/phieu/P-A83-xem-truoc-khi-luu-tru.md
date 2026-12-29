# P-A83 · Đọc trước số bản thảo, ghi chú đi cùng khi lưu trữ Chương, Quyển

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** hộp Lưu trữ ở trang Truyện ([P-E33](P-E33-luu-tru-tu-trang-truyen.md)).
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 5 (TL 29/12). TL chốt theo mô phỏng [#1068](https://github.com/nguyenvanhoang0/Lilikan/pull/1068) và [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 6, 7. 

- **Làn** A · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #1068 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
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

- [x] Ca đỏ theo Nghiệm thu
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu qua IPC thật.
- [x] Chương mới: `docs` 1, `notes` 0, `versions` 1, `extra` sai; Quyển có Chương, bản thảo, một Chương đã ở Lưu trữ riêng; bản thảo độc lập.
- [x] Chương: số xem trước bằng `attached` của `vault_archive_list` sau khi lưu trữ. Quyển: số Chương, bản thảo bằng số mục của lượt đó ở danh sách.
- [x] Ba loại Quyển số 0: trống; chỉ có Chương ở Lưu trữ riêng; chỉ có cảnh dự kiến. `outcome` đúng điều xảy ra; xóa Quyển trống rồi hoàn tác.
- [x] Doc của ý tưởng, bản thảo thuộc Chương: `input.invalid`.
- [x] Số câu SQL không tăng theo số Chương.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39 và lệnh gộp 29/12: PR #1151 đã duyệt Đạt.

## Không làm

Giao diện; đổi đường lưu trữ.

## Bàn giao

**Đã đọc** 5/5. Đọc thêm: `volume.rs` (`delete_volume`), `volume_undo.rs`, `volume_lifecycle.rs` để lấy đúng phép xét và chữ ký; `m01_idea/placement.rs`, `m04_tl/volume_lifecycle.rs` để biết `holds_items` trả gì; báo cáo mô phỏng #1068.

**Đã xong**

- `vault_archive_preview` trả kiểu hợp theo `item_kind`: `chapter`, `volume`, `doc`. Câu đếm `ATTACHED` tách khỏi `vault_archive_list` và dùng chung; số Chương dùng chung `NUMBERS`.
- `attached` của Quyển là tổng của các Chương đi cùng, không gồm bản thảo.
- `outcome` xét mục trả về từ `archive_children` và `holds_items` của điểm nối, nên cả ý tưởng đặt ở Quyển cũng ra `archive`, như lượt xóa.
- `conflict.state` cả khi một mục của Quyển vắng mặt trong kho, vì lượt lưu trữ cũng từ chối.
- `lib_volume_delete_undo` trả `volume_id`. Các lệnh Quyển ở adapter dùng chung `VOLUME_HOOKS`.

**Ngoài phạm vi, một dòng:** `n1_vault/storage/mod.rs` mở `read_transaction` cho phần nền, vì `holds_items` cần `Transaction` còn `Vault::read` chỉ đưa `Connection`. Không đổi hành vi.

**Kiểm** Linux: lõi 2.938, adapter 352, bộ thử tích hợp của lõi đạt hết (ba ca `p_c13_…` đỏ khi chạy bằng root, đạt bằng người dùng thường). fmt, Clippy, SQLite, hợp đồng, `tools/check_*.py`, pnpm check, lint, format:check, Node 480 đạt. Playwright để CI chạy. Bảng sửa sai tạm để thấy ca đỏ ở thân PR. Truyện 3.000 Chương, Quyển 300 Chương, bản dựng thử: Chương 15–17 ms, Quyển 4–5 ms.

**Còn mở**

- Chạm #1069 (có trong #1143) ở `archive_commands.rs`, `volume.rs`, `library.rs`: `archive_children` nay nhận `volume_id` thay cho `operation`, và #1069 cũng thêm `VOLUME_HOOKS`. Chạm #1081, #1113 ở `archive_list.rs`. Bên gộp sau lấy `main`.
- `holds_items` không lọc nhánh, còn lượt xóa chỉ dời cảnh ở nhánh chính. Hai bên chỉ khác nhau khi Quyển chỉ có cảnh ở nhánh phụ.

**Tiêu hao** 1 phiên; không có số đo hạn mức.

**Câu hỏi cho TL** Chương còn đặt ở nhánh khác thì `vault_archive` trả `conflict.state`, nhưng phiếu chỉ yêu cầu báo trước lỗi này cho Quyển. Xem trước Chương hiện vẫn trả số. Có cần báo lỗi như Quyển không?

**Đóng phiếu (TL, 29/12):** PR #1151 đã gộp vào `main` qua PR ghép #1177. TL trả lời: giữ, xem trước Chương vẫn trả số; app chưa tạo được nhánh khác, lúc ghi vẫn báo `conflict.state`.
