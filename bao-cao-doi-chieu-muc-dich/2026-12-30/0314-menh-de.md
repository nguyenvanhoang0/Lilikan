# Đối chiếu mục đích · Ai biết gì, ai nói dối, chỗ lộ bí mật · 2026-12-30 03:14

- **Tạo lúc** 2026-12-30 03:14 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** d554516fa886ff77a3b90cb8fc2efbe1d8b3a340 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: lõi chỉ cho một sự việc mỗi cảnh, mỗi Chương chưa chia cảnh; thấy thủ phạm rồi nói dối ngay trong Chương đó thì không ghi được. 1 🔴, 8 🟠, 1 🟡, 3 câu hỏi.

**Cách kiểm.** Mệnh đề chưa nối vào app thật (P-E41, P-E42). Đã đi thử màn mẫu `#/p/propositions` trên Chromium 1440x900. Lõi thật chạy trên Linux bằng ba ca thử tạm trong bản sao ngoài repo, không đưa lên; Wiki và Timeline ở đó là cổng đọc giả của bộ thử P-M41.

**Chưa kiểm:** cửa sổ thật với lõi thật; Windows; đi hết bằng bàn phím; 1.100 px; Truyện nhiều mệnh đề.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, chưa biết hết đáp án và chưa lập đủ hồ sơ (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS»), và người viết trinh thám kể không theo thứ tự xảy ra (HS `:96`; LD `01:77`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Truyện chưa có mệnh đề nào, tạo «Ai giết ông Bảy?» với một đáp án | được, chỉ cần câu hỏi và đáp án, chưa cần đáp án cuối | Không |
| Chọn người chưa có hồ sơ | «Không có tên nào khớp “Người lạ mặt”.» | Có (MD-81) |
| Tạo xong, nghĩ ra nghi phạm thứ hai | không có chỗ thêm | Có (MD-77) |
| Ghi lượt đầu tiên | phải chọn loại, cảnh, người nói, người nhận, phản ứng, đáp án | Có (MD-76, MD-78) |
| Xem ông lão đang tin gì khi viết Chương 21 | danh sách trả lời theo cuối truyện | Có (MD-75) |
| Mở một mệnh đề, đọc từng cột | rõ ai biết, ai tin sai, vì sao | Không |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09» ở `docs/hien-hanh/`; «A1.2», «A8» ở `docs/thiet-ke/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả truyện dài, khi viết hay sửa một Chương, cần hỏi «ai biết bí mật ở Chương này» để nhân vật không nói điều chưa biết | LD `01:128`, `06:47`; 09 `:1062` | **Đạt một phần** | Mở từng mệnh đề thì đọc được theo cột; danh sách và bộ lọc thì sai mốc (MD-75) |
| 2 | Tác giả cần tách sự thật, điều nhân vật tin và điều người đọc đã gặp, để lộ đúng lúc | LD `06:54`; 02 `:140`; 09 `:1058` | **Đạt một phần** | Ba lớp có đủ. Độc giả bị bỏ sót (MD-76), chuyện kể sau bị xếp sai (MD-74) |
| 3 | Tác giả cần ghi lời nói dối, hiểu lầm: ai nói, ai nghe, ai tin, để theo được hậu quả | 02 `:150` | **Sai** khi hai việc cùng cảnh, còn lại **Đạt** | MD-73, MD-79 |
| 4 | Tác giả cần giữ «chưa rõ» khi chưa có căn cứ, và app không tự coi người khác cũng biết | LD `01:161`; 02 `:146` | **Đạt** | Người không có trong lượt giữ «Chưa rõ» hoặc «Không biết có câu hỏi»; chưa chọn đáp án cuối thì ghi «Tin, chưa xác định» |
| 5 | Người viết theo mạch cần ghi dần khi viết, chưa cần Timeline hay đủ tư liệu, để không ngắt mạch | 09 `:1005`; HS `:90`; LD `01:120` | **Đạt một phần** | Không cần Timeline. Nhưng không bổ sung được về sau (MD-77), phải có hồ sơ trước (MD-81) |
| 6 | Tác giả đảo Chương cần biết chỗ lộ bí mật nào đổi theo | HS `:139`, `:268`; LD `06:54` | **Thiếu** | MD-80 |
| 7 | Tác giả cần đọc điều một nhân vật biết ngay trong hồ sơ, và ghi điều giấu, vỏ bọc, manh mối | 09 `:1005`, `:1030`; 02 `:148`–`:149` | **Chưa tới**: M7 bước 2, Kế hoạch đợt 5 và 6 `:43` | Không ghi lại |

## Phát hiện

### MD-73 · 🔴 · Mỗi cảnh chỉ ghi được một sự việc; Chương chưa chia cảnh thì cả Chương chỉ một

- **Tài liệu muốn:** «Người phát ngôn ↔ lời nói ↔ người nhận ↔ mệnh đề sai» (02 `:150`). Chốt «mỗi cảnh một lượt» coi lượt là **cả cảnh**, trong đó có nhiều sự việc: «Mỗi lượt là một cảnh… sự việc trong lượt vẫn bật tắt riêng» (A1.2 `:76`, #66).
- **Hiện đang:** lõi coi mỗi sự việc là một lượt, rồi cấm lượt thứ hai cùng chỗ (`m06_prop/turns.rs:188`). Đã thử trên lõi: ghi Anh thợ chứng kiến ở Chương 20, rồi Anh thợ nói dối ở cùng Chương 20, lượt sau bị từ chối `input.invalid`; ở cùng cảnh 20.3 cũng vậy. Ví dụ chính của A8 có hai việc ở cảnh 22.2 (`A8-Menh-de.dc.html:1618`), màn mẫu chép theo (`sample-story.ts:214`, `:223`), nên **ví dụ của thiết kế không ghi được vào kho thật**. P-E42 `:62` sẽ làm mờ chỗ đã có lượt.
- **Tác giả gặp gì:** Chương 5 chưa chia cảnh: Lan thấy hung thủ, về nhà nói dối mẹ, em trai cãi lại. Chỉ ghi được một trong ba. Nếu ghi lời nói dối, app không biết Lan đã thấy, nên báo Lan «Nói bừa mà sai» và **Lan «Tin sai»**, ngược với truyện. Muốn đúng thì phải chia cảnh cho Chương, hoặc gắn việc vào cảnh không có nó.
- **Đề xuất nhỏ nhất:** bỏ phép cấm `vacant` ở Chương và cảnh; các việc cùng chỗ xếp theo `sort` đã có. Bảng gom cột cùng cảnh dưới một ô, màn mẫu đã vẽ sẵn. Không có chỉ mục duy nhất trong kho nên không cần migration; P-K03 `:38` cũng đã cho «Nền» nhiều lượt vì cùng lý do.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ S trước P-E41; bỏ dòng «Chỗ đã có lượt» ở P-E42 `:62`; ghi rõ ở 09 MD-02 `:998` rằng một lượt có nhiều sự việc. Phép cấm đến từ báo cáo định kỳ 22/12 05:30 mục 2, khi đó chưa đối chiếu với ví dụ của A8.
- **Ai quyết:** TL. Vẫn giữ chốt «mỗi cảnh một lượt» theo đúng nghĩa của A1.2 #66.

### MD-74 · 🟠 · Chuyện xảy ra trước mà kể sau: app coi nhân vật chưa biết, đổi lời nói dối thành «nói bừa»

- **Tài liệu muốn:** «phân biệt thứ tự sự kiện, thứ tự kể và thông tin đã được tiết lộ» (LD `06:47`); người viết phi tuyến cần «Tách thứ tự tiết lộ và thời gian sự kiện» (HS `:96`). A5 đã theo nghĩa này: «Chương hồi tưởng… hiện đúng thời điểm năm 9 chứ không phải “sau Chương 3”» (`van-ban/A5-Wiki-x-Timeline.md`, mục 1).
- **Hiện đang:** mọi người, kể cả nhân vật, tính theo thứ tự kể (P-M41 `:47`, P-M67 Bất biến 5). Đã thử trên lõi: Lan nói dối ở Chương 20; Chương 22 kể lại rằng Lan đã thấy thủ phạm từ trước. Bảng ghi ở Chương 20 Lan «Tin sai», lời của Lan «Nói bừa mà sai».
- **Tác giả gặp gì:** cú lật thường gặp nhất của trinh thám là Chương 30 cho biết nhân vật đã biết từ đầu. Ghi đúng như trong truyện thì app báo nhân vật vô tình, và không nhắc gì. Lượt «Nền» (P-K03, P-E51) chữa được chuyện trước truyện, nếu tác giả tự nghĩ ra cách tách làm hai lượt; chuyện Lan biết ở giữa truyện thì phải gắn vào một Chương không hề kể nó.
- **Đề xuất nhỏ nhất:** ở hộp Thêm lượt thêm ô «Người này đã biết từ trước» với chỗ chọn «Trước truyện» hoặc một cảnh. App ghi lượt của nhân vật ở chỗ đó, còn lượt của Độc giả ở cảnh đang kể. Không đổi luật ở lõi, chỉ cần MD-73.
- **Phiếu hoặc bảng phải đổi:** P-E51 (thêm một mục ở Hợp đồng), A8 mục 1.
- **Ai quyết:** TL; câu 1 hỏi hướng.

### MD-75 · 🟠 · Danh sách và bộ lọc trả lời theo cuối truyện mà không nói

- **Tài liệu muốn:** «Ai biết bí mật ở chương 35?» (LD `01:128`). A1.2 `:60` (#50): danh sách «tính tại cảnh đang xem».
- **Hiện đang:** dấu của từng người lấy ở lượt cuối (`propositions.ts:415`); lõi lọc ở «ô cuối» (P-K10 `:36`). Đã thử: ông lão tin sai suốt 20.4 đến 22.1, mà danh sách ghi «✓ Ông lão». Lọc «Ông lão, tin sai, đến Chương 21» **không ra** «Ai làm vỡ chậu cây?». Hai ô Chương chỉ lọc mệnh đề có lượt trong khoảng, không đổi mốc tính.
- **Tác giả gặp gì:** đang viết Chương 21, xem danh sách để biết ông lão nghĩ gì, thấy «Biết», viết ông lão xin lỗi Dũng quá sớm một Chương.
- **Đề xuất nhỏ nhất:** thêm một ô «Tính tới: Chương đang viết» cạnh câu lọc, có lựa chọn «cuối truyện»; dấu và bộ lọc tính tại đó. Lõi đã tính được câu trả lời tại một chỗ bất kỳ (`answers_at`, P-M92). Chưa làm kịp thì tối thiểu ghi «Tới cuối truyện» trên danh sách.
- **Phiếu hoặc bảng phải đổi:** P-E41 (`prop_list` nhận chỗ tính), P-E42.
- **Ai quyết:** TL; câu 3 hỏi mặc định.

### MD-76 · 🟠 · Quên chọn Độc giả thì app coi người đọc chưa biết gì

- **Tài liệu muốn:** luật R5 của A8: Độc giả «Có mặt ở mọi cảnh được kể, trừ khi tác giả đánh dấu giấu với độc giả» (`A8-Menh-de.dc.html:1618`). Điều độc giả biết là phần tách riêng quan trọng (LD `06:54`).
- **Hiện đang:** ngược lại. Hộp Thêm lượt mở ra không chọn sẵn ai (`TurnDialog.svelte:64`), lượt không có Độc giả thì lõi không tính. Ngay ở màn mẫu, «Ai phải đền chậu?» có hai lượt được kể ở 20.5 và 20.6 mà Độc giả vẫn «Chưa rõ», dù chú thích dưới tên ghi «có mặt ở mọi cảnh được kể».
- **Tác giả gặp gì:** ghi mười lượt giữa các nhân vật, quên Độc giả ở mọi lượt. App báo «Còn 1 người chưa biết đáp án cuối: Độc giả» và, với lựa chọn mặc định, không cho đóng «Sáng tỏ», trong khi truyện đã nói rõ ở Chương 12.
- **Đề xuất nhỏ nhất:** Độc giả được chọn sẵn ở mọi lượt gắn cảnh, có ô «Giấu với độc giả» để bỏ. Mức tin mặc định: câu 2.
- **Phiếu hoặc bảng phải đổi:** P-E42, thêm một dòng ở Hợp đồng.
- **Ai quyết:** TL.

### MD-77 · 🟠 · Tạo mệnh đề xong thì không thêm được đáp án, người tham gia, không sửa được câu hỏi

- **Tài liệu muốn:** «Dữ liệu cấu trúc có thể hình thành dần khi tác giả tra cứu, viết» (LD `01:120`). Người viết theo mạch bị ngại vì «Chưa biết đủ mà đã bị ép quyết định» (LD `01:26`).
- **Hiện đang:** trang mệnh đề chỉ có đổi đáp án cuối trong các đáp án đã có; phần đáp án là danh sách chữ (`PropositionDetail.svelte:238`). Lệnh thêm đáp án, thêm người, sửa câu có ở P-E41 `:37`–`:38`, nhưng P-E42 không có chỗ nào gọi chúng: bảng Hoàn tác của phiếu cũng không có ba việc này. A8 có nút «+ Ai biết điều này?», P-E21 ghi là «Ngoài phiếu».
- **Tác giả gặp gì:** Chương 3 tạo «Ai giết ông Bảy?» với hai nghi phạm. Chương 14 nghĩ ra Dì Tư mới là thủ phạm. Không thêm được Dì Tư; tạo lại thì mất mọi lượt đã ghi, mà câu trùng lại bị chặn.
- **Đề xuất nhỏ nhất:** ba chỗ sửa ngay trên trang mệnh đề: «Thêm đáp án» cuối danh sách đáp án, «+ Ai biết điều này?» cuối cột tên, bút sửa ở câu hỏi.
- **Phiếu hoặc bảng phải đổi:** P-E42 (Hợp đồng, bảng Hoàn tác, Nghiệm thu).
- **Ai quyết:** TL.

### MD-78 · 🟠 · Hộp Thêm lượt chỉ có ba trong tám loại; không phiếu nào nhận năm loại còn lại

- **Tài liệu muốn:** bí mật có «dấu hiệu đã có» và độc giả có thể mới được «gợi ý» (02 `:149`, `:152`). A8 cho chọn thêm Phản bác, Lộ dấu hiệu, Bằng chứng; Tuyên truyền và Lật vỏ tùy loại mệnh đề (`A8-Menh-de.dc.html:1618`).
- **Hiện đang:** `TurnDialog.svelte:41` chỉ có Chứng kiến, Nói, Giả vờ, đúng phạm vi P-E21 `:50`. P-E42 ghi «Giữ cách hiện» và không nhắc năm loại kia. Lõi đã có đủ (`turn_types.rs:36`).
- **Tác giả gặp gì:** gieo manh mối ở Chương 4 để độc giả bắt đầu nghi: không có «Lộ dấu hiệu». Tin đồn cả làng tin chắc: không có «Tuyên truyền», nên không bao giờ có «tin cứng». Tìm thấy lá thư: phải chọn «Chứng kiến», đọc lại thành «tận mắt chứng kiến».
- **Đề xuất nhỏ nhất:** hộp có ba loại hay dùng như nay, thêm «Loại khác» mở năm loại kia, mỗi loại một dòng giải thích.
- **Phiếu hoặc bảng phải đổi:** P-E42.
- **Ai quyết:** TL.

### MD-79 · 🟠 · Lượt không giữ câu đã nói, và không mở được tới cảnh

- **Tài liệu muốn:** «Khi trích từ bản văn, giữ nguồn» (LD `01:120`); ghi ai biết «từ nguồn nào» (02 `:146`). MD-03 của đặc tả, mức Cơ bản: «mở đúng cảnh của lượt» (09 `:999`).
- **Hiện đang:** màn mẫu có dòng «Thằng nhỏ đá bóng làm bể đó bác» dưới mỗi lượt (`TurnList.svelte:103`), nhưng kho không có cột nào giữ nó; mô phỏng P-E42 vòng 2 (#1203, phần 3) đã thấy, chưa phiếu nào nhận. Nối lõi xong thì dòng này mất. Cũng không có nút mở cảnh từ lượt hay cột, và P-E42 không nhắc.
- **Tác giả gặp gì:** sáu tháng sau đọc «Anh thợ nói với Ông lão: Dũng», không nhớ câu nào, đoạn nào. Muốn sửa thì phải tự tìm lại trong Chương 20.
- **Đề xuất nhỏ nhất:** (1) tên cảnh ở lượt và đầu cột bấm được, mở cảnh ở khung viết. (2) Một ô «Câu hoặc chi tiết» tùy chọn ở lượt, lưu một dòng chữ.
- **Phiếu hoặc bảng phải đổi:** (1) P-E42. (2) thêm cột ở phiếu lõi của ghi chú, P-K16; phiếu chưa ai nhận nhưng mô phỏng đã duyệt 30/12, nên thêm cột thì phải xem lại, hoặc tách phiếu lõi riêng.
- **Ai quyết:** TL.

### MD-80 · 🟠 · Đảo Chương làm đổi ai biết, ai nói dối mà không báo

- **Tài liệu muốn:** «Cảnh báo ảnh hưởng tới tiết lộ nếu quan hệ đã khai báo» (HS `:268`). Mức báo là `WARN` cho quan hệ đã xác nhận, `CONFIRM` khi đảo cặp mốc tiết lộ (`docs/hien-hanh/Lilikan-Huong-xu-ly-van-de-ton-dong-2026-11-20.md:108`).
- **Hiện đang:** P-M70 chỉ báo lượt mất cảnh hoặc rơi ra trước điểm bắt đầu. Đã thử trên lõi: Lan thấy ở cảnh 20.2, nói dối ở 20.3. Đảo hai cảnh thì lời của Lan đổi từ «Nói dối» sang «Nói bừa mà sai», Lan từ «Biết» thành «Tin sai»; cả hai lượt vẫn ở trạng thái bình thường. P-M69 báo cho dữ kiện, không cho mệnh đề.
- **Tác giả gặp gì:** kéo Chương 24 lên trước Chương 22 để dồn nhịp. Nhân vật nay nói bí mật trước khi biết nó. Bảng đã đổi nhưng không có gì dẫn tác giả tới xem.
- **Đề xuất nhỏ nhất:** sau khi dời, với mệnh đề có lượt bị động tới, so nhãn trước và sau; có đổi thì thêm **một** việc gộp ở Cần xử lý: «Dời Chương 24 làm đổi 2 mệnh đề», mở tới đúng cột. Không chặn lệnh dời.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi M6 mới cỡ S, sau P-E41, theo khuôn P-M69.
- **Ai quyết:** TL.

### MD-81 · 🟠 · Người chưa có hồ sơ thì không đưa vào mệnh đề được, phải bỏ dở hộp

- **Tài liệu muốn:** «Không ép hoàn thiện encyclopedia thế giới» (HS `:95`); «Ghi chú cắt ngang dòng viết» là điều phải tránh (LD `01:31`).
- **Hiện đang:** gõ tên chưa có ở «Người có mặt» chỉ nhận «Không có tên nào khớp “Người lạ mặt”.», không có lối tạo. Hộp Thêm lượt cũng vậy, và lõi chỉ nhận hồ sơ có thật. Cùng một lỗi với MD-51, đã giao P-E38 cho Quan hệ; Mệnh đề chưa ai nhận.
- **Tác giả gặp gì:** «Người lạ mặt» ở Chương 2 chưa có hồ sơ. Hủy hộp, sang Wiki tạo, quay lại gõ lại câu hỏi và đáp án.
- **Đề xuất nhỏ nhất:** khi không khớp, bộ chọn có dòng «Tạo hồ sơ “Người lạ mặt”» chỉ cần tên, giữ nguyên phần đã nhập; dùng chung với P-E38.
- **Phiếu hoặc bảng phải đổi:** P-E42, cần P-E38 hoặc phần chung tách ra trước.
- **Ai quyết:** TL.

### MD-82 · 🟡 · Không ghi được nhân vật quên, hay thôi tin mà chưa tin điều khác

- **Tài liệu muốn:** trạng thái của điều nhân vật biết gồm «quên, nhớ lại» (02 `:146`); của niềm tin có «mất niềm tin» (02 `:147`).
- **Hiện đang:** không loại nào trong tám loại đưa một người về «Chưa rõ» (`answers.rs:236`, hàm `receive`). «Không tin» giữ nguyên điều đang tin.
- **Tác giả gặp gì:** nhân vật mất trí nhớ ở Chương 15; bảng vẫn ghi «Biết» tới cuối truyện, và lời nào của người đó trái sự thật đều bị xếp là «Nói dối».
- **Đề xuất nhỏ nhất:** thêm loại «Quên, thôi tin» ở phần M6 nâng cao.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6 `:47`, `danh_muc_ma.toml`.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Bí mật nhân vật đã biết từ trước nhưng tới Chương sau mới kể: app nên tính nhân vật biết từ lúc nào?** Nay tính từ Chương kể. **Đề xuất:** từ lúc nhân vật thật sự biết; chỉ Độc giả mới tính từ Chương kể. Tác giả chọn «đã biết từ trước» ngay ở hộp Thêm lượt (MD-74).
2. **Nhân vật nói dối trong cảnh được kể, mặc định Độc giả tin hay không?** **Đề xuất:** Độc giả đang chưa rõ thì mặc định «Tin», đã biết sự thật thì mặc định «Không tin»; đổi được bằng một lần bấm (MD-76).
3. **Danh sách mệnh đề mở từ chỗ đang viết thì mặc định tính tới đâu?** **Đề xuất:** tới Chương đang viết, có lựa chọn «cuối truyện»; mở từ Thư viện thì tính tới cuối truyện (MD-75).

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Liên quan, không ghi lại: MD-51 (tạo hồ sơ giữa chừng ở Quan hệ, P-E38); hộp Thêm mệnh đề không đoán được ai có mặt (P-E42 `:59`, chờ phiếu «Có mặt, được nhắc ở cảnh»); «đáp án xung đột» chưa có định nghĩa (Kế hoạch đợt 5 và 6 `:55`).
