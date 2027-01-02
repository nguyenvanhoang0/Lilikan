# Đối chiếu mục đích · Dịch và đối chiếu, thuật ngữ, nhiều ngôn ngữ · 2026-12-30 09:14

- **Tạo lúc** 2026-12-30 09:14 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** f24cfbfc19b7ad30ae3f236d6f19f2f5b3f0248c · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: tài liệu nào cũng mang «tiếng Việt» và không có chỗ đổi, nên không dịch được một truyện tiếng Anh sang tiếng Việt. 1 🔴, 5 🟠, 1 🟡, 2 câu hỏi. P-B50 còn dở (PR nháp #1175, phần lõi xong, giao diện chưa nối), nên MD-126 và MD-127 nên quyết trước khi làm tiếp.

**Cách kiểm.** Màn thật trên `main` với bộ lệnh mẫu, Chromium 1440x900: màn mẫu Đối chiếu bản dịch (P-B86) và trang Thuật ngữ bản dịch (P-E12). MD-126, MD-127, MD-131 và câu hỏi 1 chạy thêm trên lõi thật (Linux) bằng bốn ca tạm ngoài repo. Phần tạo bản dịch dựng theo Hợp đồng của P-B50, đối chiếu với mã ở nhánh #1175.

**Chưa kiểm:** hai khung trên kho thật (P-B50 chưa nối giao diện); màn Chuẩn bị chương (P-E35 chưa làm, chỉ đọc phiếu và lõi); Windows; cửa sổ dưới 1440 px; bộ gõ.

**Kiểu tác giả đã đi thử:** người tự dịch truyện của mình sang tiếng Anh, ghi thuật ngữ trong lúc dịch (Lilikan-doc `08:264`); người đã có bản gốc hay bản dịch viết ở nơi khác rồi dán vào. Người viết theo mạch và người dựng thế giới chưa dịch thì không gặp phần này: menu và liên kết ẩn khi công cụ tắt, đúng mong muốn.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Đang viết Chương, mở bản tiếng Anh cạnh bên (màn mẫu) | 3 lần bấm, rõ | Không |
| Đánh dấu một bản thảo có sẵn là bản dịch | bị chặn khi hai bên cùng ghi tiếng Việt | Có (MD-126) |
| Thấy «Cần rà», tìm chỗ nguồn đã sửa | không có đường đi | Có (MD-128) |
| Đang dịch, ghi «mạn đò» → «gunwale» rồi về viết | 7 lần bấm và 2 ô chữ, tới trang Truyện; còn phải mở lại Chương | Có (MD-130) |
| Thêm ghi chú cho thuật ngữ đã duyệt | mục rời Đã duyệt, phải duyệt lại | Có (câu hỏi 1) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «04», «09», «16» là các tệp cùng số ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang dịch một Chương cần bản gốc và bản dịch cạnh nhau, đúng phiên bản, để dịch mà không lẫn bản | LD `01:130`; 09 `:1228-1229`; 04 `:70` | **Chưa tới**, P-B50 | Màn mẫu đạt. Đứt với truyện không phải tiếng Việt: MD-126 |
| 2 | Tác giả sửa bản gốc sau khi đã dịch cần biết chỗ nào đổi, để chỉ dịch lại chỗ đó | 04 `:70`, `:123`; 09 `:1271` | **Đạt một phần** | Báo «Cần rà» đúng. Không chỉ ra chỗ đổi: MD-128 |
| 3 | Người dịch cần ghi và tra thuật ngữ ngay trong lúc dịch, vì ít ai lập bảng trước | LD `01:130`, `08:264`; 16 `:209` | **Đạt một phần** | Có bảng, giữ được. Ở xa chỗ dịch: MD-130 |
| 4 | Người dịch cần giữ lựa chọn dịch, lý do và ngữ cảnh dùng, để không dịch hai kiểu hay mất sắc thái xưng hô | LD `01:130`; 04 `:87`; 09 `:1277` | **Đạt một phần** | Có ô Ghi chú; ghi chú không tới người nhận: MD-131 |
| 5 | Tác giả gửi Chương cho người dịch, biên tập cần một gói đủ ngữ cảnh và không lộ bí mật | 04 `:70`; 09 `:1279-1284` | **Chưa tới**, P-E35 | Chọn đích danh, xem trước: đúng hướng. Thiếu: MD-131 |
| 6 | Tác giả viết nhiều ngôn ngữ cần mỗi tài liệu đúng ngôn ngữ và bộ đếm riêng, chữ giữ nguyên | 09 `:390`, `:1226`; 04 `:68` | **Sai** | MD-126 |
| 7 | Tác giả dịch cả Truyện cần biết Chương nào đã dịch, chưa dịch, cần rà | 16 `:208`; LD `01:40` | **Thiếu** | MD-127, MD-129 |

## Phát hiện

### MD-126 · 🔴 · Tài liệu nào cũng là «tiếng Việt» và không đổi được, nên truyện viết bằng tiếng Anh không có bản dịch tiếng Việt

- **Tài liệu muốn:** «Ghi ngôn ngữ ở cấp bản thảo», mức Cơ bản (09 `:1226`). Trên thanh trạng thái, «Ngôn ngữ tài liệu… bấm để đổi» (`L3-Quy-tac-bo-cuc.md:41`).
- **Hiện đang:** app luôn tạo tài liệu với ngôn ngữ của chỗ chứa (`library-adapter.ts:290-291`), và không màn nào đổi được `lang.default`, nên luôn là `vi`. Không lệnh nào đổi ngôn ngữ của Doc. P-M25, P-B45, P-B50 `:131`, P-A59 `:78` đều ghi «Không làm»; P-F05 `:43` ghi «chưa có màn: không vẽ»; không phiếu nào nhận. Lõi chặn hai bên cùng ngôn ngữ (`source.rs`, `validate_revision`). Ca tạm: Chương chứa chữ tiếng Anh, bản thảo tiếng Việt, gắn nguồn trả `input.invalid`. Trên màn mẫu, bản thảo mang tiếng Việt báo «Bản dịch phải khác ngôn ngữ với bản gốc, Tiếng Việt.» và nút mờ.
- **Tác giả gặp gì:** dán một truyện ngắn tiếng Anh vào Lilikan để dịch sang tiếng Việt. «Tạo bản dịch…» không nhận Tiếng Việt, vì app tin bản gốc là tiếng Việt. Ngược lại, người đã có sẵn bản tiếng Anh dán ở một nháp thì không đánh dấu được là bản dịch; phải tạo bản dịch trống rồi chép chữ sang, bỏ lại lịch sử của nháp cũ. Câu báo sai với chữ đang thấy, và không chỉ cách sửa.
- **Đề xuất nhỏ nhất:** một lệnh lõi đổi ngôn ngữ của Doc (chặn khi việc đổi làm hai đầu một liên kết dịch trùng ngôn ngữ). Lối vào ở ⋯ của tài liệu, và ngay tại câu báo: «Đoạn kết viết lại đang ghi là Tiếng Việt. Đổi thành…». Ngôn ngữ mặc định của Truyện đặt ở Cài đặt của Truyện.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi mới cỡ S (N3), xong trước phần giao diện của P-B50; P-B50 thêm một ca; P-F05 thêm một mục.
- **Ai quyết:** TL.

### MD-127 · 🟠 · Bản dịch là một bản thảo rời, không thuộc Chương: lẫn vào danh sách nháp, không đi theo Chương, không xuất và không ghi đăng được

- **Tài liệu muốn:** «Một Chapter có thể gồm nhiều Doc và ngôn ngữ» (`Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md:58`). Tiến độ đăng «đếm riêng theo nhánh, ngôn ngữ và nơi đăng» (09 `:1151`).
- **Hiện đang:** kho có sẵn vai `translation` cho Doc của Chương (`0005_n2_vi_tri_anh_can_xu_ly.sql:22`), nhưng chỉ bộ thử ghi vai này. P-B50 `:82`, `:90` tạo bản dịch như bản thảo cùng Quyển, tên trùng tên bản gốc; mã ở #1175 đúng như vậy. Ca tạm trên lõi:
  - bản dịch hiện trong danh sách bản thảo của Quyển; danh sách không có ngôn ngữ;
  - đưa bản dịch «vào Truyện» được, thành Chương 2 của mạch truyện;
  - dời Chương gốc ra khỏi Quyển 1 thì bản dịch ở lại Quyển 1; lưu trữ Quyển 1 thì bản dịch vào Lưu trữ theo, còn Chương gốc vẫn đang viết;
  - ghi lần đăng cho bản tiếng Anh trả `input.invalid`.
  - Xuất Truyện chỉ lấy Doc chính của Chương (`export/snapshot.rs:268-275`).
- **Tác giả gặp gì:** dịch xong 40 Chương thì «Bản thảo · 40» toàn tên trùng với Chương. Chọn nhiều nháp để đưa vào Quyển (P-A97, P-F08) là lẫn bản tiếng Anh vào truyện tiếng Việt. Muốn gửi cả tập tiếng Anh cho nhà xuất bản thì phải sao chép tay 40 lần và tự xếp thứ tự.
- **Đề xuất nhỏ nhất:** bản dịch của một Chương được gắn vào Chương đó với vai `translation` ngay khi tạo hoặc đánh dấu, trong cùng giao dịch. Khi đó nó tự rời danh sách nháp, đi theo Chương, và ghi đăng được. Bản dịch của một bản thảo rời thì vẫn là bản thảo, có dấu «EN · bản dịch». Xuất theo ngôn ngữ: câu hỏi 2.
- **Phiếu hoặc bảng phải đổi:** P-B50 (Hợp đồng `tr_translation_create` và lúc gắn), nên sửa trước khi #1175 làm tiếp; rà các chỗ đọc `chapter_docs` khi lưu trữ, dời, sao lưu.
- **Ai quyết:** TL.

### MD-128 · 🟠 · Báo «Cần rà» nhưng không cho biết bản gốc đã đổi chỗ nào

- **Tài liệu muốn:** «Khi sửa nguồn, hiện phần đổi và **Cần rà**» (04 `:70`). «Mở được phần nguồn thay đổi» (04 `:123`, KT-NN-03).
- **Hiện đang:** đầu khung chỉ có dòng «Cần rà · nguồn đã có v2» và nút «Đánh dấu đã rà». M07 vẽ «Xem thay đổi nguồn từ v1.4»; P-B86 và P-B50 `:131` đều để ở «Không làm», không phiếu nào nhận. Lõi đã có đủ: mốc đang so (`ActiveSource`) và phép so hai mốc (`ver_compare`).
- **Tác giả gặp gì:** Chương 5.000 tiếng, ba tuần sau khi dịch sửa một câu thoại. App báo «Cần rà». Tác giả đọc lại cả hai bản để tìm câu đó, hoặc bấm «Đánh dấu đã rà» cho hết báo. Sau vài lần, dòng báo mất tác dụng.
- **Đề xuất nhỏ nhất:** cạnh «Cần rà» có «Xem chỗ đã đổi»: mở màn So sánh sẵn có với hai mốc của bản gốc, mốc đang so và mốc hiện tại. Không cần ánh xạ cảnh.
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S sau P-B50 và P-F46 (cùng dùng So sánh).
- **Ai quyết:** TL.

### MD-129 · 🟠 · Dịch cả Truyện phải tạo từng Chương, và không nơi nào cho biết Chương nào đã dịch, chưa dịch, cần rà

- **Tài liệu muốn:** trang của Truyện, Quyển «Duyệt theo chương và ngôn ngữ», có lọc Chưa rà, Đã rà, Cần rà, Thiếu bản nguồn (16 `:208`). A3 F10 «Bản dịch mới» mặc định «phạm vi cả Truyện», khung trống theo cấu trúc bản gốc (`A3-Form-thiet-ke-lai.md:327-333`).
- **Hiện đang:** P-B86 `:47` ghi «Không dựng hộp A3 F10»; P-B50 chỉ tạo cho Chương đang mở, và trạng thái chỉ thấy khi mở từng Chương. Việc Cần xử lý «Bản dịch cần rà» (`tr_review_needed`) có trong danh mục và có nhãn ở màn, nhưng không mã nào tạo ra; P-B50 `:131` để ngoài. Không phiếu nào nhận ba phần này.
- **Tác giả gặp gì:** bản tiếng Anh có 40 Chương. Tác giả đổi tên một nhân vật ở bản gốc, chạm 12 Chương. Muốn biết 12 Chương nào phải rà thì mở lần lượt cả 40.
- **Đề xuất nhỏ nhất:** một cột «EN» ở danh sách Chương của Truyện, Quyển khi bật Bản dịch song song: Chưa có, Đã rà, Cần rà; bấm thì mở hai khung. Tạo cho cả Truyện để sau cũng được.
- **Phiếu hoặc bảng phải đổi:** phiếu lõi cỡ S (đọc trạng thái mọi Chương một lượt) và phiếu nối cỡ S, sau MD-127; A20 hoặc A26 thêm cột.
- **Ai quyết:** TL.

### MD-130 · 🟠 · Đang dịch thì không tra, không ghi được thuật ngữ tại chỗ

- **Tài liệu muốn:** nhiều người lập bảng thuật ngữ trong lúc dịch (LD `01:130`; `08:264`: 41% trong khi dịch, 4% luôn lập trước). «Trong Đối chiếu, tra đúng ngôn ngữ đích và hiện mục còn thiếu tên đích» (16 `:209`).
- **Hiện đang:** thử từ Chương đang viết: về Quyển, tới Truyện, «Thuật ngữ bản dịch», «Thêm thuật ngữ…», «Thêm đề xuất», «Duyệt», «Quay lại»: 7 lần bấm, và mới về tới trang Truyện. Ctrl+Shift+P gõ «thuat ngu» không ra. P-E99 đưa bảng thành tab, bớt đoạn đi về; nhưng tab che hai khung, và P-E99 không đổi nội dung màn (`:73`). Lối chuột phải ở vùng chọn (A28 `:120`) và cách tra cạnh bản dịch đều chưa phiếu nào nhận.
- **Tác giả gặp gì:** tới câu có «mạn đò», không nhớ Chương trước đã dịch là gì. Phải rời câu đang dịch để mở bảng, tìm, rồi quay lại. Làm vài lần thì bỏ bảng, và cùng một từ có hai cách dịch.
- **Đề xuất nhỏ nhất:** chuột phải ở chữ đang chọn trong bản gốc: nếu đã có thuật ngữ thì hiện cách dịch và «Chèn vào bản dịch»; chưa có thì «Thêm vào thuật ngữ…» với Gốc điền sẵn.
- **Phiếu hoặc bảng phải đổi:** phiếu nối mới cỡ S sau P-B50 và P-E99, dùng năm lệnh sẵn có.
- **Ai quyết:** TL.

### MD-131 · 🟠 · Gói gửi người dịch bỏ mất ghi chú của thuật ngữ, và gói cho biên tập không kèm được bản dịch

- **Tài liệu muốn:** một chức danh có hai cách gọi «cùng ghi chú», một cách chỉ dùng khi người nói cố ý giễu cợt (09 `:1277`). Gói chọn được «bản gốc/bản dịch… người nói/người nghe, xưng hô» (09 `:1282`).
- **Hiện đang:** mục thuật ngữ trong gói chỉ có «Gốc → Đích» (`m10_tr/context.rs:226`). Ca tạm: thuật ngữ có ghi chú «chỉ dùng khi Hạnh giễu», tệp xuất ra chỉ còn «- Kiếm Tâm → Heart Sword». Gói chỉ nhận một Doc (`Selection.doc_id`). P-E35 `:23` lấy ví dụ gửi «Biên tập viên» mà chỉ có bản gốc, và không nhắc ghi chú, dù cho phép sửa lõi. Lõi có mục ghi chú tự do và ghi chú cảnh; P-E35 cũng không nói màn có ô cho chúng.
- **Tác giả gặp gì:** đã ghi hai cách dịch cho một cách xưng hô kèm lúc nào dùng cách nào. Người dịch nhận hai dòng trái nhau, không có lời giải thích, và chọn sai. Biên tập viên nhận bản tiếng Việt, không có bản tiếng Anh cần sửa.
- **Đề xuất nhỏ nhất:** P-E35 thêm ba điều: dòng thuật ngữ kèm ghi chú, bỏ được ở xem trước; ô «Lời nhắn cho người nhận» (mục `free`); lựa chọn «Kèm bản dịch EN» khi Chương đã có.
- **Phiếu hoặc bảng phải đổi:** P-E35 (đang chờ). Ghi chú có thể chứa điều riêng, nên phải thấy ở xem trước.
- **Ai quyết:** TL.

### MD-132 · 🟡 · Rà theo cảnh, đoạn không có trong bảng đợt nào

- **Tài liệu muốn:** NDO-05, mức Nâng cao: đối chiếu theo cảnh hoặc đoạn, tách và gộp (09 `:1230`, `:1311`).
- **Hiện đang:** `Lilikan-15:149` ghi «để sau đợt 4»; bảng đợt 6 không có dòng nào cho M10. Màn mẫu hiện câu «Chưa có cảnh tương ứng. Hai khung cuộn độc lập.» ở mọi bản dịch.
- **Tác giả gặp gì:** đọc câu đó rồi đi tìm chỗ nối cảnh, không có. Hai khung dài thì phải cuộn tay từng bên.
- **Đề xuất nhỏ nhất:** thêm dòng «M10 bước 2» vào bảng đợt 6: ánh xạ cảnh, cuộn theo nhau. Tới lúc đó P-B50 không hiện câu này.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6, mục 3; một câu ở P-B50.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Thuật ngữ do chính tác giả gõ có cần bấm Duyệt lần nữa không?** Chốt 22/12 (A1.2 #110): mục mới luôn là Đề xuất. P-E12 `:39` đi xa hơn: sửa ghi chú hay gắn hồ sơ cũng đưa mục đã duyệt về Đề xuất, và mục đó không vào gói cho tới khi duyệt lại (đã thử: thêm ghi chú thì «Đã duyệt» mất một mục). Chốt #118 lại nói duyệt «một lần». Người tự dịch vừa gõ vừa duyệt chính mình. **Đề xuất:** hộp Thêm có hai nút «Thêm và duyệt» (nút chính) và «Để Đề xuất»; sửa ghi chú hay hồ sơ thì giữ Đã duyệt, chỉ đổi Gốc hoặc Đích mới phải duyệt lại.
2. **Bản đầu có xuất được cả Truyện theo bản dịch không?** Nay chỉ sao chép từng Chương dịch. **Đề xuất:** có, hộp Xuất Markdown thêm ô «Ngôn ngữ» khi Truyện có bản dịch; Chương chưa dịch thì nêu tên và bỏ qua, không lẫn chữ tiếng Việt vào. Cần MD-127 xong trước.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: tệp gói đầu dòng là mã kỹ thuật, so ngôn ngữ «en-US» với «en», gửi lại, danh sách gói đã xuất (P-E35; #409 · 29/12 03:30 mục 6); câu báo Hoàn tác lượt rà và ngôn ngữ của bản gốc cho giao diện (câu hỏi ở #1175); bản dịch mở một mình khi bản gốc ở Lưu trữ (P-B50 ca 15); so sánh ghép đoạn theo ID (MD-99, P-G18). Đã xem, không ghi là lỗi: `lang.term` ở mức Nâng cao trong khi NDO-06 ghi Cơ bản, vì gói «Dịch, Song ngữ» bật sẵn cả hai.
