# Đối chiếu mục đích · Ai biết gì, ai nói dối, chỗ lộ bí mật · 2027-01-01 05:16

- **Tạo lúc** 2027-01-01 05:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; hai lượt trước là [30/12 3:14](../2026-12-30/0314-menh-de.md) và [31/12 4:13](../2026-12-31/0413-menh-de.md).
- **Main** 0f62e0534dc11b80b9dc13e840f712ac5e07d9a4 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Mười sáu mục cũ đều đã sửa hoặc có nơi nhận. Chỗ lệch nặng nhất còn lại: nghĩ ra câu hỏi ở Chương 14 thì không ghi được manh mối đã gieo ở Chương 4, và chưa phiếu nào mở lối. 0 🔴, 3 🟠, 0 🟡, 1 câu hỏi.

**Cách kiểm.** Lệnh của Mệnh đề đã gộp (P-E41, #1576), màn thật thì chưa (P-E42 `san_sang`; P-F34, P-E51, P-G54 `cho`). Đã đi thử màn mẫu `#/p/propositions` trên Chromium 1440x900. Đã chạy bảy ca tạm trên lõi (Linux) ở bản sao ngoài repo, không đưa lên; Wiki và Timeline ở đó là cổng đọc giả của bộ thử P-M41.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; bàn phím; 1.100 px; cảnh kéo dài qua hai Chương. P-F34, P-E51, P-G54, P-K01 mới đọc chữ, chưa có mã.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, nghĩ ra câu hỏi sau khi đã viết nhiều Chương (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS»), và người viết trinh thám kể không theo thứ tự xảy ra (HS `:96`; LD `01:77`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Câu hỏi bắt đầu ở 20.3, ghi thêm một việc ở 1.3 | Màn mẫu cho chọn và lưu; lõi từ chối `input.invalid` | Có (MD-329) |
| Lan được biết không phải Dũng, rồi không phải Minh, rồi kể lại điều đầu | Điều đầu biến mất, lời kể lại thành «Nói bừa mà đúng» | Có (MD-330) |
| Lan nghi Dũng, rồi nghi thêm Minh | Chỉ còn nghi Minh | Có (MD-330) |
| Lan thấy hung thủ ở Chương 20; Chương 21 hồi tưởng, lúc đó Lan còn ngỡ là Dũng | Chương 21 ghi Lan «Biết», lời của Lan là «Nói dối» | Có (MD-331) |

## Mong muốn và hiện trạng

Nguồn đọc lại trước khi xem thiết kế, phiếu và mã. Mong muốn 1 đến 8 giữ từ hai lượt trước; 9 mới. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09» ở `docs/hien-hanh/`; «A5», «A8» ở `docs/thiet-ke/van-ban/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả truyện dài, khi viết hay sửa một Chương, cần hỏi «ai biết bí mật ở Chương này» để nhân vật không nói điều chưa biết | LD `01:128`, `06:47`; 09 `:1062` | **Đạt** ở lõi, màn **chưa tới** (P-E42); Chương hồi tưởng thì **sai** | `prop_list` nhận chỗ tính (`summaries.rs`); MD-331 |
| 2 | Tác giả cần tách sự thật, điều nhân vật tin và điều người đọc đã gặp, để lộ đúng lúc, kể cả lộ một phần | LD `06:54`; 02 `:140`, `:151` | **Chưa tới**: P-F34 hàng 5, P-G54 | Ba lớp đã có ở lõi |
| 3 | Tác giả cần ghi lời nói dối, hiểu lầm: ai nói, ai nghe, ai tin, để theo được hậu quả | 02 `:146`, `:150` | **Đạt** ở lõi | Hiểu lầm do tự thấy: P-F34 hàng 4 |
| 4 | Tác giả cần giữ «chưa rõ» khi chưa có căn cứ, và app không tự coi người khác cũng biết | LD `01:161`; 02 `:146` | **Đạt** | Người không có trong lượt vẫn «Chưa rõ» hoặc «Không biết có câu hỏi» ở mọi ca tạm |
| 5 | Người viết theo mạch cần ghi dần khi viết, chưa cần Timeline hay đủ tư liệu, để không ngắt mạch | 09 `:1005`; HS `:90`; LD `01:120` | **Đạt một phần** | Thêm, sửa về sau: P-F34. Ghi lùi về Chương trước chỗ bắt đầu thì **thiếu** (MD-329) |
| 6 | Tác giả đảo Chương cần biết chỗ lộ bí mật nào đổi theo | HS `:139`, `:268` | **Chưa tới** | P-E51 Phần 2 |
| 7 | Tác giả cần đọc điều một nhân vật biết ngay trong hồ sơ, và ghi điều giấu, vỏ bọc, manh mối | 09 `:1005`, `:1030`; 02 `:148`, `:149` | **Chưa tới** | M7 bước 2, Kế hoạch đợt 5 và 6 |
| 8 | Người viết theo mạch chia cảnh, chia Chương về sau cần điều đã ghi theo đúng chỗ | HS `:90`; LD `01:33` | **Chưa tới** | P-F34 hàng 11; P-A99, P-G45 ca 6b |
| 9 | Người viết trinh thám cần theo từng người nghi ai, đã loại ai, để dẫn manh mối cho đúng | LD `01:77`; 02 `:146`, `:147` | **Thiếu** | MD-330 |

## Phát hiện

### MD-329 · 🟠 · Nghĩ ra câu hỏi ở Chương 14 thì không ghi được manh mối đã gieo ở Chương 4

- **Tài liệu muốn:** «Dữ liệu cấu trúc có thể hình thành dần khi tác giả tra cứu, viết» (LD `01:120`). Người đọc «thấy một manh mối ở chương 12 và được biết sự thật ở chương 40» (09 `:1061`).
- **Hiện đang:** câu hỏi mới lấy cảnh đang viết làm chỗ bắt đầu (P-E42 `:32`), và lõi từ chối mọi việc đứng trước chỗ đó (`turns.rs:177`). Đã thử: câu hỏi bắt đầu ở 20.3, ghi việc ở 20.1 thì trả `input.invalid` ở ô cảnh, không nói rằng vì cảnh đứng trước chỗ bắt đầu. Ô «Cảnh» ở màn mẫu vẫn liệt kê từ 1.1 và lưu được. Lõi đã có `set_proposition_start` (`start.rs`): đã thử, lùi về 20.1 thì ghi được ngay. Nhưng lệnh `prop_start_set` chỉ có ở P-E51 `:27`, và ở đó chỉ dùng cho «Trước truyện» và ô chỗ bắt đầu lúc tạo.
- **Tác giả gặp gì:** đang viết Chương 14 mới tạo «Ai giết ông Bảy?». Quay lại ghi con dao đã lộ ra ở Chương 4: chọn cảnh, điền đủ, bấm lưu thì báo lỗi, không nói vì sao. Muốn ghi được thì phải cất câu hỏi này, tạo lại từ Chương 4 rồi nhập lại mọi việc. P-F34 hàng 12 (biết từ trước) cũng vấp đúng chỗ này khi chọn một cảnh sớm hơn chỗ bắt đầu.
- **Đề xuất nhỏ nhất:** chọn cảnh sớm hơn thì hộp nói «Câu hỏi này đang bắt đầu ở Chương 14. Lưu thì nó bắt đầu từ Chương 4.»; lưu gọi `prop_start_set` rồi ghi việc, một Hoàn tác trả lại cả hai. P-E42 gộp trước thì tạm làm mờ các cảnh sớm hơn, kèm lý do.
- **Phiếu hoặc bảng phải đổi:** P-F34, thêm một hàng và dời `prop_start_set` từ P-E51 sang đây, vì hàng 12 cần nó mà phiếu cho làm trước P-E51; P-E42, một câu ở hộp Thêm việc.
- **Ai quyết:** TL.

### MD-330 · 🟠 · Mỗi người chỉ giữ được một điều: loại nghi phạm thứ hai thì quên người thứ nhất

- **Tài liệu muốn:** điều nhân vật biết cần ghi «tới mức nào» (02 `:146`), và «ai tin hoặc nghi điều gì» (02 `:147`). Trinh thám đi «theo manh mối và thứ tự tiết lộ» (LD `01:77`).
- **Hiện đang:** mỗi ô giữ đúng một đáp án hoặc một «Không phải X», điều mới đè điều cũ (`answers.rs`, `Cell::update`). Đã thử trên lõi: Anh thợ tận mắt thấy, nói thật với Lan «không phải Dũng» rồi «không phải Minh». Bảng chỉ còn «không phải Minh». Lan kể lại với mẹ «không phải Dũng» thì bị xếp là «Nói bừa mà đúng», và mẹ thành «Đúng, căn cứ sai» (`answers.rs:185`). Nghi hai người cũng vậy: nghi Dũng rồi nghi Minh thì mất Dũng. P-M67 `:126` để ngoài miền việc suy ra người còn lại, nhưng không nói rằng điều cũ bị mất.
- **Tác giả gặp gì:** thám tử loại dần ba nghi phạm qua ba Chương. Tới Chương 18, bảng ghi thám tử chỉ biết «không phải Chú Năm». Thám tử nhắc lại điều đã kiểm ở Chương 12 thì app nói là nói bừa. Tác giả tin bảng thì viết thêm cảnh giải thích thừa, không tin thì bỏ công cụ.
- **Đề xuất nhỏ nhất:** giữ một tập các «Không phải X» đã biết và các người đang nghi; điều mới chỉ thay điều trái với nó. Nói lại điều đã loại là «Nói thật». Không tự suy ra người còn lại.
- **Phiếu hoặc bảng phải đổi:** P-G54, vì Bất biến 2 («Biết thêm một đáp án không làm mất đáp án đã biết») đã đổi đúng chỗ giữ này: thêm hai ca. Không cần migration thêm, bảng luôn tính lại từ lượt.
- **Ai quyết:** TL.

### MD-331 · 🟠 · Chương hồi tưởng: nhân vật thời trẻ bị coi là đã biết chuyện về sau

- **Tài liệu muốn:** người viết phi tuyến cần «Tách thứ tự tiết lộ và thời gian sự kiện» (HS `:96`). «Chương hồi tưởng… hiện đúng thời điểm năm 9 chứ không phải “sau Chương 3”» (A5 `:55`).
- **Hiện đang:** Mệnh đề chỉ xếp theo thứ tự kể (`turn_read.rs`, `position`). Đã thử trên lõi: Lan thấy hung thủ ở Chương 20; Chương 21 hồi tưởng, Lan khi đó thật lòng bảo mẹ là Dũng. Bảng ghi Lan «Biết» ở Chương 21 và lời của Lan là «Nói dối». Chốt 31/12 08:03 (câu 35) đã cho Dữ kiện theo mốc đọc theo lúc xảy ra khi cảnh có giờ. P-K01 Phần 2 nhận phần đó và hẹn Quan hệ ở phiếu sau (`:84`), không nhắc Mệnh đề. P-F34 hàng 12 chỉ chữa chiều ngược lại: biết từ trước mà kể sau.
- **Tác giả gặp gì:** viết Chương hồi tưởng, đặt «Tính tới» ở Chương đó để xem Lan lúc ấy biết gì, và nhận câu trả lời của mười năm sau. Trên lưới Wiki × Timeline (A5), cùng một cột Chương sẽ hiện vết thương của năm xưa cạnh hiểu biết của hôm nay.
- **Đề xuất nhỏ nhất:** theo câu 1. Trước mắt, cột ở Chương có cảnh hồi tưởng mang dấu «đọc theo thứ tự Chương», cùng câu với P-K01 ca 13.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi M6 mới sau P-K01, dùng chung cách so giờ; dấu ở P-E42 hoặc P-F34.
- **Ai quyết:** chủ dự án (câu 1), rồi TL.

## Câu hỏi cho chủ dự án

1. **Chương hồi tưởng có giờ thì «ai biết gì» cũng tính theo lúc xảy ra, như đã chốt cho Dữ kiện theo mốc, phải không?** **Đề xuất:** phải, với nhân vật; Độc giả vẫn tính theo thứ tự kể. Cảnh chưa có giờ thì theo số Chương như nay, có dấu báo. Hợp với chốt câu 33 («từ lúc nhân vật thật sự biết; chỉ Độc giả tính từ Chương kể»). Có thể để sau bản beta, miễn là có dấu.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-73 | Đã sửa ở lõi (P-G09); `prop_turn_create` đã nhận nhiều việc một chỗ |
| MD-74 | Đã chốt 31/12 08:03, P-F34 hàng 12 nhận. Chọn một cảnh sớm hơn chỗ bắt đầu thì còn vấp MD-329 |
| MD-75 | Lõi và lệnh đã xong (P-E41); ô «Tính tới» ở P-E42 |
| MD-76 đến MD-79, MD-81 | Còn, P-F34 hàng 1 đến 9 nhận đủ. Phần «câu đã nói» đã có ở lệnh |
| MD-80 | Còn, P-E51 Phần 2; P-G62 mà nó chờ đã gộp |
| MD-82 | Còn, Kế hoạch đợt 6, hàng «M6 nâng cao» |
| MD-156 | Còn, P-E42 nay có đủ đường làm |
| MD-227, MD-228, MD-231 | Còn, P-F34 hàng 10, 11, 4 nhận đủ |
| MD-229 | Còn, P-A99 và P-G45 ca 6b; câu ở hộp tại P-F84 |
| MD-230 | Đã chốt 31/12 08:03, P-G54 nhận đủ |
