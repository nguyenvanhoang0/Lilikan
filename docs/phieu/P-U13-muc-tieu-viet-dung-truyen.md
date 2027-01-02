# P-U13 · «Mục tiêu viết…» đặt đúng Truyện đang viết, và sửa được số ngay hôm nay

- **Tạo lúc** 2027-01-02 11:34 (UTC+07:00)
- **Ảnh hưởng đến** Mục tiêu viết, người viết nhiều Truyện.
- **Bản sửa của** Không có. [đối chiếu giao diện 2/1 11:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/1112-bang-lenh.md), HD-548; [đối chiếu mục đích 2/1 11:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1117-muc-tieu-hanh-trinh.md), MD-425, MD-427. TL sửa 2/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1230.md).

- **Làn** B · **Bước** Đợt 5 (trước beta) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**3 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U13`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/journey/goal-request.svelte.ts` | dòng 1–23 | 1–23 | 126 |
| 2 | `app/src/lib/features/journey/DailyGoal.svelte` | dòng 85–235 | 85–235 | 607 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 1600–1640 | 1600–1640 | 263 |

- **Gấp** (TL 2/1): app ghi, sửa, bỏ mục tiêu của một Truyện khác mà không nói.

## Mục tiêu

Tab Hành trình viết của «Mùa gió chướng» đang mở ở phía sau, tác giả viết «Cầu Bến Gió» rồi gọi «Mục tiêu viết…», đặt 300 tiếng. Mục tiêu nằm ở «Cầu Bến Gió», hộp ghi rõ tên đó. Nay nó nằm ở «Mùa gió chướng», có khi đè lên mục tiêu đang có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, từ Bảng lệnh và từ ⋯ tài liệu | lệnh gửi đi mang đúng Truyện đang viết |
| 2 | Cả hai Truyện đều có tab Hành trình viết; tab kia mở trước | chỉ hộp của đúng Truyện mở |
| 3 | Truyện kia đã có mục tiêu 1.500 tiếng: sửa, rồi «Bỏ mục tiêu» | chạm đúng mục tiêu của Truyện đang viết; mục tiêu kia còn nguyên |
| 4 | Hai khung, hai Truyện | theo khung đang giữ quyền sửa |
| 4b | Đang viết nháp rời, tab Hành trình viết của «Mùa gió chướng» mở phía sau | không hộp của Truyện nào mở; mục mờ, ghi «Mục tiêu đặt theo Truyện», tới khi [P-G93](P-G93-danh-sach-muc-tieu-viet.md) gộp |
| 5 | Hộp | dòng đầu có tên Truyện; chưa đặt tên thì «Truyện chưa đặt tên». Chưa có trong A27: ghi Chỗ lệch |
| 6 | Đọc mục tiêu lỗi, tab đích đóng trước khi hộp mở | yêu cầu hết hiệu lực, không hộp nào tự bật sau đó |
| 7 | Gõ nhầm 30.000 rồi sửa thành 3.000 trong cùng ngày (MD-425) | sửa mục tiêu đang có thì hộp có «Áp từ: tuần này · tuần sau» (kỳ ngày: «hôm nay · ngày mai»; kỳ tháng: «tháng này · tháng sau»), kèm dòng nói trước kết quả. Đặt trong chính hôm nay thì chọn sẵn kỳ này, còn lại chọn sẵn kỳ sau |
| 7b | Hoàn tác lượt đổi áp từ kỳ này; trước đó đang có một số hẹn cho kỳ sau | số của kỳ này về như cũ **ngay**, số đã hẹn cũng trở lại. Nay `revert` luôn gửi `effective_day: null` nên chỉ đổi từ kỳ sau |
| 8 | Mục tiêu tuần gõ nhầm 30.000, thứ Năm sửa thành 3.000, chọn «tuần này» | cả tuần này là 3.000. Gửi ngày hôm nay thì lõi chia theo ngày, ra 14.572 |
| 8b | Đặt hôm thứ Ba, thứ Năm sửa, chọn «tuần này» | theo số mới từ thứ Ba; không `input.invalid` |
| 9 | Ba tuần viết luật phép thuật ở hồ sơ Wiki, mục tiêu vẫn 0 (MD-427) | hộp ghi «Chỉ tính chữ gõ ở bản thảo và Chương. Chữ ở hồ sơ Wiki xem ở Sản lượng.»; chọn phút cũng có câu đó |
| 10 | Kho chỉ đọc; lõi im lặng | như nay |

## Phạm vi sửa

`app/src/lib/features/journey/`, `app/src/app/` (`StudioPage.svelte`, chỗ gọi từ Bảng lệnh), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust: lõi đã nhận `effective_day`.

## Hợp đồng

- Yêu cầu mở hộp mang **phạm vi** (một Truyện, hoặc mọi Truyện); `DailyGoal` chỉ nhận khi đúng phạm vi của nó.
- Kỳ tuần, tháng áp từ kỳ này: gửi **ngày đầu kỳ**; đoạn đang áp bắt đầu sau ngày đó thì gửi ngày đầu của đoạn. Trong kỳ còn đoạn cũ (đã tạm dừng rồi tiếp tục) thì câu nói trước ghi đúng số lõi sẽ tính.
- Hoàn tác có số hẹn: hai lượt gửi, mỗi lượt một `op_id`, số hiện tại trước, số hẹn sau. Bỏ cờ chung không kèm đích.
- Bộ thử của P-F51 chỉ có một Truyện: thêm ca **hai Truyện** cho cả hai lối mở, xem đúng lệnh gửi đi.
- [P-G93](P-G93-danh-sach-muc-tieu-viet.md) làm danh sách trên nền này; [P-F49](P-F49-hanh-trinh-viet-quay-lai-sau-khi-nghi.md) sửa cùng tab: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** mục tiêu tính cả chữ ở Wiki (câu 65 ở Kế hoạch đợt 5 và 6); tự chuyển lại mục tiêu đã lỡ đặt nhầm.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử với hai Truyện trên Windows.

## Không làm

Danh sách mục tiêu ([P-G93](P-G93-danh-sach-muc-tieu-viet.md)).

## Bàn giao

**Chờ duyệt vòng 1**, PR #1998. Đã đọc 3/3; đọc thêm `m08_journey/goals.rs`, `goal_progress.rs` để biết lõi nhận `effective_day` từ ngày nào và chia chỉ tiêu tuần ra sao (ca 8).

**Đã xong**

- Ca 1 đến 4, 6: `askForGoal(story)` mang mã Truyện, `DailyGoal` chỉ nhận yêu cầu của Truyện mình; đọc lỗi hoặc đóng tab thì yêu cầu hết hiệu lực.
- Ca 5, 9: dòng đầu hộp là tên Truyện; câu về chữ ở hồ sơ Wiki có ở cả tiếng lẫn phút.
- Ca 7, 8: «Áp từ» ở `goal-target.ts`. «Hôm nay» của mục tiêu tuần gửi ngày đầu tuần, nên cả tuần theo số mới, tuần đã qua giữ số cũ. Lõi không cho lùi qua ngày đặt mục tiêu hay ngày tạm dừng: khi đó số mới áp từ ngày sớm nhất được, câu xem trước nói ngày và chỉ tiêu thật của tuần. Hoàn tác trả cả số cũ lẫn lần hẹn bị thay.

**Ngoài Phạm vi sửa:** `app/src/lib/bridge/sample-commands.ts`, hai chỗ cầu mẫu trả khác lõi: đổi số lùi quá ngày đầu của đoạn đang áp phải là `input.invalid`; tiếp tục sau tạm dừng không biến ngày đã nghỉ thành ngày viết. `goal-steps.json` thêm 18 bước, lõi và cầu mẫu cùng đọc.

**Ca cũ đã sửa theo mặc định mới:** `daily-goal.spec.js`, `period-goal.spec.js` chọn rõ «Ngày mai», «Tuần sau» khi xem lần hẹn.

**Chỗ lệch bản sao** (A26 `.dlg2`, A27 «Đổi chỉ tiêu…»; canvas `1798614438-7b78`)

- Tên Truyện ở dòng đầu hộp: bản sao chưa có, theo ca 5.
- «Áp từ» của A27 có «Đầu kỳ kế tiếp · Hôm nay · Ngày khác»; mã có «Hôm nay · Ngày mai/Tuần sau» theo ca 7.
- A27: ngày trước mốc đổi giữ số cũ, kỳ bị cắt chia theo ngày; mã đổi cả tuần theo ca 8.

**Kiểm:** xem thân PR. Người kiểm còn: thử hai Truyện trên Windows. Phần hình ở `docs/phat-trien/no-hinh/P-U13.md`.

**Còn mở:** #1952 viết lại phần ghi của `DailyGoal.svelte`, #1876 cũng sửa tệp này: bên gộp sau lấy `main`.

**Câu hỏi cho TL**

1. Ca 7 nêu kỳ tháng, nhưng hộp chưa đặt được mục tiêu tháng (`SIMPLE_PERIODS`), nên chưa có «tháng sau». Để P-G93 thêm cùng kỳ tháng?
2. «Đặt trong chính hôm nay» hiểu là mục tiêu **tạo** hôm nay; lõi không trả ngày của lần đổi số, nên số cũ vừa đổi nhầm hôm nay vẫn chọn sẵn kỳ sau. Mục tiêu tạo hôm nay mà đang có lần hẹn cũng chọn sẵn kỳ sau, vì ô đang hiện số đã hẹn. Giữ vậy?
