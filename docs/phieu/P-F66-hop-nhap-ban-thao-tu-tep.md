# P-F66 · Nhập bản thảo từ Word, Markdown, văn bản: chọn tệp, xem trước, chỉnh, chọn đích

- **Tạo lúc** 2026-12-30 14:30 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, Cài đặt, trang Truyện.
- **Bản sửa của** Không có. KHO-07; đặc tả 02/12 §6; thiết kế F8 mục 6; [đối chiếu mục đích 30/12 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md), MD-148. Chủ dự án chốt 30/12 14:09 theo đề xuất: bản đầu có, bản nhỏ nhất. TL sửa 30/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1430.md). TL sửa 31/12 theo câu hỏi của người làm P-G34 (#1461). TL sửa 31/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0330.md). TL sửa 31/12 theo [đối chiếu mục đích 31/12 13:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/1318-nhap-xuat.md), MD-270 đến MD-272. TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md). Chủ dự án chốt 31/12 16:06 (câu 43). TL sửa 31/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1630.md). TL sửa 1/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0930.md). MD-352 ở [đối chiếu mục đích 1/1 11:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1115-ban-dich.md). Ca 2c6 từ [đối chiếu mục đích 1/1 13:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1311-cai-dat.md) (MD-360). TL sửa 1/1 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2130.md). TL sửa 2/1 theo [đối chiếu mục đích 2/1 16:25](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1625-nhap-xuat.md), MD-443, 444, 445. TL sửa 2/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1730.md), mục 6, 7; câu hỏi ở [#2017](https://github.com/nguyenvanhoang0/Lilikan/pull/2017).

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-G67](P-G67-tach-chuong-hieu-nhieu-kieu-trinh-bay.md) đã gộp #1668) ([P-G69](P-G69-hop-cai-dat-cua-truyen.md) đã gộp #1816) ([P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md) đã gộp #1797); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**5 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F66`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/F8-Ca-du-lieu-con-lai.md` | dòng 90–113 | 90–113 | 218 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 184–196 | 184–196 | 283 |
| 3 | `app/src/lib/features/transfer/ExportMarkdownView.svelte` | dòng 1–120 | 1–120 | 581 |
| 4 | `app/src/lib/features/transfer/export-session.ts` | dòng 1–120 | 1–120 | 573 |
| 5 | `app/src/lib/features/transfer/JobCard.svelte` | dòng 1–80 | 1–80 | 284 |

## Mục tiêu

Mở Lilikan lần đầu, Thư viện trống, bấm «Nhập bản thảo…», chọn tệp Word: thấy ngay 60 Chương với tên và dòng đầu, sửa một tên, bấm «Nhập 60 Chương», rồi đứng ở Chương cuối để viết tiếp. Nay phải tạo từng Chương rồi chép dán, khoảng 180 lần bấm.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | bốn bước của F8 gọn còn **hai màn**: chọn tệp là hộp của hệ điều hành; màn xem trước có luôn cách tách và đích |
| 2 | Đổi cách tách (dropdown, mỗi mục ghi số Chương sẽ ra) | danh sách đổi ngay, không chọn lại tệp; tên đã sửa mà Chương còn thì giữ |
| 2b | Không cách nào ra đúng («Phần thứ nhất», `1.`) | mục «Dòng bắt đầu bằng…» có một ô chữ; gõ là danh sách đổi ngay. Nhiều tệp thì danh sách cách tách có thêm «Mỗi tệp một Chương» |
| 2c | Tệp có Chương 41 đến 60, vào Truyện mới; số trùng hay nhảy | một câu «Trong tệp là Chương 41–60, vào Lilikan thành Chương 1–20», nêu chỗ trùng, chỗ nhảy |
| 2c2 | Như 2c mà nối cuối Truyện đang có 40 Chương; chèn vào Quyển 1 của Truyện hai Quyển | số ra đúng 41–60 thì không có câu nào; chèn giữa thì câu tính theo đích, nêu các Chương sau đổi số. Đổi đích, bỏ hay gộp Chương thì tính lại |
| 2c3 | Hai Quyển đều đánh từ Chương 1 | câu nêu theo từng Quyển: «Quyển 2: Chương 1–30 thành Chương 31–60» |
| 2c4 | Tệp bắt đầu từ Chương 41, đích là Truyện mới ([P-G69](P-G69-hop-cai-dat-cua-truyen.md) đã gộp) | ô «Số của Chương đầu tiên» điền sẵn 41, sửa được; để 41 thì không còn câu báo ở ca 2c |
| 2c5 | Tệp có «Chương 1-2» là một Chương | xem trước nói rõ: «Chương 1-2 trong tệp là một Chương, nên các Chương sau nhỏ đi một số.» |
| 2c6 | 40 Chương từ Word toàn ngoặc kép **thẳng**, vào Truyện mới; nối vào Truyện đang có kiểu khác | ô «Kiểu ngoặc kép» điền sẵn «Thẳng», sửa được, ghi cùng lượt nhập; nối vào Truyện đang có thì không đổi thiết lập, chỉ một câu báo tệp khác kiểu |
| 2d | Hai tệp, mỗi tệp một Quyển nhiều Chương | hiện hai Quyển, tên theo tệp, sửa được |
| 3 | Hàng Chương: bấm tên để sửa; ⋯ có «Gộp vào Chương trước», «Bỏ»; bấm đúp hay Enter mở đoạn đầu | làm được cả bằng phím; hàng đã bỏ mờ đi, có «Lấy lại» |
| 3c | Tệp 60 Chương, chỉ muốn thử 5 Chương đầu | danh sách nhận Shift, Ctrl để chọn nhiều hàng, rồi «Chỉ nhập 5 Chương này» hoặc «Bỏ 5 Chương»; làm được cả bằng phím |
| 3b | Chọn 12 tệp, có «Mở đầu.txt», «Vĩ thanh.txt» không số | «Mở đầu», «Lời mở đầu», «Tiền truyện» đứng đầu, «Kết», «Vĩ thanh» đứng cuối, tệp không số khác đứng sau tệp có số như nay. Khi các tệp khác có số thì những tệp đó mang dấu **không số**, tên Chương lấy theo tên tệp nếu trong tệp không có, và Chương 1 vẫn là Chương 1. Một danh sách tên dùng chung cho chỗ xếp và chỗ đặt dấu (`label.rs`); chỉ khớp cả tên, «Kết bạn.txt» không bị đưa xuống cuối. ⋯ của hàng có «Lên một chỗ», «Xuống một chỗ» (TL 1/1, câu hỏi ở #1797) |
| 3d | Nhập lại thư mục Markdown do Lilikan xuất: có `KS-Mở đầu.md`, `KS-Vĩ thanh.md`, `LT-….md` | tệp `KS-` **chọn sẵn**, mang dấu không số, xếp theo tên sau khi bỏ dấu: «Mở đầu» đứng đầu, «Vĩ thanh» đứng cuối. Chỉ `LT-` bỏ chọn sẵn. Được đổi kỳ vọng P-G34 ca 9, P-G35 ca 7d |
| 3e | Thư mục xuất có `KS-Khúc giữa.md`: tên tệp không ghi vị trí | đứng sau các Chương có số, kèm một câu «1 Chương không số đặt ở cuối vì tên tệp không ghi vị trí: Khúc giữa»; «Lên một chỗ» như ca 3b |
| 4 | Đích: «Truyện mới» (chọn sẵn khi Thư viện trống), hoặc Truyện có sẵn với «Quyển mới», «Cuối Truyện», một Quyển | mở từ ⋯ của Truyện thì chọn sẵn Truyện đó: «Cuối Truyện» khi Truyện chưa chia Quyển, «Quyển mới» khi đã chia |
| 4b | Nhập 5 trong 12 Chương, tuần sau nhập lại cả tệp | một dòng trên danh sách «5 Chương có thể đã có trong Truyện», kèm «Bỏ 5 Chương này»; **không** tự bỏ (P-G35 ca 6). Chương không đặt tên có dấu khi trùng số **và** trùng dòng đầu của bài với một Chương cũ chưa đặt tên; chỉ trùng số thì không |
| 4c | Truyện có Quyển 1 gồm Chương 1–30 không tên, nhập Quyển 2 cũng đánh từ Chương 1 đến 30 | không dấu nào, không có nút «Bỏ 30 Chương này» |
| 4d | Truyện chưa chia Quyển, tệp có Quyển | chọn sẵn «Quyển mới theo tệp», để không mất cấp Quyển của tệp |
| 5 | «Không giữ được»: 12 ảnh, 3 bình luận… | một dòng gọn, mở ra thì đủ; không có gì thì không hiện |
| 5b | Tệp có dòng trống giữa các đoạn | ô «Bỏ dòng trống giữa các đoạn» theo ca 5c của [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md); đổi ô thì đoạn mở đầu xem trước đổi theo. Hiện khi `has_blank_paragraphs`, chọn sẵn theo `suggest_drop_blank` |
| 6 | Bảng mã cũ, `.doc`, có mật khẩu, tệp hỏng | câu của lõi kèm cách làm tiếp; nút «Chọn tệp khác…» |
| 6c | Chọn 12 tệp, một tệp hỏng | câu lỗi nêu tên tệp đó. Lõi trả vị trí của tệp trong `fields`, màn tự lấy tên từ danh sách đã chọn; không đưa tên tệp vào `detail` |
| 6b | Đích là Truyện có sẵn | dưới ô đích có câu «Tệp thành Chương mới. Chưa nhập được bản dịch vào Chương đang có.», và câu «Bản đã biên tập của Chương đang có: mở Chương, tạo phiên bản rồi dán vào.»; chữ đổi khi câu 56 được làm |
| 7 | Đang nhập | thẻ việc như xuất; Hủy được; rời màn rồi quay lại còn thấy |
| 8 | Nhập xong | tới Truyện, thông báo «Đã nhập 60 Chương» kèm «Mở Chương cuối» và «Bỏ lượt nhập này» |
| 8b | Đích là «Truyện mới» | có ô tên Truyện, điền sẵn tên tệp, và ô ngôn ngữ, chọn sẵn theo mặc định Thư viện; đích khác thì ẩn hai ô |
| 8c | Tệp có Quyển | đích «Quyển mới» đổi thành «Quyển mới theo tệp»; chọn một Quyển đang có thì ghi «bỏ cấp Quyển của tệp» |
| 8d | «Phần đầu» | hàng riêng ở đầu, ghi «vào Bản thảo», đổi được thành Chương |
| 8e | «Mở đầu», «Vĩ thanh» | hàng ghi «không số», đổi được thành Chương thường |
| 9 | Tệp đổi sau khi xem trước | báo và xem lại, chỉnh sửa còn áp được thì giữ |
| 10 | 3.000 Chương | danh sách cuộn mượt, chỉ vẽ hàng đang thấy |
| 11 | Kho chỉ đọc | lối vào mờ kèm lý do |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/file_import/preview.rs` và bộ thử (ca 4b); `app/src/lib/features/transfer/`, lối vào ở `app/src/lib/features/library/` (Thư viện trống, nút Tạo, ⋯ của Truyện), `app/src/lib/features/settings-general/` (Cài đặt › Dữ liệu), `app/src/lib/features/command-palette/` (một lệnh), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; chỗ xếp tệp ở `crates/lilikan-core/src/foundation/n1_vault/manuscript/` và bộ thử (ca 3b). Không lệnh mới.

## Hợp đồng

- Tên lệnh ở mọi nơi là «Nhập bản thảo…», khác «Nhập gói…» (gói của Lilikan).
- Chưa chỉnh gì thì đi hết bằng ba lần bấm, như F8 ghi.
- Dùng lại phần chạy việc nền của màn Xuất.
- Ghi Chỗ lệch: F8 vẽ bốn bước, nay hai màn; F8 chưa nêu `.txt`, còn hứa giữ ảnh, danh sách, chú thích và hỏi «thay nội dung» khi trùng tên; B4, A21 gọi lệnh là «Nhập tệp…». Ba phiếu nhập tệp thắng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** kéo thả tệp vào cửa sổ; thay nội dung Chương đang có.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 đi được chỉ bằng bàn phím.
- [ ] **Người kiểm:** nhập một bản thảo Word thật của mình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nhập ảnh; xuất Word.

## Bàn giao

Đã đọc 5/5. Đọc thêm `n2_library/file_import/`, `n1_vault/manuscript/{split,label,numbers,suggest}.rs` (ca 3b, 3d, 4b sửa ở đó), `import-session.ts` (cách giữ việc nền). Bảng ca → bộ thử ở thân PR. Làm theo Quyết định TL 2/1 16:40 và 18:52.

**Điểm nối**

- Màn `import-manuscript`, tham số `story`. Vào màn là mở ngay hộp chọn tệp; hủy hộp thì về nơi cũ. Phần chỉnh và việc nền ở `ManuscriptSession`: rời màn khi đã chỉnh thì lần sau còn nguyên.
- `manuscript.ts` là luật của hàng, số Chương, phần giữ lại khi đọc lại tệp; hàm thuần.
- Cầu mẫu `sample-manuscript.ts` so với kho thật bằng `app/tests/fixtures/p-f66/file-import.json` (8 tệp mẫu).

**Sửa theo Quyết định TL 2/1 18:52**

- Ca 4b, 4c: so dòng đầu của bài đang viết với dòng đầu sẽ nhập, cùng một phép cắt (`first_written_line`, 80 ký tự). Chương trống không có dòng đầu nên không có dấu.
- Ca 3e: lõi đánh dấu `unplaced`; câu chỉ kể Chương còn đứng cuối, nên «Lên một chỗ», bỏ hay đổi thành Chương thường thì Chương đó ra khỏi câu.
- Ca 4d: `placeOf` nhìn thêm Quyển của tệp; đổi cách tách mà hết Quyển thì về «Cuối Truyện».
- Ca 6c: lỗi có `fields` là `files:<vị trí>`, ở cả lượt xem trước lẫn lượt nhập. Ở lượt chọn đầu, giao diện chưa biết tác giả đã chọn tệp nào, nên `vault_file_import_preview` có thêm câu trả lời `refused { paths, error }`, chỉ khi tệp đến từ hộp chọn.

**Ngoài Phạm vi sửa**

- `n2_library/file_import/{mod,plan}.rs`, `lenh_nen_v0.toml`: `vault_file_import` nhận thêm `order` (ca 3b, «Lên một chỗ») và `volume_titles` (ca 2d); trống là như cũ. Trước đó yêu cầu không nói được hai điều này.
- `src-tauri/src/import_export.rs`, `loi.toml`: ca 6c như trên; không mã lỗi mới.
- `App.svelte`, `SettingsPage.svelte`: lối vào. `Toast`: nhãn riêng cho nút hoàn tác, để ghi «Bỏ lượt nhập này».

**Chỗ lệch bản sao**

- F8 vẽ bốn bước, nay hai màn; F8 chưa nêu `.txt`, còn hứa giữ ảnh, danh sách, chú thích và hỏi «thay nội dung» khi trùng tên. B4, A21 gọi là «Nhập tệp…».
- F8 có cột «Loại», «Ghi chú»: gộp vào cột đầu («không số», «vào Bản thảo») và dấu cuối hàng.
- App không có nút «Tạo» chung: lối vào ở ⋯ của Thư viện, và là một nút ở màn Thư viện trống.

**Chọn cách hẹp nhất**

- `KS-Vĩ thanh` đứng cuối nhóm Chương thường, trước ngoại truyện `NT-`, như tệp «Vĩ thanh» thường.
- Nhãn số ở đầu tên Chương không kể vào «Không giữ được», vì app tự ghi số và câu số Chương đã nói chỗ khác.

**Câu hỏi cho TL:** không còn.

**Còn chờ:** Người kiểm nhập tệp Word thật trên Windows; nợ hình ở `docs/phat-trien/no-hinh/P-F66.md`.

**Tiêu hao:** hai phiên; phần trăm hạn mức không đo được.
