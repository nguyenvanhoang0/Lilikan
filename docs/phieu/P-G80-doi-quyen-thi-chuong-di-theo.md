# P-G80 · Dời một Quyển thì các Chương bên trong đi theo (lõi và lệnh)

- **Tạo lúc** 2027-01-01 07:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, số Chương, mọi nơi theo thứ tự kể.
- **Bản sửa của** Không có. Chủ dự án chốt 1/1 07:20, câu 45 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). MD-302. TL sửa 1/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0730.md). TL sửa 31/12 theo mô phỏng [#1794](https://github.com/nguyenvanhoang0/Lilikan/pull/1794).

- **Làn** D · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Mô phỏng** #1794 đã duyệt 1/1 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) đã gộp #1296); **Mở khóa** [P-E91](P-E91-sap-lai-trang-quyen.md)

## Mục lục đọc

**8 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G80`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 40–246 | 40–246 | 919 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 246–350 | 246–350 | 424 |
| 3 | `docs/phieu/P-A96-chuong-moi-dung-cuoi-quyen.md` | dòng 95–110 | 95–110 | 302 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/volume_order.rs` | dòng 20–223 | 20–223 | 846 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 475–672 | 475–672 | 706 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 315–339 | 315–339 | 82 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 408–526 | 408–526 | 461 |
| 8 | `src-tauri/src/library.rs` | dòng 125–150 | 125–150 | 43 |

## Mục tiêu

Quyển 1 có Chương 1 đến 10, Quyển 2 có Chương 11 đến 20. Đưa Quyển 2 lên trước: mười Chương của nó thành Chương 1 đến 10, mười Chương của Quyển 1 thành 11 đến 20. Một lần Hoàn tác trả lại tất cả. Nay chỉ tên Quyển đổi chỗ, thứ tự đọc giữ nguyên.

## Bất biến

1. Chỉ đổi chỗ: không Chương nào đổi Quyển, ID hay nội dung.
2. Trong Quyển được dời, thứ tự giữa các Chương giữ nguyên; sau khi dời chúng đứng liền nhau. Thứ tự giữa các Chương còn lại giữ nguyên.
3. Một giao dịch cho Quyển và mọi Chương; một lần Hoàn tác trả đúng cả hai.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | — | như Mục tiêu |
| 2 | Đưa Quyển 1 xuống sau Quyển 2, giữa hai Quyển có Chương 11, 12 ngoài Quyển | — | Chương của Quyển 1 đứng ngay sau Chương cuối của Quyển 2; hai Chương ngoài Quyển giữ thứ tự với các Chương khác |
| 3 | Đưa Quyển 3 lên trước Quyển 2 đang trống; mọi Quyển đứng sau chỗ mới đều trống | — | tính theo Quyển **có Chương** gần nhất sau chỗ mới; không có thì như ca 2, sau Chương cuối của Quyển có Chương đứng ngay trước |
| 3b | Mọi Quyển khác đều trống, trước Quyển được dời có Chương ngoài Quyển | — | chỉ tên Quyển đổi chỗ, không Chương nào đổi chỗ; một Hoàn tác |
| 4 | Chương của Quyển xen kẽ với Quyển khác; đưa lên, đưa xuống | — | sau khi dời thì liền nhau, theo thứ tự cũ; mốc chèn bỏ qua các Chương của chính nhóm |
| 5 | Quyển không có Chương đang dùng | — | `input.invalid` ở `volume_id`; màn dùng `lib_volume_move` như nay |
| 6 | Quyển đã ở đúng chỗ đó | — | `input.invalid`, không ghi; xét ca 5 trước ca 6 |
| 7 | Thứ tự kể đã đổi từ lúc xem trước | — | `conflict.stale`, không ghi |
| 8 | Hoàn tác sau khi một Chương trong nhóm đã dời tiếp, hay Quyển đã dời tiếp | — | Chương: `conflict.state`, như nay; chỉ Quyển dời tiếp: Chương về chỗ cũ, Quyển giữ chỗ mới |
| 9 | Chương của Quyển đang ở Lưu trữ | — | giữ khóa cũ, như `lib_chapters_move` |
| 10 | Mất phản hồi, gửi lại cùng `op_id`; cùng `op_id` mà khác đích | sau khi ghi | kết quả cũ, không ghi thêm, kể cả khi sau đó đã có Chương mới; `conflict.state` |
| 11 | Ngắt giữa lượt ghi | sau khi dời nửa số Chương | như chưa dời |
| 12 | Quyển 500 Chương trong Truyện 3.000 Chương | — | ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; `src-tauri/src/library.rs`, `main.rs`, bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh, phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Lệnh `lib_volume_chapters_move` { `op_id`, `story_id`, `context_id`, `stamp`, `volume_id`, `before_volume_id` }, trả `volumes`, `chapters` theo thứ tự mới và `stamp` mới. `stamp` lấy từ `lib_chapter_list`. `lib_volume_move` giữ nguyên nghĩa cũ.
- **Dùng lại lượt dời nhóm:** tách phần trong giao dịch của `move_chapters_with_hooks` thành một hàm nội bộ nhận `&Transaction` và dấu gửi lại của bên gọi, hai lệnh cùng gọi; hàm công khai cũ tự mở giao dịch và chỉ dời Quyển mới tạo nên không gọi thẳng được. Quyển nhận là chính Quyển đó. Ca 3b: kiểm phần Hoàn tác nhận một lượt chỉ có hàng Quyển. Hàng đổi chỗ Quyển ghi ngay sau các Chương, như lượt gom đang ghi, nên **Hoàn tác là `lib_chapters_move_undo`**, không thêm lệnh. Dấu nhận ra lượt gửi lại tính từ Truyện, nhánh, Quyển và `before_volume_id`, **không** từ các bước do lõi dựng, và xét trước ca 5, 6, 7: gửi lại khi Quyển đã ở chỗ mới vẫn là thành công.
- Đi **lên**: nhóm đứng ngay trước Chương đầu của Quyển có Chương gần nhất sau chỗ mới. Đi **xuống**: ngay sau Chương cuối của Quyển có Chương đứng ngay trước chỗ mới. Lên hay xuống xét theo danh sách Quyển, kể cả khi thứ tự đọc đang lệch danh sách vì lượt dời cũ.
- Báo mô-đun một lần, như lượt dời nhóm; phát cả sự kiện đổi chỗ của Quyển, như `lib_volume_move`. Cảnh dự kiến của Quyển đi theo Quyển, không phải ghi gì.
- Bản xem trước số Chương do màn tự tính từ danh sách, như hộp Gom ([P-E91](P-E91-sap-lai-trang-quyen.md)).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06.
- **Ngoài miền:** dời nhiều Quyển một lượt; tự dời Chương đang ở Lưu trữ theo Quyển.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 8 đỏ trước khi sửa. Bộ thử của P-A65, P-A96 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi `lib_volume_move`, `lib_chapters_move`.

## Bàn giao

Điền trước khi mở PR.
