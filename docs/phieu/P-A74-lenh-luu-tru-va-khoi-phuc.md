# P-A74 · Lệnh đọc trang Lưu trữ, Lưu trữ và khôi phục Chương, Quyển, bản thảo

- **Tạo lúc** 2026-12-26 18:32 (UTC+07:00)
- **Ảnh hưởng đến** trang Lưu trữ của [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md); phiếu nối màn Lưu trữ (dự kiến).
- **Bản sửa của** Không có. Phiếu nối của [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md) chưa viết được: lõi có Lưu trữ, khôi phục Chương và khôi phục Quyển ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md), [P-A63](P-A63-hoan-tac-dat-chuong-ngoai-quyen.md), [P-A66](P-A66-xoa-quyen-con-ban-thao.md)) nhưng chưa có lệnh Tauri, chưa có danh sách mục ở Lưu trữ, và bản thảo chưa Lưu trữ riêng được. Chủ dự án đồng ý viết 26/12 18:24.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** — · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md), [P-A63](P-A63-hoan-tac-dat-chuong-ngoai-quyen.md), [P-A66](P-A66-xoa-quyen-con-ban-thao.md), [P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md) đã gộp); **Mở khóa** phiếu nối màn Lưu trữ (dự kiến)

## Mục lục đọc

**12 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A74`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 56–144 | 56–144 | 452 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 225–264 | 225–264 | 134 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 136–215 | 136–215 | 214 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 254–445 | 254–445 | 613 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 454–500 | 454–500 | 149 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 417–480 | 417–480 | 278 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 89–162 | 89–162 | 340 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 192–264 | 192–264 | 213 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 52–140 | 52–140 | 300 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 82–100 | 82–100 | 128 |
| 11 | `app/src/lib/features/archive/archive.ts` | dòng 128–165 | 128–165 | 231 |
| 12 | `docs/phieu/P-B80-luu-tru-xoa-khoi-phuc.md` | dòng 45–64 | 45–64 | 986 |

## Mục tiêu

Tác giả đưa Chương 13 và bản thảo «Ghi chép cửa sông» vào Lưu trữ. Trang Lưu trữ đọc ra hai hàng, có ngày và Quyển cũ. Khôi phục bản thảo thì nó về đúng Quyển 3. Nếu Quyển 3 cũng ở Lưu trữ thì lệnh không tự quyết: trả lỗi để màn hỏi, và tác giả chọn đặt ngoài Quyển thì bản thảo về Bản thảo của Truyện, vẫn hoàn tác được.

## Quyết định của TL

Theo [PR #933](https://github.com/nguyenvanhoang0/Lilikan/pull/933), chủ dự án đồng ý ngày 28/12 07:37.

1. Mới nhất trước, trong một lượt gốc trước, rồi Chương theo thứ tự kể, bản thảo theo `sort_key`, cùng khóa thì theo ID. Con trỏ mang đủ khóa.
2. Thêm `number` cho Chương, Quyển (trống ở loại khác) và `volume.number`. Vị trí cũ của hồ sơ, ý tưởng, cảnh để phiếu nối màn ghi Chỗ lệch.
3. Adapter dùng `with_released_rights` cho bản thảo vừa rời khung Chính. Chỉ quyền của khung khác còn chặn. Ca 7 kiểm lõi, thêm ca adapter Lưu trữ sau khi viết rồi đọc đủ chữ.
4. Ca 11 kiểm thứ tự trong lượt, ca 12 cắt trang giữa lượt.
5. [Duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/933) chọn cách b. Đếm các vị trí đang dùng đứng trước theo quy tắc đánh số hiện tại, cộng chính mục đang hiển thị. Quyển chứa mục được tính đúng một lần. Ví dụ Quyển 1 có một Chương, Quyển 2 có bốn. Lưu trữ Chương đầu của Quyển 2, cả Quyển 1 rồi Chương cuối của Quyển 2. Hàng cuối vừa lưu ghi Chương 3, Quyển 1. Đổi thứ tự kể thì tính lại, không giữ số lịch sử.

Chủ dự án cho phép sửa tối thiểu `n1_vault/archive.rs` và bộ thử để ghi, kiểm `undo_of_op_id` của biên nhận.

## Bất biến

1. **Bản thảo như Chương.** Lưu trữ giữ Quyển, thứ tự, phiên bản, neo, điểm Viết tiếp. Khôi phục khi Quyển cũ ở Lưu trữ: `conflict.state`, trừ khi `outside_volume = true`. Quyển cũ đã xóa thì về cấp Truyện. Quyển đang dùng thì cờ bị bỏ qua.
2. **Đi cùng Quyển thì chỉ về qua Quyển:** gọi riêng Chương hay bản thảo là `conflict.state`, có hay không có cờ.
3. **Hoàn tác khôi phục** trả đúng trạng thái trước lượt đó, kể cả liên hệ với Quyển đang ở Lưu trữ. Mục đã dời tiếp thì `conflict.state`, không ghi.
4. **Một giao dịch, gửi lại an toàn** (MHT-06): cùng `op_id` cùng nội dung thì cùng kết quả; khác mục hay khác lệnh thì `conflict.state`.
5. **Danh sách không giấu, không đoán.** Một lượt đọc dùng một ảnh chụp; số câu SQL không theo số hàng. Tên không đọc được thì trống, hàng vẫn có.
6. **Lưu trữ bản thảo không đổi mạch kể**, không gọi điểm nối mạch kể.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Bản thảo ở Thư viện, ở Truyện, ở Quyển: Lưu trữ, khôi phục | về đúng chỗ, đúng thứ tự |
| 3 | Bản thảo Lưu trữ riêng, rồi Quyển Lưu trữ; khôi phục không cờ, có cờ, rồi Hoàn tác | `conflict.state`; về Truyện; lại ở Lưu trữ và vẫn thuộc Quyển |
| 4 | Như ca 3 với Chương | như lõi [P-A63](P-A63-hoan-tac-dat-chuong-ngoai-quyen.md) |
| 5 | Bản thảo, Chương đi cùng Quyển: khôi phục riêng | `conflict.state`, không ghi |
| 6 | Khôi phục Quyển | cả nhóm về; mục Lưu trữ riêng từ trước vẫn ở Lưu trữ |
| 7 | Lõi giữ quyền ở khung khác khung Chính | `conflict.edit_rights`, không ghi |
| 8 | Doc là bản văn của Chương; Doc không phải văn xuôi | `input.invalid` ở `object_id` |
| 9 | `vault_archive` với Quyển; hai lệnh với hồ sơ, ý tưởng, cảnh | `input.invalid` ở `object_id` |
| 10 | Mục đã ở Lưu trữ; mục đang dùng; ID không có | `notfound.archived` khi Lưu trữ lại; `conflict.state` khi khôi phục; `notfound.object` |
| 11 | Danh sách có Quyển kèm hai Chương, một bản thảo riêng, một hồ sơ, một ý tưởng, một cảnh | đúng thứ tự trong lượt, đủ hàng, tên, `root_id`; `counts` đúng |
| 12 | Cắt giữa lượt có các mục cùng thời điểm; 1.000 mục | không lặp, không sót |
| 13 | Tắt Wiki, Timeline | vẫn trả hàng của hai mô-đun; màn tự ẩn |
| 14 | Sao lưu rồi phục hồi Truyện có bản thảo ở Lưu trữ | vẫn ở Lưu trữ, khôi phục được |
| 15 | Tìm chữ chỉ có trong bản thảo đã Lưu trữ, rồi khôi phục | không ra; ra lại sau khi bắt kịp chỉ mục |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (tệp mới cho ba lệnh, phần dùng chung với `narrative.rs`) và bộ thử; `src-tauri/src/library.rs`, `src-tauri/src/main.rs` và bộ thử adapter; kiểu TS sinh lại; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`: **chỉ** một dòng mới và hai mô tả ghi ở Hợp đồng (phiếu cho phép). Không migration, không mã lỗi mới. Ngoại lệ N1 theo quyết định trên.

## Hợp đồng

- **`vault_archive_list`** (mới, `query`, bước 4, mô tả «Mục đang ở Lưu trữ kèm gốc của lượt, Quyển cũ và số mục đi theo, phân trang (dùng: A74, TL 26/12)»). `Req { scope_id?, item_kinds?, after?, limit }`, `limit` 1–200, `after { archived_utc_ms, root_id, item_order, sort_key, object_id }`; mới nhất trước, cùng giờ theo ID gốc, trong lượt theo quyết định TL. `Res { items, next, counts }`, `counts: [{ item_kind, count }]` theo `scope_id`, chỉ ở trang đầu.
  - `items: [{ object_id, item_kind, title, number, scope_id, story_id, story_title, archived_utc_ms, root_id, volume, attached }]`. `story_id` trống khi thuộc Thư viện. `root_id` khác `object_id` là mục đi cùng. `volume` trống hoặc `{ volume_id, title, number, archived }`. `attached { docs, notes, versions }` chỉ có ở Chương, trống ở loại khác.
  - Loại được trả: `volume`, `chapter`, `doc`, cùng mọi loại có điểm nối tên adapter truyền vào (nay là `wiki_profile`, `idea`, `tl_scene`). Loại khác không trả và không đếm.
  - Tên của mô-đun dùng lại `ReviewTargetNames` và danh sách `REVIEW_NAMES`. Sổ đối tượng không có ngữ cảnh, nên truyền **ngữ cảnh chính** của phạm vi (Thư viện thì ngữ cảnh Thư viện); cảnh không có ở đó thì tên trống.
  - Chỉ phạm vi đang dùng. Phạm vi không có hay ở Lưu trữ: danh sách rỗng.
- **`vault_archive`** `Req { op_id, object_id, undo_of_op_id? }`, `Res {}`: Chương và bản thảo độc lập. Có `undo_of_op_id` thì là hoàn tác đúng lượt khôi phục đó. Quyển vẫn đi `lib_volume_delete` với cách Lưu trữ.
- **`vault_restore`** `Req { op_id, object_id, outside_volume }`, `Res {}`: Quyển, Chương, bản thảo. Hồ sơ, ý tưởng, cảnh giữ lệnh riêng đang có.
- Chương, Quyển gọi thẳng hàm của `narrative.rs`; Truyện suy từ sổ đối tượng, không bắt màn gửi. Danh sách điểm nối của adapter trống như `lib_volume_delete` hiện nay.
- **Lịch sử của bản thảo:** `structure_ops.op_kind` có CHECK và chưa có mã Lưu trữ bản thảo; không mở migration cho việc này. Lưu trữ, khôi phục về chỗ cũ chỉ ghi lượt N1. Đặt ngoài Quyển ghi thêm một lượt `move` cùng `op_id` với `volume_id`, `sort_key` trước và sau, gọi `invalidate_volume_undo_placement`; hoàn tác đọc lại từ đó.
- Lưu trữ bản thảo đi qua `Editor` như `lib_draft_move` để thấy khung đang giữ quyền sửa.
- Mô tả của `vault_archive`, `vault_restore` trong danh mục sửa theo phạm vi trên.

## Miền hỗ trợ

- Trong miền: MHT-01, MHT-02, MHT-05, MHT-06; 1.000 mục ở Lưu trữ.
- Ngoài miền: nhánh phụ (Chương còn ở nhánh khác vẫn `conflict.state`); tìm theo tên ở lõi, vì màn đọc hết rồi tự lọc.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch: luồng của ca 3 và cách ghi lịch sử)
- [x] Ca đỏ theo Bảng ca
- [x] Bản thảo: Lưu trữ, khôi phục, hoàn tác
- [x] Danh sách, ba lệnh, bộ thử adapter
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười lăm ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa trừ ca hồi quy (ghi rõ).
- [x] Chèn lỗi giữa lượt khôi phục đặt ngoài Quyển: không gì đổi.
- [x] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter; `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Xóa vĩnh viễn (chờ chủ dự án chốt); Lưu trữ cả Truyện; Lưu trữ Arc, mục tiêu, quan hệ ở trang chung; nối màn.

## Bàn giao

**Đã đọc** 6/6 mục bước sửa góp ý + 12/12 mục phiếu. Đọc thêm mẫu thử P-A66, IPC Wiki và DDL Viết tiếp để kiểm dữ liệu thật. Tra `structure.rs`, `drafts.rs`, N1 và DDL sự kiện để xác định thứ tự dời, chuyển thành Chương và khôi phục. Đối chiếu `chapter.rs` để tính lại số sau khi dời.

**Đã xong** Ba lệnh và adapter. Biên nhận N1 đối chiếu loại, gốc, đích hoàn tác kể cả NULL. Khung Chính nhả quyền khi Lưu trữ. Trang giữ thứ tự trong lượt, số theo quyết định TL 5, đủ 1.000 ID, tổng ở trang đầu và số truy vấn bằng nhau cho 1 và 200 hàng.

B1 giữ ba bất biến. Không dời tiếp thì hoàn tác được. Dời sau khôi phục hoặc chuyển thành Chương thì trả `conflict.state` trước khi ghi. Hai lượt trùng giờ phân biệt bằng thứ tự sự kiện khi còn đủ dữ liệu.

**Kiểm** `cargo test -p lilikan-core --lib volume_drafts_lifecycle::archive_commands` trước sửa đỏ 7 ca, trong đó `undo_after_library_move` trả Ok thay vì từ chối. Sau sửa đạt 27/27, gồm kiểm nguyên trạng thái, vị trí và lịch sử. IPC đạt 4/4, có hồ sơ Wiki thật khi tắt mô-đun. Bộ Rust đầy đủ đạt 3.097, bỏ qua 7. Dùng `--config /tmp/a74-cache.toml` đặt mức tối ưu phụ thuộc 0 tại máy. fmt, Clippy, SQLite, hợp đồng, mọi `tools/check_*.py`, pnpm check, lint, format:check đạt.

**Còn mở** Lượt khôi phục tại chỗ chỉ có biên nhận N1, không lưu cờ `outside_volume`. Chỉ từ chối cờ đổi khi có lượt `move` chứng minh đã đặt ngoài. Khi thiếu thứ tự sự kiện, so thời gian và từ chối nếu trùng.

**Tiêu hao** 4 lượt phiên kể cả kế hoạch. Không có số đo hạn mức 5 giờ trước → sau hay đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án** Không còn.

**Đóng phiếu (TL, 28/12):** PR #933 đã gộp vào `main`, chủ dự án cho gộp 28/12 17:29. Câu còn mở của lượt duyệt vòng 2: lưu trữ cả Quyển thì các Chương đi cùng hiện cùng một số; chủ dự án chốt 28/12 19:41: hiện đúng số từng Chương, phiếu nối màn Lưu trữ làm.
