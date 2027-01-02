# P-K52 · «Đưa vào Truyện…»: chép cảnh ở Timeline độc lập vào một Truyện

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Timeline độc lập, Chưa phân bổ.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07, câu 63 ở [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md): làm sau beta, trước bản bán đầu. TL sửa 2/1 theo mô phỏng [#1986](https://github.com/nguyenvanhoang0/Lilikan/pull/1986). TL chốt nốt 2/1 theo mô phỏng vòng 2 [#1996](https://github.com/nguyenvanhoang0/Lilikan/pull/1996).

- **Làn** D · **Bước** Đợt 6 (sau beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Hợp đồng, UI/UX · **Mô phỏng** #1996 đã duyệt 2/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md), [P-G68](P-G68-timeline-doc-lap-doi-ten-cat-xoa.md); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K52`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/exchange/mod.rs` | dòng 51–180 | 51–180 | 371 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/exchange/load.rs` | dòng 457–555 | 457–555 | 276 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 214–242 | 214–242 | 106 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/object_registry.rs` | dòng 77–105 | 77–105 | 172 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/provenance.rs` | dòng 59–111 | 59–111 | 189 |
| 6 | `docs/phieu/P-G68-timeline-doc-lap-doi-ten-cat-xoa.md` | dòng 23–80 | 23–80 | 1.216 |

## Mục tiêu

Lập 30 cảnh ở Timeline độc lập trước khi có Truyện. Tạo Truyện xong, ⋯ › «Đưa vào Truyện…», chọn Truyện: 30 cảnh nằm ở «Chưa phân bổ», đúng thứ tự, kèm tóm tắt, loại và Arc. Nay phải gõ lại từng cảnh.

## Bất biến

1. Bản gốc ở Timeline độc lập không đổi.
2. Một lượt ghi, một Hoàn tác; bị ngắt thì có đủ hoặc không có gì.
3. Không cảnh nào có sẵn trong Truyện bị đổi.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | giữa lượt ghi | như Mục tiêu; chỉ bỏ các cảnh vừa chép |
| 2 | Chọn một phần cảnh | — | chỉ chép phần chọn |
| 3 | Arc đã có trong Truyện; Arc của Thư viện | — | hộp cho chọn dùng Arc trùng tên hoặc tạo mới; cảnh vào đúng Arc |
| 4 | Loại cảnh tác giả tự thêm; làn | — | loại chưa có ở Truyện đích thì chép theo; làn để trống. Giờ: Timeline độc lập chưa nhận giờ nên không có gì để chép |
| 5 | Ý, hồ sơ Dùng chung nối với cảnh | — | nối theo; nối tới mục không dùng được trong Truyện thì bỏ, có nêu |
| 6 | Chép lần hai vào cùng Truyện; một cảnh đã chép nay ở Lưu trữ | — | «Đã chép 30 cảnh vào truyện này lúc…», theo lượt gần nhất chưa Hoàn tác, đếm theo lượt chép nên không tụt khi cất bớt; vẫn cho chép |
| 7 | Hoàn tác khi một cảnh đã được sửa, dời, đổi Arc hay gắn bản văn, kể cả trong cùng mili giây với lượt chép | — | từ chối, nêu cảnh nào. Nay `update_scene` không ghi giờ sửa vào `objects`: nó và `move_scene` nhận thêm `now` rồi gọi `touch_object`; Arc và bản văn thì hỏi thẳng `tl_arc_members`, `tl_scene_parts` |
| 8 | Timeline của Truyện đang tắt; kho chỉ đọc; gửi lại cùng `op_id` | — | mờ kèm nút bật; mờ kèm lý do; một kết quả |
| 8b | Timeline nguồn đang ở Lưu trữ | — | `notfound.archived`, không chép |
| 9 | 500 cảnh | — | một lượt, ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` và bộ thử; `crates/lilikan-core/src/contracts/` và `crates/lilikan-core/src/modules/m01_idea/` (điểm nối chép); `crates/lilikan-core/src/foundation/n1_vault/` (`provenance.rs`, `object_registry.rs`); `src-tauri/src/` (`module_hooks.rs`, `main.rs`); `src-tauri/src/timeline.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml`, `docs/phat-trien/sqlite/danh_muc_ma.toml` (phiếu cho phép); `app/src/lib/features/timeline/`, `scene-forms/`, `app/src/lib/bridge/`, `app/src/lib/i18n/`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- `m04_tl/exchange/` chỉ đọc, ghi bản ghi của gói, không có hàm chép thẳng trong kho: tách phần đổi trường của cảnh ra dùng chung, không đi vòng qua gói giả.
- Lệnh: `tl_standalone_copy_preview`, `tl_standalone_copy`, `tl_standalone_copy_undo`. Hoàn tác xóa luôn Arc mới tạo nếu Arc đó còn trống. Dấu đã chép ghi ở `provenance` của N1.
- Điểm nối chép chỉ cần ở M1 (ý gắn vào cảnh), có cả chiều **hoàn tác** gỡ `idea_uses` theo `op_id`.
- Hồ sơ lọc theo `objects` (chủ là Truyện đích hoặc Thư viện, đang dùng), như `m04_tl/view.rs` đang đọc; không qua `contracts/wiki.rs`, vì hợp đồng đó không có phạm vi sở hữu và từ chối khi Wiki tắt.
- `touch_object`, `purge_unused_object` ở N1 đang chỉ mở cho phần nền: mở cho mô-đun qua một hàm bọc có kiểm chủ.
- TL kiểm lại tên lệnh và số dòng khi P-G68 gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** dời thay vì chép; đồng bộ hai bên về sau; giờ của cảnh ở Timeline độc lập; chiều ngược lại.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc ngoài các ca trên.

## Bàn giao

Điền trước khi mở PR.
