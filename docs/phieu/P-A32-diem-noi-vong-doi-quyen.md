# P-A32 · Xóa, Lưu trữ và hoàn tác Quyển đưa cảnh dự kiến về Truyện trong cùng giao dịch

- **Tạo lúc** 2026-12-17 18:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-M20](P-M20-timeline-canh-du-kien-arc.md) (B2 chuyển sang đây), P-M17 (ý tưởng đặt ở Quyển sẽ đăng ký cùng điểm nối).
- **Bản sửa của** Không có. Tách từ B2 của PR #321 theo quyết định TL trên #321 (issuecomment-7798860507) và Dừng vá vòng 2.

- **Làn** A · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-M20](P-M20-timeline-canh-du-kien-arc.md); **Mở khóa** không

## Mục lục đọc

**4 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A32`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 54–73 | 54–73 | 487 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 2.4. Vị trí Ý tưởng, Wiki và cảnh dự kiến theo Quyển | 72–82 | 286 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 140–353 | 140–353 | 742 |
| 4 | `docs/phieu/P-M20-timeline-canh-du-kien-arc.md` | Quyết định TL 17/12 (gỡ Dừng vá sau vòng 2, PR #321) | 46–54 | 272 |

## Mục tiêu

Xóa mặc định Quyển chỉ có cảnh dự kiến, hoặc Lưu trữ Quyển có Chương và cảnh dự kiến: cùng ID cảnh về «Chưa phân bổ» cấp Truyện trong cùng giao dịch với thao tác Quyển, giữ khóa xếp và thành viên Arc. N2 không đọc ghi bảng Timeline.

## Điểm nối

`P-M20` (PR #321, `b1a13c4`) → `modules/m04_tl/`: cảnh dự kiến lưu ở `tl_scenes.volume_id`, khóa xếp `plan_sort_key`; ca dùng dời cảnh và kiểm tính năng tại nơi đi, nơi đến đã có (`scene.rs`), dùng lại để dời về «Chưa phân bổ»; bộ thử mẫu ở `m04_tl/tests*`. N2: `foundation/n2_library/volume.rs` `lib_volume_delete` (xóa, Lưu trữ theo `VolumeDeleteMode`).

## Phạm vi sửa

`foundation/n2_library/` (điểm nối), `modules/m04_tl/` (cài điểm nối cho cảnh), lớp hợp thành ở `src-tauri/src/library.rs` (truyền các điểm nối vào lệnh Quyển). Chủ dự án cho phép thêm một ca dùng trong `foundation/n1_vault/archive.rs` để mở lại đúng ID Quyển đã xóa khi hoàn tác cấu trúc.

## Hợp đồng

- N2 khai trait điểm nối vòng đời Quyển (tên người làm chọn), gọi với `&Transaction`, `story_id`, `volume_id`, loại thao tác (xóa, Lưu trữ, hoàn tác) và `op_id`. N2 gọi mọi điểm nối đã truyền **trước** bước kiểm khóa ngoại và xóa Quyển, trong cùng giao dịch, ở mọi đường gọi xóa, Lưu trữ, hoàn tác của Quyển. Điểm nối lỗi thì cả giao dịch quay lui.
- Không có danh sách toàn cục: lớp hợp thành truyền danh sách điểm nối; bộ thử N2 dùng điểm nối giả.
- M4 cài điểm nối: dời cảnh `volume_id` = Quyển đó sang NULL, ghi lại để hoàn tác trả về Quyển những cảnh chưa bị dời tiếp. Khôi phục Quyển từ Lưu trữ không kéo cảnh về.
- Có cảnh dự kiến thì Quyển được tính là có nội dung khi tác giả chọn Lưu trữ, kể cả khi chưa có Chương (02/12 §3).
- Lượt dời theo thao tác Quyển và lượt trả cảnh khi hoàn tác chỉ kiểm toàn vẹn Truyện, Quyển và giao dịch. Kiểm `tl.lin` hai đầu của P-M20 vẫn áp dụng cho lệnh dời do tác giả gọi. Khi Truyện tắt `tl.lin`, vẫn đọc được cảnh ở «Chưa phân bổ», còn tạo, sửa hoặc dời cảnh bằng lệnh của tác giả bị chặn.
- Gửi lại cùng `op_id`: một lượt dời.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-06). Truyện ở nhánh chính. **Ngoài miền:** chọn giữ cảnh trong Quyển khi Lưu trữ (phiếu giao diện sau), ý tưởng và hồ sơ đặt ở Quyển (đăng ký khi P-M17, P-M27 làm).

## Bất biến

1. Sau khi thao tác Quyển chốt, không cảnh nào trỏ `volume_id` tới Quyển đã xóa.
2. Thao tác Quyển và lượt dời cảnh cùng chốt hoặc cùng quay lui.
3. ID cảnh, thành viên Arc, thứ tự tương đối của các cảnh không đổi khi dời. (Từ P-G89, cảnh được cấp `plan_sort_key` mới lúc nhả ra «Chưa phân bổ».)

## Bảng ca

| Ca | Thao tác | Ngắt | Kết quả |
|---|---|---|---|
| 1 | Xóa Quyển chỉ có 2 cảnh | không | 2 cảnh ở «Chưa phân bổ», cùng ID, Arc giữ |
| 2 | Lưu trữ Quyển có Chương và 2 cảnh | không | cảnh ở Truyện; Chương theo Quyển |
| 3 | Xóa Quyển | sau dời, trước chốt | Quyển và cảnh như cũ |
| 4 | Gửi lại `op_id` ca 1 | — | một lượt dời |
| 5 | Hoàn tác ca 1 sau khi dời tiếp 1 cảnh sang Quyển khác | — | 1 cảnh về Quyển cũ, cảnh kia giữ chỗ mới |
| 6 | Khôi phục Quyển ở ca 2 | — | Quyển, Chương mở lại; cảnh vẫn ở Truyện |
| 7 | Truyện tắt `tl.lin`, Quyển 7 bật và có 2 cảnh. Xóa Quyển, đọc nhóm «Chưa phân bổ», thử tạo cảnh mới rồi hoàn tác lượt xóa | — | Xóa chốt, đọc được 2 cảnh với cùng ID và Arc. Tạo cảnh mới trả `conflict.state`. Hoàn tác trả cả 2 cảnh về Quyển 7 |

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Điểm nối N2, cài M4, lớp hợp thành
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Bảy ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Hai ca gốc B2 của PR #321 đạt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện chọn giữ cảnh; ý tưởng và Wiki đặt ở Quyển; đổi DDL.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 4/4 mục phiếu. Đối chiếu báo cáo vòng 1, các quyết định trên PR và nhật ký Windows. Đọc thêm `src-tauri/src/tests.rs`, `state.rs`, các đoạn liên quan của M4 để dựng ca qua IPC, `tests/reopen/fixture.rs` để xác định điểm ngắt B1, và bảng ca cùng phạm vi của P-A32.
- **Đã xong** Rebase lên `f714594`. Xóa, Lưu trữ và hoàn tác giữ ID, khóa xếp và Arc trong giao dịch N2–M4. Commit `0fac43a` kiểm hai ca B2 qua lệnh `lib_volume_delete` được Tauri đăng ký. Ca Xóa kiểm hai cảnh về Truyện. Ca Lưu trữ kiểm thêm Chương đi cùng Quyển.
- **Kiểm** Với `cargo test -p lilikan --locked volume_moves_timeline_scenes_through_ipc`, khi tạm bỏ hook, ca Xóa đỏ ở khóa ngoại và ca Lưu trữ đỏ vì nhóm «Chưa phân bổ» rỗng. Khôi phục hook thì cả hai xanh. Ca B1 đã đỏ trên `c9f69cd` khi tiến trình đầu chưa sẵn sàng sau 15 giây. Lượt kiểm lại dùng cùng bộ thử B17 và ngưỡng hiện hành. `cargo fmt`, Clippy, Rust lõi trên host, Tauri/WebView2 trong container, SQLite, hợp đồng, `tools/check_*.py` và ba lệnh `pnpm` đạt.
- **Đã gộp** PR #352 (`e9e29a6`), lethihaha Đạt vòng 2 trên `37f04a4`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50214015500).
- **Còn mở** Chủ dự án chốt cách chọn chỗ khi Hoàn tác xóa Quyển mà khóa xếp cũ đã có Quyển khác dùng; hiện trả `conflict.state` và giữ dữ liệu.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo. Số phiên 3.

**Câu hỏi cho chủ dự án**

- Nếu khóa xếp cũ của Quyển đã có mục khác dùng, có cần cho tác giả chọn chỗ đặt mới không? Hiện hoàn tác trả `conflict.state` và giữ dữ liệu.

