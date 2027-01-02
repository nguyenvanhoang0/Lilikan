# P-G93 · Danh sách Mục tiêu viết: nhiều mục tiêu, đo theo phiên, Chương, tháng, ghim và lấy lại

- **Tạo lúc** 2027-01-01 12:33 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết, thanh trạng thái.
- **Bản sửa của** Không có. Tách 1/1 từ [P-F51](P-F51-muc-tieu-theo-ky.md) ([#1714](https://github.com/nguyenvanhoang0/Lilikan/pull/1714)) để phần đã xong của phiếu đó được duyệt trước. MD-112. TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md). TL sửa 2/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0930.md). TL sửa 2/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0830.md). [đối chiếu mục đích 2/1 11:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1117-muc-tieu-hanh-trinh.md), MD-426. TL sửa 2/1 theo [đối chiếu giao diện 2/1 21:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/2113-viet-tiep.md), HD-591.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F51](P-F51-muc-tieu-theo-ky.md) đã gộp #1714); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G93`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A27-Muc-tieu-theo-ky.md` | dòng 1–207 | 1–207 | 3.406 |
| 2 | `app/src/lib/features/journey/goals.ts` | dòng 1–76 | 1–76 | 412 |
| 3 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 269–281 | 269–281 | 461 |

## Mục tiêu

Tác giả có ba việc song song: «3.000 tiếng mỗi tuần» cho mọi Truyện, «4 Chương mỗi tháng» cho truyện đang đăng, «2 phiên mỗi ngày» khi sửa bản thảo. Cả ba nằm trong một danh sách, cái ghim đầu tiên hiện ở thanh trạng thái. Bỏ một mục tiêu rồi vẫn lấy lại được.

## Bất biến

1. Mục tiêu đặt bằng hộp của P-F51 hiện nguyên trong danh sách, không phải đặt lại.
2. Kỳ đã qua giữ chỉ tiêu của lúc đó; kỳ tạm dừng không tính là hụt.
3. «Chưa đo» không bao giờ hiện thành 0.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Đo theo tiếng, phút, phiên, Chương; kỳ ngày, tuần, tháng | đúng bốn cách đo, ba kỳ của lõi; tổng của kỳ lấy từ lõi |
| 3 | Phạm vi mọi Truyện, một Truyện, một Quyển (ba phạm vi của lõi) | chữ ở bản thảo rời tính vào «mọi Truyện»; Quyển chỉ đo theo Chương, cách đo khác mờ kèm lý do; không cộng hai lần |
| 4 | Ghim, bỏ ghim, xếp thứ tự bằng chuột và bàn phím | thanh trạng thái, khi mục đó đang bật, hiện mục ghim đầu **hợp với bài đang viết** (Quyển chứa Chương đang viết, rồi Truyện, rồi mọi Truyện), đủ bốn cách đo: «2 / 4 Chương tháng này»; đặt nhãn «Xong nháp» thì số đổi ngay. Nay `pick-goal.ts` bỏ qua phiên và Chương |
| 5 | Đổi chỉ tiêu; tạm dừng, tiếp tục; bỏ; lấy lại; Hoàn tác từng việc | theo A27; mục đã bỏ nằm ở «Đã bỏ» |
| 6 | Mục tiêu của Truyện, của Quyển đang ở Lưu trữ; đã xóa | không chạy, ghi lý do; không hiện |
| 7 | Chưa có mục tiêu nào; đọc lỗi; lõi im lặng | một câu và một nút; «Thử lại»; hết hạn chờ thì có «Thử lại» |
| 8 | Ngày tắt ghi, ngày đo một phần, tuần đầu, tháng đầu | cùng câu với hộp của P-F51 |
| 9 | Gửi lại cùng `op_id`; kho chỉ đọc; Hành trình viết tắt | một lượt; mờ kèm lý do; khối báo tắt chung |
| 10 | Thay mục tiêu khi kho bận hai lần liền: cả hai mục tiêu cùng còn, câu «Kho đang bận» không có «Thử lại» (duyệt #1714) | lỗi thử lại được thì có «Thử lại» ngay trong hộp |
| 11 | Chỉ có nháp rời, chưa có Truyện ([P-F61](P-F61-soan-thao-mo-khi-chua-co-chuong.md) ca 10) | «Mục tiêu viết…» hiện; mục tiêu tính cho mọi Truyện |
| 12 | Sang tuần mới: «Tuần này 0 trên 3.000», không nơi nào nói tuần trước viết 3.100 là đạt (MD-426) | mỗi mục tiêu có hàng ô của A27 cho các kỳ gần đây: tám tuần, hoặc mười bốn ngày, sáu tháng; đủ các cách hiện của A27, theo chỉ tiêu của lúc đó. Lõi trả được tiến độ của bất cứ ngày nào |
| 13 | Bấm số của mục tiêu ở thanh trạng thái: nay là chữ thường, Tab bỏ qua (HD-591) | là nút như bốn mục bên cạnh: mở tab Hành trình viết ở chỗ mục tiêu. Tên mục ở menu và ở Cài đặt là «Mục tiêu viết» |

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/app/today-goal.ts`, `app/src/app/pick-goal.ts`, `app/src/app/StudioStatus.svelte`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: mười một lệnh `jour_goal_*` đã có.

## Hợp đồng

- Hiện cho mọi người ở mục «Mục tiêu» của tab Hành trình viết: công cụ này không có mức Nâng cao để bật. A27 vẽ theo mức: ghi Chỗ lệch.
- Không câu chê, không màu đỏ, không đếm chuỗi bị đứt.
- Ca 6: `jour_goal_list` không cho biết Truyện đã cất hay xóa; lấy từ danh sách Truyện của Thư viện, kể cả ở Lưu trữ.
- Hộp đặt nhanh của P-F51 giữ nguyên, sau phần sửa của [P-U13](P-U13-muc-tieu-viet-dung-truyen.md); Truyện có hơn một mục tiêu thì hộp có nút mở mục «Mục tiêu» (`onlist`, nay chưa nơi nào nối), và dòng ở tab hiện mục ghim đầu của Truyện đó; «Thêm mục tiêu» mở hộp đầy đủ.
- Ít nhất một ca so cầu mẫu với lõi thật, dùng lại `app/tests/fixtures/p-f51/`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; 50 mục tiêu.
- **Ngoài miền:** nhắc viết theo giờ; xuất nhật ký.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách lõi tính mục tiêu.

## Bàn giao

Điền trước khi mở PR.
