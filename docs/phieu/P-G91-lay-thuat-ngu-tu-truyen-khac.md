# P-G91 · Bảng Thuật ngữ: «Lấy từ Truyện khác…»

- **Tạo lúc** 2027-01-01 11:35 (UTC+07:00)
- **Ảnh hưởng đến** Thuật ngữ bản dịch.
- **Bản sửa của** Không có. MD-354 ở [đối chiếu mục đích 1/1 11:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1115-ban-dich.md). Khuôn: ca 6 của [P-F96](P-F96-lich-dat-ngay-va-lay-tu-truyen-khac.md). TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md).

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F76](P-F76-thuat-ngu-danh-sach-va-trang-doc.md) đã gộp #1788); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G91`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m10_tr/terms.rs` | dòng 285–345 | 285–345 | 187 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/terms.rs` | dòng 505–520 | 505–520 | 81 |
| 3 | `docs/phieu/P-F96-lich-dat-ngay-va-lay-tu-truyen-khac.md` | dòng 20–60 | 20–60 | 543 |

## Mục tiêu

Dịch xong phần một với 60 thuật ngữ, có ghi chú. Mở bảng của phần hai: «Lấy từ Truyện khác…», chọn phần một, 58 mục vào bảng, app nêu hai mục đã có. «Windward Wharf» ở cả hai phần là một cách viết. Nay bảng trống, phải gõ lại từng mục.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Hoàn tác | như Mục tiêu; gỡ đúng các mục vừa lấy, mục đã sửa sau đó thì giữ và nêu tên |
| 2 | Chỉ lấy mục Đã duyệt của cặp ngôn ngữ đang xem | giữ ghi chú, vào thẳng trạng thái Đã duyệt |
| 3 | Mục trùng tên gốc | bảng này đã có mục Đã duyệt hay Đề xuất thì bỏ qua, nêu tên; mới có «Từ chối» thì vẫn lấy. Bảng kia có hai cách dịch cùng duyệt thì lấy cả hai |
| 4 | Mục gắn hồ sơ Wiki của Truyện kia | vào thành mục chưa gắn hồ sơ; Truyện này có đúng một hồ sơ cùng tên thì bước xem trước có «Gắn luôn 41 mục vào hồ sơ cùng tên», chọn sẵn, kể tên được, chung một Hoàn tác |
| 4b | Lấy 58 mục, 41 mục có hồ sơ cùng tên, 2 tên trùng nhiều hồ sơ | 41 hồ sơ hết «Chưa có tên đích» và có «Tên theo ngôn ngữ»; hai tên trùng để chưa gắn |
| 5 | Truyện kia không có mục nào cho cặp này; chỉ có một Truyện; Truyện kia ở Lưu trữ | mờ trong danh sách kèm lý do; mục lệnh mờ; **hiện**, ghi «Lưu trữ», chọn được, như ca 8 của [P-F96](P-F96-lich-dat-ngay-va-lay-tu-truyen-khac.md) |
| 6 | Sau đó sửa ở một trong hai bảng | bảng kia không đổi |
| 7 | Gửi lại cùng `op_id`; kho chỉ đọc; Thuật ngữ tắt | một lượt; mờ kèm lý do; không có lối |
| 8 | 2.000 mục | một giao dịch; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` và bộ thử; `src-tauri/src/translation.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh, phiếu cho phép), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện, phiếu cho phép); `app/src/lib/features/translation-terms/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- Chép, không dùng chung: hai bảng về sau riêng nhau.
- Hộp chọn Truyện dùng `StoryDialog` sẵn có; mục lệnh ở ⋯ của bảng và ở trạng thái trống của bảng.
- Bản sao thiết kế chưa vẽ: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** gắn thuật ngữ vào hồ sơ Dùng chung (sau beta, cùng câu 27 của Kế hoạch đợt 5 và 6); nhập từ tệp.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bảng thuật ngữ chung cho nhiều Truyện.

## Bàn giao

Điền trước khi mở PR.
