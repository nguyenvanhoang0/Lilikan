# Đối chiếu mục đích · Chạy ngoại tuyến, dữ liệu ở máy, số đo và chẩn đoán · 2026-12-31 18:11

- **Tạo lúc** 2026-12-31 18:11 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ hai của việc này; lượt đầu là [30/12 17:10](../2026-12-30/1710-rieng-tu.md).
- **Main** 9f25533e18aaf4c01b846854226a730b29530190 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: lỗi lưu nay đã để lại dấu trên máy (P-G41), nhưng người thử không có lối nào tới dấu đó, trừ khi giao diện sập tới lần thứ ba. 0 🔴, 1 🟠, 2 🟡, không có câu hỏi mới. Sáu mục của lượt trước: hai đã sửa, một đã sửa phần chặn và còn chờ đo, ba còn chờ phiếu.

**Cách kiểm.** Chạy `main` và nhánh của PR #1588 (`5496e79de`, chưa gộp), Chromium 1440x900, bộ lệnh mẫu, ghi mọi yêu cầu mạng của trang. Đọc mã của P-G41, P-G42, P-F28, P-E78, và bản nháp trang web ở PR #1100 (`aaa4a0d57`).

**Chưa kiểm:** bản cài trên Windows: WebView2 có gửi gì thật không (ca mạng của P-C30), có để lại bản chụp lúc sập ở đâu và chứa gì, màn gỡ cài thật. Các ca chỉ chạy trên Windows của P-G42 không chạy lại ở đây. Chính trình duyệt thử có gọi ra dịch vụ của Google, một lần tới `redirector.gvt1.com`; không phải yêu cầu của trang, không lặp lại được và chưa rõ vì sao, nên ca mạng của P-C30 cần ghi cả kết nối của WebView2, không chỉ của trang. Tìm kiếm và sao lưu lúc mất mạng đi qua lõi, bộ lệnh mẫu không thay được.

**Kiểu tác giả đã đi thử:** người viết theo mạch, mở app là viết; người dựng thế giới trước khi viết.

| Đường đi | Bản | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|---|
| Kho rỗng → «Tạo nháp» → gõ → ngắt mạng → gõ tiếp | `main` | 1 lần bấm, chữ vẫn vào | Không |
| Dán đoạn có ảnh và liên kết từ một trang web | `main` | Giữ chữ và liên kết, bỏ ảnh, không tải gì; bấm thường vào liên kết không rời trang | Không |
| Kho rỗng → «Tạo hồ sơ» → ngắt mạng → đặt tên «Liora» | `main` | Tạo được hồ sơ | Không |
| Mở thêm mười trang | `main` | Trang không gửi yêu cầu nào ra ngoài máy | Không |
| Lỗi lưu lặp lại → Trợ giúp → «Báo lỗi» | #1588 | Chỉ sao chép được số phiên bản | Có (MD-289) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «05», «10», «12», «13», «16» là tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả ở nơi không có mạng cần viết, lưu, tìm được để không phụ thuộc đường truyền | 12 `:8`, `:41`; LD `06:11` | **Đạt**, phần đã kiểm | Lượt thử ở trên |
| 2 | Tác giả giữ bản nháp riêng cần tự quyết điều gì được gửi đi | LD `01:107`, `01:141`; 13 `:163` | **Đạt trong mã**, chưa đo trên bản cài | P-G42 Phần 2 đã gộp; ca mạng: **Chưa tới**, P-C30 |
| 3 | Tác giả không muốn bị theo dõi cần biết app ghi gì về mình, rồi tắt, xóa, xuất được | 17 `:379`, `:414`; 16 `:193` | **Chưa tới** | Nói rõ: P-F70. Tắt: P-F51. Xóa nhật ký: P-G60. Xuất nhật ký, tắt và xóa tệp báo lỗi: Kế hoạch đợt 6. Câu nói rõ còn thiếu một phần: MD-290 |
| 4 | Tác giả cần chắc số đo không chứa chữ, tên, đường dẫn | 05 `:185`; 17 `:389` | **Đạt** | Mỗi dòng chỉ có loại, mã lỗi, khoảng thời gian, giờ (`diagnostics/storage.rs`); P-G41 ca 8 |
| 5 | Người thử gặp lỗi cần gửi được thông tin đã xem trước, đủ để tìm ra nguyên nhân | 05 `:182`; 13 `:92`; 16 `:191` | **Đạt một phần** | Dấu đã có: P-G41. Lối gửi: MD-289 |
| 6 | Tác giả đổi hay trả máy cần biết truyện còn nằm ở đâu để tự giữ hoặc tự xóa | LD `01:107` | **Đạt một phần** | Cài đặt đã nói «Bản đang viết nằm trong dữ liệu của Lilikan trên máy này» (P-E75). Bộ gỡ cài: có câu ở #1588, chưa gộp. Trang web: MD-291 |

## Phát hiện

### MD-289 · 🟠 · Lỗi lưu đã để lại dấu, nhưng người thử không có lối nào tới dấu đó

- **Tài liệu muốn:** gói chia sẻ một lần, có bản xem trước (05 `:182`); «Gói hỗ trợ có bản xem trước, chỉ ghi phiên bản, mã tác vụ/lỗi, thời lượng…» (13 `:92`).
- **Hiện đang:**
  - P-G41 (đã đóng) ghi một dòng cho mỗi đợt lưu lỗi, sao lưu lỗi, phục hồi lỗi. Mục tiêu của phiếu là người thử báo «thỉnh thoảng chưa lưu được rồi tự hết» thì mở tệp ra tìm được nguyên nhân.
  - Lối duy nhất tới tệp là «Mở thư mục báo lỗi» ở màn sự cố (`IncidentWindow.svelte:81`), chỉ hiện khi giao diện sập quá hai lần trong một phiên (`tai_lai_giao_dien_toi_da`). Lỗi lưu thì không bao giờ tới màn đó.
  - Trợ giúp › «Báo lỗi» ở #1588 chỉ có nút «Sao chép phiên bản». Mở được thư mục thì trong đó cũng là tệp SQLite, tác giả không đọc được để xem trước.
  - Gói chẩn đoán ở đợt 6, sau bản beta. PK-13 ở PR #521 đã hỏi beta gửi lỗi bằng cách nào và đang chờ trả lời. Mục này thêm một điều: dấu nay đã có sẵn, chỉ thiếu lối lấy.
- **Tác giả gặp gì:** người thử beta thấy «Chưa lưu được» ba lần trong một tối rồi tự hết. Vào Trợ giúp › Báo lỗi, dán được «Lilikan 0.1.0» và kể lại bằng lời. Mã lỗi, giờ và độ dài của cả ba đợt nằm trong máy mà không ai biết để lấy. Mười bốn ngày sau thì tự xóa.
- **Đề xuất nhỏ nhất:** ở mục «Báo lỗi» thêm nút «Sao chép báo lỗi»: số phiên bản và các dòng lỗi trong 14 ngày, viết thành chữ, ví dụ «30/12 21:40 · chưa lưu được 40 giây rồi hết · db.disk_full». Tác giả dán ra là thấy đúng những gì sẽ gửi, nên cũng là bản xem trước. Gói có chọn từng phần vẫn để đợt 6.
- **Phiếu hoặc bảng phải đổi:** một phiếu nhỏ (một lệnh đọc, một nút) trước P-C30, sau khi #1588 gộp; ghi cách báo lỗi vào P-C30; đóng luôn PK-13.
- **Ai quyết:** TL.

### MD-290 · 🟡 · Trợ giúp nói phần ghi lỗi «không có chữ của truyện», còn bản chụp lúc sập thì có thể có (PR #1588)

- **Tài liệu muốn:** «chính sách riêng tư khớp hành vi» (13 `:163`).
- **Hiện đang:** «Dữ liệu của bạn» ghi: «Giờ mở app và lỗi cũng được ghi, tự xóa sau 14 ngày, không có chữ của truyện.» (`settings-general/vi.json`, `your_data.description` trên nhánh PR). Câu này đúng với tệp báo lỗi. Nhưng từ P-G42, bản chụp bộ nhớ lúc giao diện sập được giữ lại máy tới 14 ngày, và chính phiếu đó ghi bản chụp «có thể lẫn chữ của truyện» (P-G42 `:97`). Không câu nào trong app nhắc tới bản chụp. Việc dọn chỉ chạy lúc mở app (`windows/environment.rs:75`), nên thôi dùng app thì bản chụp ở lại. P-F51 `:104` sắp lặp lại cùng câu này dưới công tắc.
- **Tác giả gặp gì:** giao diện sập giữa một cảnh chưa muốn ai đọc. Đem máy đi sửa, tác giả tin Trợ giúp nên chỉ lo cất bản thảo, không biết còn một tệp có thể lẫn vài đoạn của cảnh đó. Đây là suy từ phiếu và mã, chưa mở bản chụp thật trên Windows.
- **Đề xuất nhỏ nhất:** thêm một câu: «Khi giao diện sập, máy giữ thêm một bản chụp bộ nhớ, có thể lẫn vài dòng đang viết; Lilikan xóa nó ở lần mở app sau 14 ngày.» Câu «không gửi đi» chờ P-C30 đo.
- **Phiếu hoặc bảng phải đổi:** P-F70 ca 6, ở #1588, vì PR đang sửa lại Trợ giúp; P-F51 dẫn tới mục này là đủ.
- **Ai quyết:** TL.

### MD-291 · 🟡 · Bản nháp trang web còn tả lần đầu mở app theo cách cũ, và chưa nói app ghi gì (PR #1100)

- **Tài liệu muốn:** bản mô tả quyền riêng tư khớp hành vi (13 `:163`, `:183`). Mục tiêu của P-W11: đọc một trang là biết «truyện nằm ở đâu, app có gửi gì đi không».
- **Hiện đang:** bản nháp viết ngày 29/12, chưa sửa lại.
  - «Khi cửa sổ chọn thư mục hiện ra, hãy chọn một thư mục trống» (`bat-dau-viet.md:12`), «Bạn chọn một thư mục trên máy làm kho» (`du-lieu-cua-ban.md:14`, `hoi-dap.md:16`). Từ P-E78 (gộp 31/12), app tự đặt kho ở Documents\Lilikan hoặc hồ sơ người dùng, không hỏi gì (`vault.rs:305`).
  - Trang «Dữ liệu của bạn» chưa nói app ghi giờ viết, giờ mở app và lỗi, cũng chưa nói gỡ app xong thì truyện còn ở lại máy.
- **Tác giả gặp gì:** đọc hướng dẫn rồi mở app, chờ một cửa sổ không bao giờ hiện, tưởng cài hỏng. Người khác tin là mình đã chọn chỗ để kho, tìm mãi không nhớ ra thư mục nào.
- **Đề xuất nhỏ nhất:** trong lượt sửa đang chờ của #1100, viết lại mục «Mở lần đầu» và hai câu về kho theo P-E78; lấy ba câu ở Trợ giúp › «Dữ liệu của bạn» sang trang web để hai nơi nói như nhau.
- **Phiếu hoặc bảng phải đổi:** P-W05, ở #1100.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới. PK-13 ở PR #521 (bản beta gửi lỗi bằng cách nào) vẫn chờ trả lời; MD-289 là một cách trả lời nhỏ, không phải dời gói chẩn đoán lên đợt 5.

## Mục cũ của việc này

| Mã | Nay | Ghi chú |
|---|---|---|
| MD-179 | đã sửa phần chặn, còn chờ đo | P-G42 Phần 2 đã gộp: mọi cửa sổ dùng môi trường không gửi bản chụp lúc sập. Ca mạng trên bản cài ở P-C30, phiếu đang chờ |
| MD-180 | còn trên `main` | #1588 đã có mục «Dữ liệu của bạn»; xem MD-290. Câu dưới công tắc: P-F51 `:104`. Tắt và xóa tệp báo lỗi: Kế hoạch đợt 6 |
| MD-181 | còn | P-A90 `:95` đã nhận đúng câu |
| MD-182 | đã sửa 31/12: P-G41 | Dấu đã ghi; lối lấy ra là MD-289 |
| MD-183 | còn trên `main` | #1588 đã thêm câu ở trang xác nhận gỡ, có đường dẫn (`installer.nsi:478`). Trang hướng dẫn cài trên web chờ P-W10 |
| MD-184 | đã sửa 31/12: P-F28 | Nút nay là «Mở thư mục báo lỗi», mở đúng thư mục con |

**Đã xem mà không ghi:** gạch chân chính tả luôn bật trên `main` (MD-140, P-E57 đổi mặc định thành tắt, #1605); phục hồi không đưa nhật ký về (P-G65); «Thống kê sử dụng» chưa làm nên không ghi gì.

Cập nhật ở sổ: MD-284 đến MD-286 ghi `TL nhận: P-F70` theo quyết định của TL ở PR #1588 (31/12, 17:37); MD-287 vào P-F62 hàng 3b, MD-288 vào P-F88 hàng 18, theo phiếu đã gộp.
