# P-B17 · Mở Lilikan lần hai đưa cửa sổ đang mở lên trước

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N13) · **Trạng thái** xong · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md); **Mở khóa** [P-B22](P-B22-man-chua-mo-kho-theo-a19.md) (màn 4b dùng câu `vault.locked` mới)

## Mục lục đọc

**7 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B17`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | Mở tài liệu và Viết tiếp | 260–281 | 701 |
| 2 | `docs/phieu/P-A09-mo-kho-va-viet-tiep.md` | Hợp đồng | 22–25 | 66 |
| 3 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Bàn giao › khối B05-R3. | 68–68 | 77 |
| 4 | `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` | 2. Lệnh Tauri | 27–57 | 990 |
| 5 | `src-tauri/src/main.rs` | toàn tệp | 1–152 | 410 |
| 6 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | P-B17 · Mở Lilikan lần hai | 119–146 | 482 |
| 7 | `docs/phieu/P-B16-giao-dien-sap-khong-ket-cua-so.md` | Bất biến | 33–43 | 741 |

## Mục tiêu

Tác giả mở Lilikan khi một tiến trình Lilikan đang chạy thì thấy cửa sổ đang có được đưa lên trước, không có cửa sổ thứ hai chỉ để báo "Kho đang mở ở một cửa sổ Lilikan khác". Phát hiện khi người kiểm P-B10 trên Windows ngày 08/12 (lần chạy thứ hai chỉ có mốc `first_window`, màn Chưa mở kho với `vault.locked`).

## Bất biến

Thiết kế: canvas A19 mục 3 (chốt 09/12). Dùng plugin single-instance của Tauri. "Tiến trình cũ" là tiến trình Lilikan đang chạy của cùng người dùng Windows.

1. **Lần mở thứ hai không tạo cửa sổ.** Có tiến trình cũ thì lần mở thứ hai báo cho nó rồi thoát, không tạo cửa sổ, không mở kho, không ghi lần chạy chẩn đoán có mốc `first_window`. Ví dụ: mở lần hai từ lối tắt → số cửa sổ Lilikan vẫn là 1; `diagnostics.sqlite3` không thêm dòng phiên.
2. **Cửa sổ cũ lên trước, giữ đúng trạng thái.** Tiến trình cũ khôi phục cửa sổ nếu đang ẩn (về đúng kích thước, vị trí; đang phóng to thì vẫn phóng to), giữ chế độ (Tập trung, toàn màn hình) và đưa lên trước. Windows không cho lên trước thì nút thanh tác vụ nháy, đó là kết quả đúng. Ví dụ: cửa sổ phóng to rồi ẩn → mở lần hai → cửa sổ hiện lại phóng to.
3. **Không cắt ngang việc đóng.** Cửa sổ cũ đang qua cổng kết phiên thì vẫn đóng như cũ; lần mở thứ hai chỉ đưa nó lên trước. Đang có hộp xác nhận đóng (P-B10) thì focus về hộp. Ví dụ: đang lưu trước khi đóng 5 giây, mở lần hai ở giây 2 → cửa sổ lên trước, tới giây 5 đóng, không còn tiến trình nào.
4. **Cửa sổ cũ kẹt thì báo, có hạn.** Tiến trình cũ hỏi giao diện còn sống; không có trả lời sau `[cua_so] hoi_giao_dien_toi_da` (3.000 ms) thì mở thông báo "Lilikan đang mở nhưng không phản hồi" với hai lựa chọn Đợi thêm (mặc định) và Mở lại giao diện (A19 hình 3a; ở phiếu này là hộp thoại Windows, [P-B21](P-B21-man-su-co-theo-a19.md) thay bằng cửa sổ sự cố). Mở lại giao diện tải lại trang theo đường của P-B16 nhưng không tính vào bộ đếm sập. Ví dụ: giao diện treo, mở lần hai ở 0 → ở 2.999 ms chưa có hộp; ở 3.000 ms hộp hiện; chọn Đợi thêm → không đổi gì.
   A tính hạn từ lúc nhận tín hiệu mở đầu tiên. Khi có cửa sổ native, A đưa cửa sổ lên trước hoặc yêu cầu nháy thanh tác vụ và đăng hạn đúng một lần. Nếu cửa sổ được dựng sau hạn, A xử lý hết hạn ngay. READY chỉ cho phép gửi một ping trước hạn. READY hoặc ACK ping đến muộn không đổi hạn. ACK đóng hợp lệ hủy cả lượt thăm dò và hộp đang chờ hoặc đã hiện.
5. **`vault.locked` chỉ còn cho chương trình khác.** Không có tiến trình Lilikan cũ mà kho vẫn bị giữ (Lilikan của người dùng Windows khác, công cụ đồng bộ) thì `vault_open` trả `vault.locked`; câu hiện là "Kho đang bị một chương trình khác giữ." (`loi.vault.locked`, TL đã sửa 09/12).

## Bảng ca

| # | Cửa sổ cũ đang | Kết quả bắt buộc |
|---|---|---|
| 1 | Bình thường | Không cửa sổ mới, lần mở thứ hai thoát; cửa sổ cũ lên trước (bất biến 1, 2) |
| 1a | A đã giữ mutex lúc khởi động, đang đăng ký cửa sổ nhận | B dùng chung hạn 1.000 ms để tìm cửa sổ nhận và gửi tín hiệu. Nếu đã sẵn sàng hoặc đăng ký sau 50 ms, A nhận đúng một tín hiệu và giữ mốc nhận cho các ca 4a–4d. Nếu hết hạn mà A vẫn giữ quyền, B thoát. Mọi nhánh đều có 0 lượt `setup` và 0 dòng `diag_runs` của B |
| 2 | Ẩn xuống thanh tác vụ, trước đó phóng to | Khôi phục phóng to, lên trước |
| 3 | Đang qua cổng kết phiên | A đã báo nhận đóng ở giây 0, B đến ở giây 2 khi phản hồi IPC lưu `session_end` còn bị giữ. A lên trước. Nếu WebView im lặng đến qua giây 5, có 0 hộp sự cố mới và trang vẫn giữ lượt đóng. Nhả phản hồi ở giây 5 hoặc giây 6 thì A hoàn tất lượt đóng và cả hai tiến trình đều thoát |
| 3a | B hết hạn phản hồi ở 3.000 ms, yêu cầu hiện hộp đang chờ | ACK đóng đến ở 3.001 ms vô hiệu hóa yêu cầu lúc presenter xử lý nó ở 3.002 ms. Có 0 hộp mới và 0 lần tải lại. Phản hồi lưu về thì lượt đóng hoàn tất. Khi chưa có ACK, hiện đúng 1 hộp. Nếu ACK đến sau khi hộp đã hiện, hủy hộp và bỏ lựa chọn cũ |
| 4 | Kẹt (giữ trả lời của giao diện) | A nhận B ở 0 ms, C ở 200 ms. Kể cả khi tác vụ của C chạy trước tác vụ của B, ở B+2.999 ms có 0 yêu cầu hộp và ở B+3.000 ms có đúng 1. Đợi thêm giữ trang; Mở lại giao diện tải lại trang và giữ bộ đếm sập của P-B16. Sau khi đáp hộp, lượt mới có thể bắt đầu hạn riêng |
| 4a | Có cửa sổ native, giữ READY. A nhận B ở 0 ms, C ở 200 ms | A lên trước hoặc yêu cầu nháy thanh tác vụ, đăng một hạn. Ở B+2.999 ms có 0 yêu cầu hộp, B+3.000 ms có đúng 1 |
| 4b | READY ở B+2.000 ms, ACK ping đúng ID ở B+2.500 ms | Gửi một ping, B+3.000 ms có 0 yêu cầu hộp |
| 4c | READY ở B+3.100 ms, sau khi hết hạn | Vẫn đúng một hộp. Lượt cũ không gửi ping hay đăng hạn mới |
| 4d | A nhận B trước khi có cửa sổ native | Khi có cửa sổ ở B+2.000 ms, dùng phần hạn còn lại. Nếu đến B+3.100 ms mới có cửa sổ, đưa A lên trước hoặc yêu cầu nháy thanh tác vụ và xử lý hết hạn ngay đúng một lần |
| 5 | Không có tiến trình cũ, kho bị chương trình khác giữ | `vault.locked`, câu mới |
| 6 | Bình thường; hai lần mở thêm cách nhau 200 ms | A xử lý đủ hai tín hiệu rồi về trạng thái rảnh, vẫn một cửa sổ và không hộp nào |

Ca bắt buộc (09/12, sau duyệt vòng 1 #113): tiến trình thứ hai thoát trước khi khởi động bộ ghi chẩn đoán; `diagnostics.sqlite3` không có dòng `diag_runs` của nó và dòng của tiến trình đầu vẫn `outcome` trống. Khi P-B17 gộp, bỏ dòng ngoài miền "hai tiến trình Lilikan chạy chồng lấn" ở P-C10.

## Phạm vi sửa

`src-tauri/`, `app/src/app/` (chỉ nối focus về hộp xác nhận đóng đã có, không đổi hiển thị), `app/tests/`. Chữ: khóa `loi.vault.locked` (câu mới) và `incident.ui_not_responding.*` TL đã thêm vào `vi.json` (09/12); không sửa tệp này.

## Hợp đồng

Không thêm lệnh. Giữ `vault.locked` cho trường hợp kho bị chương trình khác giữ; mô tả trong `loi.toml` đã sửa 09/12. Thêm phụ thuộc `tauri-plugin-single-instance` vào `src-tauri/Cargo.toml` (ghi lý do trong PR).

## Dữ liệu

Không ghi bảng.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; một người dùng Windows, một bản cài.
- Ngoài miền: nhiều người dùng Windows cùng mở một thư mục kho; kho trên ổ mạng; tiến trình chính cũ treo hẳn (lần mở thứ hai không nhận được trả lời, A19 mục 3, để sau); mở lần hai kèm đường dẫn kho khác (luồng F7, để sau); **lượt mở thứ hai đến lúc P-B16 dựng lại cửa sổ chính (cửa sổ vắng, chưa có cửa sổ thay thế)** (quyết định TL 11/12, vòng 4 #127; hết hiệu lực khi [P-B34](P-B34-mo-thu-hai-khi-dung-lai-cua-so-chinh.md) gộp).

## Quyết định của TL (09/12, theo canvas A19)

- **Không phải phiếu UI/UX** (quyết định 09/12): chữ của hộp thoại TL đã thêm sẵn vào `vi.json` (khóa `loi.vault.locked`, `incident.ui_not_responding.*`, chép đúng A19); phiếu chỉ đọc khóa, không đổi chữ, không vẽ màn. Tài khoản nào cũng nhận.

- Plugin single-instance của Tauri (đưa cửa sổ lên trước và chuyển tham số có sẵn; khóa tệp kho chỉ biết "bị giữ", không biết ai giữ).
- Cửa sổ cũ kẹt: bất biến 4, hạn `[cua_so] hoi_giao_dien_toi_da` = 3.000 ms, nút mặc định Đợi thêm vì Mở lại giao diện làm mất phần chưa lưu.
- Màn 4b "Kho đang bị giữ" vẽ ở [P-B22](P-B22-man-chua-mo-kho-theo-a19.md); phiếu này chỉ sửa câu báo.

### Quyết định áp dụng từ 11/12

Ca 4 giữ lần mở thứ hai qua tiến trình thật và điểm ngắt phản hồi WebView. CI thay hàm hiện hộp thoại để chọn Đợi thêm và Mở lại giao diện qua callback của adapter. Người kiểm bấm hộp thoại thật trên Windows. Lượt mở thứ ba đến khi đang chờ dùng chung hạn của lượt đầu và một hộp. [Kế hoạch 10–14/12](../phat-trien/Lilikan-Ke-hoach-10-14-12.md#quyết-định-áp-dụng-mặc-định)

Sau duyệt vòng 1, ghi hạn tại điểm nhận tín hiệu. Khi adapter đã nhận `close-acknowledged` và chưa hoàn tất hoặc hủy lượt đóng đó, lần mở thêm chỉ chuyển focus. Kiểm lại lượt đóng ngay trước khi hiện hộp và trước khi tải lại trang. Lần mở mới sau khi hủy đóng có thể bắt đầu ca 4. Sập WebView thật vẫn theo P-B16. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/127#issuecomment-7608231268)

Sau duyệt vòng 2, ACK đóng và thời điểm bắt đầu hiện hộp native được xử lý trên cùng luồng điều phối. Bắt đầu hiện hộp phải trả quyền điều khiển cho vòng lặp và yêu cầu đang chờ có thể bị vô hiệu hóa. Ca chồng lấn lúc đăng ký cửa sổ nhận thuộc miền hỗ trợ và có hạn chờ hữu hạn. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/127#issuecomment-7608938071)

Chốt dùng cửa sổ modeless `native-windows-gui` cho 3a và backport Windows single-instance 2.4.5 cho 1a. PR TL #137 khóa hai phụ thuộc và phải gộp trước khi rebase và trả duyệt PR #127. [Bàn giao TL](https://github.com/nguyenvanhoang0/Lilikan/pull/127#issuecomment-7609446918) · [PR TL #137](https://github.com/nguyenvanhoang0/Lilikan/pull/137)

Sau duyệt vòng 3, hạn của A độc lập với hạn chuyển tín hiệu 1.000 ms của B. Khi setup có cửa sổ native, xử lý lượt đang giữ bằng hạn gốc. READY chỉ mở đường gửi ping, kể cả khi chưa gửi được ping thì lượt vẫn hết hạn đúng mốc. [Quyết định TL](https://github.com/nguyenvanhoang0/Lilikan/pull/127#issuecomment-7614887028)

## Tiến độ

- [x] Viết ca: lần mở thứ hai khi đã có tiến trình chạy
- [x] Đưa cửa sổ cũ lên trước, lần mở thứ hai thoát không mở cửa sổ
- [x] Kiểm hai lựa chọn ca 4 qua adapter theo quyết định 11/12
- [x] Ghi Bàn giao

## Nghiệm thu

- [ ] **Người kiểm:** trên Windows mở Lilikan, rồi mở lần nữa từ lối tắt: cửa sổ cũ lên trước, không có cửa sổ thứ hai, `diagnostics.sqlite3` không có lần chạy mới chỉ có `first_window` (chờ người kiểm)
- [ ] **Người kiểm, ca 4:** khi WebView kẹt, mở Lilikan lần nữa. Kiểm hộp thoại thật, Đợi thêm là nút mặc định, Đợi thêm giữ trang và Mở lại giao diện tải lại trang.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không mở nhiều cửa sổ cho cùng một kho (bước 10, khung phụ).

## Bàn giao

- **Đã đọc 6/6 mục bước + 7/7 mục phiếu.** Đọc thêm Bất biến, Bảng ca, Phạm vi sửa, Miền hỗ trợ, Quyết định TL, Tiến độ, Nghiệm thu và Bàn giao của P-B17 để đối chiếu góp ý. Tra quy tắc nhánh trong AGENTS, danh sách tự duyệt và khung Bàn giao để kiểm bản sửa.
- **Đã xong** Đầu #127 giữ hạn từ lúc nhận B, đưa cửa sổ lên trước hoặc yêu cầu nháy thanh tác vụ khi có cửa sổ native. READY mở đường gửi đúng một ping trước hạn. Ca 4a–4d kiểm B và C dùng chung hạn, ACK đúng ID, READY muộn và cửa sổ chính dựng trước hoặc sau hạn. Ca 1a và 3a tiếp tục kiểm B thoát trước `setup` và ACK đóng hủy yêu cầu hiện hộp hoặc hộp đã hiện.
- **Kiểm đỏ → xanh** `cargo test --locked -p lilikan b17_unready_webview_expires_at_the_first_receipt_deadline`. Trên `17ad2bd`, ở 3.000 ms trả `None`, cần `Some(0)`. Bản sửa đạt ca này và bộ `cargo test` (431 đạt, 2 bỏ qua). Fmt, Clippy, SQLite, hợp đồng, `check_*.py` và app check/lint/format đạt trên Linux. Fixture Windows kiểm focus và số bộ hẹn giờ trong `startup-unready`. [CI của #127](https://github.com/nguyenvanhoang0/Lilikan/pull/127/checks)
- **Còn mở** Hai ca Người kiểm Windows. Cập nhật dòng ngoài miền của P-C10 sau khi P-B17 gộp.
- **Tiêu hao** 8 phiên làm mã. Môi trường thiếu số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không có.
