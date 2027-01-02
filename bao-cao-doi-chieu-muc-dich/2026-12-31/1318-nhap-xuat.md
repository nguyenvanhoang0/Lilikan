# Đối chiếu mục đích · Đưa truyện vào, mang truyện ra, đổi máy · 2026-12-31 13:18

- **Tạo lúc** 2026-12-31 13:18 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 12:15](../2026-12-30/1215-nhap-xuat.md).
- **Main** 110cfc3913a8a29db33d70cc7482e701ccc03a85 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Lõi đọc tệp Word đã có và giữ đủ chữ, nhưng tách Chương sai ở vài cách gõ thường gặp. Nặng nhất: tên Chương nằm ở dòng dưới «Chương 1» thì cả bộ mất tên, hoặc thành gấp đôi số Chương, một nửa trống. 0 🔴, 4 🟠, 0 🟡, 1 câu hỏi. Cả bốn nên vào P-G35, P-F66 trước khi có người nhận.

**Cách kiểm.** 19 tệp `.docx`, `.md`, `.txt` dựng bằng mã, chạy qua đúng hàm đọc và tách của lõi trên `main` (`read_manuscript_file`, `suggest_split`, `split`, `split_files`). Bộ thử của lõi cho xuất và đọc bản thảo: 107 đạt, 1 bỏ qua (ca đo cỡ lớn). Bộ thử màn Xuất Markdown: 28 đạt. App chạy trên bộ lệnh mẫu, Chromium 1440x900: Thư viện, trang Truyện, Cài đặt › Dữ liệu, màn Xuất Markdown.

**Chưa kiểm:** tệp do chính Word hay Google Docs lưu (P-G34 cũng ghi vậy); cửa sổ Tauri; Windows. Màn nhập bản thảo chưa có (P-F66), nên phần sau bước tách đọc theo phiếu. Nhập gói đang ở PR #1571, chưa gộp, chưa thử.

**Kiểu tác giả đã đi thử:** người đăng kỳ có bộ Chương trong Word, muốn viết tiếp ngay; người viết theo mạch, mỗi Chương một tệp, muốn thử vài Chương trước.

| Tệp đưa vào | Lõi trả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| «Chương 1: Bến Gió» trên một dòng, hoặc Heading 1 | đúng Chương, đúng tên | Không |
| «Chương 1» rồi «Bến Gió» ở dòng dưới | 3 Chương, cả 3 không tên | Có (MD-269) |
| Như trên, cả hai dòng đều Heading 1 | gợi ý 6 Chương, 3 Chương trống | Có (MD-269) |
| Chỉ Chương 41 đến 43 | 3 Chương, số 41 bị bỏ | Có (MD-270) |
| `Quyển 1.docx`, `Quyển 2.docx`, mỗi tệp 3 Chương | 2 Chương | Có (MD-271) |
| «Chap 1: …», «[Chương 1] …», «1. …» | cả tệp là một Chương | Có (MD-272) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «03», «10», «13» là các tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu; «02/12» là `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả đang dùng Word, đã có nhiều Chương, cần đưa bộ truyện vào với ít phút sửa tay, để viết tiếp ngay | LD `06:44`; 13 `:104`; 02/12 `:118` | **Chưa tới**, phần lõi **đạt một phần** | P-G35, P-F66. Lõi: MD-269, MD-272 |
| 2 | Tác giả muốn thử trước cần đưa vài Chương vào rồi làm một việc thật, để chuyển từng phần | LD `06:44`, `06:50`; 13 `:104` | **Đạt một phần** | MD-270 |
| 3 | Tác giả giữ truyện thành một thư mục tệp cần đưa cả thư mục vào một lượt | 13 `:104` | **Đạt một phần** | MD-271 |
| 4 | Tác giả gửi biên tập cần xuất đúng Chương, đúng thứ tự | LD `01:103`; 17 `:582` | **Đạt** với Markdown | P-G29 đã gộp. Bản đang viết: P-G52. Word: Kế hoạch đợt 6 |
| 5 | Tác giả đăng web cần chép Chương ra mà chữ nghiêng còn đúng | LD `01:99`, `06:49`; 03 `:32` | **Chưa tới** | MD-147, P-F05 còn chờ |
| 6 | Tác giả đổi máy cần dựng lại đủ truyện | 13 `:76`; 10 `:29` | **Chưa tới**, phần lõi có | P-E71, P-E75 đã gộp; P-G43, P-C30 còn mở |
| 7 | Tác giả viết ở hai máy cần xem trước rồi chọn nhận hay giữ | 10 `:42`; 17 `:648` | **Chưa tới** | PR #1571, P-A90, P-G28 (xem mục cũ MD-145) |

## Phát hiện

### MD-269 · 🟠 · Tên Chương ở dòng dưới «Chương 1» thì mất tên, hoặc ra gấp đôi số Chương

- **Tài liệu muốn:** «Nhập được một phần truyện thật và tiếp tục viết ngay» (LD `06:44`); phép thử là «số phút sửa tay» sau khi nhập (13 `:104`).
- **Hiện đang:** tên chỉ lấy từ chính dòng có số (`manuscript/split.rs`, `Heading::of`; P-G34 ca 2: «tên là phần sau số, không có thì trống»). Thử ba Chương:
  - Hai dòng gõ tay, căn giữa, in đậm: cả ba Chương không tên, «Bến Gió» thành đoạn đầu của bài. Tệp `.txt` và kiểu Heading 1 rồi Heading 2 cũng vậy.
  - Cả hai dòng đều Heading 1: gợi ý sẵn «theo đề mục cấp 1» cho **6** Chương, xen kẽ một Chương trống không tên và một Chương có tên. Đổi sang «theo dòng Chương N» thì đủ 3 nhưng mất tên. Không cách tách nào ra đúng.
- **Tác giả gặp gì:** bộ 60 Chương trình bày kiểu sách in, số một dòng, tên một dòng. Bản xem trước hiện 60 hàng không tên: phải gõ lại 60 tên ở đó, rồi mở từng Chương xóa dòng tên thừa ở đầu bài. Với Heading 1, bấm Nhập theo gợi ý thì được 120 Chương, và Chương 2 của truyện mang số 4.
- **Đề xuất nhỏ nhất:** dòng nhãn không có tên mà đoạn có chữ kế tiếp là đề mục, hoặc ngắn và không kết thúc bằng dấu chấm câu, thì lấy đoạn đó làm tên. Với đoạn thường, chỉ áp khi quá nửa số Chương của tệp cùng dạng, để không lấy nhầm câu mở đầu. Hai đề mục cùng cấp đứng liền nhau thì là một Chương.
- **Phiếu hoặc bảng phải đổi:** P-G35 thêm một ca và cho phép sửa `manuscript/split.rs` (P-G34 đã đóng); hoặc phiếu lõi riêng cỡ S, làm trước P-F66.
- **Ai quyết:** TL.

### MD-270 · 🟠 · Nhập từ Chương 41 thì trong app thành Chương 1, bản xem trước không nói

- **Tài liệu muốn:** nhập «một phần truyện thật» (LD `06:44`), «chuyển từng phần» (LD `06:50`), «nhập vài chương và tiếp tục một nhiệm vụ thật» (13 `:104`).
- **Hiện đang:** lõi đọc được số 41 (`Label::number`) nhưng chỉ dùng để nhận mục lục, rồi bỏ; kết quả chỉ báo «3 nhãn số đã bỏ». `SplitChapter` không có số gốc, P-G35 cũng không trả ra màn. App luôn đánh số liền từ 1 (P-F13, bất biến 2) và không có chỗ đặt số khởi đầu. Tệp đánh trùng hay nhảy số (1, 2, 2, 4) thành 1, 2, 3, 4, cũng không báo.
- **Tác giả gặp gì:** truyện đã đăng 60 Chương. Để thử app, tác giả chỉ đưa Chương 41 đến 60 vào rồi viết Chương 61. App gọi đó là Chương 21; tệp xuất là `021-…`, Tiến độ và lần đăng cũng ghi 21, lệch với nơi đăng. Đưa 40 Chương đầu vào sau thì chỉ nối được vào cuối, phải tự dời lên.
- **Đề xuất nhỏ nhất:** lõi trả số gốc của từng Chương. Bản xem trước ghi một câu khi số lệch: «Trong tệp là Chương 41–60, vào Lilikan thành Chương 1–20», và nêu chỗ trùng, nhảy số. Có đặt được số khởi đầu hay không: Câu hỏi 1.
- **Phiếu hoặc bảng phải đổi:** P-G35 (trường số gốc trong kết quả xem trước), P-F66 (một câu).
- **Ai quyết:** TL phần báo; chủ dự án phần số khởi đầu.

### MD-271 · 🟠 · Nhiều tệp Word: phiếu tự trái nhau, và tệp có nhiều Chương thì dồn thành một

- **Tài liệu muốn:** người dùng «Word, Docs hoặc một thư mục chương» nhập được vài Chương rồi làm việc thật (13 `:104`).
- **Hiện đang:** hai chỗ.
  - P-G35, Hợp đồng: hộp chọn «một `.docx`, `.txt` hay nhiều `.md`, `.txt`», tức mỗi lượt một tệp Word. Cùng phiếu đó, Phạm vi sửa ghi «hộp chọn nhiều tệp `.docx`, `.md`, `.txt`», và ca 5b lấy ví dụ «12 - Bến sớm.docx».
  - Chọn nhiều tệp thì mỗi tệp luôn là **một** Chương (`split.rs:234`, P-G34 ca 9). `Quyển 1.docx` và `Quyển 2.docx`, mỗi tệp ba Chương Heading 1, ra 2 Chương: tên lấy của Chương đầu mỗi tệp, các Chương sau thành đề mục trong bài. Báo cáo không nhắc.
- **Tác giả gặp gì:** người giữ mỗi Chương một tệp Word, làm theo Hợp đồng thì phải nhập 60 lượt. Người giữ mỗi Quyển một tệp, chọn cả hai, thì 50 Chương dồn thành 2 Chương rất dài; muốn đúng phải bỏ lượt và nhập lại từng tệp.
- **Đề xuất nhỏ nhất:** (1) hộp chọn nhận một hay nhiều tệp ở cả ba định dạng; (2) khi chọn nhiều tệp, tệp nào tự nó có từ hai Chương theo cách tách gợi ý thì tách bên trong, tên tệp thành tên Quyển; tệp còn lại vẫn là một Chương.
- **Phiếu hoặc bảng phải đổi:** P-G35 (Hợp đồng, thêm một ca), P-F66 ca 2 (cách tách khi có nhiều tệp).
- **Ai quyết:** TL.

### MD-272 · 🟠 · Dòng mở Chương gõ kiểu khác thì cả bộ thành một Chương, và bản xem trước không có lối chỉnh

- **Tài liệu muốn:** nhập xong thì tiếp tục viết ngay (LD `06:44`); bốn bước có «xem trước và chỉnh» (02/12 `:118`).
- **Hiện đang:** đoạn thường chỉ được nhận khi bắt đầu bằng «Chương», «Hồi», «Chapter» và vài nhãn khác (`label.rs:111`).
  - «Chap 1: …», «[Chương 1] …», «1. …»: lựa chọn duy nhất là «cả tệp là một Chương».
  - «Vĩ thanh» gõ tay ở cuối nhập luôn vào thân Chương cuối, không báo; «Mở đầu» vào Bản thảo cùng tên truyện, nếu có. Dùng Heading 1 thì cả hai đều đúng.
  - Bản xem trước cho đổi tên, bỏ, gộp (P-G35 ca 5, P-F66 ca 3), không cho **tách thêm**.
- **Tác giả gặp gì:** 60 Chương gõ «Chap 1» đến «Chap 60». Màn hiện một Chương 180.000 tiếng. Lối còn lại là quay về Word thay chữ hàng loạt, điều app không gợi ý, hoặc chia tay 59 lần bằng P-F84 khi phiếu đó xong.
- **Đề xuất nhỏ nhất:** thêm cách tách «Dòng bắt đầu bằng…» với một ô chữ, tác giả gõ `Chap` hay `[Chương`, danh sách đổi ngay. Thêm «chap» và dạng có ngoặc vuông vào bộ nhận. «Mở đầu», «Vĩ thanh», «Tiền truyện», «Kết» đứng riêng một dòng thì tách khi tệp đã có dòng «Chương N».
- **Phiếu hoặc bảng phải đổi:** P-G35 (thêm cách tách), P-F66 ca 2.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Truyện có đặt được số của Chương đầu tiên không, ví dụ bắt đầu từ 41?** Nay số luôn liền từ 1. *Đề xuất:* có, một ô ở Cài đặt của Truyện, mặc định 1; khi nhập bản thảo vào Truyện mới thì điền sẵn theo số trong tệp. Tên tệp xuất, Tiến độ và lần đăng cùng theo số đó. Bản beta có thể chỉ có câu báo ở bản xem trước (MD-270).

## Mục cũ của việc này

| Mục | Nay |
|---|---|
| MD-145 Nhận Chương đã đổi tên, đổi chỗ ở máy kia | **Còn.** P-G28 `san_sang`, chưa ai nhận. P-C30 chờ P-A90 và P-E28 nhưng **không chờ P-G28**, nên bản beta có thể có nút nhập gói mà Chương vừa đặt tên vẫn bị khóa. Đề xuất thêm P-G28 vào «Cần có trước» của P-C30 |
| MD-146 Tệp xuất đánh số lại từ 001 | **Đã sửa 30/12**, P-G29 (#1523). Bộ thử của lõi đạt |
| MD-147 «Sao chép» ra dấu sao hoặc mất nghiêng | **Còn**, P-F05 `cho`. Mã vẫn dùng `writeText` (`StudioPage.svelte:1700`) |
| MD-148 Xuất Word chưa đợt nào nhận | **Đã có nơi nhận:** Kế hoạch đợt 6, sau beta, trước bản bán đầu |
| MD-149 Kho chỉ đọc không xuất Markdown được | **Còn**, P-A90 ca 13 |
| MD-150 Gói tên `.zip`, không có ngày | **Còn**, P-A90 ca 12; phần nhập ở PR #1571 |

Câu hỏi 1 của lượt trước (nhập từ Word): chủ dự án đã đồng ý, P-G34 đã gộp; bốn phát hiện trên là phần còn hở của hướng đó. Nay trong app vẫn chưa có lối nhập, 60 Chương vẫn khoảng 180 lần bấm.

Đã có nơi nhận nên không ghi lại: gạch chân, liên kết mất khi nhập Word ([báo cáo định kỳ 31/12 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0530.md), mục 4); dòng trống giữa các đoạn (P-G35 ca 5c); xuất đúng bản đang hiện (MD-245, P-G52); chuyển thư mục sao lưu bằng OneDrive (P-F71).
