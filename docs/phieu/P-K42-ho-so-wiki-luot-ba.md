# P-K42 · Hồ sơ Wiki lượt ba: lấy lại trường lỡ xóa, thứ tự mục theo tác giả, tag có ô lọc

- **Tạo lúc** 2027-01-02 02:34 (UTC+07:00)
- **Ảnh hưởng đến** Danh sách Wiki, trang hồ sơ, trang Soạn, khung bên.
- **Bản sửa của** Không có. [đối chiếu giao diện 2/1 2:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0213-wiki-danh-sach.md), HD-517 đến HD-521; [đối chiếu mục đích 2/1 2:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0216-ho-so-wiki.md), MD-390, MD-392, MD-393, MD-394. [đối chiếu giao diện 2/1 4:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0411-wiki-soan.md), HD-526. TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md).

- **Làn** B · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F54](P-F54-danh-sach-wiki-tim-lai-duoc.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K42`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-browse/browse.ts` | dòng 70–106 | 70–106 | 221 |
| 2 | `app/src/lib/features/wiki-browse/ProfileTags.svelte` | dòng 60–130 | 60–130 | 119 |
| 3 | `app/src/lib/features/wiki-browse/live.ts` | dòng 30–60 | 30–60 | 130 |
| 4 | `app/src/lib/features/translation-terms/TermDialog.svelte` | dòng 160–200 | 160–200 | 104 |

## Mục tiêu

Mở hồ sơ Hạnh để đọc, lỡ Ctrl+A rồi gõ vào ô «Giọng nói». Ở ngay ô đó có «Lấy lại chữ trước», kể cả sau khi đã sang trang khác rồi quay lại. Nay hai câu đó mất hẳn, kho cũng không giữ.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Xóa trống một trường: lưu ngay, không báo; cả nguồn của trường cũng mất (MD-390) | thông báo «Đã xóa Giọng nói» có Hoàn tác, trả cả chữ lẫn nguồn; mọi trường, không chỉ trường có nguồn |
| 2 | Gõ đè một trường rồi rời trang, Ctrl+Z không làm gì | ô có «Lấy lại chữ trước»: giữ giá trị **đầu tiên** của ô trong lần mở app, lần mở ô sau không ghi đè; giá trị ngay trước lần ghi cuối mà khác thì giữ thêm. Trả cả nguồn và vị trí của trường như hàng 1; lấy lại xong thì nút đổi thành «Lấy lại chữ vừa rồi». Đổi kho thì quên |
| 2b | Gõ «x» đè hai câu, rời ô, bấm lại vào ô hai lần, rồi lấy lại | về đúng hai câu gốc |
| 3 | Đưa «Tính cách và động cơ» lên đầu ở trang Soạn mà trang đọc, khung bên vẫn theo danh sách ghi cứng (MD-392) | trang đọc và khung bên theo đúng thứ tự ở trang Soạn: nhóm đứng theo mục đầu tiên đang có, mục trong nhóm cũng vậy; nhóm chưa dùng đứng sau, theo danh sách nay. Vẫn tám nhóm. Kho không ghi hồ sơ nào «đã xếp lại», nên vài hồ sơ cũ đổi thứ tự một lần |
| 4 | «Soạn» ở khung bên mở trang đọc (MD-393) | mở thẳng trang Soạn |
| 5 | Đang lọc tag, loại mà tạo hồ sơ thì hồ sơ mới không có tag, loại đó (MD-394) | trang tạo chọn sẵn loại; tag đang lọc là một viên bỏ được, tạo xong thì gắn |
| 6 | Hồ sơ của Truyện chưa đặt tên: bốn chỗ ghi tên Truyện để trắng (HD-517) | «Truyện chưa đặt tên», một hàm chung |
| 7 | «Thêm tag…» 47 dòng không có ô lọc, «Tạo tag mới…» ngoài khung nhìn (HD-518) | trên 7 tag thì có ô lọc ở đầu; gõ tên chưa có thì dòng cuối là «Tạo tag «…»» và gắn luôn. Ý tưởng dùng cùng thành phần. «+ Trường» ở trang soạn hồ sơ cũng vậy (HD-526): nay gõ «nhom 12» thì dấu cách chọn luôn «Nhom 1» và ô đó nhận chữ «12». Ở mọi menu, vừa gõ chữ xong thì dấu cách là chữ, không phải lệnh chọn |
| 8 | Thêm tên theo ngôn ngữ từ hồ sơ: con trỏ ở «Ngôn ngữ gốc» (HD-519) | Gốc đã điền thì vào Đích; chưa điền thì vào Gốc |
| 9 | «Thử lại» ở dòng Nguồn, Tên theo ngôn ngữ xong thì con trỏ về `body` (HD-520) | về mục đầu của dòng vừa đọc, không có thì về tên hồ sơ |
| 10 | Dòng «Nguồn:» đọc sau làm trang tụt 30 px; lệch mép trái với «Tag»; nút «Thêm tag…» đổi cỡ khi khóa; viền «Thêm…» 1,3 : 1; viên tag mất ranh giới ở Tương phản cao (HD-521) | vẽ cùng lượt với trang; chung lề, cỡ chữ; nút mờ giữ kiểu; viền từ 3 : 1; viên tag có viền |
| 11 | Hàng 1, 2 khi kho chỉ đọc hay vừa mất quyền sửa | nút mờ kèm lý do, không mất chữ đang nhớ |

## Phạm vi sửa

`app/src/lib/features/wiki-browse/`, `wiki-edit/`, `translation-terms/`, `ideas/` (hàng 7), `app/src/lib/ui/` (menu có ô lọc), `app/src/app/StudioPage.svelte`, `App.svelte`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Hàng 1: Hoàn tác ghi lại giá trị rồi gắn lại nguồn bằng lệnh sẵn có; [P-F53](P-F53-gan-nguon-cho-ho-so.md) ca 5b làm cùng việc cho trường có nguồn, bên gộp sau dùng lại.
- Hàng 2: nhớ trong bộ nhớ app, theo hồ sơ và trường; không ghi kho. Lịch sử lâu dài của trường để sau, xét cùng [P-K40](P-K40-ban-truoc-cua-y-tuong.md).
- Hàng 3: lõi đã trả thứ tự, sửa `applicableGroups` (`wiki-browse/browse.ts`, thứ tự nhóm đang ghi cứng ở đó) và `pageOf`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 100 tag.
- **Ngoài miền:** thứ tự mục áp cho mọi hồ sơ cùng loại.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca; hàng 1, 2, 3 đỏ trước khi sửa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách gom tám nhóm.

## Bàn giao

Điền trước khi mở PR.
