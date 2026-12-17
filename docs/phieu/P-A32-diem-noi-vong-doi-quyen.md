# P-A32 · Xóa, Lưu trữ và hoàn tác Quyển đưa cảnh dự kiến về Truyện trong cùng giao dịch

- **Tạo lúc** 2026-12-17 18:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-M20](P-M20-timeline-canh-du-kien-arc.md) (B2 chuyển sang đây), P-M17 (ý tưởng đặt ở Quyển sẽ đăng ký cùng điểm nối).
- **Bản sửa của** Không có. Tách từ B2 của PR #321 theo quyết định TL trên #321 (issuecomment-7798860507) và Dừng vá vòng 2.

- **Làn** A · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-M20](P-M20-timeline-canh-du-kien-arc.md); **Mở khóa** không

## Mục lục đọc

**4 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A32`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 54–73 | 54–73 | 487 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 2.4. Vị trí Ý tưởng, Wiki và cảnh dự kiến theo Quyển | 72–82 | 286 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 137–330 | 137–330 | 642 |
| 4 | `docs/phieu/P-M20-timeline-canh-du-kien-arc.md` | Quyết định TL 17/12 (gỡ Dừng vá sau vòng 2, PR #321) | 46–54 | 272 |

## Mục tiêu

Xóa mặc định Quyển chỉ có cảnh dự kiến, hoặc Lưu trữ Quyển có Chương và cảnh dự kiến: cùng ID cảnh về «Chưa phân bổ» cấp Truyện trong cùng giao dịch với thao tác Quyển, giữ khóa xếp và thành viên Arc. N2 không đọc ghi bảng Timeline.

## Điểm nối

`P-M20` (PR #321, `b1a13c4`) → `modules/m04_tl/`: cảnh dự kiến lưu ở `tl_scenes.volume_id`, khóa xếp `plan_sort_key`; ca dùng dời cảnh và kiểm tính năng tại nơi đi, nơi đến đã có (`scene.rs`), dùng lại để dời về «Chưa phân bổ»; bộ thử mẫu ở `m04_tl/tests*`. N2: `foundation/n2_library/volume.rs` `lib_volume_delete` (xóa, Lưu trữ theo `VolumeDeleteMode`).

## Phạm vi sửa

`foundation/n2_library/` (điểm nối), `modules/m04_tl/` (cài điểm nối cho cảnh), lớp hợp thành ở `src-tauri/src/library.rs` (truyền các điểm nối vào lệnh Quyển). Ba phần là ngoại lệ có chủ đích của phiếu này: ghi lý do trong PR.

## Hợp đồng

- N2 khai trait điểm nối vòng đời Quyển (tên người làm chọn), gọi với `&Transaction`, `story_id`, `volume_id`, loại thao tác (xóa, Lưu trữ, hoàn tác) và `op_id`. N2 gọi mọi điểm nối đã truyền **trước** bước kiểm khóa ngoại và xóa Quyển, trong cùng giao dịch, ở mọi đường gọi xóa, Lưu trữ, hoàn tác của Quyển. Điểm nối lỗi thì cả giao dịch quay lui.
- Không có danh sách toàn cục: lớp hợp thành truyền danh sách điểm nối; bộ thử N2 dùng điểm nối giả.
- M4 cài điểm nối: dời cảnh `volume_id` = Quyển đó sang NULL, ghi lại để hoàn tác trả về Quyển những cảnh chưa bị dời tiếp. Khôi phục Quyển từ Lưu trữ không kéo cảnh về.
- Gửi lại cùng `op_id`: một lượt dời.

## Miền hỗ trợ

Chỉ các mã MHT (MHT-02, MHT-06). Truyện ở nhánh chính. **Ngoài miền:** chọn giữ cảnh trong Quyển khi Lưu trữ (phiếu giao diện sau), ý tưởng và hồ sơ đặt ở Quyển (đăng ký khi P-M17, P-M27 làm).

## Bất biến

1. Sau khi thao tác Quyển chốt, không cảnh nào trỏ `volume_id` tới Quyển đã xóa.
2. Thao tác Quyển và lượt dời cảnh cùng chốt hoặc cùng quay lui.
3. ID cảnh, `plan_sort_key`, thành viên Arc không đổi khi dời.

## Bảng ca

| Ca | Thao tác | Ngắt | Kết quả |
|---|---|---|---|
| 1 | Xóa Quyển chỉ có 2 cảnh | không | 2 cảnh ở «Chưa phân bổ», cùng ID, Arc giữ |
| 2 | Lưu trữ Quyển có Chương và 2 cảnh | không | cảnh ở Truyện; Chương theo Quyển |
| 3 | Xóa Quyển | sau dời, trước chốt | Quyển và cảnh như cũ |
| 4 | Gửi lại `op_id` ca 1 | — | một lượt dời |
| 5 | Hoàn tác ca 1 sau khi dời tiếp 1 cảnh sang Quyển khác | — | 1 cảnh về Quyển cũ, cảnh kia giữ chỗ mới |
| 6 | Khôi phục Quyển ở ca 2 | — | Quyển, Chương mở lại; cảnh vẫn ở Truyện |

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế: phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Điểm nối N2, cài M4, lớp hợp thành
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Sáu ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Hai ca gốc B2 của PR #321 đạt.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện chọn giữ cảnh; ý tưởng và Wiki đặt ở Quyển; đổi DDL.

## Bàn giao

- **Đã đọc** 12/12 mục bước, 4/4 mục phiếu, 1/1 mục Rust. Đọc thêm khung Bàn giao và quy tắc Cơ chế trong `phieu-viec.md`, mẫu PR và `SO_HUU.toml` để kiểm phạm vi. Đối chiếu hai ca B2 và quyết định TL trên #321, 17 §5.5, các mục liên quan trong danh mục, hợp đồng, DDL và sổ chủ sở hữu. Xem các đoạn liên quan của `n2_library/structure.rs`, `n2_library/tests/volume.rs`, `m04_tl/scene.rs`, `m04_tl/tests.rs`, `n1_vault/archive.rs`, `n1_vault/object_registry.rs` và `src-tauri/src/library.rs` để xác định đường gọi, biên nhận và cách đặt điểm ngắt cho kế hoạch.
- **Đã xong** Nhận phiếu ở commit `7cb4ef4` và lập kế hoạch cho sáu ca để chủ dự án xác nhận trên PR nháp.
- **Kiểm** Cổng `bat-dau` đạt trên `main` tại `f29cc2a`. `python3 tools/quick_check.py` đạt 2/2 cho thay đổi phiếu, `git diff --check` đạt. Ca đỏ và bộ kiểm triển khai chuyển sang phiên sau theo quy trình phiếu Cơ chế.
- **Còn mở** Xác nhận kế hoạch, chạy sáu ca trên mã cũ, cài điểm nối và chạy bộ kiểm đầy đủ.
- **Tiêu hao** Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất không có số đo trong phiên này. Số phiên 1.

**Câu hỏi cho chủ dự án**

- Ca 5 cần mở lại cùng ID Quyển đã thành `purged_stub`. Điểm nối nào của N1 được phép dùng? Tạm giữ nguyên quy tắc một chủ ghi và phạm vi phiếu.
- Nếu cảnh dời sang Quyển khác rồi trở về «Chưa phân bổ», lưu dấu lượt dời ở đâu trong lịch sử hiện có? Hoàn tác chỉ nhận cảnh còn đủ căn cứ chưa dời tiếp.
- Khi Truyện tắt `tl.lin` và Quyển bật, lượt dời theo thao tác Quyển có theo kiểm quyền hai đầu của P-M20 không? Tạm giữ kiểm hiện có và quay lui khi lỗi.

