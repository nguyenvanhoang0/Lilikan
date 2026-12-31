# P-G52 · Xuất Markdown ở Soạn thảo lấy đúng bản đang hiện, và nói rõ là bản nào

- **Tạo lúc** 2026-12-31 08:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Xuất Markdown.
- **Bản sửa của** Không có. [Đối chiếu mục đích 31/12 7:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0712-phien-ban.md), MD-245. TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F63](P-F63-soan-thao-sat-mep-bot-tang.md); **Mở khóa** [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md)

## Mục lục đọc

**3 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G52`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/export/snapshot.rs` | dòng 330–460 | 330–460 | 483 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/mod.rs` | dòng 150–260 | 150–260 | 448 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 1669–1729 | 1669–1729 | 211 |

## Mục tiêu

Bản chính là v1, đang viết v2. Bấm ⋯ › «Xuất Markdown…» ở Soạn thảo: tệp có đúng chữ v2 đang hiện, thẻ báo «v2 · 012-Bến sớm.md». Nay Sao chép ra v2 mà Xuất ra v1, không câu nào nói; tác giả gửi nhầm bản cho biên tập viên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; Sao chép rồi Xuất từ cùng menu | hai bản chữ trùng byte |
| 2 | Đang viết bản chính | như nay |
| 3 | Khung chỉ đọc hiện bản cũ hay một mốc | xuất đúng bản đó, thẻ ghi tên bản hoặc giờ của mốc |
| 4 | Còn chữ chưa lưu | lưu xong mới xuất |
| 5 | Xuất ở trang Truyện, trang Quyển, Cài đặt | bản chính như nay |
| 6 | Tệp trùng tên đã có ở đích, là bản chính xuất hôm trước | hỏi thay như nay, câu hỏi nói «Tệp đang có khác nội dung»; không tự đè |
| 7 | Mốc không thuộc Doc của Chương; đã bị dọn | `input.invalid` ở `revision_id`; `notfound.object` |
| 8 | Gửi lại cùng `op_id`, cùng và khác `revision_id` | một kết quả; `conflict.state` |
|
 
9
 
|
 
X
u
ấ
t
 
h
ỏ
n
g
,
 
g
õ
 
t
h
ê
m
 
m
ộ
t
 
c
â
u
,
 
b
ấ
m
 
«
T
h
ử
 
l
ạ
i
»
 
|
 
l
ư
u
 
r
ồ
i
 
x
u
ấ
t
 
*
*
b
ả
n
 
m
ớ
i
 
n
h
ấ
t
*
*
 
đ
a
n
g
 
h
i
ệ
n
;
 
g
ử
i
 
l
ạ
i
 
v
ì
 
c
h
ư
a
 
c
ó
 
t
r
ả
 
l
ờ
i
,
 
h
a
y
 
s
a
u
 
c
â
u
 
h
ỏ
i
 
t
h
a
y
 
t
ệ
p
,
 
t
h
ì
 
g
i
ữ
 
đ
ú
n
g
 
b
ả
n
 
c
ũ
.
 
L
ư
u
 
k
h
ô
n
g
 
đ
ư
ợ
c
 
t
h
ì
 
k
h
ô
n
g
 
x
u
ấ
t
,
 
b
á
o
 
n
h
ư
 
S
a
o
 
c
h
é
p
 
M
a
r
k
d
o
w
n
 
|

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/` và bộ thử; `src-tauri/src/` (chuyển tham số); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `vault_export`, phiếu cho phép); `app/src/lib/bridge/`, `app/src/app/StudioPage.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Sao chép và Xuất dùng chung một hàm** lấy tài liệu và `revision_id`, theo khung mà dải khung đang ghi (ca 6b của [P-F63](P-F63-soan-thao-sat-mep-bot-tang.md)); nay cả hai chỉ biết khung chính.
- `vault_export` nhận thêm `revision_id`, **chỉ** ở phạm vi Chương; vắng thì bản chính như nay. Biên nhận trả lại `revision_id` đã dùng để [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md) ghim đúng bản.
- Tên tệp giữ như nay, không thêm «v2»: số của phiên bản chỉ có nghĩa trong app. Dòng chú trong menu và thẻ ghi tên bản.
- Lệnh và bản chép lưu cho lượt xuất lại không đổi: xuất lại cả Truyện sau đó vẫn theo bản chính.
- Xuất cả Truyện, Quyển theo bản nào khi đang viết dở v2 là câu 7 ở [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md), không thuộc phiếu này.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** xuất bản dịch; bản thảo rời.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi định dạng Markdown.

## Bàn giao

Điền trước khi mở PR.
