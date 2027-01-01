# Đối chiếu mục đích · Đăng kỳ, tiến độ từng Chương, bản nào đã đăng ở đâu · 2027-01-01 10:10

- **Tạo lúc** 2027-01-01 10:10 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 9:12](../2026-12-31/0912-tien-do-dang.md).
- **Main** fa6f6e4de2223d6b28cad0ef6cb0095566b92fcc · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nhánh #1725 đã sửa phần lớn các mục cũ. Chỗ lệch mới nặng nhất: app sắp chỉ ra được Chương nào đã sửa sau khi đăng, nhưng đăng lại nhiều Chương thì phải ghi từng Chương, vì cả hộp lẫn lõi đều bỏ Chương đã đăng khỏi lượt ghi nhiều. 0 🔴, 2 🟠, 1 🟡, không có câu hỏi mới.

**Cách kiểm.** App chạy trên Chromium 1440x900 với bộ lệnh mẫu, ở hai nơi: `main`, và mã của PR [#1725](https://github.com/nguyenvanhoang0/Lilikan/pull/1725) (P-F57, nháp, `66ab5fb1`) để không báo điều PR đó đã sửa. Dữ liệu thử (lần đăng, giờ lưu) đặt thẳng vào bộ mẫu. Phần lõi chỉ đọc mã và ca thử, không chạy lại; các chỗ dẫn tên tệp `.svelte`, `record-*.ts` là ở nhánh #1725.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; cửa sổ dưới 1440 px; nhiều nơi đăng cùng lúc (P-G64) và hai dấu «đã sửa» (P-G61), vì chưa có mã; nhập tệp Word thật (P-G35, P-F66 chưa xong, nên «vừa nhập» ở đây là Chương chỉ có bản lưu hôm nay). Số lần bấm cho 32 và 40 Chương là nhân từ một Chương.

**Hai kiểu tác giả đã đi thử** («LD» là Lilikan-doc `nghien-cuu/`, «HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`): người đã có sẵn nhiều Chương trên mạng rồi mới dùng Lilikan (LD `06:7`); và người viết theo mạch, đã đăng rồi quay lại sửa (HS `:270`). Người dựng thế giới trước chưa có gì để đăng nên không đi.

| Đường đi, ở #1725 | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Xác nhận sẵn sàng, bản đó không còn trong các mốc để chọn, mở Kho › «Mở bản đã lưu» › «Ghi lần đăng…» | chọn sẵn «v1 · đã xác nhận sẵn sàng» | Không; MD-250 phần chọn bản đã sửa ở đó |
| 41 Chương đã đăng, sửa lại và đăng lại một loạt, ghi bằng «Ghi nhiều Chương đã đăng…» | «Không ghi lại vì đã có lần đăng…», nút «Ghi 0 lần đăng» mờ | Có (MD-349) |
| Năm Chương vừa nhập, ghi đã đăng ngày 01/12 | năm Chương đều «Chưa rõ bản», không có nút nào để lấy bản vừa nhập cho cả danh sách | Có (MD-350) |
| Định ghi Chương 41, chọn nhầm Chương 40 đã đăng | hộp không nói gì, ghi luôn | Có (MD-351) |

## Mong muốn và hiện trạng

Bảy mong muốn của lượt trước đọc lại nguồn vẫn đúng. Mong muốn 4 thêm vế sửa nhiều Chương một lúc; mong muốn 5 đổi nguồn theo chốt 31/12. «09» là `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md`; «TH» là `docs/hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đăng kỳ vừa đăng xong cần ghi đúng bản nào đã đăng ở đâu, để sau này mở lại được đúng chữ đó | LD `01:103`, `01:107`; TH `:155-158`; 09 `:1202` | **Chưa tới** trên `main`; **đạt một phần** ở #1725 | Chọn theo giờ lưu, sửa và bỏ lần ghi nhầm đã có ở #1725. Ghi trùng không báo: MD-351. Mở lại: P-F46 (#1678) |
| 2 | Tác giả giữa hai kỳ, hoặc lúc tạm nghỉ, cần biết kho còn bao nhiêu Chương đăng được ngay, để giữ lịch | LD `01:69`, `01:75`, `01:105`; 09 `:1204` | **Đạt một phần** ở #1725 | «Chưa đăng» tách khỏi «Bản cập nhật». «Đã sửa sau khi xác nhận»: chờ P-G61 |
| 3 | Tác giả truyện dài cần thấy ba tiến độ viết, biên tập, đăng tách nhau, để biết tác phẩm đang ở đâu | LD `01:103`; 09 `:1095`, `:1198-1204` | **Đạt một phần** ở #1725 | Dòng đếm đúng ca 60/48/32. Đặt nhãn nhiều Chương: P-E91 Phần 3 ca 7 |
| 4 | Tác giả sửa Chương đã đăng, có khi nhiều Chương cùng lúc, cần biết Chương nào nay khác bản trên mạng, để đăng lại đủ | LD `01:71`, `01:103`; HS `:66`, `:69`, `:123`; 09 `:1095` | **Chưa tới** | Dấu báo: P-G61, P-F57 ca 3c. Ghi lại sau khi đăng lại: MD-349. Chương vừa nhập: MD-350 |
| 5 | Tác giả đăng nhiều nơi hoặc đổi nền tảng cần theo dõi riêng từng nơi mà không mất lịch sử | LD `01:75`; 09 `:1192`, `:1206` | **Chưa tới** | P-G64, chốt 31/12. Đổi tên, đổi nơi mặc định đã có ở #1725 |
| 6 | Tác giả có lịch cần thấy ngày tới hạn, và app không tự coi là đã đăng | LD `01:72`; HS `:99`; 09 `:1206` | **Chưa tới** | Kế hoạch đợt 6, «M9 bước 2» |
| 7 | Tác giả đã đăng nhiều Chương trước khi dùng Lilikan cần ghi lại việc đó, kể cả khi không còn đúng bản | LD `06:7`; 09 `:1202`; HS `:272` | **Đạt một phần** ở #1725 | Ghi một lượt và «Chưa rõ bản» đã có. Còn đúng chữ trong tay thì không gắn được cả loạt: MD-350 |

## Phát hiện

### MD-349 · 🟠 · Đăng lại nhiều Chương đã sửa thì phải ghi từng Chương

- **Tài liệu muốn:** «Chương đã đăng vẫn có thể có bản sửa sau công bố» (LD `01:103`), và truyện dài hay gặp việc «sửa một chi tiết chạm nhiều chương» (LD `01:71`). Người đang đăng kỳ cần tra «bản từng đăng, kho chương và bản cập nhật chờ đăng» (HS `:123`).
- **Hiện đang:** dấu «đã sửa sau khi đăng» chỉ hết khi có lần đăng mới (P-F57 Phần 2 ca 3c). Mà lượt ghi nhiều Chương bỏ mọi Chương đã có lần đăng ở nơi đó: màn ở `record-many.ts:33` của #1725, lõi ở `m09_pub/batch.rs:92` trên `main` (ca thử `case_6_records_thirty_two_chapters_or_nothing` khóa luật này, theo P-G22 ca 6). Luật đó đúng cho lần đầu đưa truyện cũ vào, nhưng chặn luôn lần đăng lại.
  - Thử ở #1725: chọn ba Chương đã đăng thì hộp ghi «Ghi 0 lần đăng», nút mờ. Ghi từng Chương là 4 lần bấm: mở hộp, mở ô Chương, chọn, ghi. Ô Chương kê đủ 42 Chương, không có ô gõ để lọc. ⋯ ở hàng Chương cũng không có «Ghi lần đăng…».
- **Tác giả gặp gì:** đã đăng 41 Chương, đổi «Ông Sáu» thành «Ông Tám» ở 40 chỗ (đúng ca của P-F21), nằm trong 30 Chương. Tối đó sửa cả 30 bài trên trang truyện. Về Lilikan, 30 Chương cùng ghi «đã sửa sau khi đăng», muốn hết phải bấm 120 lần. Bỏ không ghi thì tuần sau sửa thêm một câu ở Chương 7, dấu báo lẫn vào 30 dấu cũ, và app vẫn mở bản cũ khi bấm «Mở bản» của Chương nào đã đăng lại.
- **Đề xuất nhỏ nhất:** khi đang lọc «đã sửa sau khi đăng», có «Ghi đã đăng lại {N} Chương…»: dùng lại hộp ghi nhiều Chương, một ngày, mỗi Chương chọn sẵn mốc theo ngày như nay, bỏ ra được từng Chương, một Hoàn tác. Lượt này chỉ nhận Chương **đã có** lần đăng, nên luật của lần đầu giữ nguyên.
- **Phiếu hoặc bảng phải đổi:** lõi: P-G61, vì cùng mô-đun và chưa có người nhận: `pub_record_add_many` thêm một cờ cho lượt đăng lại, mặc định như nay. Màn: P-F57 Phần 2, cạnh ca 3c, vốn đang chờ P-G61; hoặc P-G64 nếu muốn #1725 xong sớm.
- **Ai quyết:** TL.

### MD-350 · 🟠 · Nhập truyện đã đăng vào thì mọi Chương thành «Chưa rõ bản», dù chữ vừa nhập chính là chữ trên mạng

- **Tài liệu muốn:** tệp người thử đầu tiên là người đăng kỳ «đã có nhiều chương» (LD `06:7`). Khi đăng hay xuất, «cần nhận đúng chương và phiên bản» (LD `01:103`), và phải xác định được «chính xác bản đã đăng từ dữ liệu của chính tác giả» (LD `01:107`).
- **Hiện đang:** bản nào lưu sau ngày đăng thì không được chọn sẵn (`record-choice.ts:70-76` ở #1725, đúng P-F57 ca 4). Chương vừa nhập chỉ có bản của hôm nay, nên cả loạt thành «Chưa rõ bản». Hai nút cho cả danh sách là «Chọn bản theo ngày đăng» và «Để cả danh sách «Chưa rõ bản»» (`RecordManyDialog.svelte:242-247`): với truyện vừa nhập, hai nút cho cùng một kết quả. Muốn lấy bản vừa nhập thì mở ô bản của từng Chương, 2 lần bấm mỗi Chương.
  - Để lại làm sau thì «Gắn bản…» cũng từng Chương, 2 lần bấm, và chọn sẵn bản **mới nhất**. Chương đã sửa sau khi nhập mà bấm theo đà thì bản vừa sửa thành bản đã đăng; hộp có câu «Bản này sửa sau ngày 23/12», nhưng với Chương nhập thì câu đó đúng với mọi bản nên không giúp phân biệt.
  - Sửa ngay trong tối nhập thì bản nhập còn không có trong ô để chọn: lượt đọc chỉ trả bản cuối mỗi buổi, hai lần ghi cách nhau dưới 4 giờ là một buổi, và chưa tính `save_kind = 'import'` của P-G35 (`n4_versions/session_saves.rs:17`, `:54-56`; đọc mã, chưa chạy). Bản đó vẫn nằm trong kho, chỉ là không chọn được.
  - Chương chưa gắn bản thì P-G61 ca 3 trả «chưa biết», P-F57 ca 3d để ngoài bộ lọc «đã sửa sau khi đăng», P-F46 không mở hay so sánh được.
- **Tác giả gặp gì:** nhập 32 Chương từ đúng tệp Word đã đăng, ghi một lượt «đã đăng», rồi sửa năm Chương theo góp ý. Bộ lọc «đã sửa sau khi đăng» trống, 32 Chương cùng ghi «Chưa gắn bản nên chưa biết đã sửa hay chưa». Ba việc app hứa cho người đăng kỳ (mở lại, so sánh, biết Chương nào đã sửa) không dùng được cho toàn bộ phần đã đăng, nếu không bấm thêm 64 lần.
- **Đề xuất nhỏ nhất:** hộp ghi nhiều Chương có nút thứ ba cho cả danh sách: «Chữ đã nhập là chữ đã đăng», chọn mốc đầu tiên của mỗi Chương (bản «Nhập từ …» của P-G35). Chỉ hiện khi có Chương không có bản nào trước ngày đăng. App không tự chọn, nên vẫn đúng Bất biến 1 của P-G22. «Gắn bản…» ở Chương nhập thì chọn sẵn mốc «Nhập từ …» thay cho bản mới nhất.
- **Phiếu hoặc bảng phải đổi:** P-F57 ca 4 và 4b, phần màn ở #1725. Lõi cần một sửa nhỏ: lượt đọc `saves` luôn trả mốc nhập, kèm dấu để màn nhận ra và ghi «Nhập từ …»; nên vào P-G61 (cùng lượt đọc), vì P-G35 (#1797) mới tạo loại mốc này.
- **Ai quyết:** TL. Câu 13 chủ dự án đã chốt là cho ghi «Chưa rõ bản»; đề xuất này thêm một lựa chọn, không đổi chốt đó.

### MD-351 · 🟡 · Ghi lần đăng cho Chương đã đăng rồi mà hộp không nói gì

- **Tài liệu muốn:** «cần nhận đúng chương và phiên bản» (LD `01:103`); «Biết tác phẩm đang ở đâu» gồm số đã đăng (09 `:1095`).
- **Hiện đang:** thử ở cả `main` và #1725: chọn một Chương đã đăng, hộp không có dấu hay câu nào, «Ghi lần đăng» ghi luôn. Danh sách Lần đăng có hai hàng cùng «Đã đăng», không phân biệt lần đầu với bản cập nhật. P-G64 ca 3 có câu «đã đăng v1 · 01/12», nhưng Bất biến 3 của phiếu đó giữ màn như cũ khi Truyện chỉ có một nơi, tức là trường hợp thường gặp nhất.
- **Tác giả gặp gì:** đăng Chương 41, chọn nhầm Chương 40 trong danh sách dài. Số «40 đã đăng» không tăng, và nếu Chương 40 đang có dấu «đã sửa sau khi đăng» thì dấu đó mất, dù bài trên mạng chưa sửa.
- **Đề xuất nhỏ nhất:** dưới ô Chương thêm một câu «Đã đăng v1 ngày 01/12. Ghi tiếp là bản cập nhật.», ở mọi Truyện. Hàng ở Lần đăng ghi «Bản cập nhật» cho lần thứ hai trở đi ở cùng nơi.
- **Phiếu hoặc bảng phải đổi:** P-F57 (một ca), hoặc P-G64 ca 3 bỏ giới hạn từ hai nơi.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. Câu 13 («Chưa rõ bản») và câu 14 (nhiều nơi đăng) đã chốt 31/12 10:05.

## Mục cũ của việc này

«Đã có ở #1725» nghĩa là đã có mã trên nhánh, chưa vào `main`.

| Mã | Nay |
|---|---|
| MD-116, MD-117, MD-119, MD-120 | **Đã có ở #1725**, đã thử: bản kê theo giờ lưu; «Sửa ngày, liên kết, bản…», «Bỏ lần ghi nhầm…»; nhóm «Chưa đăng»; ghi nhiều Chương. Nhóm «Bản cập nhật» chưa thử |
| MD-118 | **Đã có ở #1725**: dòng đếm theo mức đã đạt. `main` vẫn «0 Xong nháp · 0 Đã biên tập · 3 Đã đăng» |
| MD-121 | **Đã có ở #1725** («Nơi đăng…»), chưa thử |
| MD-122 | **Còn**: nhãn ở trang Truyện, trang Quyển là P-F57 Phần 2 ca 4 đến 6, Bàn giao ghi chưa làm |
| MD-123 | **Đã có ở #1725** theo thân PR, chưa thử |
| MD-124 | **Còn**, P-F05 ca 1b. P-F63 đã gộp; nay phiếu chờ P-C44 |
| MD-125 | Câu về ngày lịch: **đã bỏ ở #1725**. Lịch đăng: Kế hoạch đợt 6 |
| MD-250 | **Đã có một phần ở #1725**: bản đã xác nhận được chọn sẵn (đã thử). Giờ của bản đó và «Đã sửa sau khi xác nhận» chờ P-G61 |
| MD-251 | **Còn**, P-G61 chưa có người nhận. Nên gộp MD-349 vào cùng lúc |
| MD-252 | **Còn**, P-E91 Phần 3 ca 7, chờ P-G61 và P-G80 |

**Đã có nơi báo nên không ghi mã mới, nhưng nay gấp hơn:** lần đăng không giữ số Chương lúc đăng (#409 · 29/12 23:30 mục 7). Đặc tả 02/12 nói «Chương đã đăng giữ số đã đăng trong bản ghi lần đăng» (`docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md:77`), và hộp Dời hứa Chương đã đăng «vẫn theo số của bản đã đăng» (`structure/vi.json:99`). Tới sha trên, `m09_pub` chưa có cột này và mình chưa thấy phiếu nào nhận. P-G80, P-G69 vừa chốt sẽ đổi số cả loạt Chương, còn P-F57 sắp cho ghi 32 lần đăng một lượt, lần nào cũng thiếu số. Nên có phiếu lõi trước khi #1725 gộp.
