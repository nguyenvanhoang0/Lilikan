# P-A79 · Neo theo đúng chữ khi chữ trích lặp trong cùng một đoạn

- **Tạo lúc** 2026-12-29 00:45 (UTC+07:00)
- **Ảnh hưởng đến** liên kết tên Wiki ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md)); neo phần cảnh của Timeline ([P-A47](P-A47-cap-nhat-neo-khi-luu-doc.md)).
- **Bản sửa của** Không có. Tách từ mô phỏng [#1020](https://github.com/nguyenvanhoang0/Lilikan/pull/1020), [#1021](https://github.com/nguyenvanhoang0/Lilikan/pull/1021) (TL 29/12). 

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md)

## Mục lục đọc

**3 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A79`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 53–254 | 53–254 | 580 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save.rs` | dòng 361–374 | 361–374 | 49 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save.rs` | dòng 434–447 | 434–447 | 52 |

## Mục tiêu

Đoạn «Sáu nhìn bến. Sáu cười.» có neo ở cả hai chữ «Sáu». Tác giả gõ «Sáu ơi, » lên đầu đoạn rồi lưu: hai neo vẫn ở đúng hai chữ cũ, không mất và không nhảy sang chữ vừa gõ.

## Bất biến

1. **Chọn theo chữ hai bên.** Chữ trích có nhiều chỗ khớp trong đoạn mới thì mỗi chỗ có một điểm: số chữ liền trước giống nhau cộng số chữ liền sau giống nhau, so với hai bên của neo ở revision nó đang gắn. Chỗ có điểm cao nhất thắng. Ví dụ neo ở «Sáu» đầu: chỗ mới ở vị trí 0 được 1 (chỉ khoảng trắng phía sau), chỗ ở vị trí 8 được 20 → chọn 8.
2. **Hòa điểm:** biên cũ là một trong các chỗ hòa thì giữ nguyên; không thì `Ambiguous`. Không đoán.
3. **Một chỗ khớp** hoặc không chỗ nào: hành vi như nay, trừ khi chỗ duy nhất đó thuộc về một neo khác theo điều 7.
4. **Biên cũ vẫn khớp chữ không còn là đủ:** có chỗ khác điểm cao hơn hẳn thì neo dời sang đó.
5. **Đếm theo scalar, so nguyên chữ**, không bỏ dấu, không chuẩn hóa; offset vẫn theo quy ước của N3.
6. **Không ghi thêm gì mới:** cùng `Relinked`, `NeedsRelink`, cùng hợp đồng `AnchorSaveHook`. Không migration.
7. **Hai neo không tranh một chỗ.** Hai neo cùng chủ, cùng chữ trích, vốn ở hai chỗ khác nhau mà cùng nhắm một chỗ mới: neo điểm cao hơn được, neo kia xét chỗ còn lại, hết chỗ thì `Lost`. Hai neo vốn cùng vùng thì cùng dời.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, qua đường lưu thật | hai neo dời +8, đúng hai chữ cũ |
| 2 | Gõ thêm giữa hai chữ «Sáu» | neo đầu giữ nguyên, neo sau dời |
| 3 | Chép nguyên đoạn nối vào cuối đoạn | hòa điểm, giữ biên cũ (ca sẵn có vẫn đạt) |
| 4 | Thêm một chữ ở đầu và chép nội dung nối vào cuối | hòa điểm, biên cũ không khớp: `Ambiguous` (ca sẵn có vẫn đạt) |
| 5 | Xóa chữ «Sáu» thứ nhất cùng câu của nó | neo đầu không được nhận chữ thứ hai khi neo thứ hai đang giữ đúng chữ đó: báo `Lost` |
| 6 | Neo dài qua hai đoạn, chữ trích lặp | chọn theo chữ hai bên ở đoạn đầu và đoạn cuối |
| 7 | «Sáu» dạng NFC và NFD cùng đoạn | không coi là một; offset đúng |
| 8 | Hai chỗ khớp chồng nhau («nana» trong «nanana») | chọn theo điểm, không lặp vô hạn |
| 9 | Neo gắn ở revision cũ hơn nhiều lượt lưu | so với bản đang gắn, không với bản cha |
| 10 | 500 neo trong một đoạn 5.000 chữ, gõ ở đầu đoạn | ghi số đo lưu trước và sau; mỗi revision nguồn chỉ đọc nội dung một lần |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` và bộ thử của N3; thêm ca ở `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save.rs`, không sửa kỳ vọng sẵn có.

## Hợp đồng

- Chỉ đọc nội dung revision đang gắn khi có từ hai chỗ khớp; giữ lại trong lượt lưu để neo sau dùng chung. Ca 5 cũng cần khi có hai neo cùng chữ trích.
- Bất biến 7: xét cả nhóm neo cùng chủ, cùng đoạn, cùng chữ trích trước khi ghi; kết quả không phụ thuộc thứ tự ID.
- Không đổi chữ ký công khai của `anchor`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-12; Chương 20.000 chữ, 500 neo.
- **Ngoài miền:** chữ dời sang đoạn khác; gắn lại neo đã `lost`; đoán khi chữ bên trong neo bị sửa; chỉ có một neo mà chữ cũ bị xóa còn chữ trùng khác ở lại (như nay, neo sang chữ còn lại).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Chấm điểm và chọn chỗ
- [ ] Số đo, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 5 đỏ trên mã cũ.
- [ ] Mọi ca neo của Timeline vẫn đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dò mờ (`fuzzy`); đổi cách lưu chữ trích; giao diện.

## Bàn giao

Điền trước khi mở PR.
