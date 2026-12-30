# Đối chiếu mục đích · Chạy ngoại tuyến, dữ liệu ở máy, số đo và chẩn đoán · 2026-12-30 17:10

- **Tạo lúc** 2026-12-30 17:10 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** 402d7dd8ab2ccda778fec34fbbcdbf6ed16fd1a1 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Viết, lưu không cần mạng và mã của Lilikan không gửi gì đi. Chỗ lệch nặng nhất: phần WebView2 đi kèm vẫn để mặc định cho Windows gửi báo cáo sập tới Microsoft, mà chưa phiếu nào đo mạng trên bản cài thật. 0 🔴, 5 🟠, 1 🟡, 1 câu hỏi.

**Cách kiểm.** Chạy app trên `main` bằng Chromium 1440x900, cầu mẫu, ghi lại mọi yêu cầu mạng. Đọc mã adapter, bộ ghi chẩn đoán, mẫu bộ cài, và mã nguồn `wry` 0.55.1, `webview2-com` 0.38.2 đúng theo `Cargo.lock`.

**Chưa kiểm:** bản cài trên Windows, gồm việc WebView2 có gửi gì thật không và màn gỡ cài thật; tìm kiếm và sao lưu lúc mất mạng (đi qua lõi, cầu mẫu không thay được). Trang tài liệu của Microsoft không mở được từ phiên này, chỉ đọc qua trích dẫn của công cụ tìm kiếm.

**Kiểu tác giả đã đi thử:** người viết theo mạch, mở app là viết; người dựng thế giới trước, chỉ xem các trang Wiki, Ý tưởng, Timeline, Lịch, chưa tạo hồ sơ.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Thư viện → «Tạo nháp» → gõ → ngắt mạng → gõ tiếp | 1 lần bấm, chữ vẫn vào | Không |
| Dán đoạn HTML có ảnh từ một trang web | Chỉ chữ vào bài; ảnh và liên kết bị bỏ, không tải gì từ trang đó | Không |
| Mở 12 trang, gồm Wiki, Ý tưởng, Timeline, Lịch, Tìm kiếm | Không yêu cầu nào ra ngoài máy | Không |
| Muốn biết app ghi gì về mình: đọc cả bốn nhóm Cài đặt và bài hướng dẫn | Chỉ có «Lilikan lưu trên máy» và hai câu về nhật ký trong bản sao lưu | Có (MD-180) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «05», «10», «12», «13», «16» là tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu; «02/12» là Đặc tả luồng dữ liệu và thống kê.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả ở nơi không có mạng cần cài, viết, lưu, tìm được để không phụ thuộc đường truyền | 12 `:8`, `:41`; LD `06:11` | **Đạt**, phần đã kiểm | Lượt thử ở trên; bộ cài kèm WebView2 ngoại tuyến (`tauri.conf.json`, P-C29). Cài thật trên Windows: chờ người kiểm của P-C29 |
| 2 | Tác giả giữ bản nháp riêng cần tự quyết điều gì được gửi đi, gửi cho ai | LD `01:107`, `01:141`; 13 `:163` | **Đạt một phần** | Mã Lilikan không gửi gì; MD-179, MD-181 |
| 3 | Tác giả không muốn bị theo dõi cần biết app ghi gì về mình và tắt, xóa được | 17 `:379`, `:414`; 16 `:194`; 02/12 §10 | **Đạt một phần** | Tắt ghi giờ viết: **Chưa tới**, P-F51 Phần 2. Đếm số lần dùng: chưa làm nên không ghi gì. MD-180 |
| 4 | Tác giả dùng app trên máy mình cần chắc là số đo không chứa chữ, tên, đường dẫn | 05 `:185`; 17 `:389` | **Đạt** | `diag_runs`, `diag_samples` chỉ có mã, số, phiên bản, giờ; giữ 14 ngày (`diagnostics/0001`, `tham_so_mac_dinh.toml:68`) |
| 5 | Người thử gặp lỗi cần gửi được gói báo lỗi đã xem trước, đủ để tìm ra nguyên nhân | 05 `:182`; 13 `:92`; 10 `:22` | **Chưa tới** (tạo gói: Kế hoạch đợt 6), phần số đo **Thiếu** | MD-182 |
| 6 | Tác giả đổi hay trả máy cần biết truyện còn nằm ở đâu để tự giữ hoặc tự xóa | LD `01:107`; 16 `:191` | **Đạt một phần** | Chữ về nơi giữ truyện: **Chưa tới**, P-E75. MD-183 |

## Phát hiện

### MD-179 · 🟠 · Báo cáo sập của WebView2 có thể gửi tới Microsoft, và chưa phiếu nào đo mạng trên bản cài

- **Tài liệu muốn:** «Thử offline và quan sát mạng trên gói thật», có «chính sách riêng tư khớp hành vi» trước khi nhận tác giả (13 `:163`); mốc beta phải có «bản ghi mạng» (13 `:183`).
- **Hiện đang:**
  - WebView2 có tùy chọn `IsCustomCrashReportingEnabled`. Tài liệu Microsoft ghi: để `true` thì Windows không gửi dữ liệu sập tới Microsoft; mặc định là `false`, khi đó theo lựa chọn của Windows trên máy ([CoreWebView2EnvironmentOptions](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/winrt/microsoft_web_webview2_core/corewebview2environmentoptions?view=webview2-winrt-1.0.4370.26), [Data and privacy](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy)). Trang [Overview](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/overview-features-apis?tabs=win32cpp) của họ lại viết ngược, `false` mới là chặn, nên cần đo thật.
  - `wry` 0.55.1 dựng WebView2 với giá trị mặc định (`src/webview2/mod.rs:325`), `webview2-com` 0.38.2 đặt mặc định `false` (`src/options.rs:71`). Mã Lilikan không đổi (không có trong `src-tauri/src`).
  - P-C29, P-C30 không có ca quan sát mạng. P-W05, P-W11 viết trang «Dữ liệu của bạn» chỉ từ «điều đã kiểm trong mã» (P-W11 `:31`), nên sẽ không thấy phần này.
- **Tác giả gặp gì:** đọc trên web rằng app không gửi gì đi. Một tối giao diện sập lúc đang mở Chương 12; máy đang cho phép Windows gửi dữ liệu chẩn đoán, và bản chụp bộ nhớ lúc sập được gửi đi. Bản chụp kiểu này có thể lẫn vài đoạn đang viết. Đây là suy từ tài liệu và mã, chưa thấy trên máy thật.
- **Đề xuất nhỏ nhất:** P-C30 thêm một ca: cài bản thật, ghi lại kết nối mạng khi mở, viết, làm sập giao diện, đóng. Trước khi P-W05 có người nhận, thêm dòng này vào phần cần đối chiếu. Chặn được thì chặn: `wry` cho đưa vào môi trường WebView2 tự dựng (`with_environment`).
- **Phiếu hoặc bảng phải đổi:** P-C30, P-W05 (đang `san_sang`), P-W11; phiếu nhỏ nếu Câu hỏi 1 chọn chặn.
- **Ai quyết:** TL phần kiểm và phần chữ; chủ dự án chọn có chặn hay không.

### MD-180 · 🟠 · App không nói nó ghi gì về tác giả, và tắt «Ghi hoạt động» rồi vẫn còn một nơi ghi giờ mở app

- **Tài liệu muốn:** «Tùy chọn bật, dừng, xóa chẩn đoán có hiệu lực riêng với nhật ký tác giả» (17 `:379`).
- **Hiện đang:**
  - Bộ ghi chẩn đoán luôn bật, chưa có khóa (`main.rs:324`). Mỗi lần mở app ghi giờ mở và kết cục, mỗi lần Viết tiếp ghi thêm một dòng. TL đã chấp nhận luôn bật cho v0 (B05-Q3), nhưng không màn nào nói có việc này.
  - Đã đọc cả bốn nhóm Cài đặt và bài hướng dẫn: không câu nào nói app ghi gì hay có gửi đi không.
  - P-F51 `:64` hứa sau khi tắt thì «không phiên, không phút nào được ghi». Câu đúng với nhật ký, không đúng với tệp chẩn đoán. Năm mục Trợ giúp mới của P-F70 không có mục dữ liệu; P-W11 chỉ nói trên web. Dòng «Chẩn đoán» ở Kế hoạch đợt 6 chỉ có tạo gói, không có bật, tắt, xóa.
- **Tác giả gặp gì:** không thích bị theo dõi nên tắt «Ghi hoạt động trên máy». Tuần sau app sập, bấm «Mở thư mục nhật ký», thấy một tệp vẫn đang được ghi mỗi ngày. Tệp không có chữ nào của truyện, nhưng tác giả không có chỗ nào để biết điều đó, và thôi tin câu trong app.
- **Đề xuất nhỏ nhất:** thêm mục thứ sáu ở Trợ giúp, «Dữ liệu của bạn», ba câu: truyện nằm ở đâu; app ghi gì trên máy (giờ viết, tắt được; giờ mở app và lỗi, tự xóa sau 14 ngày, không có chữ của truyện); app có gửi gì đi không, theo kết quả MD-179. Công tắc và xóa chẩn đoán ghi thêm vào dòng đợt 6.
- **Phiếu hoặc bảng phải đổi:** P-F70 ca 6; P-F51 câu dưới công tắc; Kế hoạch đợt 6 dòng «Chẩn đoán».
- **Ai quyết:** TL.

### MD-181 · 🟠 · Gói một Truyện mang theo cả bí mật và phần đã cất, mà nút xuất không nói

- **Tài liệu muốn:** trước khi gửi, xác định «đoạn hoặc bản được đọc và giới hạn tiết lộ» (LD `01:135`). Gói cho người nhận là «bản xuất riêng từ một tập nội dung đã duyệt», dữ liệu dự án đầy đủ «dùng luồng phục hồi riêng» (17 `:576`).
- **Hiện đang:** gói `.lilikan` của P-A90 là dữ liệu đầy đủ: phiên bản cũ, ý tưởng, hồ sơ Wiki, Timeline (P-A90 `:28`) và cả mục ở Lưu trữ (P-A90 `:45`; `package/snapshot.rs:226`). Câu duy nhất cạnh nút chỉ phân biệt để đọc với để mở lại bằng Lilikan (P-A90 `:85`). Cùng trang đó đang có chữ «gói chia sẻ» (`vi.json:825`), dễ hiểu gói Truyện là thứ để đem cho.
- **Tác giả gặp gì:** bạn đọc thử cũng dùng Lilikan. Tác giả bấm «Xuất gói Truyện…» rồi gửi. Người kia mở ra thấy hồ sơ ghi sẵn thủ phạm, ý cho đoạn kết và ba cảnh đã bỏ. Gửi rồi thì không lấy lại được.
- **Đề xuất nhỏ nhất:** thêm một câu dưới nút: «Gói có mọi thứ của Truyện: bản cũ, ý tưởng, hồ sơ và mục đã cất. Gửi cho người đọc thì dùng Xuất Markdown.» Câu ở `vi.json:825` đổi thành «…không có trong gói của từng Truyện.»
- **Phiếu hoặc bảng phải đổi:** P-A90 Phần 2 (đang `san_sang`), sửa trước khi có người nhận.
- **Ai quyết:** TL.

### MD-182 · 🟠 · Số đo bỏ trống đúng phần an toàn dữ liệu: lưu lỗi không để lại dấu nào

- **Tài liệu muốn:** bộ đo tối thiểu trả lời câu «Dữ liệu có được xử lý và giữ an toàn?» bằng DL-03, DL-04, DL-09 (05 `:46`, `:47`); DL-03 «Theo dõi lỗi, thử lại, thay đổi chưa ghi», mức P0 (05 `:104`).
- **Hiện đang:** app chỉ đo thời gian mở (HP-01) và Viết tiếp (SD-02). P-C05 `:50` để DL-03, DL-04 cho «đợt sau», và không phiếu hay đợt nào nhận. P-G26 thêm mã lỗi cho chỉ mục tìm, tức phần dựng lại được; lỗi lưu, sao lưu, phục hồi thì không ghi. P-E93 cho app tự thử lại khi lưu lỗi, nên lỗi thoáng qua sẽ hết mà không ai biết.
- **Tác giả gặp gì:** người thử beta thấy «Chưa lưu được» vài lần mỗi tối rồi tự hết. Họ báo «thỉnh thoảng lưu lỗi» kèm số phiên bản. Trong máy không còn mã lỗi, không giờ, không số lần, nên không ai tìm ra là do ổ đầy, phần mềm diệt virus hay lỗi của app; lần sau có thể mất chữ thật.
- **Đề xuất nhỏ nhất:** theo khuôn P-G26, ghi một dòng cho mỗi đợt lưu lỗi: mã lỗi, số lần thử, bao lâu thì hết. Sao lưu và phục hồi lỗi cũng một dòng. Không có chữ, tên hay đường dẫn.
- **Phiếu hoặc bảng phải đổi:** thêm vào P-G26 (đang `san_sang`) hoặc phiếu nhỏ sau nó, trước P-C30.
- **Ai quyết:** TL.

### MD-183 · 🟠 · Gỡ cài xong truyện vẫn nằm trên máy, mà bộ gỡ không nói

- **Tài liệu muốn:** «Quyền giữ, xóa, gửi hoặc công khai các bản này vẫn thuộc tác giả» (LD `01:107`).
- **Hiện đang:** giữ lại truyện khi gỡ là đúng và đã chốt (P-C29, bất biến 2). Nhưng trang xác nhận gỡ là trang chuẩn, không có câu thêm nào (`installer.nsi:477`–`:479`), và tệp chữ `Vietnamese.nsh` không có câu về dữ liệu còn lại. P-C29 `:53` giao việc này cho «tài liệu cài», nhưng P-W05, P-W10 không nhắc. Thư mục đó nằm trong vùng ẩn của Windows, và gỡ xong thì không còn Trợ giúp để đọc.
- **Tác giả gặp gì:** trả máy công ty hoặc bán máy cũ. Gỡ Lilikan, xóa thư mục kho ở Documents, tin là đã sạch. Người dùng sau cài lại Lilikan trên cùng tài khoản thì mở ra đủ mọi Truyện. Chiều ngược lại, người lỡ gỡ thì tưởng đã mất hết.
- **Đề xuất nhỏ nhất:** một câu ở trang xác nhận gỡ: «Truyện của bạn vẫn ở lại máy này, trong thư mục …. Cài lại Lilikan là mở được. Muốn xóa hẳn thì tự xóa thư mục đó.» Lặp lại câu này ở trang hướng dẫn cài.
- **Phiếu hoặc bảng phải đổi:** phiếu nhỏ cho bộ cài, hoặc ghép vào P-F70 Phần 3 (đang chạm phần của bộ cài); P-W10.
- **Ai quyết:** TL.

### MD-184 · 🟡 · «Nhật ký» vừa là giờ viết của tác giả, vừa là tệp lỗi của app

- **Tài liệu muốn:** nhật ký cá nhân và chẩn đoán là hai loại dữ liệu riêng (10 `:65`; 17 `:414`).
- **Hiện đang:** Cài đặt có «Đưa nhật ký vào bản sao lưu kho» và «Nhật ký cá nhân» (`vi.json:824`, `:825`), nghĩa là giờ viết. Màn sự cố có «Mở thư mục nhật ký» (`vi.json:615`), nghĩa là tệp lỗi. P-F28 ca 4 đổi đích của nút mà giữ tên.
- **Tác giả gặp gì:** app vừa sập, thấy «Mở thư mục nhật ký», ngại gửi cho người hỗ trợ vì nghĩ trong đó có giờ giấc viết của mình; hoặc mở ra tìm nhật ký viết mà không thấy.
- **Đề xuất nhỏ nhất:** đổi nhãn thành «Mở thư mục báo lỗi».
- **Phiếu hoặc bảng phải đổi:** P-F28 ca 4 (đang `san_sang`).
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Có chặn việc WebView2 gửi báo cáo sập tới Microsoft không?** Nay để mặc định, tức theo lựa chọn chẩn đoán của Windows trên máy tác giả. *Đề xuất:* có, chặn trước bản beta. Nếu làm khó thì trang «Dữ liệu của bạn» phải nói thẳng, không viết «không gửi gì đi».

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: tắt ghi giờ viết (MD-113, P-F51); nơi giữ truyện (MD-01, P-E75); câu «gửi gói chẩn đoán» và nút mở cả thư mục dữ liệu (P-F28); tạo gói chẩn đoán có xem trước (Kế hoạch đợt 6); trang Thư viện chức năng và số lần dùng (MD-175, câu 19). Không nhận thư mục OneDrive, Dropbox là chốt 11/12 (MHT-09).

Cập nhật ở sổ: MD-172 đến MD-178 ghi `TL nhận` theo bình luận của TL ở PR #1200 (30/12, 16:38). P-E67 nay nằm trong P-F70.
