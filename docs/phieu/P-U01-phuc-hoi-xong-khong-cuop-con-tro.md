# P-U01 · Phục hồi xong khi đang viết thì không mất chữ; lượt lỗi giữ đúng bản đã chọn

- **Tạo lúc** 2027-01-01 22:55 (UTC+07:00)
- **Ảnh hưởng đến** Phục hồi toàn Thư viện, danh sách kho.
- **Bản sửa của** Không có. [đối chiếu giao diện 1/1 22:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-01/2211-cai-dat-du-lieu.md), HD-505, HD-506, HD-508, HD-509. TL sửa 2/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2330.md).

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md) ([P-F88](P-F88-don-sau-cac-dot-31-12.md) đã gộp #1706); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**3 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U01`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 455–490 | 455–490 | 141 |
| 2 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 100–140 | 100–140 | 240 |
| 3 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 250–360 | 250–360 | 226 |

## Mục tiêu

Bấm Phục hồi, quay về Chương 3 viết tiếp. Xong thì thẻ ở góc đổi thành «Xong», câu đang gõ không mất chữ nào. Nay hộp «Đã phục hồi» bật lên giữa câu, mất khoảng mười ký tự, rồi dấu cách kế tiếp đóng luôn hộp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; đang ở Thư viện, Tìm kiếm | hộp chỉ mở khi trang Cài đặt đang hiện. Màn khác: thẻ «Xong» có «Mở kho mới», «Đóng», không lấy con trỏ |
| 2 | Lượt phục hồi **lỗi** khi đang viết | như ca 1, thẻ ghi lỗi, có «Xem» mở Cài đặt đúng chỗ |
| 3 | Đổi sang kho khác khi đang phục hồi | thẻ còn, kết quả vẫn báo |
| 3b | Ở màn khác, bấm «Mở kho mới» trên thẻ mà kho đó không mở được | ở lại màn đang viết, lỗi hiện ở thẻ kèm «Thử lại»; cùng cách với ca 7 của [P-G97](P-G97-man-chua-mo-kho-viec-nen-lam.md), bên gộp sau nối |
| 4 | Đóng hộp ở Cài đặt bằng Enter, Esc, dấu cách | con trỏ về nút đã mở hộp, không về `body` |
| 5 | Chọn bản 09/12, đặt tên trùng kho đã có, bấm Phục hồi, rồi «Chọn thư mục khác…» (HD-506) | bản 09/12 và tên giữ nguyên, mở lại thẳng bước xem lại; chỉ bỏ khi phục hồi xong hoặc tác giả hủy. Tên trùng báo ngay ở ô tên |
| 6 | Đặt kho trong thư mục đồng bộ (HD-508) | «Thư mục này đang được OneDrive hoặc Dropbox đồng bộ nên không đặt kho ở đây được.» |
| 7 | Tên trống, tên Windows giữ riêng («con»), tên 300 ký tự | mỗi trường hợp một câu đúng việc, nút Phục hồi mờ |
| 8 | Đọc danh sách kho lỗi | «Chưa đọc được danh sách kho. Kho đang mở không bị ảnh hưởng.», luôn có «Thử lại» |
| 9 | Bốn kho trên máy (HD-509) | nút có tên kho («Mở Kho cũ»); đường dẫn chỉ cắt khi hết chỗ; tiêu đề 14 px, thẳng hàng với các dòng khác |
| 10 | Sao lưu, nhập gói, xuất xong khi đang viết | cùng luật với ca 1: kiểm lại mọi hộp kết quả của việc nền |

## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/transfer/` (ca 10), chỗ đặt thẻ việc nền ở `app/src/app/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Thẻ việc nền dùng ô ở góc dưới mà P-F42 Phần 2 dựng, không thêm thẻ thứ hai.
- B4 chưa vẽ thẻ «Xong» khi ở màn khác, chưa vẽ danh sách kho: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** hủy giữa lượt phục hồi.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 5 đỏ trước khi sửa. Ca 1 gõ liền tay lúc việc xong và so đủ chữ.
- [ ] **Người kiểm:** thử ca 1 trên Windows với kho thật, gõ Telex.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách phục hồi.

## Bàn giao

Điền trước khi mở PR.
