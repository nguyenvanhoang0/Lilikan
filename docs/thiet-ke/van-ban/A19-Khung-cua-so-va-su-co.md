<!-- Sinh từ bang/A19-Khung-cua-so-va-su-co.dc.html bằng tools/design_to_text.py; không sửa tay -->

Lilikan · A19 Khung cửa sổ và sự cố
A19 · Cơ chế ứng dụng (N13) · thêm 09/12/2026
## Khung cửa sổ riêng và các trạng thái sự cố
Thiết kế cho P-B16 (giao diện sập không làm kẹt cửa sổ) và P-B17 (mở lần hai đưa cửa sổ cũ lên trước), cùng khung cửa sổ riêng thay khung Windows. Mọi thông báo sự cố giữ một giọng: nói việc gì xảy ra, phần nào an toàn (giờ lưu gần nhất), phần nào mất, và một việc nên làm.
P-B16P-B1717 §5.2 bất biến kết phiênB05-R3 màn Chưa mở khoA0 · dải khung đã gắn
1
### Khung cửa sổ riêng
Khung · thay khung Windows
Bỏ khung và ba nút mặc định của Windows (decorations tắt). Lilikan tự vẽ dải khung: dấu L, tiêu đề chỗ đang ở, vùng kéo và ba nút Ẩn, Phóng to / Thu gọn, Đóng. Giữ mọi thói quen của Windows: kéo, nhấp đúp, bố cục ghép, Alt+F4, Win+mũi tên.
Trạng thái
Chủ đề
Trỏ, nhấn thử ba nút. Bấm Đóng để xem trạng thái đang lưu trước khi đóng.
(logo)Mùa gió chướng · Quyển 2 · Chương 12 · Cầu Bến Gió Đang lưu trước khi đóng…
Quyển 2 · Chương 12
Cầu Bến Gió
(logo)Mùa gió chướng · Quyển 2 · Chương 12 · Cầu Bến Gió
123 456 7
Giải phẫu thanh khung, cao 36 px, khi thanh điều hướng ở phải, trên hoặc dưới. Số khớp với bảng bên phải.
1 · Dấu L
Dấu Lilikan thu nhỏ, cùng nét với logo trên thanh điều hướng. Thanh điều hướng ở bên trái (mặc định) thì bỏ dấu này, vì logo đã nằm ngay dưới; tiêu đề lùi vào thẳng mép vùng trang (rộng thanh + 16 px). Nhấp: mở menu cửa sổ (Khôi phục, Di chuyển, Đổi cỡ, Ẩn, Phóng to, Đóng). Nhấp đúp: Đóng, như Windows.
2 · Tiêu đề
Chỗ đang ở, theo đường dẫn của trang: Truyện · Quyển · Chương. Dài thì cắt ở giữa, giữ tên Chương. Cùng chữ với tiêu đề cửa sổ trên thanh tác vụ và Alt+Tab.
3 · Vùng kéo
Cả dải trừ các nút. Kéo để dời cửa sổ, kéo lên mép trên để phóng to. Nhấp đúp: Phóng to / Thu gọn. Chuột phải: menu cửa sổ.
4 · Ẩn
Thu cửa sổ xuống thanh tác vụ. Phím Win+↓ khi đang thu gọn.
5 · Phóng to / Thu gọn
Một nút hai trạng thái: cửa sổ thường hiện ô vuông, nhãn “Phóng to”; đang phóng to hiện hai ô chồng, nhãn “Thu gọn”. Giữ chuột hoặc trỏ 0,6 giây hiện bố cục ghép của Windows 11.
6 · Đóng
Đi qua cổng kết phiên như Alt+F4: chốt phần đang viết rồi mới đóng (17 §5.2). Màu đỏ đất chỉ hiện khi trỏ hoặc nhấn.
7 · Viền đổi cỡ
6 px trong suốt quanh cửa sổ (ngoài phần vẽ), góc 12 px. Bóng và bo góc 8 px theo Windows 11; phóng to thì bỏ bo góc.
#### Trạng thái nút
ThườngNét chữ thanh điều hướng, 82 % độ đậm
TrỏCả ô 46 × 36 px nền sáng 10 %; Đóng: cả ô nền đỏ đất #B13A2B, nét trắng
Trỏ ĐóngNét trắng trên #B13A2B, tương phản khoảng 6 : 1
NhấnNền 22 %; Đóng: #962F22
Không có focusTiêu đề và nét còn 55 %; vẫn bấm được
#### Quy tắc
Kích thước
Dải 36 px. Mỗi nút 46 × 36 px; khi trỏ, cả ô 46 × 36 px đổi nền, không bo, như nút khung của Windows 11. Nét 12 px dày 1,5 px đầu tròn. Tính theo DIP, theo tỉ lệ màn hình.
Mép màn hình
Phóng to thì vùng bấm của Đóng chạm góc trên phải, ba nút chạm mép trên: đẩy chuột vào góc là trúng (luật Fitts). Không chừa lề phải.
Bố cục ghép
Adapter trả HTMAXBUTTON cho vùng nút Phóng to khi Windows hỏi (WM_NCHITTEST), để giữ bố cục ghép và trỏ giữ của Windows 11. Không làm được thì vẫn có Win+Z.
Bàn phím
Ba nút không nằm trong vòng Tab của trang. Alt+Space mở menu cửa sổ; Alt+F4 đóng; Win+↑ / Win+↓ phóng to, thu gọn, ẩn. Nhấn Alt hiện gợi ý phím trên thanh.
Trình đọc màn hình
Nhóm “Điều khiển cửa sổ”, mỗi nút có tên đúng trạng thái (Ẩn, Phóng to hoặc Thu gọn, Đóng). Tiêu đề cửa sổ đổi theo trang để Narrator đọc đúng chỗ.
Tương phản cao
Chế độ tương phản cao của Windows: dùng màu hệ thống (ButtonText, Highlight), bỏ màu đỏ đất, viền 1 px quanh ô khi trỏ.
Chủ đề
Nền dải lấy màu thanh điều hướng của chủ đề (--rail), nên năm chủ đề đều liền mạch với thanh bên trái. Chủ đề Ngà có thanh sáng: nét chuyển sang màu chữ.
Thanh điều hướng ở trên hoặc dưới
Dải khung vẫn ở trên cùng, thanh điều hướng nằm ngay dưới. Thanh trạng thái không đổi chỗ.
#### Tập trung
(logo)Mùa gió chướng · Quyển 2 · Chương 12 · Cầu Bến Gió
Cầu Bến Gió
Tập trung: dải khung ẩn. Đưa chuột lên mép trên 4 px, hoặc nhấn Alt, dải trượt xuống; rời chuột 1,2 giây thì ẩn lại. Esc vẫn là thoát Tập trung.
Khi giao diện đã chết. Ba nút nằm trong WebView, nên khi WebView2 sập chúng không bấm được. Lối thoát còn lại là Alt+F4 và chuột phải nút trên thanh tác vụ › Đóng cửa sổ; adapter coi cả hai là yêu cầu đóng có hạn chờ (P-B16). Vì vậy mọi thông báo sự cố đều do adapter mở ở một cửa sổ riêng, không vẽ trong trang đang chết. Nền cửa sổ đặt màu --bg của chủ đề, để khi trang trắng hoặc chưa tải không thành khung đen.
2
### P-B16 · Giao diện sập không làm kẹt cửa sổ
Cơ chế N13 · làn B
Ba đường đi và năm màn tác giả thấy. Đề xuất cho hai dòng Cần chốt: tự tải lại ngay, tối đa 2 lần mỗi tiến trình; hạn chờ là hạn chờ giao diện xác nhận đã nhận yêu cầu đóng, không phải hạn chờ lưu xong.
Đóng khi giao diện còn sống
AdapterNhận yêu cầu đóng (nút Đóng, Alt+F4, thanh tác vụ)
Giao diệnTrả “đã nhận” ngay, trước khi lưu
Giao diệnCổng kết phiên: khóa vùng viết, chốt, ghi điểm Viết tiếp. Trên 0,6 giây hiện “Đang lưu trước khi đóng…”
Giao diệnLưu lỗi: hộp xác nhận đóng (hình 2e). Thành công: báo adapter hủy cửa sổ
Đóng khi giao diện không trả lời
AdapterNhận yêu cầu đóng, gửi cho giao diện
AdapterKhông có “đã nhận” sau [cua_so] xac_nhan_dong_toi_da (đề xuất 3 giây)
AdapterẨn cửa sổ ngay, hủy cửa sổ, thoát tiến trình; khóa kho nhả theo tiến trình
AdapterGhi dấu “đóng dự phòng” để lần mở sau báo (hình 2d)
WebView2 sập giữa lúc viết
AdapterNghe sự kiện tiến trình WebView2 lỗi
AdapterLần 1, lần 2 trong tiến trình: tải lại trang ngay, không hỏi (hình 2a, 2b)
AdapterLần 3: không tải lại; mở cửa sổ sự cố “Giao diện lỗi lặp lại” (hình 2c)
Giao diệnVào lại Viết tiếp, hiện dải “Lilikan vừa mở lại giao diện”
(logo)Lilikan
(logo)
Đang mở lại chỗ bạn đang viết…
2a · Màn mở lại. Trang vừa tải lại hiện nền giấy và dấu L trong lúc đọc điểm Viết tiếp; không có khung đen, không có vòng xoay lớn.
(logo)Mùa gió chướng · Quyển 2 · Chương 12 · Cầu Bến Gió
i
Lilikan vừa mở lại giao diện vì phần hiển thị gặp lỗi. Bạn đang ở đúng chỗ, theo lần lưu lúc 14:32. Phần gõ sau giờ đó không giữ được.
Đã hiểuXem chi tiết
Cầu Bến Gió
2b · Sau khi tự tải lại. Dải nằm trên vùng viết, không chặn gõ, không tự tắt; tắt bằng Đã hiểu. Giờ là lần lưu bền gần nhất.
(logo)Lilikan · Sự cố
!
##### Giao diện Lilikan gặp lỗi lặp lại
Lilikan đã mở lại giao diện hai lần nhưng vẫn lỗi. Phần đã lưu đến 14:32 vẫn an toàn trong kho.
Thường do WebView2 hỏng hoặc thiếu bộ nhớ. Thoát rồi mở lại; nếu vẫn lỗi, hãy cài lại WebView2 và gửi gói chẩn đoán.
Mở thư mục nhật kýMở lại một lần nữaThoát Lilikan
Lilikan✕
!
Giao diện Lilikan gặp lỗi lặp lại
Lilikan đã mở lại giao diện hai lần nhưng vẫn lỗi. Phần đã lưu đến 14:32 vẫn an toàn trong kho.
Mở thư mục nhật ký
Mở lại một lần nữaThoát Lilikan
Trái: cửa sổ sự cố. Phải: bản dự phòng bằng hộp thoại Windows khi không mở được WebView mới (WebView2 hỏng hẳn); cùng chữ, cùng nút mặc định.
2c · Lần sập thứ ba trong một tiến trình. Adapter mở cửa sổ sự cố riêng (WebView mới, khung Lilikan, chỉ có nút Đóng). Nút chính Thoát Lilikan; Enter chọn nút chính, Esc như Đóng.
(logo)Mùa gió chướng · Quyển 2 · Chương 12 · Cầu Bến Gió
i
Lần trước Lilikan đóng khi giao diện không phản hồi. Đã mở theo lần lưu lúc 21:05 hôm qua; phần gõ sau giờ đó không giữ được.
Đã hiểu
Cầu Bến Gió
2d · Lần mở sau một lần đóng dự phòng. Chỉ hiện một lần; mở được đúng Chương thì nằm trên vùng viết, về Thư viện thì nằm đầu Thư viện.
(logo)Mùa gió chướng · Quyển 2 · Chương 12 · Cầu Bến GióĐang lưu trước khi đóng…
Cầu Bến Gió
##### Chưa lưu được phần đang viết
Lilikan đã thử lưu nhưng chưa được: ổ đĩa đã đầy. Nếu đóng bây giờ, phần gõ từ 14:32 đến giờ sẽ mất.
Đóng và bỏ phần chưa lưuTiếp tục viết
2e · Đóng khi lưu lỗi (17 §5.2 bất biến 2, đã có ở P-B10, chưa có trên canvas). Nút mặc định Tiếp tục viết, Esc cũng là Tiếp tục viết. Trước đó, cổng kết phiên quá 0,6 giây thì dải khung hiện “Đang lưu trước khi đóng…”.
3
### P-B17 · Mở Lilikan lần hai
Cơ chế N13 · làn B
Ca thường không có màn mới: cửa sổ cũ lên trước, lần mở thứ hai không tạo cửa sổ nào. Màn mới chỉ có ở ca cửa sổ cũ kẹt và ca kho bị chương trình khác giữ.

| Cửa sổ cũ đang | Lần mở thứ hai | Tác giả thấy |
|---|---|---|
| Bình thường | Báo tiến trình cũ, thoát ngay, không tạo cửa sổ | Cửa sổ cũ lên trước, giữ chế độ (Tập trung, toàn màn hình). Windows không cho lên trước thì nút trên thanh tác vụ nháy cam, đó là kết quả đúng |
| Ẩn xuống thanh tác vụ | Như trên | Cửa sổ khôi phục đúng kích thước và vị trí trước khi ẩn (phóng to vẫn phóng to) |
| Đang đóng (cổng kết phiên) | Như trên; tiến trình cũ không hủy việc đóng | Cửa sổ cũ lên trước với “Đang lưu trước khi đóng…”, đóng xong là hết; muốn viết tiếp thì mở lại. Nếu đang hiện hộp xác nhận đóng thì focus về hộp |
| Kẹt (giao diện không trả lời trong [cua_so] hoi_giao_dien_toi_da) | Như trên | Tiến trình cũ mở cửa sổ sự cố “Lilikan đang mở nhưng không phản hồi” (hình 3a) |
| Kho bị chương trình khác giữ | Không có tiến trình Lilikan cũ: mở bình thường, gặp vault.locked | Màn Chưa mở kho, trạng thái “Kho đang bị giữ” (hình 4b) |

(logo)Lilikan · Sự cố
!
##### Lilikan đang mở nhưng không phản hồi
Cửa sổ Lilikan đang chạy không trả lời. Có thể nó đang bận việc nặng; đợi thêm thường là đủ.
Mở lại giao diện sẽ đưa bạn về lần lưu lúc 14:32; phần gõ sau giờ đó không giữ được.
Mở lại giao diệnĐợi thêm
Lilikan✕
!
Lilikan đang mở nhưng không phản hồi
Đợi thêm thường là đủ. Mở lại giao diện sẽ đưa bạn về lần lưu lúc 14:32; phần gõ sau giờ đó không giữ được.
Mở lại giao diệnĐợi thêm
3a · Cửa sổ cũ kẹt khi mở lần hai. Do tiến trình cũ mở (nó còn giữ cửa sổ và có thể tải lại trang). Nút chính Đợi thêm, vì Mở lại giao diện làm mất phần chưa lưu.
Ngoài miền P-B17, ghi lại để làm sau.
Tiến trình chính treo hẳn: lần mở thứ hai không nhận được trả lời. Gợi ý sau này: chờ 3 giây rồi hiện hộp Windows “Lilikan đang chạy nhưng không trả lời. Mở Trình quản lý tác vụ để kết thúc Lilikan, rồi mở lại.”
Mở lần hai kèm đường dẫn (bấm đúp gói .lilikan, lối tắt tới kho khác): chuyển đường dẫn cho cửa sổ cũ, đi vào luồng Mở kho khác › Xem trước ở F7.
4
### Màn Chưa mở kho
Nền N1 · làn B
Hiện khi khởi động mà chưa có kho mở được (B05-R3). Thay trang trạng thái tạm hiện nay. Thanh điều hướng chỉ còn Cài đặt và Trợ giúp; dải khung đủ ba nút.
(logo)Lilikan
(logo)
##### Chưa mở kho nào
Kho là thư mục giữ các Truyện, Wiki và bản sao lưu của bạn. Chọn thư mục kho có sẵn, hoặc tạo kho mới ở chỗ bạn muốn.
Tạo kho mới…Mở kho…
Kho lần trước: D:\Viết\Kho Lilikan · Mở lại
4a · Chưa chọn kho (hủy hộp chọn, lần đầu dùng).
(logo)Lilikan
!
##### Kho đang bị một chương trình khác giữ
Lilikan không mở được D:\Viết\Kho Lilikan vì một chương trình khác đang dùng nó: Lilikan của tài khoản Windows khác, công cụ đồng bộ, hoặc một Lilikan cũ còn chạy ngầm.
Đóng chương trình đó rồi Thử lại. Không thấy chương trình nào thì khởi động lại máy.
Mở kho khác…Thử lại
Mở thư mục kho để xem chương trình nào đang dùng nó
4b · Kho đang bị chương trình khác giữ (vault.locked sau P-B17). Thử lại giữ op_id.
(logo)Lilikan
!
##### Không thấy thư mục kho
D:\Viết\Kho Lilikan không còn ở chỗ cũ: có thể đã đổi tên, dời đi, hoặc ổ đĩa chưa cắm.
Bản làm việc vẫn mở được; sao lưu tạm dừng tới khi nối lại thư mục.
Để sau, vẫn viếtChỉ chỗ mới…
4c · Không thấy thư mục kho (vault.not_found). Nối tiếp luồng “Chỉ chỗ mới” ở F7.
5
### Tham số, chữ và quyết định cần chốt
Chờ chủ dự án chốt
Số và chữ dưới đây là đề xuất; đi qua PR TL vào tham_so_mac_dinh.toml và loi.toml trước khi làm mã. Không đặt hằng trong mã.

| Mục | Đề xuất | Lý do |
|---|---|---|
| [cua_so] xac_nhan_dong_toi_da | 3000 ms | Giao diện chỉ cần trả “đã nhận”, không chờ lưu; 3 giây đủ cho máy chậm mà vẫn không để khung đen lâu |
| [cua_so] tai_lai_giao_dien_toi_da | 2 lần mỗi tiến trình | Lỗi thoáng qua tự hết sau 1–2 lần; lần 3 là lỗi lặp, cần tác giả biết |
| [cua_so] hoi_giao_dien_toi_da | 3000 ms | Hạn hỏi giao diện còn sống khi có lần mở thứ hai (P-B17) |
| [cua_so] hien_dang_luu_khi_dong | 600 ms | Dưới ngưỡng này không nháy chữ “Đang lưu trước khi đóng…” |
| loi.vault.locked | “Kho đang bị một chương trình khác giữ.” | Câu cũ “ở một cửa sổ Lilikan khác” sai sau P-B17 |
| Tự tải lại hay hỏi trước | Tự tải lại ngay | Đúng tinh thần “mở là viết ngay”; hỏi trước thêm một bước khi tác giả đang mất mạch |
| Single-instance | Plugin single-instance của Tauri | Có sẵn đường đưa cửa sổ lên trước và chuyển tham số; khóa tệp kho chỉ biết “bị giữ”, không biết ai giữ |
| Thông báo sự cố | Cửa sổ sự cố riêng, dự phòng hộp Windows | Giữ khung Lilikan khi WebView mới còn chạy được; hộp Windows chỉ khi WebView2 hỏng hẳn |
| Khung cửa sổ | Khung riêng (decorations tắt) như mục 1 | Theo yêu cầu 09/12; cần phiếu riêng ở làn khung, vì chạm adapter (vùng kéo, bố cục ghép) và vỏ giao diện |

