# P-G97 · Kho hỏng hay chưa mở được: nút chính là việc nên làm, không phải «Thử lại» vô ích

- **Tạo lúc** 2027-01-01 19:34 (UTC+07:00)
- **Ảnh hưởng đến** màn Chưa mở kho, hộp phục hồi.
- **Bản sửa của** Không có. [đối chiếu giao diện 1/1 19:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/1910-su-co.md), HD-485 đến HD-489. TL sửa 1/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2030.md). TL thêm ca 7 ngày 1/1 theo [đối chiếu giao diện 1/1 22:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/2211-cai-dat-du-lieu.md), HD-507. TL sửa 2/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2330.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md) ([P-F88](P-F88-don-sau-cac-dot-31-12.md) đã gộp #1706) ([P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) đã gộp #1679); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G97`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/app/VaultGate.svelte` | dòng 60–200 | 60–200 | 422 |
| 2 | `app/src/app/VaultGate.svelte` | dòng 255–380 | 255–380 | 257 |
| 3 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 1–60 | 1–60 | 866 |

## Mục tiêu

Kho trên máy hỏng. Màn báo đúng điều đó, nút chính là «Phục hồi từ bản sao lưu…», con trỏ đứng sẵn ở đó. Nay nút chính là «Thử lại»: bấm Enter thì lỗi y như cũ, còn lối cứu là một dòng chữ nhỏ bên dưới.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Lượt kiểm trả «hỏng» (HD-486) | «Phục hồi từ bản sao lưu…» là nút chính, nhận con trỏ nếu tác giả chưa bấm gì; «Thử lại», «Mở kho khác…» là nút thường |
| 1b | Tệp chỉ đang bị giữ | như nay, «Thử lại» là nút chính |
| 2 | Kho đầu tiên đã tạo nhưng chưa mở được vì kho bận (HD-485) | nút chính «Thử lại», mở đúng kho đó với cùng `op_id`; «Tạo kho mới…» là nút thường. Nay Enter là tạo thêm một kho |
| 3 | Lilikan tìm mà không thấy bản sao lưu nào (HD-487) | nói ngay: «Lilikan chưa thấy bản sao lưu của kho này. Chọn nơi có bản sao lưu.» |
| 3b | Tìm ở nơi khác gặp bản của kho khác, rồi hủy hộp | câu báo chỉ ở trong hộp; đóng hộp thì hết |
| 3c | Ở ca 3, bấm nút chính mở thẳng hộp chọn thư mục của Windows, chọn nơi không có bản sao lưu của kho này | câu báo ở dưới hàng nút của màn, còn tới lần tìm sau |
| 4 | Đang phục hồi (HD-488) | chỉ nút vừa bấm có vòng quay; nút khác mờ, không đổi bề rộng; liên kết khóa thì mờ, con trỏ chuột thường |
| 5 | Hộp «Đã phục hồi»: bấm «Dùng tiếp» bằng Enter (HD-489) | con trỏ về «Đóng»; câu hỏi một hàng, hai nút cùng hàng bên dưới |
| 6 | 1.100 và 1.440 px; sáu chủ đề | khung lỗi cách hàng nút 16 px như các khung khác |
| 7 | Đang ở một kho, bấm «Mở» ở kho khác trong Cài đặt mà kho đó bị giữ hay không có quyền đọc | ở lại Cài đặt, báo lỗi ngay tại dòng của kho đó, kèm «Thử lại»; kho đang viết vẫn mở. Nay cả app bị thay bằng màn «Chưa mở được kho», không có lối về |

## Phạm vi sửa

`app/src/app/VaultGate.svelte`, `app/src/app/App.svelte` (`openVault`, ca 7), `app/src/lib/features/settings/` (hộp phục hồi, `vault-damage.svelte.ts`), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Màn đã có luật tương tự cho kho do bản mới hơn tạo (thử lại vô ích thì «Mở kho khác…» là nút chính): gom thành một hàm chọn nút chính theo loại sự cố.
- Nhớ nút vừa bấm: dùng lại phần P-F42 đã dựng.
- A19 chưa vẽ ca kho hỏng và ca đang phục hồi: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; chuột, bàn phím.
- **Ngoài miền:** kho chỉ hỏng một phần ([P-G92](P-G92-kho-hong-mot-phan.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách phục hồi.

## Bàn giao

Điền trước khi mở PR.
