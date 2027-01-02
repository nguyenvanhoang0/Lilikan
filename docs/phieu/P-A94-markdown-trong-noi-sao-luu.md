# P-A94 · Nơi sao lưu tự nói được: tệp «Đọc trước» và bản Markdown của mỗi Truyện

- **Tạo lúc** 2026-12-29 20:10 (UTC+07:00)
- **Ảnh hưởng đến** nơi sao lưu.
- **Bản sửa của** Không có. Gộp P-E96 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án chốt 29/12 19:55, câu 2 của [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md). Lilikan-10:62 và 17 §7.2 ghi `readable/` là «có thể». TL sửa 31/12 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0530.md). TL sửa 1/1 theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2230.md). TL sửa 1/1 theo mô phỏng [#1749](https://github.com/nguyenvanhoang0/Lilikan/pull/1749). TL sửa 31/12 theo mô phỏng [#1755](https://github.com/nguyenvanhoang0/Lilikan/pull/1755). TL sửa 1/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1530.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1755 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) đã gộp #1412) ([P-G29](P-G29-tep-xuat-mang-so-chuong.md) đã gộp #1523); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 3.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A94`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/export/files.rs` | dòng 30–205 | 30–205 | 577 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 1–110 | 1–110 | 418 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/export/mod.rs` | dòng 57–240 | 57–240 | 693 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/backup/runner.rs` | dòng 92–257 | 92–257 | 522 |
| 5 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 600–620 | 600–620 | 413 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 65–186 | 65–186 | 522 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 799–836 | 799–836 | 100 |
| 8 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 605–620 | 605–620 | 408 |

## Mục tiêu

Máy hỏng, tối nay phải nộp Chương 12. Tác giả mở thư mục sao lưu ở máy mượn, vào `Mùa gió chướng › Quyển 2 › 012-Cầu Bến Gió.md`, chép chữ ra nộp. Không cần cài Lilikan.

## Bất biến

1. Chỉ có **một** bộ Markdown cho mỗi Truyện: của thế hệ mới nhất. Không nhân theo số thế hệ.
2. **Không phải nguồn phục hồi:** app không đọc lại nội dung các tệp này để phục hồi (chỉ đọc tệp kê); hỏng, mất hay bị sửa không ảnh hưởng gói và phục hồi.
3. Ghi lỗi thì bản sao lưu vẫn thành công. Tác giả hay app **hủy** lượt sao lưu thì vẫn là hủy.
4. Không đè, không xóa tệp tác giả tự đặt vào hoặc đã sửa tay trong thư mục này.
5. Nội dung đúng mốc đã chụp trong gói, không lẫn chữ gõ sau.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Sao lưu Truyện hai Quyển, Chương ngoài Quyển, bản thảo | cây thư mục theo Truyện, Quyển; tệp theo số và tên Chương; bản thảo ở thư mục riêng |
| 2 | Sửa một Chương rồi sao lưu lại | chỉ tệp đó đổi |
| 3 | Đổi tên, dời, lưu trữ Chương; đổi tên Truyện | bộ mới đúng tên và chỗ, không để lại tệp cũ do Lilikan ghi |
| 4 | Tên có ký tự Windows cấm, trùng nhau, rất dài; Truyện, Quyển chưa đặt tên | tệp theo luật của Xuất Markdown. Thư mục Quyển là `01-<tên>` theo thứ tự trong Truyện, chưa tên thì `01-Quyển 1`; Chương ngoài Quyển nằm thẳng ở thư mục Truyện; hai Truyện trùng tên thì thêm « (2)». Tên thư mục cắt ở 40 ký tự để tên Chương luôn còn chỗ trong trần 240 |
| 5 | Tác giả sửa một tệp `.md` trong đó | giữ tệp ấy, bản của Lilikan ghi tên khác |
| 6 | Bị ngắt giữa chừng, đóng app | lần sau làm lại, không tệp dở |
| 6b | Lượt sao lưu sau đó thấy nội dung không đổi nên không công bố thế hệ mới | vẫn dựng lại bộ Markdown từ gói hiện hành |
| 6c | Truyện đã có bản sao lưu từ trước khi có phiếu này | lượt sao lưu kế dựng bộ Markdown dù Truyện không đổi |
| 7 | Bản thảo độc lập | một tệp ở thư mục «Bản thảo độc lập» |
| 7b | Bản thảo độc lập được đưa vào Truyện; Truyện bị xóa; Truyện vào Lưu trữ | xóa các tệp Lilikan đã ghi mà băm còn khớp; như vậy; giữ |
| 7c | Bản chính là v1, đang viết lại ở v2, v2 sửa sau và khác v1 | có thêm `012-Cầu Bến Gió (đang viết v2).md` cạnh tệp của v1; «Đọc trước» có một dòng giải thích |
| 7d | Đổi v2 thành bản chính rồi sao lưu | tệp chính theo v2, tệp «đang viết» bị xóa nếu băm còn khớp |
| 7e | Đổi chỗ kho sang thư mục tên khác ([P-A93](P-A93-chuyen-thu-muc-kho.md)) rồi sao lưu | bộ Markdown và «Đọc trước» của đúng kho này đổi sang tên mới, không để lại bộ thứ hai; tệp tác giả đã sửa thì giữ |
| 7f | Chương 12 có bản dịch tiếng Anh; hai bản cùng tiếng Anh; bản dịch chưa có chữ | có thêm `012-Cầu Bến Gió (EN).md` cạnh bản gốc; bản thứ hai thêm « (2)»; bỏ. «Đọc trước» có một dòng giải thích. Phần xuất sẵn có chỉ lấy bản gốc nên phải thêm |
| 8 | Gói Toàn Thư viện | không ghi thêm bộ thứ hai; là lượt **dọn** các tệp của Truyện đã xóa, bản thảo đã đưa vào Truyện (ca 7b), vì gói của chính chúng không chạy nữa. Chưa tới lượt này thì tệp còn nằm lại |
| 9 | Thiếu chỗ, mất ổ | bỏ phần này, sao lưu vẫn thành công |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/`, `export/` (dùng lại phần đổi Markdown và đặt tên) và bộ thử; 17 §7.2, §7.3. Không lệnh mới, không đổi định dạng gói. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Nằm **ngoài** thư mục thế hệ, cạnh «Đọc trước» (Phần 2), ngay trong `backup\`: `Đọc bằng Markdown - <tên thư mục kho>`; hai kho trùng tên thì thêm bốn ký tự đầu của mã; không vào băm kiểm của gói.
- Kèm một tệp kê các tệp do Lilikan ghi và tổng kiểm của chúng: nhờ đó biết tệp nào được đổi hay xóa.
- Tệp kê là `.lilikan.json` nằm trong thư mục `Đọc bằng Markdown - …`, ghi cả tên và tổng kiểm của tệp «Đọc trước» (ca 7e).
- Tên thư mục kho cũng cắt ở 40 ký tự. Nơi lưu quá dài làm một Chương vượt trần đường dẫn thì bỏ riêng Chương đó, «Đọc trước» ghi một dòng; không làm hỏng lượt sao lưu.
- Hai kho trùng tên: tệp «Đọc trước» cũng thêm bốn ký tự đầu của mã. Chính tệp này không ghi được thì theo Bất biến 3.
- Ca 7c: «khác bản chính» so bằng khóa nội dung; «sửa sau cùng» theo thứ tự lượt lưu, không theo giờ máy.
- [P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) (#1679), [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) (#1698) đang sửa cùng `backup/`: bắt đầu sau khi hai PR đó gộp.
- Tệp kê ghi **mã kho**: tìm bộ của kho theo mã này, không theo tên thư mục (ca 7e).
- Tệp kê ghi thêm **ID thế hệ** mà bộ Markdown đang theo. Mỗi lượt sao lưu, kể cả lượt trả về sớm vì nội dung không đổi, so ID này với thế hệ hiện hành; khác hoặc thiếu thì dựng lại từ chính gói đó. Chạy trong lượt nền, hủy được.
- Phiên bản chính của mỗi Doc, thêm tối đa **một** phiên bản khác: bản được sửa sau cùng, chỉ khi khác bản chính (ca 7c). Ảnh không kèm.
- Đo trên kho 2 triệu từ: thời gian thêm và dung lượng thêm; quá 20% thời gian của lượt sao lưu thì nêu cách giảm ở Bàn giao.
- Ngoại truyện, Chương ở Lưu trữ đặt tên theo ca 4, 5, 7 của P-G29.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-07, MHT-10; 3.000 Chương.
- **Ngoài miền:** công tắc ở Cài đặt; Wiki, Timeline, ý tưởng; định dạng Word.

## Phần 2 · Thư mục sao lưu có tệp «Đọc trước» nói đây là gì và Truyện nào ở đâu (từ P-E96 cũ)

### Mục tiêu

Máy hỏng, tác giả mở thư mục sao lưu ở máy mượn: thấy «Đọc trước - Mùa gió chướng.txt» ghi đây là bản sao lưu của Lilikan, cách phục hồi, và «Mùa gió chướng · bản lúc 21:04 ngày 29/12 · thư mục story\\…». Nay chỉ thấy tên thư mục toàn mã.

### Bất biến

1. Tệp này chỉ để người đọc: app chỉ đọc lại tệp kê của phần trên, không đọc tệp này; hỏng hay mất không ảnh hưởng phục hồi.
2. Ghi tệp lỗi thì bản sao lưu vẫn tính là thành công.
3. Không đè hay xóa tệp trùng tên không phải do Lilikan ghi.
4. Không chứa chữ của bản thảo; tên Truyện thì có.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Sao lưu xong một Truyện, một bản thảo độc lập, cả Thư viện | mỗi mục một dòng: tên, giờ theo lịch máy, đường dẫn tương đối của thế hệ mới nhất |
| 2 | Đổi tên Truyện rồi sao lưu | tên mới |
| 3 | Tên có dấu, ký tự lạ, rất dài, bản thảo chưa đặt tên | đọc được bằng Notepad trên Windows |
| 4 | Hai kho dùng chung một nơi lưu | mỗi kho một tệp ngay trong `backup\`: `Đọc trước - Mùa gió chướng.txt`; trùng tên thì thêm bốn ký tự đầu của mã. Không đặt trong thư mục tên toàn mã, vì người mở sẽ không thấy |
| 5 | Tác giả có sẵn tệp trùng tên; ghi lỗi | giữ tệp của tác giả, ghi tên khác; sao lưu vẫn thành công |
| 6 | Hai lượt sao lưu xong gần nhau | tệp không bị ghi dở |

### Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; 17 §7.3 (một dòng). Không lệnh mới, không đổi định dạng gói.

### Hợp đồng

- UTF-8 có BOM, xuống dòng kiểu Windows, tiếng Việt; ghi qua tệp tạm rồi đổi tên.
- Nằm ngoài thư mục thế hệ, nên không vào băm kiểm của gói và không bị lượt dọn thế hệ xóa.

### Miền hỗ trợ

- Trong miền: MHT-07, MHT-10; 500 Truyện.
- **Ngoài miền:** ngôn ngữ khác.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; bộ thử sao lưu, phục hồi, dọn thế hệ và Xuất Markdown sẵn có đạt, không sửa kỳ vọng.
- [ ] **Người kiểm:** mở cây thư mục trên Windows và đọc vài Chương.
- [x] Phần 2: Mọi ca của Bảng ca; bộ thử sao lưu, phục hồi, dọn thế hệ sẵn có đạt.
- [ ] Phần 2: **Người kiểm:** mở bằng Notepad trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn hình.

## Bàn giao

**Trạng thái: chờ duyệt vòng 2.** Đã đọc 8/8, hai mô phỏng #1749, #1755. Đọc thêm phần còn lại của `backup/`, `export/`, `package/snapshot*`: phiếu sửa và đọc chính dữ liệu đó.

**Đã làm** (`n1_vault/backup/readable/`, gọi từ `runner.rs`)

- Sau mỗi lượt sao lưu, kể cả lượt dùng lại gói cũ, so gói hiện hành với tệp kê; khác thì dựng lại bộ Markdown từ chính gói đó. Lỗi bỏ qua, riêng hủy vẫn là hủy.
- Tệp kê ghi băm **trước** khi ghi tệp, nên bị ngắt ở đâu lượt sau cũng nhận ra tệp của mình.
- Số và tên Chương chạy bằng chính câu đánh số của N2 trên bản ghi của gói, khớp Xuất Markdown.
- «Đọc trước» viết lại khi có đổi, có cả dòng Toàn Thư viện của gói có từ trước.

**Đo** (Linux, bản phát hành, 2 triệu từ): 1.000 Chương thêm 0,5 s trên 9,6 s ở lượt đầu, 0,13 s khi sửa một Chương; 3.000 Chương thêm 1,4 s trên 30 s, rồi 0,25 s. Thêm 10 MB. Dưới mức 20%.

**Ngoài Phạm vi sửa:** hàm tìm đường dẫn ở `src-tauri/src/tests/package_jobs/automatic/library.rs` giả định `backup/` chỉ có một mục; nay lấy thư mục mang mã kho, không đổi kỳ vọng nào.

**Đã chọn hẹp**

- Quyển ở Lưu trữ: thư mục `LT-<tên>`, không số.
- Phiên bản đang viết chưa có chữ thì không có tệp.
- Mất tệp kê: tệp trùng nội dung được nhận lại, «Đọc trước» cũ không rõ chủ thì giữ và ghi tệp tên khác.
- Bị chương trình khác giữ: bỏ riêng tệp đó, lượt sau làm nốt.

**Chưa kiểm:** Windows thật (đổi tên thư mục khi có tệp đang mở, Notepad); để hai ô Người kiểm.

**Sửa theo góp ý vòng 1**

- Hai ca đỏ trên Windows: lỗi ở ca thử, nay so đường dẫn đã phân giải và bỏ `\\?\` khi đo độ dài.
- Hai kho có tên chỉ khác chữ hoa, chữ thường là trùng tên: kho sau thêm bốn ký tự đầu của mã. Ca thử đỏ trên mã cũ cả ở Linux.
- «Đọc trước» vẫn được nhận là của mình khi tên kho chỉ đổi chữ hoa, chữ thường.
- Không còn chỗ cho thư mục Truyện: mọi tệp tính là bị bỏ, «Đọc trước» có dòng nói rõ. Nơi lưu dài từ 212 ký tự thì không đặt được bộ Markdown, nên cũng không có tệp kê và «Đọc trước».
- Ca «đóng app»: thử mọi điểm ngắt, từ đó về sau không ghi được gì.

**Câu hỏi cho TL**

1. Doc vai «phần» (`part`) của Chương chưa có tệp, vì phiếu chỉ nêu bản gốc và bản dịch; nay app chưa có lối tạo loại này. Đề xuất: thêm khi có.
2. Câu chữ của «Đọc trước» do người làm đặt (`readable/guide.rs`), cần rà.

**Tiêu hao:** một phiên; không đo được % hạn mức.
