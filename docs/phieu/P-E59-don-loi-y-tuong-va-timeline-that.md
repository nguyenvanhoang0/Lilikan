# P-E59 · Dọn lỗi nhỏ ở thẻ ý tưởng, Arc và cảnh trên kho thật

- **Tạo lúc** 2026-12-29 10:20 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng, Timeline của Truyện.
- **Bản sửa của** Không có. Mục Nên sửa ở lượt duyệt #1041, #1042; chủ dự án đồng ý 29/12 09:48. [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1030.md), mục 3, 4. [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1330.md), mục 7 (TL 29/12). TL sửa 30/12 theo [đối chiếu giao diện 11:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1111-timeline.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E19](P-E19-timeline-va-arc-that.md) đã gộp #1041) ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp #1042); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E59`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–83 | 1–83 | 291 |
| 2 | `docs/phieu/P-E19-timeline-va-arc-that.md` | dòng 28–60 | 28–60 | 702 |
| 3 | `docs/phieu/P-E06-noi-dung-va-the-y-tuong.md` | dòng 50–64 | 50–64 | 690 |

## Mục tiêu

Tác giả tạo Arc «Bờ xa», máy chậm nên hộp báo chưa rõ kết quả. Tác giả sửa tên thành «Bờ gần» rồi Lưu: chỉ có một Arc, tên «Bờ gần».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tạo Arc «Bờ xa», hết hạn chờ dù lõi **đã** ghi, đổi tên rồi Lưu | một Arc «Bờ gần» |
| 2 | Đổi tên cảnh, hết hạn chờ dù đã ghi, gõ lại tên cũ rồi Lưu | cảnh mang tên cũ, không đóng hộp mà bỏ qua |
| 3 | Như ca 1 với hộp tạo Timeline | một Timeline, đúng tên mới |
| 4 | Như ca 1 nhưng lõi **chưa** ghi | một Arc, tên mới |
| 5 | Tạo thẻ «Lá thư» ở Thư viện, mất phản hồi, hủy, đổi sang một Truyện, tạo «Lá thư» | hai thẻ ở hai phạm vi, không báo «dữ liệu không khớp» |
| 6 | Bỏ thẻ của Thư viện mà ý của Truyện cũng mang | hộp ghi «{count} ý đang dùng tag này, chưa kể ý ở Truyện đang Lưu trữ.», không ghi «của Thư viện» |
| 7 | Mở nơi dùng trỏ Chương 2.900 của Truyện 3.000 Chương | tới đúng Chương |
| 8 | Tạo Arc với Chương 1 đến 200, hết hạn chờ dù đã ghi, rút còn 1 đến 20 rồi Lưu | Arc chỉ có Chương 1 đến 20 |
| 9 | Như ca 1 nhưng lượt cũ bị từ chối | một Arc với nội dung mới |
| 10 | Hoàn tác sau ca 1 | không còn Arc nào |

## Phạm vi sửa

`app/src/lib/features/timeline/`, `app/src/lib/features/scene-forms/`, `app/src/lib/features/ideas/` và bộ thử của chúng. Thêm đúng **một** lệnh `tl_timeline_rename` gọi `rename_timeline` có sẵn ở M4 (`src-tauri/src/timeline.rs`, `main.rs`, `m04_tl/commands.rs`, `lenh_nen_v0.toml`, tệp sinh; phiếu cho phép). Không sửa luật ở lõi.

## Hợp đồng

- Nơi dùng là **cảnh** đang có «Mở Timeline» khi Timeline của Truyện đó bật: `#/p/timeline?story=<ID>`, `idea_use_list` đã trả `story_id`. Cuộn tới đúng cảnh thì để sau, ghi Chỗ lệch.
- **Chưa rõ kết quả thì xử lý xong lượt cũ trước:** gửi lại đúng nội dung cũ với `op_id` cũ, có kết quả rồi mới gửi nội dung mới thành một lượt **sửa** với `op_id` mới. Khi lượt cũ còn treo thì không dùng lối tắt «không đổi gì».
  - Phần thêm, phần gỡ của lượt sửa tính từ **thành viên mà lượt cũ đã ghi**, không từ lúc mở hộp.
  - Lượt cũ bị từ chối hẳn thì gửi nội dung mới thành lượt **tạo** với `op_id` mới.
  - Chỉ có một câu báo; Hoàn tác đưa về trước lượt đầu.
- `tl_timeline_rename`: mutation, `op_id`, tên trống thì `input.invalid`, kho chỉ đọc thì `vault.read_only`. Màn chỉ dùng cho ca 3; nút đổi tên Timeline ngoài phiếu này.
- Khóa chờ của thẻ thêm phạm vi: tạo ở Thư viện và ở Truyện là hai lượt khác nhau.
- Ca 7 chỉ thêm bộ thử, dựng theo ca 60 bản thảo đã có sẵn 3.000 Chương.
- **Thêm ở Timeline** (đối chiếu 11:11, một ca cho mỗi mục): lưu xong mà đọc lại lỗi thì thông báo nổi có «Thử lại», không để câu báo ngoài khung nhìn (HD-170); Hoàn tác và Thử lại trả focus về mục hay nút liên quan, không về `body` (HD-174); Quyển có tên ghi «Quyển 2 · Gió chướng» (HD-175); hộp xóa Arc ghi «Thuộc Arc: 9 Chương, 3 cảnh», bỏ phần bằng 0, chưa có Arc thì bỏ câu mời chọn (HD-176); viền nút Bản đồ Chương và các ô dùng `--color-control-line` (HD-177, ghi Chỗ lệch với A25); tên Arc ở dòng Chương cắt một dòng kèm chú giải (HD-178).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; chuột, bàn phím.
- **Ngoài miền:** đếm ý ở Truyện đang Lưu trữ (lõi chưa có đường đọc).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ý dùng ở một cảnh: bấm «Mở Timeline» tới Timeline đúng Truyện; Timeline tắt thì không có nút.
- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 3, 5, 6, 8 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi bố cục; sửa luật ở lõi; nút đổi tên Timeline.

## Bàn giao

Điền trước khi mở PR.
