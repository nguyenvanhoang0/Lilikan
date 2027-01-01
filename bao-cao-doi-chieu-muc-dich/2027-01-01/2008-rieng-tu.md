# Đối chiếu mục đích · Chạy ngoại tuyến, dữ liệu ở máy, số đo và chẩn đoán · 2027-01-01 20:08

- **Tạo lúc** 2027-01-01 20:08 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có. Lượt soát thứ ba của việc này; lượt trước là [31/12 18:11](../2026-12-31/1811-rieng-tu.md).
- **Main** 6fcb7f280631104e4bfd7c3fe42189606e97f4a4 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Nặng nhất: app sập hay treo rồi bấm «Sao chép báo lỗi» (#1706) thì app đáp «Máy chưa ghi lỗi nào gần đây», trong khi đó là lối báo lỗi duy nhất của bản beta. 0 🔴, 2 🟠, 0 🟡, không có câu hỏi mới. Cả hai nằm ở PR chưa gộp, sửa được trước khi gộp.

**Cách kiểm.** Chạy `main`, nhánh #1706 (`62d06961a`) và nhánh #1714 (`dba283e56`), Chromium 1440x900, bộ lệnh mẫu, ghi mọi yêu cầu mạng của trang. Đọc mã của `n6_framework/diagnostics`, `window_recovery`, `n1_vault/backup`; đọc phiếu P-F51, P-F70, P-F88, P-G41, P-G60, P-G65, P-C30 và chữ của #1698.

**Chưa kiểm:** bản cài trên Windows, gồm ca mạng của P-C30 và một lần sập, treo thật của WebView2. MD-379 đọc từ mã và thử nút với bộ lệnh mẫu, chưa làm sập app thật. Lưu, tìm kiếm và sao lưu lúc mất mạng đi qua lõi, bộ lệnh mẫu không thay được.

**Kiểu tác giả đã đi thử:** người viết theo mạch, mở app là viết; người dựng thế giới trước khi viết.

| Đường đi | Bản | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|---|
| Kho rỗng → «Tạo nháp» → ngắt mạng → gõ | `main` | 1 lần bấm, chữ vào | Không |
| Kho rỗng → «Tạo hồ sơ» → ngắt mạng → «Liora», Enter | `main` | Tạo được hồ sơ | Không |
| Mở thêm chín trang | `main` | Trang không gửi yêu cầu nào ra ngoài máy | Không |
| Trợ giúp → «Sao chép báo lỗi», máy chưa có lần lưu lỗi | #1706 | Chép được số phiên bản và một câu | Có (MD-379) |
| Cài đặt › Dữ liệu › Hoạt động trên máy này → tắt ghi → sang Kho và sao lưu | #1714 | Tắt được bằng 1 lần bấm; «Đưa nhật ký vào bản sao lưu kho» đang bật | Có (MD-380) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «05», «10», «12», «13», «16» là tệp cùng số ở `docs/hien-hanh/`; «17» là Thiết kế hợp nhất mô-đun lưu trữ và sao lưu.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả ở nơi không có mạng cần viết, lưu, tìm được để không phụ thuộc đường truyền | 12 `:8`, `:41`; LD `06:11` | **Đạt**, phần đã kiểm | Ba hàng đầu ở bảng trên |
| 2 | Tác giả giữ bản nháp riêng cần tự quyết điều gì được gửi đi | LD `01:107`, `01:141`; 13 `:163` | **Đạt trong mã**, chưa đo trên bản cài | P-G42; ca mạng: **Chưa tới**, P-C30. Gói một Truyện mang gì: #1698 đã có câu nói rõ |
| 3 | Tác giả không muốn bị theo dõi cần biết app ghi gì, rồi tạm dừng, xóa, xuất được | 05 `:181`; 17 `:417`; 16 `:193` | **Đạt một phần** | Trợ giúp đã nói (P-F70). Tắt: #1714. Xóa: P-G60. Xuất: Kế hoạch đợt 6 |
| 4 | Tác giả cần chắc số đo không chứa chữ, tên, đường dẫn | 05 `:185`; 17 `:392` | **Đạt** | Báo lỗi ở #1706 chỉ có phiên bản, giờ, độ dài, mã lỗi |
| 5 | Người thử gặp lỗi cần gửi được thông tin đã xem trước, đủ để tìm ra nguyên nhân | 05 `:182`; 13 `:92`; 16 `:191` | **Đạt một phần** | Lưu, sao lưu, phục hồi lỗi: #1706. Sập, treo: MD-379 |
| 6 | Tác giả có nhật ký viết cần biết nhật ký đi theo đâu, và tắt được | 10 `:65`; 16 `:193` | **Sai** ở câu báo | Công tắc có và chạy đúng; câu ở #1714 nói ngược: MD-380 |
| 7 | Tác giả đổi hay trả máy cần biết truyện còn nằm ở đâu để tự giữ hoặc tự xóa | LD `01:107` | **Đạt**, trừ trang web | Trợ giúp và trang gỡ cài đã nói. Trang web: MD-291 |

## Phát hiện

### MD-379 · 🟠 · App sập hay treo xong, «Sao chép báo lỗi» đáp «Máy chưa ghi lỗi nào gần đây» (PR #1706)

- **Tài liệu muốn:** phần chẩn đoán có «trạng thái kết thúc và mã lỗi đã làm sạch» và gói chia sẻ có xem trước (05 `:182`). HP-10 đếm phiên «không có crash hoặc treo phải đóng» (05 `:129`).
- **Hiện đang:**
  - Nút chỉ đọc bốn loại: lưu lỗi rồi hết, lưu lỗi chưa hết, sao lưu lỗi, phục hồi lỗi (`diagnostics/storage.rs:67` trên nhánh PR, hằng `KINDS`).
  - Cùng tệp đó đã có dấu của sự cố giao diện mà nút bỏ qua: loại `ui_recovery` (giao diện không dựng được, treo nên tự mở lại) và kết cục `crash`, `forced_close` của từng lần chạy ở `diag_runs`.
  - Không có dòng nào thuộc bốn loại kia thì màn đáp «Đã sao chép số phiên bản. Máy chưa ghi lỗi nào gần đây.» (`settings-general/vi.json:158`). Câu này sai khi máy có ghi lần sập hay treo. Chữ được chép thì đúng hơn: «Chưa có lần lưu, sao lưu hay phục hồi nào lỗi trong 14 ngày qua.»
  - Hai lần sập đầu trong một lần chạy, app tự mở lại giao diện và không ghi dòng nào (`window_recovery.rs:289`). Chỉ treo và lần sập thứ ba mới để lại dấu.
- **Tác giả gặp gì:** người thử beta đang viết thì màn trắng rồi tự mở lại, mất câu cuối. Vào Trợ giúp, bấm «Sao chép báo lỗi» đúng như được dặn; app nói máy chưa ghi lỗi nào. Người thử nghĩ mình nhớ nhầm nên thôi không báo, hoặc gửi một lá thư nói máy không có lỗi. P-C30 `:37` chọn nút này làm cách báo lỗi của bản beta, nên loại sự cố nặng nhất lại dễ bị bỏ sót nhất.
- **Đề xuất nhỏ nhất:**
  1. Đọc thêm `ui_recovery` và các lần chạy kết thúc bằng `crash`, `forced_close`, viết thành dòng như các lỗi khác: «30/12 21:40 · giao diện không phản hồi, đã mở lại».
  2. Mỗi lần app tự mở lại vì sập cũng ghi một dòng `ui_recovery`, như đường treo đang làm (`state.rs:455`).
  3. Chưa kịp làm hai việc trên thì đổi ngay câu ở màn cho khớp chữ được chép: «Đã sao chép số phiên bản. Chưa có lần lưu, sao lưu hay phục hồi nào lỗi gần đây.»
- **Phiếu hoặc bảng phải đổi:** P-F88 hàng 20, ở #1706. PR đang chờ duyệt vòng cuối thì việc 3 làm ngay, việc 1 và 2 sang một hàng của P-F94; cần có trước P-C30.
- **Ai quyết:** TL.

### MD-380 · 🟠 · Màn tắt ghi nói nhật ký không rời máy «trừ khi bạn bật» đưa vào bản sao lưu, mà mục đó bật sẵn (PR #1714)

- **Tài liệu muốn:** nhật ký «vào bản sao lưu kho thành tệp riêng […], mặc định bật, tắt được» (10 `:65`; bảng F9 `:48`). Chính sách riêng tư phải «khớp hành vi» (13 `:163`).
- **Hiện đang:**
  - Câu dưới công tắc: «Nhật ký không rời máy này, trừ khi bạn bật «Đưa nhật ký vào bản sao lưu kho».» (`i18n/vi.json:1048` trên nhánh PR).
  - Mục đó mặc định bật (`danh_muc_ma.toml:326`, `mac_dinh = true`). Lõi đưa nhật ký vào mọi gói Toàn Thư viện khi nó bật (`n1_vault/backup/support.rs:264`). Mở màn ở nhánh PR: công tắc đang bật, và vẫn bật sau khi tắt ghi.
  - Câu này theo đúng Hợp đồng của phiếu (P-F51 `:120`, «trừ khi tác giả bật đưa vào bản sao lưu»), nên phiếu cũng cần sửa.
- **Tác giả gặp gì:** tác giả viết lén vào giờ làm, không muốn ai biết giờ viết của mình. Đọc câu này, không nhớ mình từng bật gì nên yên tâm, rồi chép thư mục sao lưu ra USB đưa người khác giữ hộ. Trong đó có tệp nhật ký: từng phiên, ngày giờ, số tiếng. Từ P-G65 (#1679), phục hồi kho đó ở máy khác là Hành trình viết hiện lại đủ.
- **Đề xuất nhỏ nhất:** đổi câu thành «Nhật ký nằm trên máy này và đi theo bản sao lưu Toàn Thư viện. Không muốn vậy thì tắt «Đưa nhật ký vào bản sao lưu kho» ở Kho và sao lưu.» Phần sau về tệp báo lỗi giữ nguyên. Trợ giúp › «Dữ liệu của bạn» thêm cùng ý vào câu nói về giờ viết. Không đổi mặc định.
- **Phiếu hoặc bảng phải đổi:** P-F51 `:120` và #1714, trước khi gộp. P-W05 lấy lại đúng câu đã sửa.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

Không có câu mới.

## Mục cũ của việc này

| Mã | Nay | Ghi chú |
|---|---|---|
| MD-179 | đã sửa phần chặn, còn chờ đo | Ca mạng trên bản cài vẫn ở P-C30 |
| MD-180 | Trợ giúp: đã sửa; công tắc: còn chờ | P-F70 đã vào `main`. #1714 có công tắc và câu về tệp báo lỗi; xem MD-380. Tắt, xóa tệp báo lỗi: Kế hoạch đợt 6 |
| MD-181 | còn chờ gộp | #1698 đã có câu «Gói có mọi thứ của Truyện: bản cũ, ý tưởng, hồ sơ và mục đã cất. Gửi cho người đọc thì dùng Xuất Markdown.» |
| MD-182, MD-184 | đã sửa | Không thấy lại |
| MD-183 | đã sửa 01/01: P-F70 | Trang gỡ cài có câu và đường dẫn (`Vietnamese.nsh:20`); chưa xem trên Windows. Trang hướng dẫn cài trên web: P-W10 |
| MD-289 | còn chờ gộp | #1706 đã có nút và các dòng lỗi lưu, sao lưu, phục hồi; phần sập và treo là MD-379 |
| MD-290 | đã sửa | Câu về bản chụp bộ nhớ có trên `main` |
| MD-291 | còn | #1100 chưa có commit mới từ 29/12; TL đã ghi việc ở đó ngày 31/12 |

**Đã xem mà không ghi:** kho nằm trong OneDrive hay Dropbox bị từ chối làm nơi sao lưu (P-E78, MHT-09); nhật ký chưa về sau khi phục hồi (P-G65, #1679); bản kho cũ được cất khi thay kho hỏng vẫn giữ nhật ký cũ (P-G60 ca 9d).

Cập nhật ở sổ: MD-376, 377, 378 ghi `TL nhận: P-F94` hàng 28, 29, 30, theo phiếu đã gộp.
