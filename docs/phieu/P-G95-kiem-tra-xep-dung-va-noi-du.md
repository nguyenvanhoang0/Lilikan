# P-G95 · Cột Kiểm tra: chỗ lặp sát nhau đứng đầu, sửa một chỗ không báo «hết» khi còn chỗ khác

- **Tạo lúc** 2027-01-01 18:34 (UTC+07:00)
- **Ảnh hưởng đến** cột Kiểm tra ở Soạn thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 18:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1811-kiem-tra.md), MD-371 đến MD-375; hàng 1b chuyển từ [P-F94](P-F94-don-sau-dot-1680.md) hàng 18. TL sửa 1/1 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1930.md). TL sửa 1/1 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2130.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F79](P-F79-cot-kiem-tra-di-toi-tung-cho.md) đã gộp #1724); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G95`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/writing-checks/checks.ts` | dòng 60–290 | 60–290 | 1.011 |
| 2 | `app/src/lib/features/writing-checks/tokens.ts` | dòng 1–40 | 1–40 | 200 |

## Mục tiêu

Viết xong một cảnh, mở Kiểm tra: dòng đầu là «nhìn» ba lần trong sáu tiếng, không phải «ba» của «ba lô» và «ba năm». Sửa xong chỗ đó, cột nói còn hai chỗ nữa trong Chương.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Nhóm «Từ lặp gần nhau», cảnh 689 tiếng của báo cáo (MD-371) | xếp theo **đoạn sát nhất** đủ số lần báo ở trong cụm (số tiếng từ lần đầu tới lần cuối của đoạn đó), nhỏ đứng trước; một lần lẻ cách 90 tiếng không làm «nhìn» ba lần trong sáu tiếng tụt xuống; bằng nhau thì nhiều lần hơn, rồi thứ tự trong bài. Không đổi luật tìm, không đổi ngưỡng |
| 1b | Kiểm tra: bỏ qua «bỗng» cho cả Truyện ở Chương 1, mở Chương 2 chỉ có một câu sạch: ghi «Không còn chỗ nào ngoài 1 chỗ đã bỏ qua» | chỉ đếm lượt bỏ qua đã che đúng chỗ trong bài này; không có thì «Không có từ nào lặp…». Ký tự `\u2060` ở `writing-checks/vi.json` viết lại dạng thoát |
| 2 | «bỗng» lặp ở đoạn 1, 3, 5 (MD-372) | vẫn một dòng; dòng phụ «đoạn 1 · còn 2 nơi khác trong Chương». Một nơi là một cụm đủ số lần báo, lấy lần lượt từ đầu bài, không đè lên nhau |
| 2b | Sửa hết chỗ ở đoạn 1 | «Xong chỗ này · còn 2 nơi», không ghi «Đã sửa hết»; hết cả ba nơi mới ghi «Đã sửa hết»; bấm dòng đó thì tới nơi kế ngay, không phải bấm hai lần |
| 2c | Bỏ qua › «Chỗ này» khi còn nơi khác | thông báo nói đã bỏ qua ở đoạn 1, còn 2 nơi; dòng chuyển sang nơi kế |
| 3 | Hồ sơ «Hòa»; bài có «Hoà», «Hoà», «Hòa» (MD-373) | «Hòa · 3 chỗ khớp tên»; từ lặp cũng coi hai cách đặt dấu là một; chỗ tô theo đúng chữ trong bài |
| 4 | Bỏ qua câu 45 tiếng rồi viết tiếp thành 185; đoạn 210 thành 810 (MD-374) | báo lại khi dài thêm quá một ngưỡng nữa so với lúc bỏ qua; sửa vài chữ thì vẫn im. Lượt bỏ qua cũ không có số thì giữ như nay |
| 4b | Đoạn đó báo lại ở 810 tiếng, bấm Bỏ qua lần hai | im; viết thêm quá một ngưỡng nữa mới báo. «Báo lại» ở danh sách đã bỏ qua gỡ mọi lượt của đoạn đó |
| 5 | Bản thảo ngoài Truyện; Thư viện có hồ sơ «Quyên» (MD-375) | có mục Từ khóa Wiki, đọc hồ sơ Dùng chung như «@»; «Quyên» không bị báo là từ lặp. Nút Gắn vẫn không có |
| 6 | Chương 20.000 tiếng | không chậm hơn nay quá 1,2 lần; ghi số đo |

## Phạm vi sửa

`app/src/lib/features/writing-checks/`, `app/src/lib/text/` (chỉ dùng lại), `app/src/app/` (chỗ đọc hồ sơ cho cột), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ca 3 dùng lại `text/tone-placement.ts` của Tìm kiếm khi tạo khóa so; không viết phép quy thứ hai. Lượt bỏ qua đã lưu theo khóa cũ vẫn phải nhận ra.
- Ca 4, 4b: số tiếng lúc bỏ qua nằm ở **đuôi của khóa** (ví dụ `paragraph:<id>|n=810`), lõi giữ nguyên khóa của giao diện nên không cần Rust và lần bỏ qua thứ hai là dòng mới. Khóa cũ không có đuôi thì như nay. Lượt ghi giữ riêng khóa của dòng (không đuôi), để «Bỏ qua» lỗi thì câu lỗi vẫn đứng đúng dòng như P-F79 ca 19; có ca thử. Ngưỡng lấy đúng ngưỡng câu dài, đoạn dài đang đặt.
- A0 xếp theo số lần: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** đổi ngưỡng 3 lần trong 100 tiếng (thử trên truyện thật trước beta, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)); tên gõ nhầm (đợt 6).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3 đỏ trước khi sửa.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1913 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1913 đã duyệt Đạt.

## Không làm

Sửa chữ thay tác giả.

## Bàn giao

Đã đọc 2/2. Mọi ca của Bảng ca đã làm, có bộ thử.

**Điểm nối:**

- `dismissal-key.ts`: khóa lượt bỏ qua có đuôi `|n=<số tiếng>`; `readDismissalKey` trả khóa của dòng, nhận cả khóa lưu theo cách đặt dấu cũ. Câu lỗi khi ghi hỏng đi theo khóa này.
- `CheckBook.listed`: danh sách «Đã bỏ qua», mỗi câu, đoạn một dòng; `restore` gỡ mọi lượt của chỗ đó, hỏng thì một Thử lại gửi lại cả loạt.
- `RepeatFinding.others`, `leftIfDismissed`; `CheckReport.muted`: số lượt bỏ qua đang che chỗ của chính bài này.
- `LiveChecks.loadNames(null)`: bài ngoài Truyện, đọc hồ sơ Dùng chung như «@».

**Ca đỏ trên mã cũ:** 11/11 ca tính và 10/11 ca giao diện đỏ. Ca «câu lỗi đứng dưới dòng đoạn dài» là hồi quy, xanh trên mã cũ.

**Số đo ca 6** (20.000 tiếng, mã cũ → mới): bài mẫu 34,7 → 31,4 ms; bài ngẫu nhiên 39,9 → 39,4 ms; 600 hồ sơ và 100 lượt bỏ qua 54,8 → 59,3 ms (1,08 lần).

**Chỗ lệch bản sao:** A0 xếp từ lặp theo số lần, ở đây theo độ gần (ca 1).

**Câu hỏi cho TL:**

1. Cụm từ lặp cũng ghi «còn … nơi khác», vẫn xếp như cũ.
2. Đang sửa dở một nơi thì dòng vẫn nói về nơi đó; sửa xong thì nói về nơi kế, kèm «Xong chỗ này · còn 2 nơi» (gồm cả nơi kế).
3. Hai nơi cùng một đoạn: bỏ qua «Chỗ này» vẫn nhớ theo đoạn nên bỏ cả hai; số báo đã trừ.
4. Dòng viết từ theo cách đặt dấu ở lần đầu của nơi đó.
5. Đoạn bỏ qua hai lần hiện một dòng ở «Đã bỏ qua», đếm là một.

**Chưa chạy hết tại máy:** trọn bộ Playwright (chỉ 205 ca quanh cột Kiểm tra); `cargo test` của lõi dừng ở khoảng 1.200/4.860 ca, chưa ca nào đỏ, vì diff không có Rust và CI cũng bỏ bộ này khi chỉ đổi `app/`. Chromium là bản cài sẵn của máy, vì mạng chặn tải bản của gói.

**Đọc ngoài mục lục:** các tệp của `features/writing-checks/` phải sửa; `command-palette/profiles.ts` (phạm vi của «@»); `check_dismissals.rs` (xác nhận lõi giữ nguyên khóa).

**Tiêu hao:** 1 phiên.

**Đóng phiếu (TL, 2/1):** PR #1913 đã gộp vào `main` qua PR ghép #1963. Kiểm tra: đi lần lượt từng chỗ lặp. Hai mục còn lại ở P-C50 hàng 25.
