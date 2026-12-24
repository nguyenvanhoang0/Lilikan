# Lilikan · Nợ hình (phần hình chưa duyệt của PR khung tạm)

- **Tạo lúc** 2026-12-11 09:30 (UTC+07:00)
- **Ảnh hưởng đến** [phien-code.md](../quy-trinh/phien-code.md) §1 (chế độ khung tạm); [duyet-pr.md](../quy-trinh/duyet-pr.md) §5; [Kế hoạch chia lại 11–14/12](Lilikan-Ke-hoach-chia-lai-11-12.md).
- **Bản sửa của** Không có.

**Sổ này đóng từ 24/12, không thêm dòng mới.** PR gộp theo chế độ khung tạm ghi một tệp riêng ở [no-hinh/](no-hinh/README.md); các dòng tới P-B90 vẫn theo dõi ở đây. Tài khoản Claude duyệt theo lô khi còn hạn mức, đối chiếu với canvas hiện hành, rồi ghi kết quả vào cột cuối. Lỗi tìm ra thành phiếu sửa hình riêng. Từ 16/12, ô **Người kiểm** chỉ xem hình của phiếu khung tạm không chặn `xong`: dòng ở đây thay cho ô ([phien-code.md](../quy-trinh/phien-code.md) §1).

Lô duyệt đầu tiên là [P-T22](../phieu/P-T22-duyet-no-hinh-lo-1.md) (22/12), gồm mười bốn dòng dưới đây tới P-B51. Dòng thêm sau thuộc lô kế tiếp.

| Phiếu | PR | Phiên bản canvas của bản sao | Chỗ chưa đối chiếu | Kết quả duyệt lô |
|---|---|---|---|---|
| P-B20 | #116 | A0 `1796777652-0773` | Lưới thẻ Kệ; bìa Quyển tên dài; hàng nút Chương kiểu Cột (lệch canvas, không chặn); kiểu Lưới | Lệch 6 chỗ (24/12, canvas `1798042426-8033`): dòng 11–16 |
| P-B23 | #128 | A19 `1796799738-66d6` | Khung cửa sổ ở màn chưa vào vỏ và trong vỏ; đỏ đất và nét 80% (`--frame-close` còn ghi cứng ở `TitleBar.svelte`; đưa vào token cùng [P-B40](../phieu/P-B40-mau-thanh-theo-chu-de.md)) | Lệch 1 chỗ (24/12, canvas `1798042426-8033`): dòng 17; phần còn lại đạt, chờ xem Windows. Nút 46 × 36 px và nền trỏ cả ô là canvas đổi sau (#94, 21/12), không tính nợ |
| P-B31 | #140 | Không dùng canvas (phông theo He-thiet-ke mục Chữ) | Dấu chồng ấ ầ ắ ằ ế ề ố ồ NFC và NFD trong vùng viết trên WebView2 thật, chưa có ảnh (ca 6, chờ người kiểm); chưa đối chiếu với canvas | chưa duyệt |
| P-B21 | #166 | A19 `1796799738-66d6` | Năm màn A19 (2a–2d, 3a) Sáng/Tối; màu và khoảng cách trên WebView2; dải 2b, 2d bỏ lề âm; cửa sổ cao 240 px | Lệch 7 chỗ (23/12, canvas `1797993055-4eac`): dòng 1–7 bảng dưới; chờ xem Windows |
| P-B22 | #167 | A19 `1796799738-66d6` | Màn Chưa mở kho 4a, 4b, 4c; liên kết mở thư mục cha, nút chính đổi theo bản làm việc; cỡ chữ 15/14 px (bản sao 16/13 px) | Lệch 3 chỗ (23/12, canvas `1797993055-4eac`): dòng 8–10 bảng dưới; chờ xem Windows |
| P-B36 | #191 | A19 `1796984890-b3ff` | 4c hai nhánh: nút Mở kho khác…, vùng lỗi lấp đầy cửa sổ, token giữ theo P-B22 | Lệch 1 chỗ (23/12, canvas `1797993055-4eac`): dòng 9 bảng dưới, chung với P-B22; chờ xem Windows |
| P-B38 | #267 | A0 `1797323672-45cb` | Màu ngón ở năm chủ đề, trạng thái rê/kéo và thanh 8 px khi bật Tương phản trên WebView2 Windows 10/11 | Đạt, chờ xem Windows (24/12, canvas `1798042426-8033`) |
| P-B39 | #268 | A8 N12 `1797323672-45cb` | Catalog Picker chọn một/nhiều, rỗng và cửa sổ hẹp; đối chiếu màu, chữ và khoảng cách trên Windows/WebView2 | chưa duyệt |
| P-B40 | #355 | A0/A19 `1797472615-e7f8`, bảng màu `1797408574-7b73` | Màu thanh, dải tiêu đề, logo và Tương phản cao của năm chủ đề trên Windows/WebView2; chữ thanh Ngà áp màu TL đã chỉnh | chưa duyệt; chờ P-B92 gộp (TL 23/12) |
| P-B25 | #376 | T1 `1797521026-cef4` | Vùng viết và dấu phân cảnh sau dán trên WebView2. Bản sao dùng lề dọc 14 px cho dấu phân cảnh, editor hiện dùng `--space-6`. | chưa duyệt |
| P-B27 | #381 | B5 `1797521026-cef4` (B5 đồng bộ `1797408574-7b73`) | Cơ bản, Nâng cao và dải mật độ, rỗng, lỗi đích, cửa sổ 360 px. Đối chiếu màu, khoảng cách và bố cục trên Windows/WebView2 theo B5 | chưa duyệt |
| P-B26 | #378 | B4 `1797323672-45cb` | Cài đặt › Dữ liệu, thẻ sao lưu và việc nền, các bước phục hồi Toàn Thư viện, 4c khi có bản làm việc. Kiểm hình và hộp chọn đường dẫn tiếng Việt trên Windows/WebView2 | chưa duyệt |
| P-B29 | #397 | B5 `1797521026-cef4` (B5 đồng bộ `1797408574-7b73`) | Màn thật, số đếm và phân trang, trạng thái đích, phạm vi Thư viện và cửa sổ 360 px. Đối chiếu màu, khoảng cách và thông báo Soạn thảo trên Windows/WebView2. | chưa duyệt |
| P-B51 | #548 | Không ghi trong PR; nguồn là B4 «Thẻ việc nền» và A0 ⋯ tài liệu (TL bổ sung dòng 22/12) | Menu ⋯ ở đầu Soạn thảo; thẻ việc nền nằm trong trang Soạn thảo, tên tệp dài; chưa có nút «Mở thư mục» (chốt 22/12) | chưa duyệt |
| P-B62 | #569 | B1, A20 `1797928071-7cbb` | Dải tab «Mục khác trong Thư viện», thông báo ngắn và dải chỉ đọc ở năm chủ đề, Tương phản cao và cửa sổ 360 px trên Windows/WebView2 | chưa duyệt |
| P-B65 | #624 | A9, A23, B1 `1797934975-45c6` | Danh sách hồ sơ (cột Nguồn, dòng «Tên khớp») và trang hồ sơ (thanh dính, thẻ nhóm, trích dẫn, «+ Thêm») ở năm chủ đề, 1.440 và 1.100 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B74 | #572 | A0 `1797928071-7cbb` | Thanh «Tìm trong tài liệu» và hàng thay ở Sáng/Tối, 1.280 và 480 px; màu chỗ tô ở năm chủ đề; menu «⋯» có dấu ✓; hộp «Thay tất cả?» (bản sao không có hình). Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B63 | #570 | A0, L2, L3, A24 `1797928071-7cbb` | Dải tab, menu ＋ và Bố cục (chưa có biểu tượng, dòng mô tả), đầu khung, khe kéo và tab con ở năm bố cục, Có khe và Liền khung, Sáng/Tối, 840 px. Khe và lề 16 px, bản sao 18 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B57 | #600 | B2, B3, L2 `1797934975-45c6` | Bút và ô sửa tên ở đầu trang Truyện, trang Quyển, đầu Studio, dòng Quyển và dòng Chương; lỗi dưới ô; tên dài, cửa sổ hẹp (bản sao chưa có bút cạnh tên). Đối chiếu ở năm chủ đề và Tương phản cao trên Windows/WebView2 | chưa duyệt |
| P-B75 | #609 | A0 `1797939879-0320` | Thanh định dạng, menu «Kiểu đoạn» và «Chèn» với lưới Ký hiệu ở Sáng/Tối, 1.100 và 760 px; menu ⋯ khi chỗ chứa hẹp; nút 40 px thay 32–34 px của bản sao; ô nền màu sau ✦ của «Dấu phân cảnh» chưa có; nút Đậm, Nghiêng đang bật chưa phân biệt được ở Tương phản cao. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B66 | #636 | A15, A23 `1797939879-0320` | Trang trống và dải trùng tên, trang soạn ở Bản thảo và Điền trường, các hộp (gắn nhãn, chọn mục, tách, chọn hồ sơ), dòng mục đã bỏ và trường ẩn; năm chủ đề, 1.440 và 1.100 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B61 | #608 | A0, B4 `1797939879-0320` | Dòng nhắc «Chưa có bản sao lưu.» ở Thư viện (1.280 và 420 px; bản sao không có hình), hai câu mở đầu của Cài đặt › Dữ liệu, câu ngắn ở màn mất thư mục kho. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B67 | #653 | A20 `1797934975-45c6` | Hồ sơ đang dùng và ba hộp Đổi tên, Gộp, Lưu trữ 560 px; dải Hoàn tác bị từ chối, dải đã lưu trữ, nhóm chỗ dùng mở ra, ở năm chủ đề và Tương phản cao, 1.440 và 1.100 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B64 | #607 | A0, A24 `1797939879-0320` | Ray 64 px, cột và tay kéo, đầu bảng, lớp «Sắp xếp và ẩn», bảng Ghi chú, cửa sổ lớn 640 px ở Sáng/Tối, 840 px, cột bên trái; cỡ chữ tên bảng và nhãn ray theo token. Đối chiếu năm chủ đề và Tương phản cao trên Windows/WebView2 | chưa duyệt |
| P-B79 | #717 | A21 `1798042426-8033` | Trang Quyển (dòng Chương, nút nhãn, menu, đường chèn khi kéo), trang Truyện (khối Chương ngoài Quyển) và ba hộp Dời, Gom, Thứ tự kể 560 px, ở năm chủ đề và Tương phản cao, 1.440 và 1.100 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B81 | #679 | A20, A26 `1797939879-0320` | Trang Cần xử lý (bảng, phần hướng dẫn mở dưới hàng, dải tắt công cụ, trống), cửa sổ gắn lại 760 px hai khung, màn đưa việc về, ở Sáng/Tối, 1.440 và 1.100 px. Đối chiếu năm chủ đề và Tương phản cao trên Windows/WebView2 | chưa duyệt |
| P-B71 | #674 | A25 `1797939879-0320` | Thanh nổi cạnh vùng chọn, cột Timeline 240–420 px và đoạn được tô, hai hộp «Cảnh mới từ vùng chọn», «Timeline mới» 480 px (bản sao 520 px), danh sách Timeline, ở năm chủ đề và Tương phản cao, 1.440 và 1.100 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B69 | #673 | A26 `1797939879-0320` | Duyệt nhanh (thẻ, hàng nút, màn hết lượt, khung chọn phạm vi và lượt dở), ô ghi ý ở con trỏ, bảng Ý tưởng 240–420 px, hộp «Gắn nơi dùng», ở năm chủ đề và Tương phản cao, 1.440 và 1.100 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B83 | #718 | A24, A11 `1798042426-8033` | Khung Bảng lệnh và Mở nhanh 620 px: ô tìm, nhóm, dòng đang chọn, lệnh mờ khi kho chỉ đọc, «Còn n kết quả»; năm chủ đề và Tương phản cao, 1.440, 1.100 và 840 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B73 | #676 | A26, A13 `1797939879-0320` | Trang Tiến độ (ba danh sách, chi tiết dưới hàng, dấu «Đang ghi»), hộp Ghi lần đăng, Bổ sung bản, Xác nhận sẵn sàng đăng 560 px và lỗi ngày, mục «Thu hồi nhãn không đích», biểu tượng dải Đăng kỳ tắt, ở năm chủ đề và Tương phản cao, 1.440 và 1.100 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B85 | #719 | B4 `1798042426-8033` | Nhập gói (xem trước, không có gì mới, bảng mục trùng), Xuất Markdown (biểu mẫu, kết quả), thẻ việc nền và ô thu gọn, hộp «Thay tệp cũ?» (bản sao không có hình); năm chủ đề và Tương phản cao, 1.440, 1.100 và 480 px. Đối chiếu trên Windows/WebView2 | chưa duyệt |
| P-B59 | #672 | B1, Trang-thai `1797939879-0320` | Hàng nút «+ Tạo nháp», màn kho trống hai dòng, tab «Bản thảo» và dòng bản thảo ở Thư viện; khối «Bản thảo» ở trang Truyện (bản sao không có hình) và trang Quyển (A21 vẽ thành tab); tên in mờ ở đầu Studio; nút khóa ở kho chỉ đọc. Đối chiếu ở năm chủ đề, Tương phản cao và 480 px trên Windows/WebView2 | chưa duyệt |
| P-B90 | #736 | Main `1797939879-0320` | Chủ đề Sáng khi Windows tối, ở ba kiểu trình bày; nền báo lỗi và viền focus khác bảng Main (có sẵn ở «Theo hệ thống»). Đối chiếu trên Windows/WebView2 | chưa duyệt |

## Chỗ lệch cần sửa

Kết quả duyệt lô ([P-T22](../phieu/P-T22-duyet-no-hinh-lo-1.md)): app khác canvas mà phiếu gốc chưa chốt lý do. TL gom thành phiếu sửa hình. Số đo ở chủ đề Sáng, trừ khi ghi khác. Chỗ đã chốt ở phiếu gốc (thang chữ 15/14 px, bo và đệm theo token, nền và màu của Button chung, bỏ giờ lưu) không ghi lại ở đây; ở P-B20 là bìa mặc định, chữ và thanh tiến độ trên thẻ Kệ, bo góc và cỡ chữ trên bìa. Cột «Kết quả» ghi phiếu đã nhận dòng đó; để trống là chưa có phiếu.

| # | Phiếu | Màn và trạng thái | Canvas | App | Mức | Kết quả |
|---|---|---|---|---|---|---|
| 1 | P-B21 | 2a Màn mở lại · chấm trên dấu L 56 px | `#E0AE8A`, 7 px | `#A4572F`, 8 px | Nhẹ | P-B92 |
| 2 | P-B21 | 2b · nút «Xem chi tiết» | Viền 1 px `rgba(32,48,42,.16)`, chữ đậm 600 | Không viền, chữ 400 | Rõ | |
| 3 | P-B21 | 2c «Mở lại một lần nữa», 3a «Mở lại giao diện» | Viền 1 px như dòng 2, chữ 13 px đậm 600, đệm ngang 14 px | Không viền, chữ 12,5 px đậm 400, đệm ngang 8 px | Rõ | |
| 4 | P-B21 | 2d · màu cảnh báo của dải và dấu «i» | Nền dải / dấu: Sáng `#FBF1DC` / `#8F5409`; Giấy ấm, Ngà, Đồng cỏ `#F8EDD3` / `#8F5409` (A0); Tối `#3A3020` / `#E8C27A` | Sáng `#F6EEEA` / `#A4572F`; Giấy ấm `#F6EADB` / `#A4572F`; Ngà `#F4EBDD` / `#8F5409`; Đồng cỏ `#F1E9DD` / `#8F5409`; Tối `#363C32` / `#E0AE8A` | Rõ | |
| 5 | P-B21 | 2c, 3a · dấu L trên dải 32 px | Viền 1 px `rgba(255,255,255,.2)`, chữ L đậm 500, chấm `#E0AE8A` 3 px | Không viền, chữ L 400, chấm `#A4572F` 4 px (Tối `#E0AE8A`) | Nhẹ | P-B92 |
| 6 | P-B21 | 2b, 2c, 2d, 3a · chữ thân | Chữ phụ đậm `#3A4A42` (Tối `#CBD6CE`) | `--color-text` `#20302A` (Tối `#E7EFE8`) | Nhẹ | |
| 7 | P-B21 | 2c · liên kết «Mở thư mục nhật ký» | Đậm 600 | 400 | Nhẹ | |
| 8 | P-B22 | 4a · chữ L trong dấu 40 px | `#F3EFE3`, đậm 500 | Màu chữ thanh điều hướng, mờ 82 %, 400 | Nhẹ | |
| 9 | P-B22, P-B36 | 4a, 4b, 4c · chữ thân | Như dòng 6 | Như dòng 6 | Nhẹ | |
| 10 | P-B22 | 4a «Mở lại», 4b «Mở thư mục kho» | Đậm 600 | 400 | Nhẹ | |
| 11 | P-B20 | Trang Truyện, kiểu Cột · hàng «Mở trang Quyển ›» và «+ Chương cuối Quyển N» | Ngay dưới tên Quyển, trên danh sách Chương; hai nút cùng 12,5 px đậm 600, không gạch chân, cách nhau 18 px | Dưới Chương cuối, sát đường kẻ (cách 0 px); liên kết 16 px chữ 400 gạch chân, ghi tên Quyển («Mở trang Mùa nước nổi ›»), nút 12 px đậm 600, cách nhau 16 px | Rõ |  |
| 12 | P-B20 | Kiểu Cột và Lưới · cỡ chữ | Cột: tên Quyển 15 px đậm 600, số Chương 12 px. Lưới: tên dưới bìa 13,5 px đậm 600 | Cả ba 16 px (tên ở Cột đậm 500) vì trang không đặt cỡ chữ thân, trong khi `--font-size-body` là 14 px. Ở 1.440 px, Lưới cắt «Quyển 1 · Mùa nước nổi» thành «Quyển 1 · Mùa nước …» | Rõ |  |
| 13 | P-B20 | Kiểu Cột · đầu Quyển khi mở, gập, rê | Mũi tên ▾ khi mở, ▸ khi gập; rê thì nền `#E9EEE9` | Không có mũi tên; rê chỉ hiện bút sửa tên, nền không đổi; nhìn không biết là gập được | Rõ |  |
| 14 | P-B20 | Kiểu Cột và Lưới · bìa Quyển, thường và rê | Bóng `rgba(15,25,20,.18)`: Cột `0 3px 8px`, Lưới `0 8px 20px`; rê sáng thêm 6 %, bóng `0 6px 14px rgba(15,25,20,.26)` | Không bóng, rê không đổi | Nhẹ |  |
| 15 | P-B20 | Kệ · thẻ Truyện khi rê | Viền `#77857D`, bóng `0 8px 20px rgba(15,25,20,.10)` | Viền màu nhấn `#325F4B`, không bóng | Nhẹ |  |
| 16 | P-B20 | Bộ chọn Cột / Lưới · viền | Màu viền điều khiển `#77857D` | Màu đường kẻ `rgba(32,48,42,.16)` | Nhẹ |  |
| 17 | P-B23 | Mọi trang dài hơn cửa sổ · thanh cuộn dọc | Thanh cuộn bắt đầu dưới dải khung; nút Đóng chạm góc trên phải | Cả cửa sổ cuộn: rãnh 8 px chạy cạnh dải khung, lộ dải nền sáng và đẩy nút Đóng vào 8 px (mép phải ở 1.432 trên 1.440 px) | Rõ |  |
