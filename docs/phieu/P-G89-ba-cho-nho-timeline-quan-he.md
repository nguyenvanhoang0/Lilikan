# P-G89 · Ba chỗ nhỏ ở lõi Timeline và Quan hệ: chèn cảnh sau khi xóa Quyển, chuyển loại quan hệ, mở cây gia đình

- **Tạo lúc** 2027-01-01 11:00 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Quan hệ.
- **Bản sửa của** Không có. [kiểm định mã nguồn 1/1 9:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0948.md), mục 1, 2, 4.

- **Làn** D · **Bước** Đợt 4 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G89`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/volume_lifecycle.rs` | dòng 55–100 | 55–100 | 146 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/scene.rs` | dòng 515–594 | 515–594 | 316 |
| 3 | `crates/lilikan-core/src/modules/m03_rel/direct/removal/batch.rs` | dòng 45–175 | 45–175 | 497 |
| 4 | `crates/lilikan-core/src/modules/m03_rel/direct/family.rs` | dòng 325–425 | 325–425 | 393 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/commands/read_models.rs` | dòng 70–110 | 70–110 | 184 |

## Mục tiêu

Xóa Quyển 2 có hai cảnh dự kiến trong khi «Chưa phân bổ» cũng có hai cảnh: bốn cảnh nằm nối nhau, kéo một cảnh vào giữa hai cảnh nào cũng được. Nay bốn cảnh xen kẽ, và kéo vào giữa hai cảnh trùng khóa luôn báo «Thứ tự cảnh vừa đổi ở nơi khác» dù không ai đổi.

## Bất biến

1. Cấp lại khóa không đổi thứ tự đang thấy của cảnh nào.
2. Cùng một bộ quan hệ thì thêm một quan hệ và chuyển cả loại cho cùng một kết luận về số tối đa.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu; xóa Quyển, cất Quyển | — | cảnh của Quyển đứng **sau** các cảnh sẵn có, đúng thứ tự cũ |
| 2 | Kho đã có sẵn hai cảnh trùng khóa, chèn vào giữa | giữa lượt ghi | cấp lại khóa cho cả nhóm rồi chèn, trong một giao dịch; cảnh ở Lưu trữ giữ chỗ tương đối |
| 3 | Khôi phục Quyển, Hoàn tác xóa Quyển | — | cảnh về đúng chỗ trong Quyển, như nay |
| 4 | Sau lượt gộp hồ sơ, một món đồ có hai người «đang giữ»; chuyển loại khác sang «đang giữ» cho hồ sơ không liên quan | — | nhận |
| 5 | Như ca 4 mà lượt chuyển thêm người thứ ba vào đúng món đồ đó | — | từ chối, lỗi chỉ đúng cặp |
| 6 | Bỏ loại đang vượt số rồi lấy lại | — | lấy lại được |
| 7 | Mở cây gia đình của Truyện 3.000 Chương, chọn một Chương | — | đọc đồ thị và mạch kể **một** lần cho cả ba phép tính; kết quả như nay; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (`scene.rs`, `volume_lifecycle.rs`), `crates/lilikan-core/src/modules/m03_rel/direct/`, `commands/read_models.rs`, và bộ thử. Không migration, không lệnh, không giao diện.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 1, 2: theo `renew_keys` của bản thảo ([P-A97](P-A97-ban-thao-doi-duoc-va-giu-thu-tu.md)). [P-A32](P-A32-diem-noi-vong-doi-quyen.md) chốt giữ khóa khi dời để Hoàn tác đúng: nếu cấp khóa mới lúc nhả cảnh thì phải nhớ khóa cũ, nên ưu tiên sửa ở lúc chèn và lúc đọc; cách chọn nêu ở kế hoạch.
- Ca 4, 5: chỉ báo khi chỗ vượt số có quan hệ **đang chuyển** góp vào, như phần vòng đã làm ở P-G06. Một bộ ca chạy qua cả hai bản luật.
- Ca 7: [P-G78](P-G78-me-ke-em-chong-co-ten-goi.md), [P-G83](P-G83-qua-doi-thi-con-ho-hang.md) sửa cùng tệp; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-06; 5.000 quan hệ, 3.000 Chương.
- **Ngoài miền:** màn bỏ loại quan hệ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 6 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật số tối đa.

## Bàn giao

Điền trước khi mở PR.
