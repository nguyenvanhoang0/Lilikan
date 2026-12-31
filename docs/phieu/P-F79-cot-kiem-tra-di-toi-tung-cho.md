# P-F79 · Cột Kiểm tra: đi tới từng chỗ lặp, độ dài dự kiến, lối sang Cần xử lý, nét và chữ dễ thấy

- **Tạo lúc** 2026-12-31 01:00 (UTC+07:00)
- **Ảnh hưởng đến** cột công cụ Kiểm tra trong Soạn thảo; [P-E27](P-E27-noi-kiem-tra-khi-viet.md).
- **Bản sửa của** Không có. Không có. TL viết 31/12 theo [đối chiếu giao diện 0:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0011-kiem-tra.md), HD-279, 280, 282 đến 285. TL sửa 31/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0130.md). TL sửa 31/12 theo duyệt [#1497](https://github.com/nguyenvanhoang0/Lilikan/pull/1497). TL sửa 31/12 theo [kiểm định mã 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0548.md). TL sửa 31/12 theo [đối chiếu giao diện 9:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0911-viet-tiep.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 10:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1021-ban-dich.md), MD-253. TL sửa 31/12 theo [đối chiếu mục đích 31/12 12:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1210-cai-dat.md), MD-267. TL sửa 31/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1330.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 16:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1610-kiem-tra.md), MD-279, 280, 282, 283. Chủ dự án yêu cầu 31/12 17:59: «kiểm cụm từ lặp mà kết quả vẫn là từ đơn». TL chạy thử bộ tính trên một đoạn mẫu: «cảm giác» bốn lần ra hai dòng «cảm × 4», «giác × 4». TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E27](P-E27-noi-kiem-tra-khi-viet.md) đã gộp #1497); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F79`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/writing-checks/WritingChecks.svelte` | dòng 225–330 | 225–330 | 257 |
| 2 | `app/src/lib/features/writing-checks/CheckRow.svelte` | dòng 1–120 | 1–120 | 289 |
| 3 | `app/src/lib/features/writing-checks/CheckTotals.svelte` | dòng 1–47 | 1–47 | 100 |
| 4 | `app/src/lib/features/writing-checks/live-text.ts` | dòng 90–120 | 90–120 | 124 |
| 5 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 1–20 | 1–20 | 178 |
| 6 | `app/src/lib/features/writing-checks/repeats.ts` | dòng 40–120 | 40–120 | 390 |
| 7 | `app/src/lib/features/writing-checks/checks.ts` | dòng 183–232 | 183–232 | 188 |

## Mục tiêu

Chương 12 dài 5.000 tiếng, Kiểm tra báo «Hạnh · 8 chỗ khớp tên». Bấm dòng đó: trang tới chỗ thứ nhất, dòng ghi «1 / 8»; bấm › đi lần lượt tới chỗ thứ tám. Nay chỉ tới được chỗ đầu, bảy chỗ còn lại phải tự cuộn tìm.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Bấm dòng chỉ tới chỗ đầu, bấm lại là hết tô | dòng đang tô có «1 / 8» và ‹ ›; đi vòng ở hai đầu; focus ở lại cột, như chốt 25/12. Bấm lại dòng thì hết tô, như P-E27 |
| 2 | Vừa đi vừa sửa: «gió × 4», tới chỗ thứ hai, sửa hai chữ | dòng **ở lại**, đi tiếp được hai chỗ còn lại: số chỗ và ‹ › tính theo các chỗ **đang tô**, không theo kết quả tìm mới (nay dòng chỉ có khi đủ ba lần nên biến mất). Dòng rời khi bấm lại, bấm dòng khác, Esc; sửa hết thì ghi «Đã sửa hết» rồi mới rời, focus sang dòng kế. Chữ gõ thêm không tự vào lượt đang đi |
| 3 | Rời chuột khỏi dòng thì không biết dòng nào đang tô | dòng đang tô có nền chọn và `aria-pressed`; chú giải «Tới chỗ lặp và tô các chỗ trùng» |
| 4 | Không có độ dài dự kiến | «Dự kiến 2.000 tiếng · 27 %» kèm thanh, lấy đúng khóa `ed.chapter_length` mà thanh trạng thái đang đọc; chưa đặt thì không hiện |
| 4b | Mục «Độ dài 15 %» ở thanh trạng thái là chữ thường, không nói bao nhiêu trên bao nhiêu (HD-332) | là nút mở cột này; chú giải «303 / 2.000 tiếng · độ dài Chương dự kiến» |
| 5 | Không có lối sang Cần xử lý | cuối cột có «3 việc của Chương này ở Cần xử lý»; bấm thì màn mở **đã lọc đúng Chương đó**, có «Bỏ lọc»; không kể việc của công cụ đang tắt; không có việc nào thì không hiện |
| 6 | Hàng hồ sơ chỉ ghi loại | thêm đoạn: «Nhân vật · đoạn 1–4» |
| 7 | Viền nút «Sắp xếp và ẩn», ↑ ↓, nút phạm vi 1,27 đến 1,61 : 1 | `--color-control-line`, từ 3 : 1 ở sáu chủ đề |
| 8 | Tương phản cao: mất thanh dự kiến và chấm hồ sơ | có viền hay màu hệ thống |
| 9 | Tên dòng 12,5 px, gần bằng dòng phụ | `--font-size-body` |
| 10 | Bấm «Báo lại» khi lượt «Bỏ qua» chưa ghi xong: báo thành công mà mục vẫn bị bỏ qua | «Báo lại» chờ lượt trước xong rồi mới gửi |
| 11 | Thán từ một chữ («Ừ.», «Ờ.», «À.», «Ồ.», «Á.», «Ô.», «Ơ.») bị coi là chữ viết tắt tên người nên nối hai câu, kéo theo từ sau đó bị coi là tên | bảy chữ đó kết thúc câu bình thường; «Ừ. Tre xanh. Tre già. Tre non.» báo «Tre» × 3 |
| 12 | Lượt ghi của cột (thứ tự, mục ẩn, «Bỏ qua») không có hạn chờ: lõi im lặng một lượt thì mọi lựa chọn sau không được gửi, dòng đã «Bỏ qua» biến mất mà không báo gì | bọc bằng `withDeadline` như Cài đặt; quá hạn thì báo lỗi kèm Thử lại cùng `op_id`; ca giữ câu trả lời rồi tua đồng hồ |
| 13 | Bản tiếng Anh 85 từ mà báo «“the” × 12», «“and” × 5»: cột và vùng viết lấy ngôn ngữ giao diện (MD-253) | lấy `language_tag` của tài liệu đang mở ở từng khung, đọc lại sau khi đổi ngôn ngữ; ô đếm ghi «từ» khi tài liệu không phải tiếng Việt |
| 13b | Công tắc gạch chân chính tả của P-E57 áp cho cả bản Việt lẫn bản dịch đứng cạnh (MD-267) | ba lựa chọn «Tắt» (mặc định), «Trừ bản tiếng Việt», «Mọi bản». P-E57 (#1605) khai khóa `ed.spellcheck` kiểu `enum` `off`, `not_vi`, `all`, màn mới có hai lựa chọn; phiếu này thêm lựa chọn giữa. Phạm vi thêm `create-editor.ts`, `settings-writing/`; P-E57 chưa gộp thì bên gộp sau nối |
| 14 | «nàng» × 7, «gã» × 5, «lão» × 3 bị báo là từ lặp, còn «cô», «anh» thì không (MD-279) | thêm 17 chữ gọi người vào danh sách hư từ: nàng, chàng, gã, lão, thị, y, mụ, ả, ngài, ngươi, thầy, dì, cụ, mợ, thím, tao, mày |
| 15 | «Ầu ơ, gió đưa cây cải về trời» ba lần ra 8 dòng: cả câu rồi từng tiếng; bỏ qua cả câu vẫn còn 7 (MD-280) | tiếng nào mà mọi lần trong khoảng đều nằm trong một cụm đang báo hay đã bỏ qua thì không báo riêng; còn đủ ba lần ở ngoài cụm thì vẫn báo. «Cụm từ lặp lại» đang tắt thì như nay |
| 15b | «cảm giác» bốn lần ra hai dòng «cảm × 4», «giác × 4»; «bộ não», «bóng tối», «suy nghĩ» cũng vậy | một dòng «cảm giác × 4». Hai tiếng có nghĩa đi liền nhau đủ số lần báo thì báo **cả từ hai tiếng**; tiếng nào chỉ còn lại dưới số lần báo ở ngoài từ đó thì không có dòng riêng |
| 15c | «không gian» bốn lần, «không» là hư từ | «không gian × 4»: tiếng có nghĩa mà **mọi** lần đều đi với cùng một tiếng thì ghép, kể cả tiếng kia là hư từ. «của anh», «và mưa» không ghép khi tiếng có nghĩa còn đi với tiếng khác |
| 15d | Cụm và từ đơn xen nhau trong một danh sách, chỉ phân biệt bằng chữ nhỏ «cụm từ ·» | hai nhóm có tên: «Cụm từ lặp lại» (từ ba tiếng) đứng trước, rồi «Từ lặp gần nhau»; nhóm trống thì không hiện |
| 15e | Đã bỏ qua cả «cảm» lẫn «giác» ở «Mọi nơi»; hoặc chỉ «Chỗ này» ở vài đoạn | «cảm giác» không báo lại; chỉ bỏ các đoạn mà **cả hai** tiếng cùng bị bỏ |
| 15f | Bỏ qua «cảm giác» | «cảm × 4», «giác × 4» không hiện lại: từ hai tiếng đang báo hay đã bỏ qua cũng che hai tiếng của nó, đúng phạm vi đã bỏ |
| 15g | «Hạnh cười» ba lần, Hạnh là tên trong Truyện | «cười × 3»: không ghép với tên |
| 15h | Từ láy «xa xa» ba lần | như nay, không ghép |
| 15i | Tắt «Từ lặp gần nhau» | từ hai tiếng cũng tắt; «Cụm từ lặp lại» không đổi |
| 16 | Bỏ qua hết hay tắt loại báo rồi thì cột ghi «Không có từ nào lặp…», hoặc để trống (MD-282) | «Không còn chỗ nào ngoài 9 chỗ đã bỏ qua»; «Đang tắt báo từ lặp · Bật lại»; dòng ngưỡng cuối cột bỏ phần đang tắt |
| 17 | Tám câu thơ xuống dòng bằng Shift+Enter bị tính là một câu 56 tiếng (MD-283) | xuống dòng mà dòng sau mở đầu bằng chữ hoa thì hết câu; dòng sau viết thường thì vẫn một câu |

## Phạm vi sửa

`app/src/lib/features/writing-checks/`, `app/src/app/` (chỗ gắn cột), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ca 5: dùng bộ lọc `chapter_id` và số đếm mà [P-F67](P-F67-can-xu-ly-mo-dung-cho.md) thêm vào `lib_review_list`; không đọc cả danh sách để đếm. P-F67 chưa gộp thì bỏ ca này lại, bên gộp sau nối; các ca khác không chờ. Đọc lại khi cột mở, không đọc theo từng phím gõ.
- Ca 1: không dùng thanh Tìm. A0 còn vẽ thanh đó: ghi Chỗ lệch.
- Màu chấm theo loại chờ token màu thẻ của [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md): gộp rồi thì dùng, chưa thì giữ một màu.
- Màn mẫu và cột thật dùng chung thành phần, sửa một lần.
- **Ca 15b đến 15e:** chỉ cho tài liệu tiếng Việt; ngôn ngữ viết liền một từ thì như nay. Tính lại không quá 1,2 lần thời gian nay ở Chương 20.000 tiếng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; cột 240 đến 420 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Chương 20.000 tiếng.
- **Ngoài miền:** mở Kiểm tra ở khung phụ ([P-E49](P-E49-cong-cu-o-khung-phu.md)); đổi ngưỡng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, trên cột thật của Soạn thảo.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi ngưỡng hay luật tìm từ lặp ngoài ca 14 đến 15e.

## Bàn giao

Điền trước khi mở PR.
