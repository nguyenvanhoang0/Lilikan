# Đối chiếu mục đích · Tìm lại một chi tiết trong cả bộ truyện · 2027-01-02 09:22

- **Tạo lúc** 2027-01-02 09:22 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ tư của việc này; lượt trước là [01/01 7:13](../2027-01-01/0713-tim-kiem.md).
- **Main** a2e3d5c52de137613eecac88d1b4fc0ae4d1bab9 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: nháp rời ở Thư viện và nháp nằm thẳng trong Truyện **không bao giờ ra** ở Tìm kiếm, dù chữ đã lưu và chỉ mục ghi «đã cập nhật». 1 🔴, 2 🟠, 0 🟡, 0 câu hỏi mới.

**Cách kiểm.** Lần đầu việc này được thử với **lõi thật**: app ở Chromium 1.440 x 900 gọi thẳng các lệnh Tauri thật (bộ thử của `src-tauri`, Linux) qua một cầu tạm, trong bản sao ngoài repo. Kho có hai Truyện (48 Chương, 3 Quyển; 8 Chương), nửa số Chương của Truyện dài không đặt tên, bốn nháp rời, nháp trong và ngoài Quyển. Chạy cùng các bước trên giao diện của PR #1924 (P-F39, `e87e11a31`, chờ duyệt) để không báo điều PR đó đã sửa.

**Chưa kiểm:** Windows; Telex, VNI; kho lớn; Wiki và Ý tưởng (kho thử để tắt); màn của #1887 (P-K19) chỉ đọc mã.

**Hai kiểu tác giả đã đi thử.** Người viết theo mạch, dùng «Nháp độc lập, ghi nhanh, tìm kiếm» (`docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md:90`, viết tắt «HS»), và người lập dàn ý, chia Quyển (HS `:89`).

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| «Tạo nháp», gõ «Con mèo mướp nằm trên mui ghe», Ctrl+Shift+F, «mèo mướp» | «0 đoạn trong 0 nháp», ở cả phạm vi nháp đó lẫn Thư viện | Có (MD-417) |
| Từ một nháp, tìm câu ở nháp khác | phải đổi «Trong» sang Thư viện; lần sau lại phải đổi | Có (MD-419) |
| Chương 12, tìm «vết sẹo» trong cả Truyện | ra đủ 3 đoạn, nhưng hai dòng Chương không có tên, không có số | Có (MD-418) |
| Mở kết quả ở Chương 41 | tới đúng đoạn, con trỏ ở chữ khớp | Không |
| Viết thêm một câu rồi tìm ngay câu đó | ra trong 0,4 giây | Không |
| Chọn Truyện phần trước để tra, về Chương đang viết rồi tìm lại | tự về Truyện đang viết | Không |

## Mong muốn và hiện trạng

Viết lại từ nguồn trước khi xem phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «09», «16» ở `docs/hien-hanh/`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mở lại dự án dở hay lâu ngày cần tra một chi tiết cách 50 đến 100 Chương, có mốc và câu văn để kiểm | LD `01:158`; 09 `:484` | **Đạt một phần** | Câu văn đủ; không biết là Chương mấy (MD-418). Từ rời: P-G57 |
| 2 | Tác giả cần tìm cả tên lẫn chữ ở mọi bản thảo: «nháp Thư viện, nháp Truyện/Quyển và Chương» | 09 `:475` | **Sai** với nháp; Chương **Đạt** | MD-417 |
| 3 | Người viết theo mạch cần tìm lại một mẩu cảnh chưa thuộc tác phẩm nào | LD `01:157`; HS `:90` | **Sai** | MD-417, MD-419 |
| 4 | Tác giả cần chọn nơi tìm và biết kết quả tính trên phạm vi nào | 09 `:482`, `:484` | **Đạt** với Truyện, Quyển; nháp **Đạt một phần** | P-F43 đã gộp; MD-338 còn trên `main`, hết ở #1924; MD-419 |
| 5 | Tác giả đang viết cần tra xong rồi trở lại đúng chỗ, không gõ lại | LD `06:9`, `01:55`, `01:57` | **Chưa tới** | P-F39, #1924: đã thử MD-339, MD-237, mở cạnh Chương đang viết, đều được |
| 6 | Tác giả cần tìm lại điều đã ghi ở hồ sơ, ý tưởng, dàn ý | LD `01:24`; 09 `:476` | **Chưa tới** (hồ sơ, cảnh) | P-K19 (#1887), P-F82 |
| 7 | Tác giả có nhiều quyển cần tra dữ kiện xuyên quyển, sửa một chi tiết chạm nhiều Chương | LD `01:77`, `01:71` | Xuyên Quyển **Đạt**; đi hết các chỗ **Chưa tới** | P-G08, P-F39 Phần 3 |

## Phát hiện

### MD-417 · 🔴 · Nháp rời và nháp ngoài Quyển không bao giờ ra ở Tìm kiếm

- **Tài liệu muốn:** TK-01, mức Cơ bản: «Tìm tiêu đề và nội dung đã lưu… gồm nháp Thư viện, nháp Truyện/Quyển và Chương» (09 `:475`). Người viết theo mạch dựa vào «Nháp độc lập, ghi nhanh, tìm kiếm» (HS `:90`).
- **Hiện đang:** lõi chỉ coi một bài là nháp khi nó có dòng ở `doc_placements` (`crates/lilikan-core/src/foundation/n5_search/matches.rs:320`). Nháp tạo ngoài Quyển thì không có dòng đó; danh sách nháp đã tính tới điều này (`n2_library/drafts.rs:125`, `LEFT JOIN`), Tìm kiếm thì không. Màn luôn gửi bộ lọc «Chương, Nháp», nên các bài này bị bỏ. Đã thử trên lõi thật:

  | Nháp | Trong kho | Tìm theo chữ |
  |---|---|---|
  | rời, ở Thư viện (cả tìm theo tên) | có, hiện ở tab Bản thảo | **0** |
  | nằm thẳng trong Truyện, ngoài Quyển | có | **0** |
  | tạo trong một Quyển | có | 1 |
  | rời, sau khi «Dời vào Truyện…» | có | 1 |

  Mức Nâng cao cũng vậy. Bộ thử không bắt được vì ca mẫu tự thêm dòng vị trí (`n5_search/tests/projectors/sources.rs:271`), và cầu giả ở các ca màn luôn trả nháp. P-C18 `:70` đã hỏi đúng chuyện này ngày 18/12; không thấy câu trả lời hay phiếu nào nhận.
- **Tác giả gặp gì:** lần đầu mở app, việc được mời là «Tạo nháp» (P-E78). Viết sáu cảnh rời trong một tháng, nhớ có cảnh «đò lật», tìm: «Không có đoạn hay hồ sơ nào khớp». Cạnh đó là «Chỉ mục đã cập nhật» và câu «Mới tìm trong bản hiện tại của các Chương và bản thảo», nên tác giả tin là đã tìm đủ và cảnh đó đã mất, rồi viết lại. Người có Truyện cũng gặp: nháp để ngoài Quyển không ra, nháp trong Quyển thì ra.
- **Đề xuất nhỏ nhất:** tính là nháp khi bài là `prose` và không thuộc Chương nào, như danh sách nháp đang làm; không đòi có vị trí. Đã thử trong bản sao: bỏ vế `p.doc_id IS NOT NULL` ở `matches.rs:320` thì cả bốn dòng trên ra đúng, số đếm đúng, không phải dựng lại chỉ mục (chưa chạy được bộ thử N5 với bản sửa này: máy hết bộ nhớ lúc biên dịch). Còn một chỗ thứ hai: khi **chỉ** lọc «Nháp» thì danh sách bài lấy từ `doc_placements` (`matches.rs:191`), vẫn ra 0. Ca thử phải tạo nháp bằng `ed_doc_create`, không tự thêm vị trí.
- **Phiếu hoặc bảng phải đổi:** một phiếu lõi N5 cỡ S, làm ngay, trước bản beta (P-C30). Cùng tệp với P-G08 (`san_sang`): làm chung thì P-G08 phải lên trước.
- **Ai quyết:** TL.

### MD-418 · 🟠 · Kết quả không nói là Chương mấy; Chương chưa đặt tên thì dòng trống trơn

- **Tài liệu muốn:** «Kết quả bản thảo có tiêu đề, đường dẫn quyển/chương và đoạn trích khớp» (09 `:484`). Khi tra chi tiết cách 50 đến 100 Chương, cần «mốc và câu văn dùng để kiểm tra» (LD `01:158`).
- **Hiện đang:** màn chỉ in `chapter_title` (`app/src/lib/features/search/results.ts:120`, `SearchResults.svelte:156`), trống thì để trống. Đã thử «vết sẹo»: dòng đầu chỉ có «2 đoạn» và câu trích, dòng sau chỉ có «1 đoạn»; Xem nhanh ghi «Mùa gió chướng › Đầu mùa · Đoạn 3», không có Chương. Chương có tên thì ra «Bến thứ 44», không có số 44. Trong khi đó nút quay lại của chính màn này ghi «Chương 12 · Lá thư gấp tư», và Mở nhanh cũng có số. Cầu nối đã đọc sẵn `chapter_no` trong danh sách Chương, chỉ không đưa ra màn. Ca màn không lộ lỗi vì tên mẫu có sẵn số («Chương 3»).
- **Tác giả gặp gì:** đăng theo số Chương, không đặt tên. Tìm «vết sẹo», thấy hai câu mà không biết câu nào ở Chương 3, câu nào ở Chương 41, nên không biết độc giả đã đọc tới chỗ đó chưa. Phải mở từng kết quả để xem số. Nhiều Chương cùng khớp thì là một cột dòng không tên.
- **Đề xuất nhỏ nhất:** mọi chỗ nêu Chương ở màn này (dòng kết quả, dòng khớp tên, Xem nhanh, dải mật độ, mục «Chỉ Chương này») dùng cùng cách gọi với nút quay lại: «Chương 41 · Chương chưa đặt tên». Không sửa lõi.
- **Phiếu hoặc bảng phải đổi:** P-G99 (đang sửa đúng các dòng này, `cho` P-G08), hoặc P-G08 vì ca 8 của phiếu đó cần số Chương ở vạch «Đang viết · Chương 80».
- **Ai quyết:** TL.

### MD-419 · 🟠 · Tìm từ một nháp: lần nào cũng chỉ tìm trong chính nháp đó, chọn Thư viện rồi vẫn bị quên

- **Tài liệu muốn:** việc phải đo là «Ghi một mẩu ý tưởng hoặc cảnh chưa thuộc tác phẩm rồi tìm lại» (LD `01:157`); cần để ý «công gõ lại» và «thời gian lấy đúng chi tiết» (LD `01:57`). 09 `:486` cho mặc định là bản thảo hiện tại, không nói phải quên lựa chọn của tác giả.
- **Hiện đang:** mỗi lần vào Tìm kiếm từ Soạn thảo, app bật lại `preferCurrentDraft` và xóa nơi đã chọn (`app/src/app/App.svelte:1532`, `:1540`); `pickScope` xét nháp đang mở trước loại «Thư viện» đã nhớ (`scopes.ts:28`). Đã thử: ở «Nháp mới», chọn «Thư viện · Bản thảo độc lập», Esc về nháp, Ctrl+Shift+F: ô «Trong» lại là «Nháp». Ở #1924 vẫn vậy; màn trống có thêm nút «Tìm trong cả Truyện», mà nháp này không thuộc Truyện nào, bấm thì app chuyển sang «Mùa gió chướng», Truyện đứng đầu kệ.
- **Tác giả gặp gì:** có ba mươi nháp rời, đang viết nháp thứ ba mươi, tìm «đò lật» ở nháp cũ: «Không có đoạn… trong Nháp». Đổi sang Thư viện mỗi lần tra, mỗi lần ba thao tác. Mặc định này cho kết quả như Ctrl+F. MD-417 sửa xong thì đây là chỗ vướng kế tiếp.
- **Đề xuất nhỏ nhất:** đã chọn «Thư viện» thì lần sau mở từ một nháp rời vẫn là Thư viện, tới khi chọn khác hoặc đóng app. Ở phạm vi «Nháp» mà không có kết quả thì nút là «Tìm trong mọi bản thảo độc lập», không phải «Tìm trong cả Truyện».
- **Phiếu hoặc bảng phải đổi:** P-F39 ca 15, 15b; nên xem trước khi gộp #1924.
- **Ai quyết:** TL.

MD-417 nên xong trước bản beta. MD-418 rẻ, gặp ở mọi lượt tìm.

## Câu hỏi cho chủ dự án

Không có câu mới. Kế hoạch mục 4 câu 1, «tìm trong mọi Truyện» có trong bản đầu hay không, vẫn chờ; lượt này không có bằng chứng mới.

## Mục cũ của việc này

| Mã | Nay |
|---|---|
| MD-94 | **Đã sửa** hết: «Lá thư» ra dòng «Khớp tên Chương» đứng đầu |
| MD-95 | **Đã sửa** ở P-G16 |
| MD-96, 238 | **Đã sửa** ở P-F43: «Trong» có cả hai Truyện và đủ ba Quyển |
| MD-97 | **Đã sửa** ở P-F43: Xem nhanh có đoạn thật ở trước và sau |
| MD-98, 241 | **Đã sửa** ở P-F43: «bản chính hiện tại», «chưa tìm trong bản cũ» (lối sang Ý tưởng, Wiki chỉ đọc mã, vì kho thử tắt hai công cụ) |
| MD-237, 338, 339 | Còn trên `main` (338 thử lại vẫn vậy). Thử ở #1924: cả ba đã hết |
| MD-93, 341 | Còn, ở P-G57 (`cho` P-G08, P-F39) |
| MD-239 | Còn, ở P-F82 (`san_sang`) |
| MD-240 | Còn, ở P-G08 và P-K19 (#1887 chờ duyệt) |
| MD-242, 340 | Còn, ở P-G08 (`san_sang`) |
