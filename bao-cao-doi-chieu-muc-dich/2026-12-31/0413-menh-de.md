# Đối chiếu mục đích · Ai biết gì, ai nói dối, chỗ lộ bí mật · 2026-12-31 04:13

- **Tạo lúc** 2026-12-31 04:13 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 3:14](../2026-12-30/0314-menh-de.md).
- **Main** 04cb06c57b1abeebdaa73395074fdcf7dd5b1333 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Mục đỏ cũ (một cảnh chỉ ghi được một sự việc) đã sửa ở lõi, các mục cũ còn lại đều có nơi nhận hoặc đang chờ chốt. Chỗ lệch nặng nhất còn thiếu phiếu: ghi sai một lượt thì không sửa được, nên chia cảnh hay chia Chương về sau cũng không gắn lại được lượt cũ. 0 🔴, 5 🟠, 0 🟡, 1 câu hỏi mới và 1 câu nhắc lại.

**Cách kiểm.** Mệnh đề vẫn chưa nối vào app thật (P-E41 `san_sang`; P-E42, P-F34, P-E51 `cho`). Đã đi thử màn mẫu `#/p/propositions` trên Chromium 1440x900. Đã chạy ba ca thử tạm trên lõi (Linux) trong bản sao ngoài repo, không đưa lên; Wiki và Timeline ở đó là cổng đọc giả của bộ thử P-M41.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; bàn phím; 1.100 px; lệnh chia cảnh thật chạy cùng mệnh đề. P-A99, P-G45 mới đọc chữ, chưa có mã.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, ghi dần, chia cảnh sau (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS»), và người viết trinh thám có đồng phạm, có người hiểu lầm (LD `01:77`; HS `:96`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Ghi ba việc của Lan trong một Chương chưa chia cảnh | lõi ghi được, đúng thứ tự (ca của P-G09) | Không |
| Chọn nhầm người nghe, muốn sửa lượt | khung Lượt chỉ có công tắc; bấm đúp không mở gì | Có (MD-227) |
| Chia cảnh cho Chương đó rồi ghi thêm một việc ở cảnh đầu | lượt cũ đứng trước mọi cảnh, «Nói dối» thành «Nói bừa mà sai» | Có (MD-228) |
| Tạo «Ai giết ông Bảy?» với hai đáp án cuối | biết một người là đủ «Sáng tỏ» | Có (MD-230) |
| Ghi người mẹ thấy tận mắt mà hiểu sai | chọn «Chứng kiến» thì app ghi mẹ «Biết» | Có (MD-231) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước, đọc lại nguồn, vẫn đúng; tách thêm mong muốn 8. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09» ở `docs/hien-hanh/`; «A8», «A23» ở `docs/thiet-ke/van-ban/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả truyện dài, khi viết hay sửa một Chương, cần hỏi «ai biết bí mật ở Chương này» để nhân vật không nói điều chưa biết | LD `01:128`, `06:47`; 09 `:1062` | **Chưa tới** | Ô «Tính tới» ở P-E41, P-E42 |
| 2 | Tác giả cần tách sự thật, điều nhân vật tin và điều người đọc đã gặp, để lộ đúng lúc, kể cả lộ một phần | LD `06:54`; 02 `:140`, `:151` | **Đạt một phần** | Ba lớp có đủ. Độc giả chọn sẵn ở P-F34. Bí mật có hai đáp án cùng đúng thì **sai** (MD-230) |
| 3 | Tác giả cần ghi lời nói dối, hiểu lầm: ai nói, ai nghe, ai tin, để theo được hậu quả | 02 `:146`, `:150` | **Đạt** ở lõi với nói dối; hiểu lầm do tự thấy **đạt một phần** | P-G09 đã gộp; MD-231 |
| 4 | Tác giả cần giữ «chưa rõ» khi chưa có căn cứ, và app không tự coi người khác cũng biết | LD `01:161`; 02 `:146` | **Đạt** | Như lượt trước, `answers.rs` không đổi |
| 5 | Người viết theo mạch cần ghi dần khi viết, chưa cần Timeline hay đủ tư liệu, để không ngắt mạch | 09 `:1005`; HS `:90`; LD `01:120` | **Đạt một phần** | Thêm đáp án, thêm người ở P-F34. Sửa lượt đã ghi thì **thiếu** (MD-227) |
| 6 | Tác giả đảo Chương cần biết chỗ lộ bí mật nào đổi theo | HS `:139`, `:268` | **Chưa tới** | P-E51 Phần 2 (gộp từ P-G12) |
| 7 | Tác giả cần đọc điều một nhân vật biết ngay trong hồ sơ, và ghi điều giấu, vỏ bọc, manh mối | 09 `:1005`, `:1030`; 02 `:148` đến `:149` | **Chưa tới** | M7 bước 2, Kế hoạch đợt 5 và 6 |
| 8 | Người viết theo mạch chia cảnh, chia Chương về sau cần điều đã ghi theo đúng chỗ, để không phải ghi lại | HS `:90` («chia/gộp và thử trật tự»); LD `01:33`; A8 `:117` | **Thiếu** | MD-228, MD-229 |

## Phát hiện

### MD-227 · 🟠 · Ghi sai một lượt thì chỉ có xóa rồi ghi lại từ đầu

- **Tài liệu muốn:** «Sửa lượt | Bảng › Sửa lượt… › Lưu lượt», 2 thao tác (A23 `:220`). «Dữ liệu cấu trúc có thể hình thành dần khi tác giả tra cứu, viết» (LD `01:120`).
- **Hiện đang:** khung Lượt chỉ có công tắc, và nút xóa ở lượt vừa thêm (`TurnList.svelte:91`, `:123`); bấm vào lượt không mở gì. Lõi có `update_turn`, P-E41 có `prop_turn_update`, P-E42 `:54` có cả cách Hoàn tác «sửa lượt», nhưng P-E42, P-F34, P-E51 đều không nói tác giả bấm vào đâu để sửa, và Nghiệm thu không có ca nào.
- **Tác giả gặp gì:** ghi mẹ «Tin» trong khi mẹ chỉ «Nghi». Muốn đổi một ô thì phải xóa lượt, chọn lại loại, cảnh, người nói, người nghe, phản ứng, đáp án, gõ lại câu đã nói, rồi bấm «Lên» cho về đúng thứ tự.
- **Đề xuất nhỏ nhất:** ⋯ ở mỗi lượt có «Sửa lượt…», mở lại đúng hộp Thêm lượt với mọi ô đã điền, nút «Lưu lượt». Đổi được cảnh ngay trong hộp.
- **Phiếu hoặc bảng phải đổi:** P-F34, thêm một hàng ở Bảng ca. Ca Hoàn tác phải trả cả thứ tự cũ, như báo cáo định kỳ 31/12 3:30 mục 5 đã nêu.
- **Ai quyết:** TL.

### MD-228 · 🟠 · Chia cảnh sau khi đã ghi: lượt cũ đứng trước mọi cảnh, lời nói dối thành «Nói bừa mà sai»

- **Tài liệu muốn:** «Chia cảnh sau thì lượt chuyển sang cảnh đầu có sự việc» (A8 `:117`). Người viết theo mạch ưu tiên «sắp xếp, chia/gộp và thử trật tự» (HS `:90`).
- **Hiện đang:** lượt gắn cả Chương luôn đứng trước cảnh đầu (`turn_read.rs:75`), không chuyển sang cảnh nào. Đã thử trên lõi: ghi Lan nói dối mẹ ở Chương chưa chia cảnh, rồi ghi Lan thấy thủ phạm ở cảnh 20.2 của chính Chương đó. Bảng xếp lời nói dối lên trước, nhãn là «Nói bừa mà sai». Đổi thứ tự hai việc trả `conflict.state`, vì «Lên», «Xuống» chỉ chạy trong một chỗ. Không có báo.
- **Tác giả gặp gì:** nháp Chương 5 liền một mạch, ghi lời nói dối. Tháng sau chia bốn cảnh, bổ sung cảnh Lan thấy hung thủ. App nói Lan vô tình, và cách duy nhất là xóa lượt cũ, ghi lại ở cảnh 4.
- **Đề xuất nhỏ nhất:** không tự chuyển, vì app không biết việc nào thuộc cảnh nào. Chương đã chia cảnh mà còn lượt gắn cả Chương thì trang mệnh đề có một dòng «2 việc còn gắn cả Chương 5 · Chọn cảnh», mở hộp sửa của MD-227.
- **Phiếu hoặc bảng phải đổi:** P-F34, sau MD-227; A8 `:117` sửa lại câu cho khớp.
- **Ai quyết:** TL.

### MD-229 · 🟠 · Chia Chương, chuyển đoạn: phiếu quên phần của Mệnh đề

- **Tài liệu muốn:** «Sửa một nơi ảnh hưởng nhiều nơi» là điểm khó của việc chỉnh sửa (LD `01:33`). Mục tiêu của P-A99 `:29`: nửa sau thành Chương mới, mọi thứ gắn vào nó đi theo.
- **Hiện đang:** P-A99 kể tên năm mô-đun nhận phần chuyển (`:67`), không có M6; Bảng ca có Dữ kiện (ca 6) mà không có lượt, điểm bắt đầu, chỗ đóng của mệnh đề. P-G45 cũng vậy (ca 6). Lượt gắn cảnh sẽ theo cảnh, nhưng lượt gắn cả Chương ở lại Chương đầu, và xem trước không nói.
- **Tác giả gặp gì:** Chương 14 chưa chia cảnh có ba việc: Lan thấy, Lan nói dối, em cãi lại. Chia đôi, hai việc sau nay nằm ở Chương 15 của bản văn mà vẫn ghi Chương 14. Xem «Tính tới Chương 14» thì mẹ đã «Tin sai», sớm một Chương. Không có gì nhắc.
- **Đề xuất nhỏ nhất:** thêm ca 6b vào P-A99: lượt, điểm bắt đầu, chỗ đóng gắn cả Chương ở Chương đầu, và xem trước nêu «3 việc của mệnh đề gắn cả Chương 14 sẽ ở lại Chương 14». P-G45 dùng lại đúng câu đó.
- **Phiếu hoặc bảng phải đổi:** P-A99 (Bảng ca, Phạm vi sửa thêm `m06_prop`), P-G45 ca 6, P-F05 Phần 2 (câu ở hộp).
- **Ai quyết:** TL.

### MD-230 · 🟠 · Hai đáp án cùng đúng: biết một là app coi như biết hết, và mời đóng «Sáng tỏ»

- **Tài liệu muốn:** tiết lộ có thể «hé lộ một phần hay toàn phần» (02 `:151`); điều nhân vật biết cần ghi «tới mức nào» (02 `:146`). Đặc tả cho «một hoặc nhiều đáp án cuối» (09 `:997`), và hộp Thêm mệnh đề mời chọn: «Bấm ô vuông để đánh dấu đáp án cuối, chọn được nhiều».
- **Hiện đang:** «giữ đáp án nào trong số đó cũng đúng» (P-M67 `:47`, `answers.rs:158`). Đã thử trên lõi với hai đáp án cuối Dũng và Minh, nhân chứng chỉ kể Dũng cho Lan và Độc giả: cả hai thành «Biết», gợi ý trả «đóng, Sáng tỏ». Lan nói «Không phải Minh» thì bị xếp là «Nói dối». Mỗi người chỉ giữ được một đáp án: Lan được cho biết thêm Minh thì bảng bỏ mất Dũng.
- **Tác giả gặp gì:** Dì Tư giết ông Bảy, Chú Năm tiếp tay. Chương 30 lộ Dì Tư. App ghi mọi người và Độc giả đã biết, có thể đóng «Sáng tỏ», trong khi cú lật Chú Năm ở Chương 40 còn nguyên. Lan thật lòng bênh Chú Năm thì app gọi Lan là kẻ nói dối.
- **Đề xuất nhỏ nhất:** theo câu 1. Bản đầu: có từ hai đáp án cuối thì người giữ một đáp án hiện «Biết một phần», gợi ý là «Sáng tỏ một phần», và lời nói về đáp án cuối kia không bị gọi là «Nói dối». Chưa làm kịp thì đổi câu ở hộp: «Nhiều người cùng làm thì tạo mỗi người một câu hỏi».
- **Phiếu hoặc bảng phải đổi:** phiếu lõi M6 mới cỡ S (P-M67 Bất biến 2, ca 14); câu gợi ý ở P-E42.
- **Ai quyết:** chủ dự án (câu 1), vì đổi nghĩa của «đáp án cuối».

### MD-231 · 🟠 · «Chứng kiến» và «Giả vờ» làm điều khác với tên gọi, hộp không nói

- **Tài liệu muốn:** phân biệt «hiểu sai» với «biết rõ» (02 `:146`), và vỏ bọc thì «người bị ảnh hưởng tin hình ảnh ấy» (02 `:148`). «Manh mối khác kết luận chắc chắn» (02 `:171`).
- **Hiện đang:** «Chứng kiến» luôn nghĩa là biết đúng sự thật, không có ô ghi người đó hiểu ra điều gì (`answers.rs:238`; lõi từ chối khi gửi kèm đáp án). «Giả vờ» không làm người xem tin gì cả (`answers.rs:310`). Hộp Thêm lượt không giải thích hai điều này; P-F34 ca 4 chỉ thêm dòng giải thích cho năm loại còn lại.
- **Tác giả gặp gì:** mẹ thấy Dũng cầm mảnh chậu vỡ, tưởng Dũng làm. Chọn «Chứng kiến» thì bảng ghi mẹ «Biết: Anh thợ», ngược với truyện. Kẻ mạo danh giả làm con thất lạc trước mặt mẹ: chọn «Giả vờ» thì mẹ vẫn «Chưa rõ», như chưa ai lừa được ai. Loại hợp nhất cho ca đầu là «Lộ dấu hiệu», nhưng loại này bắt chọn một người để lộ, không có người đó thì lõi từ chối.
- **Đề xuất nhỏ nhất:** mỗi loại, kể cả ba loại hay dùng, có một dòng nói hệ quả. «Chứng kiến: thấy đúng sự thật. Thấy mà hiểu sai thì chọn Lộ dấu hiệu». «Giả vờ: người xem không đổi ý. Muốn họ tin thì chọn Nói».
- **Phiếu hoặc bảng phải đổi:** P-F34 ca 4, chỉ thêm chữ. Bỏ bắt buộc người để lộ ở «Lộ dấu hiệu» là việc lõi, để TL cân nhắc.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Một câu hỏi có hai đáp án cuối (hai hung thủ) thì người mới biết một đã tính là biết chưa?** Nay là rồi. **Đề xuất:** chưa, hiện «Biết một phần»; biết đủ mới là «Biết» và mới gợi ý «Sáng tỏ» (MD-230).
2. **Nhắc lại câu 30/12 3:14:** bí mật nhân vật đã biết từ trước nhưng tới Chương sau mới kể thì tính biết từ lúc nào? **Đề xuất:** từ lúc nhân vật thật sự biết; chỉ Độc giả tính từ Chương kể (MD-74). P-E51, P-F34, P-G09 đều ghi «chờ chủ dự án», nhưng câu này chưa có trong Kế hoạch đợt 5 và 6, mục 4, nên có thể chưa được hỏi.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-73 🔴 | **Đã sửa ở lõi**, P-G09 (#1498) đã gộp: bộ thử `m06_prop` chạy lại đạt, một cảnh hay một Chương ghi được nhiều việc. Tác giả chưa dùng được tới khi P-E41, P-E42 xong |
| MD-74 | Còn, chờ chủ dự án (câu 2) |
| MD-75 | Còn, ở P-E41 và P-E42; phiếu đã nhận đủ |
| MD-76 đến MD-79, MD-81 | Còn, ở P-F34. Phần «câu đã nói» của MD-79 đã có cột ở lõi |
| MD-80 | Còn, P-G12 đã gộp vào P-E51 Phần 2 |
| MD-82 | Còn, Kế hoạch đợt 5 và 6 |
| MD-156 | Còn, ở P-E42 |

P-F34 đang chờ cả P-E38 (Quan hệ), trong khi chỉ hàng 9 (tạo hồ sơ giữa chừng) cần nó. Để TL cân nhắc tách hàng 9 ra, cho tám hàng kia đi ngay sau P-E42.
