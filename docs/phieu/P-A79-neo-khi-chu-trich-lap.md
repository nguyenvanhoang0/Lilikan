# P-A79 · Neo theo đúng chữ khi chữ trích lặp trong cùng một đoạn

- **Tạo lúc** 2026-12-29 00:45 (UTC+07:00)
- **Ảnh hưởng đến** liên kết tên Wiki ([P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md)); neo phần cảnh của Timeline ([P-A47](P-A47-do-neo-khi-luu-doc.md)).
- **Bản sửa của** Bản 29/12 00:45. TL viết lại Bất biến 29/12 theo mô phỏng [#1037](https://github.com/nguyenvanhoang0/Lilikan/pull/1037), vòng 2 [#1047](https://github.com/nguyenvanhoang0/Lilikan/pull/1047) đã dựng luật này trên mã thật, và [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 1. Tách từ mô phỏng [#1020](https://github.com/nguyenvanhoang0/Lilikan/pull/1020), [#1021](https://github.com/nguyenvanhoang0/Lilikan/pull/1021) (TL 29/12). 

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1047 đã duyệt 29/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md)

## Mục lục đọc

**7 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A79`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 53–254 | 53–254 | 580 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save.rs` | dòng 361–374 | 361–374 | 49 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save.rs` | dòng 449–462 | 449–462 | 48 |
| 4 | `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save.rs` | dòng 13–104 | 13–104 | 212 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save.rs` | dòng 339–364 | 339–364 | 75 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 112–137 | 112–137 | 55 |
| 7 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 312–345 | 312–345 | 112 |

## Mục tiêu

Đoạn «Sáu nhìn bến. Sáu cười.» có neo ở cả hai chữ «Sáu». Tác giả gõ «Sáu ơi, » lên đầu đoạn rồi lưu: hai neo vẫn ở đúng hai chữ cũ, không mất và không nhảy sang chữ vừa gõ.

## Bất biến

Bản đầu chọn chỗ có chữ hai bên giống nhất. Cách đó làm neo nhảy sang câu khác khi tác giả viết lại câu đang có neo. Luật mới tìm **vùng đã sửa** trước, chỉ chấm điểm bên trong vùng đó.

1. **Vùng đã sửa.** So đoạn trước và sau lượt lưu: phần đầu giống nhau và phần cuối giống nhau, tính dài nhất có thể; phần ở giữa là vùng đã sửa. Ví dụ «Sáu nhìn bến. Sáu nhìn trời.» thành «Sáu thở dài. Sáu nhìn trời.»: phần đầu giống là «Sáu », phần cuối giống là «. Sáu nhìn trời.».
2. **Bản để so** là bản làm việc ngay trước lượt lưu, khi ở đó vùng của neo đúng là chữ trích. Không đúng (vừa đổi phiên bản, bản cha không có đoạn đó) thì so với bản neo đang gắn.
3. **Neo ngoài vùng đã sửa:** nằm trọn trong phần đầu giống thì giữ chỗ; trọn trong phần cuối giống thì dời theo độ lệch. Nằm trong cả hai (thêm hay xóa một khúc lặp chữ, như ca ở Mục tiêu) thì chọn chỗ có nhiều chữ hai bên giống hơn; bằng nhau thì giữ chỗ.
4. **Chép nguyên đoạn.** Neo dời theo phần cuối mà còn chỗ khác có chữ hai bên giống ít nhất bằng: `Ambiguous`.
5. **Neo chạm vùng đã sửa:** chỉ tìm trong vùng đã sửa của bản mới. Không thấy: `Lost`. Thấy thì chọn chỗ điểm cao nhất (số chữ giống liền trước cộng liền sau); bằng nhau thì giữ chỗ cũ nếu nó nằm trong số đó. Dời đi thì chỗ mới phải duy nhất và có trọn ít nhất một từ liền kề giống như cũ; không thì `Ambiguous`. **Từ** là dãy chữ, số liền nhau, tính cả dấu rời của NFD; khoảng trắng và dấu câu giữa neo và từ phải giống; neo đứng giữa một từ thì phần còn lại của từ đó là từ liền kề.
6. **Chữ trích không lặp** (chỉ có một chỗ ở cả bản trước và bản sau): hành vi như nay.
7. **Hai neo không tranh một chỗ.** Cùng chủ, cùng chữ trích, vốn ở hai chỗ khác nhau (so đoạn và offset, không so `revision_id`) mà cùng nhắm một chỗ: neo điểm cao hơn được. Bằng điểm thì neo có chỗ cũ đúng ở đó được; không neo nào thì cả hai `Ambiguous`. Neo thua: `Lost`. Hai neo vốn cùng vùng thì cùng dời.
8. **Đếm theo scalar, so nguyên chữ**, không bỏ dấu, không chuẩn hóa; offset theo quy ước của N3.
9. **Không ghi thêm gì mới:** cùng `Relinked`, `NeedsRelink`, cùng hợp đồng `AnchorSaveHook`. Không migration.

TL đã thử ba luật bằng một chương trình tạm ngoài repo, trên 20.000 đoạn sinh ngẫu nhiên có rất nhiều chữ lặp. Mỗi lượt lưu một chỗ sửa, một neo mỗi đoạn, số lần neo trỏ sang chữ khác mà không báo:

| Luật | Trỏ nhầm chữ | Chữ đã xóa mà neo nhận chữ khác | Báo hỏi lại thừa |
|---|---|---|---|
| Chữ hai bên (bản đầu) | 435 | 875 | 165 |
| Thêm điều kiện một từ liền kề (đề xuất của mô phỏng) | 425 | 707 | 322 |
| Vùng đã sửa (luật này) | 312 | 344 | 211 |

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, qua đường lưu thật | hai neo dời +8, đúng hai chữ cũ |
| 2 | Gõ thêm giữa hai chữ «Sáu» | neo đầu giữ nguyên, neo sau dời |
| 3 | Chép nguyên đoạn nối vào cuối đoạn | hòa điểm, giữ biên cũ (ca sẵn có vẫn đạt) |
| 4 | Thêm một chữ ở đầu và chép nội dung nối vào cuối | hòa điểm, biên cũ không khớp: `Ambiguous` (ca sẵn có vẫn đạt) |
| 5 | Xóa chữ «Sáu» thứ nhất cùng câu của nó | neo đầu không được nhận chữ thứ hai khi neo thứ hai đang giữ đúng chữ đó: báo `Lost` |
| 6 | Neo từ «cd» của đoạn «ABcd» sang đoạn sau; đoạn đầu thành «xABcdABcd» | neo về 7, như nay |
| 7 | «Sáu» dạng NFC và NFD cùng đoạn | không coi là một; offset đúng |
| 8 | «nanana», neo «nana» ở đầu; gõ «x» phía trước | dời 1; không bỏ sót chỗ chồng nhau |
| 9 | Neo ở «Sáu» đầu; lưu «Sáu đứng đó. Sáu cười.», rồi lưu «Sáu đứng đó. Sáu nhìn bến.» | vẫn ở chữ đầu sau cả hai lượt: so với bản trước lượt lưu |
| 10 | «Sáu nhìn bến. Sáu nhìn trời.», một neo ở chữ đầu; sửa thành «Sáu thở dài. Sáu nhìn trời.» | giữ chỗ, không nhảy sang chữ sau |
| 11 | «Gió lên. Sáu nhìn bến. Sáu cười. Rồi Sáu đi.», một neo ở chữ «Sáu» đầu; xóa hai câu đầu | `Lost`, không nhận chữ khác |
| 12 | «Sáu nhìn bến. Sáu cười. Sáu đi.», neo ở hai chữ đầu; xóa câu đầu | neo đầu `Lost`, neo sau về 0 |
| 13 | «Sáu. Sáu.» hai neo, xóa một câu; tạo neo theo hai thứ tự | neo đầu giữ chỗ, neo sau `Lost`, cả hai thứ tự |
| 14 | Đổi sang phiên bản không có đoạn của neo, rồi về | so với bản đang gắn (ca B3 sẵn có vẫn đạt) |
| 15 | 500 neo trong một đoạn 5.000 chữ, gõ ở đầu đoạn | dời cả 500 thêm dưới 100 ms ở bản phát hành so với khi không có neo; bản trước lượt lưu chỉ đọc một lần, mỗi đoạn chỉ so một lần; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs`; `anchor.rs` để dời nhiều neo mà không đọc lại cả Chương cho từng neo (phần tốn nhất còn lại); bộ thử của N3; thêm ca ở `crates/lilikan-core/src/modules/m04_tl/tests/anchor_save.rs`, không sửa kỳ vọng sẵn có.

## Hợp đồng

- Đọc bản trước lượt lưu đúng một lần ở mỗi lượt lưu có neo đang hoạt động; bản đang gắn chỉ đọc khi phải lùi về nó. Giữ lại trong lượt lưu, khóa theo revision.
- Mỗi neo chấm điểm mỗi chỗ đúng một lần rồi nhớ lại: tính lại mỗi lần so chậm gấp hơn 40 lần.
- Neo dài qua nhiều đoạn: dò cả chữ trích như nay; từ hai chỗ khớp trở lên thì `Ambiguous`.
- Bất biến 7: xét cả nhóm neo cùng chủ, cùng đoạn, cùng chữ trích trước khi ghi; kết quả không phụ thuộc thứ tự ID.
- Không đổi chữ ký công khai của `anchor`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-12; Chương 20.000 chữ, 500 neo.
- **Ngoài miền:** chữ dời sang đoạn khác; gắn lại neo đã `lost`; đoán khi chữ bên trong neo bị sửa; hai chỗ sửa rời nhau trong cùng một lượt lưu mà chỗ cũ vẫn khớp chữ (như nay, giữ chỗ cũ).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Tìm vùng đã sửa và chọn chỗ
- [ ] Số đo, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 5, 11, 12 đỏ trên mã cũ (ca nào không đỏ thì ghi ở Bàn giao).
- [ ] Mọi ca neo của Timeline vẫn đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Dò mờ (`fuzzy`); đổi cách lưu chữ trích; giao diện.

## Bàn giao

Điền trước khi mở PR.
