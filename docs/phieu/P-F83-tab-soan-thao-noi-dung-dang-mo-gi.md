# P-F83 · Tab của Soạn thảo: nói đúng đang mở gì, của Truyện nào; cột công cụ không lẫn Chương khác

- **Tạo lúc** 2026-12-31 08:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. [Đối chiếu giao diện 31/12 7:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0711-soan-thao-tab.md), HD-316 đến HD-321. TL sửa 31/12 theo [đối chiếu giao diện 9:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0911-viet-tiep.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F63](P-F63-soan-thao-sat-mep-bot-tang.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F83`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/StudioTabs.svelte` | dòng 150–215 | 150–215 | 245 |
| 2 | `app/src/lib/features/studio-tabs/TabStrip.svelte` | dòng 280–330 | 280–330 | 106 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 435–480 | 435–480 | 187 |
| 4 | `app/src/lib/ui/overlay/Picker.svelte` | dòng 70–110 | 70–110 | 102 |
| 5 | `app/src/lib/features/resume/status.ts` | dòng 60–110 | 60–110 | 294 |

## Mục tiêu

Mở Thuật ngữ bản dịch ở một tab: cột công cụ của Chương ẩn đi, không còn bấm «Phiên bản» mà ra bảng của Chương ở tab khác. Mở «Cầu Bến Gió» của Truyện khác bên cạnh: nhãn tab ghi «Cầu Bến Gió · Mùa gió chướng».

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Tab Hành trình viết, Thuật ngữ vẫn mang cột công cụ của Chương ở tab khác, có cả «Đặt làm bản chính…» (HD-316) | tab đang mở là một màn thì cột ẩn hẳn; về tab viết thì cột và bảng đang mở như trước |
| 2 | Tab có Chương của Truyện khác chỉ ghi tên Chương (HD-317) | «Cầu Bến Gió · Mùa gió chướng» ở nhãn, chú giải, danh sách tab thừa; tab tác giả đã đặt tên thì chỉ thêm ở chú giải |
| 3 | Danh sách tab thừa ra «Tab mới 10, 11, 2, 3»; nút ghi «Chưa chọn» (HD-318) | đúng thứ tự tab; bỏ «Chưa chọn». `Picker` nhận hai cờ, chỗ dùng khác giữ như nay |
| 4 | Tiêu đề menu Bố cục in hoa dài 480 px khi thiếu chỗ (HD-319) | tiêu đề ngắn; «Đang hiện 1 khung vì cửa sổ chưa đủ rộng» ở một dòng phụ |
| 5 | Ctrl+W rồi Enter mở hộp Chọn Chương, dù nút «Viết tiếp» đứng trước (HD-320) | đọc xong điểm Viết tiếp thì focus ở «Viết tiếp», là nút chính, chỉ có ở ô đầu; tác giả đã bấm phím hay chuột thì không dời focus |
| 6 | Kho chỉ đọc: thanh trạng thái ghi «✎ Quyền sửa», đóng tab có «Lưu và đóng tab» (HD-321) | ẩn mục Quyền sửa; hộp không có câu lưu, nút là «Đóng tab» |
|
 
7
 
|
 
Ở
 
t
a
b
 
H
à
n
h
 
t
r
ì
n
h
 
v
i
ế
t
,
 
t
h
a
n
h
 
t
r
ạ
n
g
 
t
h
á
i
 
v
ẫ
n
 
g
h
i
 
s
ố
 
t
i
ế
n
g
,
 
đ
o
ạ
n
,
 
p
h
i
ê
n
 
b
ả
n
 
c
ủ
a
 
C
h
ư
ơ
n
g
 
ở
 
t
a
b
 
k
h
á
c
;
 
b
ấ
m
 
«
3
 
t
i
ế
n
g
»
 
t
h
ì
 
m
ở
 
c
ộ
t
 
c
ủ
a
 
C
h
ư
ơ
n
g
 
đ
ó
 
(
H
D
-
3
3
1
)
 
|
 
t
a
b
 
đ
a
n
g
 
m
ở
 
l
à
 
m
ộ
t
 
m
à
n
 
t
h
ì
 
t
h
a
n
h
 
c
h
ỉ
 
c
ò
n
 
t
r
ạ
n
g
 
t
h
á
i
 
l
ư
u
,
 
t
ê
n
 
m
à
n
 
v
à
 
p
h
ầ
n
 
s
a
o
 
l
ư
u
 
|

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/app/StudioPage.svelte`, `app/src/app/StudioStatus.svelte`, `app/src/lib/ui/overlay/Picker.svelte`, `app/src/lib/features/resume/status.ts`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ca 1 khi [P-F19](P-F19-trang-ung-dung-thanh-tab.md) đưa Tìm kiếm, Cài đặt thành tab: cùng luật, xét theo loại tab, không liệt kê từng màn.
- Ca 2: Truyện «khác» là khác Truyện của bản chính; tab hai Chương của hai Truyện thì ghi cả hai.
- Chỗ lệch bề rộng ở lần mở đầu của menu là của [P-F81](P-F81-thanh-noi-di-theo-chu.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; 14 tab.
- **Ngoài miền:** nhớ tab khi mở lại app ([P-E68](P-E68-soan-thao-nho-bo-cuc.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi hình dải tab.

## Bàn giao

Điền trước khi mở PR.
