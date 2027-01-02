# Đối chiếu mục đích · Quan hệ, gia đình, cấp bậc, kỹ năng · 2026-12-30 00:20

- **Tạo lúc** 2026-12-30 00:20 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 0c0e6cdf61ef872535b9cc12ae7067a4f4c579e9 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: nhân vật đã có cha mẹ ruột thì không ghi thêm được cha nuôi, và app khuyên gỡ bớt cha hoặc mẹ. 1 🔴, 6 🟠, 3 🟡, 2 câu hỏi. Phần này chưa có trong app thật, sửa ở phiếu và lõi là kịp.

**Cách kiểm.** Màn mẫu của P-E37 (`#/p/relations`) chạy thật trên Chromium 1440x900: thêm quan hệ, đổi mốc, sửa khoảng. Lõi thật (Linux): hai ca thử tạm trong bản sao ngoài repo, đã xóa. Cây gia đình, bậc, kỹ năng, nơi chốn chưa có màn nên đọc phiếu, thiết kế và mã lõi.

**Chưa kiểm:** kho thật (P-E36, P-E38, P-E62 đều `cho`); Windows; bàn phím; nơi chốn chỉ đọc phiếu, không chạy.

**Hai kiểu tác giả đã đi thử.** Người dựng thế giới trước khi viết, có thể chưa có Chương nào (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:94`, viết tắt «HS») và người viết theo mạch, Wiki lớn dần theo bản thảo (HS `:91`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Ghi «Hạnh là đệ tử của Ông Sáu» từ hồ sơ Hạnh (màn mẫu) | 6 lần bấm, xong; hồ sơ hiện đúng chiều | Không |
| Ghi «Ông Sáu nhận nuôi Hạnh» (màn mẫu và lõi) | bị chặn | Có (MD-46) |
| Ghi quan hệ với «Bà Tư», chưa có hồ sơ (màn mẫu) | «Không có tên nào khớp», phải hủy hộp | Có (MD-51) |
| Ghi vợ trước đã mất trước truyện (lõi, hộp sửa khoảng) | không có lựa chọn nào đúng | Có (MD-49) |
| Ghi Hạnh lên một bậc tu luyện (phiếu) | không có màn nào nhận | Có (MD-47) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «02», «09», «10» ở `docs/hien-hanh/`; «ĐT» là `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Người dựng thế giới cần ghi quan hệ, gia phả, tổ chức khi chưa có Chương, để có nền trước khi viết | HS `:94`, `:108`; 09 `:771`, `:789` | **Đạt một phần**: ghi được, nhưng không ghi được điều đã kết thúc trước truyện | MD-49 |
| 2 | Người viết theo mạch cần thêm quan hệ dần, lúc thấy đáng công, để không nhập hai lần | LD `01:151`, `01:159`; HS `:91` | **Đạt một phần**: thêm nhanh, nhưng đứt khi đầu kia chưa có hồ sơ | MD-51, MD-50 |
| 3 | Tác giả ngôn tình cần ghi thái độ hai phía khác nhau và đổi theo truyện, để theo được biến động tình cảm | LD `01:77`; HS `:106`; 09 `:810` | **Đạt** ở lõi và màn mẫu: mỗi phía một nửa cạnh, có khoảng theo Chương, cảnh | MD-54 về chỗ ghi lý do |
| 4 | Tác giả đang viết hay sửa Chương cũ cần thấy quan hệ đúng lúc đó, để không dùng trạng thái tương lai | LD `01:124`; 09 `:808` | **Đạt một phần**: danh sách và mạng theo mốc; gia đình thì không | MD-48, MD-53 |
| 5 | Tác giả truyện có gia đình, dòng họ cần app tự tính xưng hô kèm lý do, để không gọi sai | 09 `:795`, `:806` | **Đạt một phần** ở lõi: đúng vai, có lý do; không phân được anh với em, bác với chú | MD-46, MD-52 |
| 6 | Tác giả tiên hiệp, LitRPG cần nhiều hệ bậc và cây kỹ năng, để biết ai ở bậc nào, học được gì | LD `01:77`; 09 `:797`; ĐT `:274`–`:278` | **Chưa tới**: lõi xong, lệnh ở P-E62, màn xem ở P-E64. **Thiếu** màn nhập | MD-47, MD-55 |
| 7 | Tác giả cần gỡ, lấy lại, và chỉ bị báo khi chắc chắn sai, để không mất công đã ghi | 09 `:799`, `:808`, `:816` | **Đạt** phần gỡ, lấy lại, sao lưu (P-M84, P-M96 đứng trước mọi lệnh ghi); **Sai** ở giới hạn số cha mẹ | MD-46, câu 1 |

## Phát hiện

### MD-46 · 🔴 · Đã có cha mẹ ruột thì không ghi được cha mẹ nuôi

- **Tài liệu muốn:** Cơ bản «chỉ báo lỗi chắc chắn sai» (09 `:808`). Loại «cha/mẹ của» có hai kiểu ruột, nuôi (ĐT `:236`). Ví dụ của chính thiết kế: «Ông Sáu → Hạnh, cha nuôi của, từ Ch.18» (F8 `:44`).
- **Hiện đang:** tối đa 2 đếm chung cả ruột lẫn nuôi (`m03_rel/catalog.rs:104`, `direct/graph.rs:76`). Lõi thật: cha ruột, mẹ ruột ghi được; cha nuôi từ Chương 18 trả `max_count_exceeded`, đặt «Từ» là «Chưa rõ» cũng vậy. Màn mẫu, chọn đúng kiểu «nuôi»: «loại «cha/mẹ của» đã đủ số quan hệ cho phép. Gỡ bớt một quan hệ loại này rồi thêm lại.» P-E37 `:44` lấy ca này làm mẫu «lỗi chắc chắn sai».
- **Tác giả gặp gì:** Hạnh mồ côi được Ông Sáu nhận nuôi, tình tiết rất thường gặp. App không cho ghi và khuyên gỡ cha hoặc mẹ ruột. Làm theo thì mất ông bà nội ngoại và mọi xưng hô bên đó.
- **Đề xuất nhỏ nhất:** với loại dựng sẵn `parent`, chỉ đếm kiểu ruột vào tối đa 2; kiểu nuôi không đếm. Luật «không vòng» giữ cho cả hai. Không cần đổi bảng.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi cỡ S trước P-E38, kèm bốn chỗ: `edit_relation` (`direct.rs:209`) nay không kiểm lại khi đổi nuôi thành ruột; cờ cùng cha khác mẹ (`family.rs:115`) đếm cả cha mẹ nuôi; cờ quá số lượng ở M7 (P-M68 Bất biến 5) dùng cùng con số; ca lỗi mẫu ở P-E37, P-E64.
- **Ai quyết:** TL.

### MD-47 · 🟠 · Không màn nào cho tạo thang bậc, cây kỹ năng, hay ghi ai lên bậc

- **Tài liệu muốn:** thang bậc lớn, nhiều hệ và cây kỹ năng tổng là Cơ bản (09 `:797`); hệ bậc, bậc theo mốc do tác giả ghi (ĐT `:274`–`:276`).
- **Hiện đang:** P-E62 `:37`–`:40` làm 17 lệnh ghi, nhưng «Không làm: Giao diện» (`:66`). P-E64 `:47` để «sửa bậc, kỹ năng» ngoài miền. P-E38 `:21` lấy Mục tiêu của P-E37, chỉ có quan hệ. Không phiếu nào khác nhắc các lệnh ghi này. A18 cũng không vẽ chỗ nhập bậc.
- **Tác giả gặp gì:** xong cả bốn phiếu, tác giả tiên hiệp mở «Cấp bậc» thấy khung trống, không có nút nào để tạo «Luyện Khí, Trúc Cơ, Kim Đan». Hai phần lõi đã làm (P-M54, P-M55) không ai dùng được.
- **Đề xuất nhỏ nhất:** một phiếu màn cỡ M: tạo hệ và gõ danh sách bậc mỗi dòng một bậc; ở hồ sơ, «Lên bậc…» chọn hệ, bậc, Chương; ở kỹ năng, «Đã học từ…». Câu của khung trống phải chỉ tới nút tạo.
- **Phiếu hoặc bảng phải đổi:** phiếu mới sau P-E62, P-E64; A18 thêm hình chỗ nhập.
- **Ai quyết:** TL.

### MD-48 · 🟠 · Cây gia đình và xưng hô không theo mốc đang chọn, dù cùng một ô chọn

- **Tài liệu muốn:** «Chung cho mọi cách xem: trục năm và mốc có ở cả hai mức» (ĐT `:268`; A18 `:26`). Khi viết cảnh cũ phải tránh trạng thái tương lai (LD `01:124`).
- **Hiện đang:** `rel_family_get`, `rel_kinship_get` không nhận mốc (P-E36 `:51`, P-M71 `:101`), còn P-E64 `:32` dùng chung ô chọn mốc của tab và không ghi là gia đình bỏ qua ô này. Lõi thật: cưới từ Chương 30 thì lúc nào cũng trả «vợ». Ngay trên dữ liệu mẫu (P-D08 `:36`): ở mốc «Bên kia mùa nước lớn», danh sách ghi cha mẹ Hạnh còn là vợ chồng, trong khi lõi đánh dấu hôn nhân này đã kết thúc ở mọi mốc.
- **Tác giả gặp gì:** chọn Chương 5 để viết lại một cảnh, sang cây gia đình thấy Lan đã là vợ của Sơn và là «bác hoặc thím» của Hạnh, dù Chương 30 mới cưới. Ô «Mốc: Chương 5» ở ngay trên làm tác giả tin là đúng.
- **Đề xuất nhỏ nhất:** cho hai hàm đọc nhận mốc và bỏ quan hệ chưa bắt đầu ở mốc đó; «đã kết thúc» cũng tính theo mốc. Chưa làm kịp thì ở cách xem Gia đình thay ô mốc bằng chữ «Mọi lúc» và ghi khoảng trên từng cạnh.
- **Phiếu hoặc bảng phải đổi:** P-E64 (đang `san_sang`, cần thêm ngay câu này), P-E36, một phiếu lõi nhỏ ở `direct/family.rs`.
- **Ai quyết:** TL.

### MD-49 · 🟠 · Không ghi được quan hệ đã kết thúc trước khi truyện bắt đầu

- **Tài liệu muốn:** «Biến cố trước truyện, hậu quả còn tồn tại» (02 `:134`); dựng thế giới khi chưa có Chương (HS `:94`, Ca A `:262`); gói Lịch sử có gia phả, triều đại (ĐT `:364`).
- **Hiện đang:** «Từ», «Đến» chỉ có Chưa rõ, Còn tiếp diễn, Chương và cảnh (màn mẫu; P-E37 `:42`). Truyện chưa có Chương thì chỉ còn «Luôn có» và «Chưa rõ». Biên cuối «Chưa rõ» được coi là hôn nhân còn hiệu lực (P-M71 `:41`, `family.rs:48`). Lõi thật: vợ trước ghi «Chưa rõ → Chưa rõ» vẫn là «vợ», không có dấu đã kết thúc; để «Luôn có» thì vợ sau bị chặn. Chưa phiếu nào nối biên theo Lịch vào màn này (P-E40 không nhắc quan hệ). Mệnh đề đã có «Nền» cho đúng nhu cầu này (P-K03).
- **Tác giả gặp gì:** vợ trước của Sơn mất mười năm trước Chương 1. Muốn app hiểu là đã hết thì chỉ còn cách ghi «đến Chương 1», tức là sai. Không ghi thì Sơn có hai vợ, và cả hai cùng hiện là «bác hoặc thím» của Hạnh.
- **Đề xuất nhỏ nhất:** thêm một lựa chọn «Trước truyện» ở «Đến». Quan hệ đó không có hiệu lực ở mọi Chương, không tính vào tối đa, và vợ chồng thì hiện là đã kết thúc.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi kèm migration thêm một chế độ biên ở `rel_spans`, theo khuôn P-K03; codec của P-M84 phải mang giá trị mới; P-E36, P-E38 thêm lựa chọn.
- **Ai quyết:** TL.

### MD-50 · 🟠 · Không có «bạn», «anh em», và không có chỗ tạo loại quan hệ riêng

- **Tài liệu muốn:** «Tác giả thêm được loại mới trong một họ» (ĐT `:256`); họ 17 dành cho loại tự đặt (ĐT `:226`). Thiết kế dùng quan hệ «anh em» nhập thẳng (F7 `:92`).
- **Hiện đang:** hộp thêm từ hồ sơ Hạnh có 24 lựa chọn, không có bạn, anh em, người yêu, đính hôn, đồng nghiệp, chủ tớ. Muốn có «anh em ruột» phải lập hồ sơ cha hoặc mẹ rồi nối hai lần (P-M71 `:52`). Lệnh `rel_type_create` có ở P-E36 `:43`, nhưng P-M03 `:96` để «giao diện tạo loại» ra ngoài, P-E37 không vẽ, P-E38 không nhắc. Màn mẫu lại có sẵn loại «bạn chèo» tự đặt để lấy lại, như thể tạo được.
- **Tác giả gặp gì:** truyện học đường: Hạnh và Minh là bạn thân, Lan là chị của Minh. Không ghi được quan hệ nào trong hai quan hệ thường gặp nhất. Chọn tạm «kết nghĩa» hoặc «thích» thì sai nghĩa.
- **Đề xuất nhỏ nhất:** cuối danh sách loại có «Loại khác…»: gõ tên, gõ tên chiều ngược nếu có, lưu vào họ 17. Thêm hai loại mẫu «bạn của» và «anh chị em của»; loại sau chỉ hiển thị, không suy xưng hô, và lời gợi ý nói rõ «nối chung cha mẹ để app tự tính».
- **Phiếu hoặc bảng phải đổi:** P-E38 (hộp, một ca), `catalog.rs` và ĐT §4.3 (hai loại mẫu).
- **Ai quyết:** TL.

### MD-51 · 🟠 · Đầu kia chưa có hồ sơ thì phải bỏ dở hộp thêm quan hệ

- **Tài liệu muốn:** Wiki phát triển dần cùng bản thảo (HS `:91`), ít nhập hai lần, ít gián đoạn (LD `01:159`). A23 `:172`: bộ chọn hồ sơ không khớp thì kèm «Tạo hồ sơ».
- **Hiện đang:** ô «Đầu kia» chỉ có hồ sơ đã có (`AddRelationDialog.svelte:176`). Gõ «Bà Tư»: «Không có tên nào khớp “Bà Tư”.», không có nút nào. P-E38 không nhắc.
- **Tác giả gặp gì:** đang ghi gia đình của Hạnh, tới bà Tư thì phải Hủy, ra danh sách Wiki, tạo hồ sơ, quay lại hồ sơ Hạnh, chọn lại loại. Dựng một nhà sáu người từ đầu là năm lần như vậy.
- **Đề xuất nhỏ nhất:** khi không khớp, hiện «Tạo hồ sơ «Bà Tư»», loại hồ sơ lấy theo loại quan hệ, tạo xong chọn luôn và ở lại hộp.
- **Phiếu hoặc bảng phải đổi:** P-E38, dùng lệnh tạo hồ sơ của P-E05.
- **Ai quyết:** TL.

### MD-52 · 🟠 · Xưng hô luôn ra «anh hoặc em», «bác hoặc chú», không có chỗ nói ai lớn hơn

- **Tài liệu muốn:** «cây gia đình và xưng hô tự tính» ở Cơ bản, không cần Timeline (09 `:789`, `:795`). Mục tiêu P-M71 `:30`: biết Sơn sinh sau Hải thì còn «chú», «thím», «em họ».
- **Hiện đang:** lõi tính được khi có thứ bậc, nhưng bên gọi luôn truyền «chưa biết» tới khi có Lịch (P-E36 `:51`, P-M71 `:92`). Tuổi theo lịch nằm ở nhóm «M5 bước 2» của đợt 6 (Kế hoạch đợt 5 và 6 `:42`). Lõi thật, đủ giới tính: anh em trai ra «anh trai, em trai»; Sơn ra «bác, chú»; con Sơn ra «anh họ, chị họ, em họ».
- **Tác giả gặp gì:** đây là câu hỏi chính khi viết lời thoại tiếng Việt: Hạnh gọi Sơn là bác hay chú. Tác giả biết rõ Sơn là em, nhưng không có chỗ ghi, và app cứ trả hai đáp án. Truyện hiện đại không dùng Lịch hư cấu thì có thể không bao giờ có đáp án.
- **Đề xuất nhỏ nhất:** câu 2. Dù chọn cách nào, màn ghi rõ vì sao có hai từ: «chưa biết ai lớn hơn».
- **Phiếu hoặc bảng phải đổi:** phiếu lõi nhỏ trước P-E38 nếu đồng ý câu 2; P-E64 thêm câu giải thích.
- **Ai quyết:** chủ dự án (câu 2).

### MD-53 · 🟡 · Mở Quan hệ từ Chương đang viết vẫn vào «Mọi lúc»

- **Tài liệu muốn:** «Khi viết cảnh cũ, kiểm tra nguy cơ dùng trạng thái tương lai» (LD `01:124`).
- **Hiện đang:** ô mốc mặc định «Mọi lúc» (P-E37 `:42`); P-E38 không nói gì khi hồ sơ mở từ Soạn thảo hay khung bên (P-F15).
- **Tác giả gặp gì:** đang sửa Chương 5, mở hồ sơ Hạnh thấy ngay «đệ tử của Lão Lục». Có ghi khoảng ở dòng dưới, nhưng phải tự đọc và tự so với Chương 5.
- **Đề xuất nhỏ nhất:** mở từ một Chương thì ô mốc đặt sẵn Chương đó, kèm «Xem mọi lúc» đã có. Mở từ Wiki thì giữ «Mọi lúc».
- **Phiếu hoặc bảng phải đổi:** P-E38.
- **Ai quyết:** TL.

### MD-54 · 🟡 · Không ghi được vì sao có quan hệ đó

- **Tài liệu muốn:** với cảm xúc, động cơ, «có thể giữ lời mô tả và mốc chứng cứ» (LD `01:128`); quan hệ có «điều kiện» và «căn cứ» khi cần (10 `:92`).
- **Hiện đang:** lõi có cột ghi chú (`direct.rs`, `scope_note`), P-E36 (`rel_update`) cho sửa. Hộp thêm, hộp sửa và danh sách của P-E37 không có ô ghi chú; P-E38 không nhắc.
- **Tác giả gặp gì:** «Hạnh hận Ông Sáu từ Chương 12». Ba tháng sau quên vì chuyện gì, phải đọc lại Chương 12.
- **Đề xuất nhỏ nhất:** một ô «Ghi chú» không bắt buộc ở hộp sửa, hiện dưới dòng quan hệ. Gắn đoạn nguồn để sau, theo khuôn P-K20.
- **Phiếu hoặc bảng phải đổi:** P-E38.
- **Ai quyết:** TL.

### MD-55 · 🟡 · Phần Nâng cao của Quan hệ không có trong bảng đợt 6

- **Tài liệu muốn:** sư môn, bậc con (tầng 1…9), luật nối hệ, mạng toàn Truyện là Nâng cao (09 `:796`, `:797`); gói Tiên hiệp, Trinh thám bật sẵn phần này (ĐT `:360`, `:361`).
- **Hiện đang:** bảng đợt 6 có M5, M7, M6 và bước 11, không có M3 (Kế hoạch đợt 5 và 6 `:38`–`:45`). Các phiếu đều ghi «ngoài miền».
- **Tác giả gặp gì:** chọn gói Tiên hiệp, Bộ công cụ (nay là bản mẫu, `toolset/sample.ts:23`) có tính năng «Quan hệ nâng cao» mà bật lên không có gì mới; muốn có «Trúc Cơ tầng 3» phải tự gõ thành một bậc lớn.
- **Đề xuất nhỏ nhất:** thêm hàng «M3 bước 2» vào bảng đợt 6; tới lúc đó, Bộ công cụ ghi «chưa có trong bản này» ở tính năng này.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6; phiếu nối Bộ công cụ.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **«Vợ chồng» và «sư phụ» quá một người cùng lúc thì chặn hay chỉ nhắc?** Đặc tả ghi tối đa 1 (ĐT `:237`, `:238`) và cũng ghi «Điều tác giả cố ý thì đánh dấu ngoại lệ» (ĐT `:301`). Lõi chặn trước khi ghi nên không có gì để đánh dấu: vợ thứ hai hay sư phụ thứ hai đều trả `max_count_exceeded`. Truyện cổ trang có vợ lẽ, tiên hiệp có hai sư phụ là chuyện thường. **Đề xuất:** chỉ nhắc, có nút «Vẫn thêm». Vòng lặp (vừa là cha vừa là con) vẫn chặn. Gộp hồ sơ đã cho vượt tối đa như vậy rồi (P-M57 `:38`).
2. **Có cho ghi «con thứ mấy» để app chọn đúng anh hay em, bác hay chú không?** Xem MD-52. **Đề xuất:** có. Ở mỗi cặp cha mẹ, tác giả xếp thứ tự các con bằng cách kéo hoặc Lên, Xuống, không cần năm sinh. Chưa xếp thì vẫn hiện cả hai từ như nay. Khi có Lịch, năm sinh chỉ dùng để báo lệch.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: thêm trùng cặp, lỗi hiện ngay trong hộp, dòng «Chưa rõ» (P-E38); dấu chiều và chú giải của sơ đồ (P-E64); Truyện mới chưa có loại mẫu (P-E36); thang bậc, kỹ năng đi theo sao lưu (P-M96). Mạng toàn Truyện, góc nhìn nhân vật ở Nâng cao là điều chủ dự án đã chốt 27–30/11.
