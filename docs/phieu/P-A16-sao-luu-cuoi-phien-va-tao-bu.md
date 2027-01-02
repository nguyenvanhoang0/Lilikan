# P-A16 · Sao lưu cuối phiên, tạo bù đầu phiên

- **Làn** A · **Bước** Đợt 2 (2b) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N4, N7) · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md) (bộ chụp và bộ đọc gói), [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md) (lỗi hệ tệp giả lập), [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md) (ánh xạ lỗi tệp và thử lại khóa chia sẻ, TL chốt 12/12), [P-A22](P-A22-moc-commit-seq-ben-cua-workspace.md) (mốc `commit_seq` bền của Workspace; TL chốt 12/12 ở PR #171: không dùng mốc tạm của P-A15 để xác nhận độ phủ); **Mở khóa** P-C13, P-B24

## Mục lục đọc

**7 mục · khoảng 6.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A16`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.3. Tự sao lưu, nhất quán và dung lượng đỉnh | 588–601 | 624 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 624–667 | 2.398 |
| 3 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N4 · Hệ tệp Windows | 668–720 | 2.439 |
| 4 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 5 | `docs/phieu/P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md` | Bất biến | 26–35 | 264 |
| 6 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 7 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 33–42 | 33–42 | 198 |

Ngoài bảng: sau khi P-A15 và P-A21 gộp, đọc **Bàn giao** của hai phiếu đó (chữ ký API chụp, đọc gói, lớp thao tác tệp giả); bảng `backup_publications` ở `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql`; `docs/quy-trinh/mien-ho-tro.md` MHT-07 đến MHT-11.

## Mục tiêu

Khi kết phiên, kho tự công bố một **thế hệ sao lưu** mới cho phạm vi vừa viết; đầu phiên kế tiếp, nếu thiếu gói hợp lệ thì tạo bù trong nền. Công bố chỉ sau khi chụp ở một mốc nhất quán, lấy đủ byte và xác thực toàn gói; ngắt hay lỗi ở bất kỳ bước nào cũng giữ nguyên thế hệ hiện hành và độ phủ trước đó. Kiểm bằng: ngắt giữa lúc sao lưu mốc 41 thì mở lại vẫn chọn thế hệ 40; ngắt sau khi công bố 41 mà trước cập nhật độ phủ thì mở lại ghi độ phủ 41 đúng một lần.

## Bất biến

**Thuật ngữ** (định nghĩa đầy đủ ở 17 §7.5): *thế hệ* = một gói đã công bố; *chỉ dấu hiện hành* = con trỏ tới thế hệ hợp lệ mới nhất; *độ phủ* = thế hệ, phạm vi, mốc nguồn, dấu phụ thuộc và phiên bản chính sách đã sao lưu được, ghi ở `backup_publications`; *công bố* = đổi tên vùng tạm đã xác thực thành tên thế hệ cùng ổ.

1. **Công bố sau xác thực.** Chỉ công bố khi gói qua bộ đọc của P-A15 (hash, đủ ảnh). Ví dụ: thiếu 1 ảnh → không công bố, thế hệ hiện hành vẫn 40.
2. **Độ phủ ghi sau công bố, đúng một lần.** Mở lại thấy thế hệ đã công bố mà chưa có độ phủ thì xác thực kê khai rồi ghi độ phủ đúng ID thế hệ. Ví dụ: ngắt sau công bố 41, trước cập nhật chỉ dấu → mở lại ghi độ phủ 41 một lần, chỉ dấu trỏ 41, giữ 40.
3. **Giữ thế hệ cũ.** Giữ thế hệ hiện hành và ít nhất một thế hệ hợp lệ liền trước; tổng số tối đa `goi.the_he_sao_luu` thế hệ mỗi phạm vi, thế hệ cũ nhất bị dọn sau khi chỉ dấu mới hợp lệ. Ví dụ: 5 thế hệ, thêm thế hệ thứ 6 → còn 5; chỉ dấu hỏng → xác thực thế hệ đã công bố trước khi chọn.
4. **Một lượt mỗi phạm vi, một lượt tự động mỗi kho.** `goi.sao_luu_tu_dong_dong_thoi` = 1. Ví dụ: hai lượt kết phiên liên tiếp cho cùng Truyện → lượt hai chờ, không chạy chồng; hai Truyện khác nhau cũng chạy lần lượt.
5. **Sửa sau mốc chụp chờ lần sau.** Thay đổi sau mốc chụp không vào gói và không làm gói "lệch"; độ phủ ghi mốc đã chụp. Ví dụ: chụp 41, commit 42 trong lúc chép → gói phủ 41; trạng thái `pending` cho 42. Mốc là của **cả Workspace** (P-A22), nên sửa Truyện khác cũng làm mốc cao hơn mốc gói và có thể tạo bù dư một lượt; dư là chấp nhận ở v0, thiếu thì không.
6. **Dấu phụ thuộc.** Wiki Dùng chung đổi sau lần sao lưu → so dấu phụ thuộc và chụp lại kể cả khi Truyện chưa ghi thêm. Ví dụ: dấu 7 → 8 mà `commit_seq` Truyện giữ 41 → trạng thái `pending`, tạo bù.
7. **Kiểm dung lượng riêng hai ổ.** Trước khi chép, kiểm chỗ cho ổ có SQLite (gồm WAL) và ổ đích (vùng tạm, gói mới, các thế hệ còn giữ). Thiếu → không bắt đầu, `io.disk_full` (đích) hoặc `db.disk_full` (SQLite); thế hệ hiện hành và độ phủ giữ nguyên.
8. **Đích đồng bộ bị từ chối.** Thư mục thuộc OneDrive hoặc Dropbox đã nhận diện: cảnh báo, từ chối làm đích công bố trong lượt này, giữ bản hoàn chỉnh (MHT-09; mức nhận diện và cảnh báo). Ví dụ: đích dưới `OneDrive\…` → từ chối trước khi ghi, thế hệ 40 và độ phủ 40 còn nguyên.
9. **Trạng thái cho tác giả.** `backup_state` ∈ {`up_to_date`, `pending`, `running`, `failed`}; lần lưu SQLite thành công có thể đi cùng `pending` hoặc `failed`, không chặn lưu. Ví dụ: sao lưu lỗi đầy ổ → `failed`, tác giả vẫn lưu được mốc 43.
10. **Nhật ký cá nhân tách riêng.** Khi `journal.in_backup` bật (mặc định), bản sao lưu kho kèm một ảnh chụp SQLite nhất quán của `journal.sqlite3` thành tệp riêng, ngoài gói Truyện và gói chia sẻ; ảnh chụp theo mốc đọc riêng không đổi độ phủ Workspace. Ví dụ: Workspace 41, nhật ký bền tới 90 → độ phủ 41 và một tệp nhật ký ghi tới 90.

## Bảng ca

Mỗi ca bắt đầu từ bản hoàn chỉnh: Workspace đã commit mốc 41, thế hệ hiện hành 40, độ phủ 40. Hàng 1–5 là hàng «Sao lưu» của bảng ca N1 và N4 (17 §7.5), tên cột giữ nguyên; ca có (**P-A21**) dùng lớp thao tác tệp giả lập.

| # | Ngắt hoặc sự kiện | Kết quả bắt buộc |
|---|---|---|
| 1 | Ngắt trước ghi bất kỳ | 40 vẫn hiện hành, độ phủ 40 |
| 2 | Ngắt sau khi lấy 2 trong 3 ảnh | Mở lại chỉ chọn được 40; vùng tạm được dọn |
| 3 | Ngắt sau công bố đủ 41, trước cập nhật chỉ dấu và độ phủ | Mở lại xác thực 41, chọn 41, ghi độ phủ 41 đúng một lần, giữ 40 |
| 4 | Tiến trình B cố sao lưu cùng kho khi A đang giữ | B nhận `vault.locked`; không có gói thứ hai |
| 5 | Khóa đường đổi tên thế hệ 41 hết ngân sách thử lại (**P-A21**, ngân sách ở P-A23) | 40 hiện hành, độ phủ 40; `op.timeout`, `detail.reason = "share_violation"`, `retry = true` |
| 6 | Tên đích quá dài, Windows từ chối (**P-A21**) | `input.invalid`, `fields = ["destination"]`, `path_rejected`; từ chối trước công bố; 40 và độ phủ 40 còn nguyên |
| 7 | Đích hết chỗ khi ghi dở vùng tạm (**P-A21**) | `io.disk_full`; vùng tạm dọn; 40 và độ phủ 40; `backup_state` = `failed` |
| 8 | Đích từ chối ghi (**P-A21**) | `io.permission`; 40 và độ phủ 40 |
| 9 | Ổ Workspace đầy trước commit 42 lúc chốt phần sửa | `db.disk_full`; mốc bền 41, phần chưa lưu ở bộ đệm cứu; 40 và độ phủ 40 |
| 10 | Khóa đổi tên nhả trước lần thử lại thứ hai (**P-A21**) | Công bố đúng một thế hệ 41 đủ byte, giữ 40 |
| 11 | Đích dưới OneDrive hoặc Dropbox (mọi trạng thái đồng bộ) | Cảnh báo, từ chối trước khi ghi; 40 và độ phủ 40 |
| 12 | Chụp 41, trong lúc chép commit 42 và bỏ 1 ảnh khỏi đầu | Gói đủ 3 ảnh của 41; độ phủ 41; `pending` cho 42 |
| 13 | Wiki Dùng chung đổi dấu 7 → 8, Truyện không ghi thêm | Trạng thái `pending`; tạo bù đầu phiên kế |
| 14 | Thế hệ thứ 6 được công bố khi đã có 5 | Còn 5; thế hệ cũ nhất bị dọn sau khi chỉ dấu mới hợp lệ |
| 15 | Chỉ dấu hỏng, thế hệ đã công bố còn | Xác thực các thế hệ rồi chọn thế hệ hợp lệ mới nhất |
| 16 | Hai lượt kết phiên liên tiếp cùng Truyện | Lượt hai chờ lượt một; không chồng |
| 17 | Bật `journal.in_backup`, nhật ký bền tới 90 | Tệp nhật ký riêng ghi tới 90; không nằm trong gói Truyện; độ phủ Workspace không đổi |
| 18 | Đầu phiên, thiếu gói hợp lệ cho phạm vi | Mở Viết tiếp trước, rồi tạo bù trong nền; không chặn mở |
| 19 | **Người kiểm (Windows):** rút ổ đích khi ghi thế hệ 41, gắn lại cùng ổ | Còn byte đã flush; 40 hiện hành; thử lại ra 41 đủ (chờ người kiểm) |
| 20 | Mở manifest mất 3.001 ms và thành công. Mở lô kế gặp Win32 32 đúng một lần | Lô kế dùng ngân sách riêng theo P-A23, mở lại và xác thực đúng hash. Nếu khóa lô giữ hết 3.000 ms thì trả `op.timeout` với `share_violation`. Mọi thế hệ, chỉ dấu và độ phủ bền giữ nguyên |
| 21 | Vừa mở lại kho có năm thế hệ. Lượt đọc danh sách tạm dừng khi xác thực bản cũ nhất, trong lúc thế hệ thứ sáu chuẩn bị chốt và dọn | Lượt liệt kê trả danh sách và độ phủ cùng một lần công bố. Nếu đọc lấy quyền trước, trả năm bản cũ và độ phủ cũ. Nếu công bố lấy quyền trước, đọc năm bản sau dọn và độ phủ mới. Không lỗi vì thư mục do chính app dọn. Kiểm thêm ngắt sau đổi tên và trước ghi độ phủ |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` (mô-đun mới: lượt sao lưu, công bố, chỉ dấu, độ phủ, dọn thế hệ cũ, hòa giải sau ngắt) và bộ thử; một dòng khai báo mô-đun trong `n1_vault/mod.rs`. Gọi API của `n1_vault/package/` (P-A15) và lớp thao tác tệp (P-A21). Không chạm `src-tauri/`, `app/`, migration (bảng `backup_publications` đã có), `package/` ngoài việc gọi.

## Hợp đồng

Giữ kiểu và mã của `vault_backup_now`, `vault_backup_list`, `backup_state`, `export_format` và các mã lỗi hiện có. Thêm khóa lý do có cấu trúc cho từ chối đích đồng bộ theo ca 11. Hàm lõi nhận phạm vi và chính sách (`session_end`, `catch_up`, `manual`, `full_library`) theo CHECK của `backup_publications`.

## Đã chốt (13/12, TL sau duyệt vòng 1 #194)

- **Đích đồng bộ.** Đích OneDrive/Dropbox đã nhận diện trong MHT-09 trả `io.unreadable` và một phần tử `fields` có `field = "destination"`, `reason_key = "synced_destination"`. P-B24 dùng cặp đó để hướng dẫn chọn thư mục NTFS cục bộ. Ví dụ: chọn thư mục dưới OneDrive, kể cả qua liên kết đã phân giải → từ chối trước khi ghi đích, thế hệ 40 và độ phủ 40 còn nguyên. Khi ổ bị rút, giữ mã và chẩn đoán theo P-A23.
- **Chỗ sửa kiểm dung lượng.** Cho phép chỉnh ở biên chuẩn bị chụp trong `n1_vault/package/` để A16 tính đủ byte lô, manifest và metadata công bố, cộng phần dành cho nhật ký nếu bật. Giữ giao dịch chụp nhất quán và hành vi của bên gọi P-A15. Ví dụ: sau khoản dành cho Workspace chỉ còn 1.549 byte mà thế hệ mới cần 1.550 → `io.disk_full` trước khi ghi vùng tạm. Byte các thế hệ đang nằm trên đĩa đã được trừ trong dung lượng trống đo được.
- **Trạng thái việc nền.** Cho chỉnh hẹp `n1_vault/jobs.rs` ở bước nhận, báo và chốt lượt việc chạy ngoài giao dịch dài, dùng cùng hạ tầng với C13. Ví dụ: J1 vào chụp → sổ báo `running`, tác giả vẫn lưu được Doc. J1 công bố và chốt xong → `done`; đích lỗi → `failed`. Giữ một attempt cho lượt chạy, giữ kết quả bền khi gửi lại. Khi hai PR cùng chạm `jobs.rs`, bên gộp sau lấy `main` và dùng chung đường ghi trạng thái.
- **Dấu Wiki Dùng chung.** A16 đọc dấu do bên sở hữu dữ liệu cung cấp qua hàm B24 nối, trong đúng giao dịch chụp. Hàm lấy dấu từ tập dữ liệu Dùng chung có trong phạm vi gói, giữ thứ tự ổn định. Ví dụ: Truyện tham chiếu hai hồ sơ, một hồ sơ đổi nội dung → dấu đổi và lượt sau thấy `pending` dù Truyện không ghi thêm. Không có dữ liệu Dùng chung trong tập chụp → không có dấu. B24 nối ca dùng lõi và kiểm đường thật.

## Dữ liệu

Không migration. Ghi `backup_publications` (độ phủ), `op_jobs`, `op_item_results` qua `jobs.rs`; ghi thư mục bộ tệp ở ổ đích; đọc `journal.sqlite3` bằng ảnh chụp nhất quán. Phục hồi khi lỗi: bất biến 2 và 3, ca 1–3.

## Dừng vá sau vòng 3 (13/12, đề xuất của TL)

Hai lỗi vòng 2 đã sửa. Hai lỗi mới của [lượt duyệt #194](https://github.com/nguyenvanhoang0/Lilikan/pull/194#pullrequestreview-6319163515) nằm ở biên đọc. Giữ đầu `527d899` để đối chứng. Đề xuất sửa lại phần đọc theo hai bất biến dưới đây, rồi giao lại sau khi chủ dự án chốt hướng.

- **Mỗi thao tác có ngân sách riêng (MHT-04/10).** Thử lại tại thao tác hệ tệp thực sự thất bại bằng đường P-A23. Ví dụ: mở manifest hết 3.001 ms rồi thành công, sau đó mở lô gặp mã 32 một lần → lô được thử lại theo ngân sách của nó, không mở lại manifest. Áp dụng tại biên mở, đọc và tra metadata. Đọc theo khối sao cho thử lại không nhân đôi hoặc mất byte trong bộ đếm và hash. Sai JSON, hash hay cấu trúc sau khi đã đọc xong là kết quả xác thực. Lỗi quyền, khóa hết hạn và mất đích giữ nguyên kết quả đã công bố, hoãn dọn. Từ [P-G59](P-G59-sao-luu-khi-ban-cu-khong-doc-duoc.md): lỗi đọc ở một bản cũ mà thư mục của phạm vi còn liệt kê được thì chỉ hoãn dọn **riêng bản đó**, lượt vẫn đi tiếp và tạo bản mới; không liệt kê được thì dừng như trên.
- **Liệt kê và dọn cùng một biên công bố (MHT-05/10).** Dùng quyền đọc/công bố chung cho đúng đích chuẩn hóa và phạm vi trong hàng đợi theo kho. Lượt liệt kê chỉ đọc danh sách, chỉ dấu và độ phủ đã khớp trong lúc giữ quyền đọc. Khi bộ nhớ đệm trống, giữ quyền tới hết lần đối chiếu từ đĩa. Lượt ghi lấy quyền độc quyền khi chốt chỉ dấu, độ phủ và dọn thế hệ. Ví dụ: lượt liệt kê thấy 1–5 trước chốt → trả đủ 1–5 cùng độ phủ của 5, rồi lượt ghi mới được dọn 1. Sau chốt và dọn → trả 2–6 cùng độ phủ của 6. Nếu chỉ dấu đã lên 6 mà chưa có hàng độ phủ 6 sau ngắt, giữ kết quả hợp lệ có độ phủ cũ. Giữ phần sao chép dữ liệu ở ngoài quyền công bố và không giữ giao dịch ghi Workspace trong lúc đợi quyền. Lỗi I/O thật vẫn dùng mã P-A23.

Phần giao lại giới hạn ở đường xác thực đọc của sao lưu trong `n1_vault/package/reader.rs`, cách điều phối đọc và dọn trong `n1_vault/backup/` và bộ thử. Giữ hợp đồng `open_package` của P-A15 và phối hợp thay đổi cùng tệp với P-A17. Hai ca 20–21 đỏ trên bản giữ, phải chạm đúng thao tác hoặc điểm đợi. Khi kiểm bản giao lại, chạy lại hai ca vòng 2, ca giữ thế hệ 14–15 và bộ thử P-A15. Ca 19 vẫn dành cho Người kiểm Windows.

## Miền hỗ trợ

- Trong miền: MHT-07 (đường dẫn dài mà Windows chấp nhận), MHT-08 (tên có dấu, hai dạng hoa thường cùng đích), MHT-10 (khóa chia sẻ thoáng qua và kéo dài), MHT-11 (đầy ổ, từ chối quyền ghi); rút ổ rồi gắn lại **cùng ổ** (ca Người kiểm).
- **Ngoài miền:** OneDrive, Dropbox đọc hoặc ghi trực tiếp (chỉ nhận diện và cảnh báo, MHT-09); ổ mạng; đích bị thay trong lúc mở (MHT-05); lịch sao lưu theo giờ (chỉ cuối phiên, đầu phiên bù và thủ công); DOCX, PDF, HTML, EPUB; ZIP (đóng gói gửi đi thuộc phiếu nhập xuất).
- **Đã chốt (12/12, TL):** ánh xạ lỗi tệp, trần thời gian và số lần thử lại khóa chia sẻ nằm ở [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md) (dùng mã sẵn có, không thêm mã; tham số `[goi] thu_lai_khoa_chia_se_*`). Phiếu này chỉ gọi hàm của P-A23. Chuyển `san_sang` khi P-A15, P-A21, P-A22 và P-A23 đã gộp và Bàn giao của chúng có chữ ký API.

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 19 ô, chỗ nghi ngờ
- [x] Nối mốc: đổi thân `read_workspace_mark(tx)` của P-A15 sang `workspace_commit_seq` của P-A22 và xóa nguồn tạm; ca kiểm không còn đường nào đọc `MAX(scope_heads.commit_seq)` hay `sqlite_sequence` làm mốc
- [x] Lượt sao lưu: chụp → xác thực → công bố → chỉ dấu (ca 1–3, 10)
- [x] Độ phủ, hòa giải sau ngắt, giữ và dọn thế hệ (ca 3, 12–15)
- [x] Lỗi hệ tệp và đích đồng bộ (ca 5–9, 11)
- [x] Đầu phiên bù, hàng đợi một lượt, nhật ký riêng (ca 16–18)
- [x] Ghi Bàn giao

## Nghiệm thu

- [ ] 21 ca có bằng chứng; ca 19 là Người kiểm (AI không tự tick)
- [ ] Mọi ca lỗi giữ nguyên thế hệ và độ phủ trước đó
  - Không tick lúc đóng phiếu và Bàn giao không ghi bằng chứng cho ô này; chưa xác nhận (rà 16/12), để phiếu dọn kiểm lại.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh
  - Không tick lúc đóng phiếu; PR đã gộp vào `main` sau khi CI chạy, không đối chiếu lại từng lượt (rà 16/12).

## Không làm

Lệnh Tauri và màn sao lưu (P-B24, P-B26, P-B28); dựng lại SQLite từ gói và khôi phục Toàn Thư viện (P-A17); chỉ mục (P-C13); tự định ánh xạ mã lỗi của P-A21; nhập; xuất.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 7/7 mục phiếu + 1/1 mục Rust. Đọc duyệt vòng 3 và quyết định TL #194, bất biến P-A23, API trong Bàn giao P-A15/P-A21, bảng độ phủ và hợp đồng `vault_backup_list`.
- **Đã xong** Xác thực khi liệt kê và hòa giải dùng ngân sách P-A23 riêng cho từng lần mở, đọc khối hoặc tra metadata. Chỉ tính byte và hash sau khi đọc thành công. Quyền đọc và quyền chốt, dọn dùng chung theo kho, phạm vi và đích đã phân giải. Chép gói ở ngoài quyền chốt. `open_package` giữ hợp đồng P-A15.
- **Kiểm** Chạy `cargo test --offline --locked -p lilikan-core c20_package_open` và `cargo test --offline --locked -p lilikan-core c21_running_list` trên `527d899`. Ca 20 hết giờ sau hai lần mở. Ca 21 trả `io.unreadable` khi chỉ dấu lên 6 và thế hệ 1 bị dọn. Cả hai xanh sau sửa. Ca 14–15, hồi quy vòng 2 và bộ P-A15 đạt. Lõi Rust đạt 539 ca, 1 ca có sẵn bỏ qua. Fmt, Clippy lõi, SQLite, hợp đồng, `tools/check_*.py` và ba lệnh pnpm đạt.
- **Còn mở** Ca 19 chờ người kiểm Windows. CI kiểm toàn workspace vì máy cục bộ thiếu `gio-2.0`. P-B24 nối chốt lưu, tạo bù và dấu Wiki.
- **Tiêu hao** 6 phiên làm phiếu. Thiếu số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

Không có câu hỏi mới. Phạm vi vòng 4 theo quyết định TL trên #194 và #203.
