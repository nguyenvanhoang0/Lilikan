# P-F81 · Thanh nổi khi bôi chữ: đi theo chữ, Esc tắt được, nói đúng lý do

- **Tạo lúc** 2026-12-31 07:05 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. [Đối chiếu giao diện 31/12 6:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0613-soan-thao.md), HD-311, HD-312, HD-313, HD-315; câu 1 ở Bàn giao của P-F14. TL sửa 31/12 theo [đối chiếu giao diện 7:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0711-soan-thao-tab.md). TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F75](P-F75-phim-ngoac-va-tu-dong-dong-ngoac.md); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F81`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/editor/SelectionBar.svelte` | dòng 1–103 | 1–103 | 391 |
| 2 | `app/src/lib/editor/SelectionLayer.svelte` | dòng 120–220 | 120–220 | 358 |
| 3 | `app/src/lib/ui/overlay/placement.ts` | dòng 1–84 | 1–84 | 489 |
| 4 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 30–60 | 30–60 | 881 |

## Mục tiêu

Bôi một câu ở đoạn 2 rồi lăn chuột xuống: thanh nổi đi theo câu đó và ẩn khi câu ra khỏi khung, cuộn về thì hiện lại. Bấm Esc: thanh tắt, chữ vẫn đang bôi. Nay thanh đứng yên, đè lên dải tên cửa sổ hoặc thanh trạng thái, và Esc không tắt được.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Cuộn quá vùng chọn: thanh nằm trên dải tên cửa sổ, chỗ đó không kéo được cửa sổ | thanh chỉ nằm trong vùng khung viết (`[data-frame-body]`); vùng chọn ra hẳn ngoài thì ẩn, về thì hiện |
| 1b | Focus đang ở nút của thanh, lăn chuột cho thanh ẩn | focus về bài, không cuộn; gõ tiếp không mất chữ |
| 1c | Menu Ngoặc, hoặc hộp «Tạo cảnh từ vùng chọn» đang mở từ thanh, rồi cuộn | menu đóng theo thanh; hộp đang mở thì thanh không ẩn |
| 2 | Ctrl+A ở Chương dài: thanh che «Đã lưu trên máy», số tiếng | vùng chọn cao hơn khung thì thanh ở mép trong của khung |
| 3 | Hai cột, bôi ở khung phụ | thanh ở trong khung phụ, không lấn sang khung kia |
| 4 | Esc khi con trỏ ở bài: thanh còn nguyên | tắt thanh, giữ vùng chọn, focus ở bài; bôi lại thì hiện lại. Esc lần hai theo luật sẵn có của trình soạn |
| 5 | Esc khi đang ghép Telex, khi thanh Tìm hay menu đang mở | việc đó nhận Esc trước |
| 5b | Đang Tập trung, thanh ẩn vì cuộn, bấm Esc | thanh ẩn không tính là đang mở: Esc đi thẳng tới việc kế |
| 6 | Kho chỉ đọc: nút «Tìm» mờ, ghi «Kho chỉ đọc» dù Ctrl+F vẫn tìm được | nút «Tìm» chạy như Ctrl+F; «Thay» vẫn mờ kèm lý do |
| 7 | «Kiểu đoạn: Kiểu đoạn» khi chưa có tên kiểu | chỉ ghi «Kiểu đoạn» |
| 8 | Khung chỉ đọc có một nút «Chép» trong ô rộng 216 px | thanh ôm sát nút: dùng `autoWidth` của [P-F75](P-F75-phim-ngoac-va-tu-dong-dong-ngoac.md), ở đây chỉ thêm ca thử |
|
 
9
 
|
 
M
e
n
u
 
B
ố
 
c
ụ
c
 
m
ở
 
l
ầ
n
 
đ
ầ
u
 
s
a
u
 
k
h
i
 
đ
ổ
i
 
b
ố
 
c
ụ
c
:
 
m
é
p
 
p
h
ả
i
 
v
ư
ợ
t
 
n
ú
t
 
1
1
0
 
p
x
,
 
c
h
e
 
c
ộ
t
 
c
ô
n
g
 
c
ụ
;
 
l
ầ
n
 
h
a
i
 
t
h
ì
 
đ
ú
n
g
 
(
H
D
-
3
1
9
)
 
|
 
`
F
l
o
a
t
i
n
g
`
 
đ
ặ
t
 
l
ạ
i
 
`
l
e
f
t
`
 
v
ề
 
0
 
t
r
ư
ớ
c
 
k
h
i
 
đ
o
 
b
ề
 
r
ộ
n
g
 
|

## Phạm vi sửa

`app/src/lib/editor/` (`SelectionBar`, `SelectionLayer`, `FormatBar`, `format-items.ts`), `app/src/lib/ui/overlay/` (`placement.ts`, `Floating.svelte`), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ca 4: trình soạn đánh dấu mọi phím Esc là đã xử lý, nên phải nghe trước nó. Ca thử bấm Esc với focus **ở vùng viết**; ca cũ chỉ thử khi focus ở nút của thanh.
- Ca 6 đổi chốt 28/12 (#834) cho riêng nút «Tìm».
- #1435 (P-E87) sửa cùng hàm Esc khi Tập trung: bên gộp sau lấy `main`.
- Nền thanh trùng nền giấy là chủ ý, giữ như nay; thiết kế vẽ nền đậm: ghi Chỗ lệch.
- Chỉ thanh bị giữ trong khung viết; menu mở từ thanh vẫn được ra ngoài khung.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** đổi các nút trên thanh.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 6 đỏ trước khi sửa.
- [ ] Bộ thử của P-F03, P-F75 đạt, trừ ca nêu ở Hợp đồng, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi hình của thanh.

## Bàn giao

Điền trước khi mở PR.
