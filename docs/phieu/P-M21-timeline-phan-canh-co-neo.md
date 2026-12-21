# P-M21 · Timeline: phần cảnh có neo Dàn ý hoặc Bản văn, tách cảnh và hàng Cần gắn lại

- **Tạo lúc** 2026-12-18 11:20 (UTC+07:00)
- **Ảnh hưởng đến** `modules/m04_tl/`, hợp đồng đọc Timeline (P-M22), Timeline × Wiki (P-M28), lệnh Timeline (P-B43).
- **Bản sửa của** Không có. Dự kiến đợt 3 (7C bước 1, neo), viết 18/12 sau khi P-A33 gộp. Sửa 18/12 (TL) theo lượt kiểm 13:30 và 14:30 đã đối chiếu với main `d273c9e`. Sửa 20/12 theo mô phỏng [#433](https://github.com/nguyenvanhoang0/Lilikan/pull/433), chủ dự án đồng ý 08:37 (mục Chốt 20/12).

- **Làn** D · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-M20](P-M20-timeline-canh-du-kien-arc.md), [P-A33](P-A33-neo-van-ban-tao-doc-gan-lai.md) đã gộp); **Mở khóa** P-M22, P-M28 (dự kiến)

## Mục lục đọc

**6 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M21`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | 1. Mức cơ bản · Tuyến tính theo chương | 824–868 | 967 |
| 2 | `docs/phat-trien/sqlite/workspace/m04_tl/0001_khoi_tao.sql` | dòng 38–137 | 38–137 | 543 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 1–170 | 1–170 | 526 |
| 4 | `docs/phieu/P-A33-neo-van-ban-tao-doc-gan-lai.md` | Bàn giao | 77–88 | 281 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 300–345 | 300–345 | 153 |
| 6 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 318–325 | 318–325 | 31 |

## Mục tiêu

Cảnh 31 có hai phần theo thứ tự: phần 1 neo Dàn ý vào đoạn [12, 40) của Doc dàn ý, phần 2 neo Bản văn vào đoạn [0, 120) của Chương 3. Tách phần 2 tại offset 60 giữ Scene ID 31 và cho ra phần 2a, 2b cùng neo mới; tách thành hai cảnh thì cảnh mới nhận phần 2b. Khi bên gọi báo neo mất đích hoặc mơ hồ, lõi giữ lần gắn cũ và tạo đúng một việc Cần gắn lại; gắn lại tay đóng việc đó.

## Bất biến

1. Phần cảnh chỉ trỏ tới lần gắn có thật của neo do M4 sở hữu (`owner_part = "m04_tl"`); tạo, gắn lại và đánh dấu mất đi qua ca dùng của N3 (P-A33) trong cùng giao dịch Workspace với ghi `tl_scene_parts`.
2. Thứ tự phần trong một cảnh liền mạch, không trùng; tách, xóa, đổi thứ tự giữ Scene ID và thành viên Arc của cảnh. **Xóa phần** (sửa 20/12): hàng `tl_mentions` của phần chuyển lên cấp cảnh (`scene_part_id` NULL, giữ neo); phần có việc Cần gắn lại còn mở thì `conflict.state`; việc đã đóng xóa cùng phần (lịch sử neo còn ở `anchor_revisions`).
3. Tách phần: neo cũ giữ lịch sử. Phần 2a giữ `scene_part_id` cũ và nhận neo mới trỏ nửa đầu; chỉ 2b là phần mới (ID mới) neo nửa sau. Hai vùng không chồng nhau, phủ đúng vùng cũ. Hàng `tl_mentions` của phần cũ cùng `doc_id`, `context_id`, `revision_id` với vai neo đang tách: vùng `start >= split` chuyển sang 2b; vùng vắt ngang điểm tách (`start < split < end`) giữ ở 2a; trong cùng giao dịch. Điểm tách nhận `Boundary { paragraph_id, offset }` như `AnchorRange` của N3 và đòi `start < split < end` (sai thì `input.invalid`, không tạo vùng rỗng). Phần đang có việc Cần gắn lại còn mở thì không cho tách (`conflict.state`).
4. Mỗi (phần cảnh, vai neo, lần gắn gốc) có tối đa một việc Cần gắn lại; báo lại cùng khóa không nhân đôi (`UNIQUE` của `tl_anchor_issues`). `original_binding_no` là lần gắn cuối không phải `lost` của neo. Báo mất đích hoặc mơ hồ đều gọi `mark_lost` của N3 (chỉ khác `issue_code`); phần cảnh vẫn trỏ lần gắn gốc đó tới khi gắn lại. Khi việc của khóa đó còn mở, báo lần nữa không gọi `mark_lost`, không ghi gì, giữ `issue_code` cũ và trả ID việc cũ (kể cả khi báo `ambiguous` sau `lost`).
5. Việc Cần gắn lại đóng bằng `resolution_code` theo `[m04.anchor]`: `relinked` khi có lần gắn mới, `unlinked` khi tác giả bỏ neo của phần. Lần gắn cũ vẫn mở được.
6. Tính năng `tl.lin` tắt: lệnh của tác giả bị từ chối như P-M20; đọc vẫn chạy; ghi dấu mất đích do bên khác báo vẫn nhận (giữ để bắt kịp khi bật lại).

## Bảng ca

| # | Thao tác | Ngắt | Được |
|---|---|---|---|
| 1 | Thêm 2 phần, neo Dàn ý và Bản văn | — | đọc lại đúng thứ tự, đúng lần gắn |
| 2 | Thêm phần neo vào Doc của ngữ cảnh khác | — | `input.invalid`, không ghi |
| 3 | Tách phần 2 tại 60 | sau ghi neo mới, trước cập nhật phần | cảnh và phần như cũ, không neo mồ côi |
| 4 | Tách phần 2 tại 60 thành cảnh mới (đầu vào: `op_id`, tiêu đề, `volume_id` tùy chọn, vị trí chèn theo `plan_sort_key`) | — | cảnh 31 giữ phần 1, 2a (cùng `scene_part_id` cũ); cảnh mới có 2b; Arc của 31 giữ |
| 5 | Báo mất đích cho phần 2 hai lần | — | một việc `lost` với `original_binding_no` là lần gắn trước lần `lost`; neo có đúng một lần gắn `lost` mới; phần 2 vẫn trỏ lần gắn gốc |
| 6 | Gắn lại tay phần 2 | — | lần gắn mới `relinked`, việc đóng `relinked` |
| 7 | Bỏ neo của phần 2 | — | việc đóng `unlinked`, phần còn mô tả |
| 8 | `tl.lin` tắt, tác giả tách phần | — | `conflict.state`, đọc vẫn được |
| 9 | Xóa phần giữa của cảnh 3 phần, phần đó có một hàng Có mặt và một việc đã đóng | — | thứ tự còn 1, 2 liền mạch; hàng Có mặt lên cấp cảnh; việc đã đóng xóa |
| 12 | Xóa phần có việc Cần gắn lại đang mở | — | `conflict.state`, không ghi |
| 13 | Tách phần 2 tại 60, có Có mặt vùng [50, 70) | — | hàng đó giữ ở 2a |
| 10 | Phần 2 có Có mặt neo ở offset 80; tách tại 60 | — | hàng Có mặt chuyển sang 2b; 2a không còn hàng nào ở nửa sau |
| 11 | Phần 2 có việc Cần gắn lại đang mở; tách | — | `conflict.state`, không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (tệp mới cho phần cảnh và hàng Cần gắn lại, bộ thử) và migration `docs/phat-trien/sqlite/workspace/m04_tl/0002_*.sql`. Không sửa N3; cần đổi N3 thì dừng và báo TL. Không ghi `review_queue` (`anchor_relink`) và không phát `tl.anchor_lost` ở phiếu này (để phiếu bên dò neo sau).

## Hợp đồng

- Bảng `tl_scene_parts`, `tl_anchor_issues` có sẵn (`m04_tl/0001`). Migration `m04_tl/0002` thêm `description TEXT` (có thể trống) vào `tl_scene_parts` để phần bỏ neo vẫn giữ mô tả (ca 7) (TL 18/12).
- Mã `issue_code`, `resolution_code` theo `[m04.anchor]` của danh mục (TL 18/12).
- Ca dùng nhận giao dịch bên gọi khi được gọi từ thao tác khác (tách Chương, dời Doc về sau), giống P-A33.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Phần cảnh và neo, tách, xóa, đổi thứ tự
- [x] Hàng Cần gắn lại
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ba ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa (ca 7 dùng cột `description` của migration 0002).
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #460, Hà Đạt, CI 5/5, gộp 3078afe 20/12).

## Không làm

Tự dò neo khi lưu (bên phát hiện mất đích: [P-A47](P-A47-do-neo-khi-luu-doc.md)); Wiki × Timeline (P-M28); hợp đồng đọc Timeline (P-M22); lệnh Tauri (P-B43); giao diện.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 tiếp tục, 6/6 sửa góp ý, 6/6 phiếu, 1/1 Rust. Đọc thêm quyết định #433 và #460, mẫu PR, SO_HUU, danh mục và mã lỗi để kiểm phạm vi. Xem M4 scene.rs để dùng lại tạo cảnh trong giao dịch, N3 anchor.rs phần điểm lưu để xử lý lỗi, N4 content.rs để xác định phạm vi đọc, bộ thử N3 và M4 để dựng dữ liệu. Tra workspace.sql dòng 41–42, 86 để kiểm vai neo đã lưu và số cột.
- **Đã xong** Phần cảnh có mô tả, hai vai neo độc lập, đổi thứ tự, xóa, tách và hàng Cần gắn lại. Migration 0002 thêm description. Chủ dự án cho phép sửa riêng INSERT mẫu để nêu tám cột cũ.
- **Điều kiện #460** Sau hai lần ghi neo, ngắt trước cập nhật phần rồi để bên gọi commit. Không còn neo hay lần gắn thừa, phần, neo cũ, Có mặt và Arc nguyên vẹn. Kiểm hai đầu vùng, hai nửa [0,60) và [60,120), ID phần và cảnh, hàng tại 60 và 80, vùng [50,70), revision khác. Nửa đầu giữ vai kia và mô tả. Tắt tl.lin vẫn đọc và báo mất được.
- **B1** Ô Bản văn nhận cả `scene_prose` và `prose`. N3 giữ vai và lịch sử. Việc vẫn dùng `prose`. Giữ kiểm chủ, ngữ cảnh và lần gắn. Không đổi N3 hay dữ liệu mẫu trong lượt sửa.
- **Kiểm** `cargo test --locked -p lilikan-core --lib m04_tl::tests::parts::review_b1` trên 3848783 đỏ 2 ca do `conflict.state` khi báo mất trên mẫu và Doc sửa được. Ca từ chối ở Dàn ý là hồi quy, xanh trên mã cũ. Sau sửa 51/51 M4 đạt, gồm báo lặp cùng ID và đóng việc khi gắn lại. Rust fmt, Clippy, test toàn workspace, SQLite, hợp đồng, mọi tools/check_*.py và ba kiểm tra app đạt.
- **Còn mở** Chờ duyệt lại B1. Khi hai biên khác đoạn, M4 dùng N3 kiểm chiều vùng trong điểm lưu luôn lùi vì API công khai chưa trả thứ tự đoạn. Không sửa N3.
- **Tiêu hao** 3 phiên. Hạn mức 5 giờ trước → sau và đỉnh ngữ cảnh không có số đo.

**Câu hỏi cho chủ dự án**

Không còn câu hỏi mở.
