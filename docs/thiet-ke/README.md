# Lilikan · Bộ chuyển giao thiết kế

- **Tạo lúc** 2026-12-03 17:10 (UTC+07:00)
- **Ảnh hưởng đến** [AGENTS.md](../../AGENTS.md) và [chỉ đường](../quy-trinh/chi-duong.md) (cột Thiết kế trỏ mã bảng ở đây); phiếu làn B ở [docs/phieu](../phieu/README.md).
- **Bản sửa của** Không có.

Bản để mọi tài khoản AI đọc được thiết kế mà không cần mở canvas. Mỗi bảng có hai dạng:

- `bang/<mã>.dc.html`: HTML gốc của bảng, đủ bố cục, màu, khoảng cách, trạng thái và logic bấm thử (mẫu `{{…}}` và lớp `DCLogic` trong `<script type="text/x-dc">`). Mở thẳng trong trình duyệt sẽ không chạy vì thiếu runtime của canvas; đọc như mã nguồn.
- `van-ban/<mã>.md`: chữ hiển thị và các bảng thành Markdown, sinh bằng `tools/design_to_text.py`. Bảng tương tác nhiều (đánh dấu ⚙) sinh phần lớn nội dung khi chạy: bản văn bản chỉ có khung, đọc thêm bản HTML.

**Tra cứu và đầu ra của phiếu thiết kế (16/12):** vị trí theo dòng của thành phần dùng chung, đặc tả theo màn, bảng phím và sổ thành phần mới ở [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md); quy chuẩn ở [thiet-ke-man.md](../quy-trinh/thiet-ke-man.md). Phiếu thiết kế có thể nộp HTML tĩnh ở `mau/<mã phiếu>/` và tài liệu đặc tả + lát cắt ở `dac-ta/`. Mỗi lần chép lại canvas: chạy lại phần sinh mục lục §C của tra cứu và kiểm các số dòng ở §A, §B (số dòng lệch khi bảng đổi).

**Bản sao A1.2 đã bỏ (17/12):** bảng `A1-2-Quyet-dinh-va-lo-trinh-ban-sao` xóa khỏi canvas và khỏi thư mục này (A1.2 #89); chỉ tra A1.2 bản chính.

**Nguồn chuẩn (08/12):** canvas gốc «Lilikan · Thiết kế UI/UX» (https://claude.ai/artifact/HUP2DT6F7em9yheN7BmP42) là chuẩn của mọi phiếu UI/UX; thư mục này là bản sao để tra và có thể cũ (số phiên bản của lần đồng bộ gần nhất ghi ở mục «Thay đổi canvas đã đồng bộ» bên dưới; canvas đổi sau lần đó thì bản sao cũ hơn). Phiếu UI/UX chỉ do tài khoản Claude mở được canvas nhận làm và duyệt ([phien-code](../quy-trinh/phien-code.md) §1).

**Nguồn quyết định:** khi bảng và tài liệu khác nhau, theo [A1.2 · Quyết định và lộ trình](van-ban/A1-2-Quyet-dinh-va-lo-trinh.md) và [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md); các bảng ở trang **Đã ghép và bảng nguồn** (tên cũ «Đã ghép vào A0», đổi 17/12) là bản cũ để tra, A0 là bản hiện hành; nhóm M03, M03b, M06, M07, M08 trên trang này là bảng nguồn bản 02/12 chưa ghép.

**Cập nhật:** khi canvas đổi, chép lại tệp `.dc.html` đã đổi vào `bang/` và chạy lại `python3 tools/design_to_text.py`.

## Quyết định chờ ghép vào canvas

- 29/12 18:17 (chủ dự án): lần đầu mở app tạo sẵn kho, vào thẳng Thư viện, có dòng «Kho của bạn ở … · Đổi chỗ…» và «Đã có truyện ở máy khác?» (P-E78); thư mục kho là nơi sao lưu đầu tiên (P-E75); thư mục kho vắng thì vẫn viết được (P-E76). Chạm A19 mục 4 (4a, 4c), B1, B4 (khối Kho, Nơi lưu gói). Câu «Kho là thư mục giữ các Truyện…» ở A19, B4 sai, câu đúng ở P-E72.
- 18/12 (chủ dự án): bỏ ô Mệnh đề ở cột công cụ Soạn thảo; lối vào Mệnh đề là ＋ tab › Mệnh đề, cảnh báo ở cột Kiểm tra (theo T4, T15; 09 M6 đã sửa). **Cảnh báo ở cột Kiểm tra đã đổi 24/12:** vào tab Mệnh đề và Cần xử lý, cột Kiểm tra chỉ xem câu chữ (A1.2 #115, #118). **Đã ghép vào A0 ngày 22/12** (ray không còn ô Mệnh đề; A1.2 #95, A26, F5 ghi theo). Còn: A8 «Lối vào» và F27 (đủ đáp án, cảnh bắt đầu; Người nói, Người nhận chỉ ở «Sửa lượt») sửa ở P-T21.

## Chờ đưa lên canvas

- **A10** (23/12, chủ dự án chốt 09:47): «Hệ cấp bậc, cây kỹ năng, chỉ số» (`wiki.stat`) chuyển từ Nâng cao xuống Cơ bản; bậc con và luật nối hai hệ thuộc «Quan hệ nâng cao». Phiếu dựng màn ([P-B84](../phieu/P-B84-bo-cong-cu-cua-truyen.md)) lấy mức ở `danh_muc_ma.toml`, không theo bản sao. Gói LitRPG bật thêm «Quan hệ nâng cao» (chủ dự án chốt 14:01), để có bậc con.
- **A18 §Cấp bậc** (23/12, theo A10): hàng «So sánh, luật nối hai hệ» tách thành «So trong cùng hệ: Có, Có» và «Luật nối hai hệ: —, Có»; dòng 77 bỏ «so sánh trong cùng hệ» khỏi phần Nâng cao.

- **F7** (24/12, theo A1.2 #118): bỏ «Kiểm tra» khỏi hai câu nêu nơi đề xuất «Có thể trùng» (§3 dòng dẫn, hàng Ngưỡng). Repo đã sửa, canvas chờ P-T21, nên bản chép F7 tạm khác canvas ở hai chỗ này.
- **Chủ dự án chốt 24/12 23:42:** ngưỡng của Kiểm tra (#115) dùng đúng số thiết kế, bật sẵn, chỉ hiện trong mục Kiểm tra; khung phụ xếp chồng (#116) cao ít nhất 240 px mỗi khung; Quyển còn bản thảo thì bản thảo về Truyện như F7, lõi sửa ở [P-A66](../phieu/P-A66-xoa-quyen-con-ban-thao.md). Chữ «Cần chốt» ở A1.2 #115, #116 bỏ khi sửa canvas.

## Thay đổi canvas đã đồng bộ

### 30/12 · Màn danh sách trong Truyện: danh sách và trang đọc

Canvas phiên bản `1798614438-7b78`. Chép lại A1.1, A1.2, A20, A21, A24, A25, A26, A28, `canvas.json`; thêm bảng nháp `P-danh-sach-moi`. Cả 67 bảng của thư mục này khớp canvas từng byte. Sinh lại `van-ban/`. Các bảng mẫu trang web (P-W…) của làn web không chép.

- **Một khung cho mọi danh sách trong Truyện** (A1.2 #121, A1.1 hàng «Danh sách»): bên trái là danh sách theo nhóm thu gọn được, bên phải là trang đọc của mục đang chọn. Dùng ở trang Quyển, trang Truyện, Lưu trữ, Viết tiếp, danh sách Timeline, Cần xử lý, Ý tưởng, Tiến độ, Thuật ngữ bản dịch. Cửa sổ hẹp còn một cột, bấm mục thì sang trang đọc, có nút về danh sách.
- **Thao tác:** bấm một lần để xem; bấm đúp hoặc Enter làm việc chính của mục, thường là mở; ↑ ↓ chuyển mục. Trạng thái Chương ở danh sách chỉ là chấm màu, chữ đầy đủ ở trang đọc.
- **Bỏ:** màn Duyệt nhanh của Ý tưởng ở A26 (thay bằng phím G, S, A trên danh sách); phân trang ở Lưu trữ; các ô lọc theo Quyển, nguồn, đối tượng, thẻ và nhãn ở các màn trên (thay bằng ô tìm và «Nhóm theo»).
- **Phiếu:** lượt đầu của [P-T25](../phieu/P-T25-danh-sach-va-trang-doc.md); phần chưa đạt và điểm chờ chốt về Duyệt nhanh ghi ở Bàn giao của phiếu.
- **Chưa áp:** A0 còn kiểu danh sách cũ; ở các màn này, sáu bảng trên là bản mới hơn A0. Chọn nhiều mục bằng Ctrl hoặc Shift mới có ở bảng nháp.
- **Chưa khớp với mã:** các màn đã dựng theo bản cũ chưa đổi theo #121; cần phiếu sửa hình.
- Dời số dòng ở các phiếu chưa xong có trỏ vào các bảng trên và ở tra cứu. Phiếu đã xong giữ số dòng cũ.

### 29/12 · A20–A28 đầy màn hình, bỏ trang riêng; hạn chế đổ bóng

Canvas phiên bản `1798520565-0dc5`. Chép lại A0, A1.1, A1.2, A5, A9, A15, A20–A28, B4, B5, `canvas.json`; cả 66 bảng của thư mục này khớp canvas từng byte. Sinh lại `van-ban/`. Canvas còn 11 bảng mẫu trang web (P-W02…P-W04, P-W14…P-W21) của làn web, không chép ở lượt này.

- **Trang nào giữ riêng** (A1.2 #119): Cần xử lý, Ý tưởng, Tiến độ là tab trong trang Truyện (A26 §1); Cài đặt của Truyện là hộp lớn mở từ ⋯ của Truyện (A0, A22 §3), Vai trò là một phần trong hộp (A20 §6); Lịch sử cấu trúc là bảng bên phải trang Truyện (A20 §5). Mục tiêu, Hành trình viết, Thuật ngữ bản dịch, Timeline là tab trong Soạn thảo, không có tiêu đề lớn hay nút «Quay lại vùng viết» (A25–A28). Lưu trữ, Kho ảnh, trang Quyển, hồ sơ Wiki giữ trang riêng.
- **Đầy màn hình:** A20–A28 rộng theo cửa sổ; trang viết cao hết vùng, các khung cách nhau một đường kẻ. Sửa nút phụ trông như bị khóa, tên thiết lập bị viền tròn, chữ nút ở A22 §1, đường trục gạch ngang nhãn ở A25.
- **Bóng đổ** (A1.2 #120, A1.1 hàng «Bóng đổ»): thẻ, trang giấy và khung trong bố cục chỉ có viền 1 px. Giữ bóng ở bìa Truyện, bìa Quyển, ảnh, kiểu trình bày Bàn nổi và lớp nổi (menu, dropdown, thông báo, hộp thoại, cửa sổ tách). Kiểu Trang giấy ở A0 bỏ bóng.
- **A22** chép bản đã bớt lặp (A1.2 #117), vì P-B78 (#778) đã gộp: bản thử sao lưu sang B4.
- **Chưa khớp với mã:** màn đã dựng theo bản cũ (P-B72, P-B78, P-B80, P-B81, P-E12…) chưa đổi theo #119, #120; cần phiếu sửa hình. A0 chưa có danh sách vai trò trong hộp Cài đặt của Truyện.
- Dời số dòng ở các phiếu chưa xong có trỏ vào các bảng trên và ở tra cứu §A, §C1. Phiếu đã xong giữ số dòng cũ.

### 25/12 · Hai ô chọn khi xóa, lưu trữ Quyển; chép A25

Canvas phiên bản `1798169362-92ee`. Chép lại A1.2, A20, A25, F7; 65 trong 66 bảng khớp canvas từng byte (khi đó còn A22). Sinh lại `van-ban/`.

- **A20 §1** theo [đặc tả 02/12 §3](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quyen-va-danh-so), A1.2 #118: hộp Xóa Quyển có ô «Nâng Timeline của Truyện lên Nâng cao để không ẩn gì»; hộp Lưu trữ cả Quyển có ô «Cho hồ sơ, ý tưởng, cảnh dự kiến đi theo Quyển». Cả hai bỏ trống sẵn, chỉ hiện khi Quyển có dữ liệu liên quan. Bản thảo đi theo lệnh đã chọn.
- **F7 §1:** ô nâng mức bỏ dấu sẵn cho khớp A20.
- **A25** chép bản đã bớt lặp (A1.2 #117), vì P-B70 (#796) đã gộp.
- **Để phiếu sau:** hai ô này không thuộc vòng đang duyệt của [P-B80](../phieu/P-B80-luu-tru-xoa-khoi-phuc.md) (#832). Lõi hiện luôn chuyển hồ sơ, ý tưởng, cảnh dự kiến về Truyện (P-A60 Bất biến 4). Số dòng A20 trong P-B80 dời 3 dòng từ mục 2 trở đi.

### 24/12 · Kiểm tra trong lúc viết, bớt thiết kế lặp, bốn chỗ hai cách làm

Canvas phiên bản `1798123671-83e7`. Chép lại A0, A1.1, A1.2, A5, A7, A8, A13, A20, A21, A23, A24, A26–A28, F5, F7, F9, P10, P10b, `canvas.json`; 64 trong 66 bảng khớp canvas từng byte. Sinh lại `van-ban/`.

A22 và A25 chép sau: A25 ngày 25/12, A22 ngày 29/12.

- **A0 · Kiểm tra** (A1.2 #115): năm mục (Lượng chữ, câu, đoạn; Thành phần văn bản khi có chọn bộ định dạng; Từ lặp gần nhau; Độ dài câu và đoạn; Từ khóa Wiki), Bỏ qua ở chỗ này / Chương này / cả Truyện, mở được thành khung phụ; ngưỡng theo ngôn ngữ ở Cài đặt › Soạn thảo. Ghi chú và Mệnh đề không còn ở Kiểm tra. Các số ngưỡng là đề xuất, chưa vào `tham_so_mac_dinh.toml`.
- **A1.2 #116:** hai khung phụ chỉ mở khi đủ chỗ (chính ≥ 560 px, mỗi phụ ≥ 320 px); không đủ thì đề xuất mở ở tab mới. Chưa áp vào A0.
- **Bớt 6 bản thử lặp** (A1.2 #117; 33 còn 27): tên bảng và số mục giữ nguyên, chỗ bỏ có lời chỉ sang nơi xem. A20 §3 → A26 §1; A23 §2 → A23 §1; A23 §4 → A8; A24 §4 → A13 §2; A25 §4 → A5; A26 §3 → A26 §1 và A5. Tình huống chung (trống, tải, lỗi, chỉ đọc, khóa) vẽ một nơi ở **A1.1 §6**; mục «Tình huống chung» của các bảng đã chép đổi tên «Tình huống của màn này», chỉ còn phần riêng.
- **Bốn chỗ hai cách làm** (A1.2 #118): Xóa Quyển chỉ bỏ nhóm (A20 §1 theo F7 §1); Mục tiêu viết một hộp cho hai mức (A26 §2, A27); «Mục tiêu chương» đổi tên «Độ dài chương dự kiến» (A0, P10, P10b; khóa `goal` giữ nguyên); mâu thuẫn dữ liệu và hồ sơ trùng vào Cần xử lý; tên dịch duyệt ở A28, «Cho vào gói» theo người nhận ở A26 §2.
- Đặc tả sửa theo: 09 M6 (nơi hiện cảnh báo mệnh đề), 16 (lối vào Gộp hồ sơ).
- Số dòng dời ở các phiếu chưa xong có trỏ vào các bảng trên (P-B72, P-B80, P-B82, P-B86, P-D07, P-M67) và ở tra cứu §A, §C1, §D. P-B76 đang có PR mở (#777) nên không sửa: trong bản mới, A24 §5 ở dòng 121–143 (`van-ban`), `S_w` ở 592–625, `sItem` của A0 ở 4464–4492.
- **Lệch đã chốt 23:42:** Quyển còn bản thảo thì bản thảo về Truyện như F7 và A20; [P-B80](../phieu/P-B80-luu-tru-xoa-khoi-phuc.md) đã sửa, lõi ở [P-A66](../phieu/P-A66-xoa-quyen-con-ban-thao.md).

### 23/12 · Logo chính thức; phân loại vùng cần thu nhỏ

Canvas phiên bản `1798042426-8033`. Chép lại A0, A1.0, A1.1, A1.2, A5, A19–A28, B1–B5, `canvas.json`; thêm A29; `bang/` khớp canvas từng byte (66 bảng). Sinh lại `van-ban/`.

- **A29 Logo Lilikan** (bảng mới, trang Tổng quan): logo chính thức là mẫu 09 «Lili gáy sách», chữ đi kèm Be Vietnam Pro (chủ dự án chốt 23/12, A1.2 #113). Bản đủ khung 64 cho cỡ trên 24 px, bản nhỏ khung 16 cho cỡ từ 24 px trở xuống; mã màu nền sáng, nền đậm; khoảng trống quanh dấu. Mười một mẫu khác giữ để tra, không dùng.
- **A0** (sửa theo neo, §8.3) và 18 bảng khác: logo thay chữ L có chấm ở thanh điều hướng, dải tiêu đề 22 px, màn khởi động và màn chưa mở kho (A19).
- **Logo là nút vào Thư viện** (A1.2 #114, A1.1 §2): bỏ icon kệ sách và ô logo riêng trên thanh điều hướng ở A0, A1.1, A20–A28, B1–B5; logo 28 px ăn màu như icon khác, tên và nhãn vẫn là «Thư viện». Dải tiêu đề giữ logo, không bấm.
- **A1.2 #112:** 17 vùng cần thu nhỏ chia 5 nhóm (trục và làn, cây, làn có điểm rẽ, lưới, mạng), 7 trường hợp riêng, 7 phần dùng chung; sửa chỗ ghi nhầm ma trận A23 là §4 «người × lượt». Chưa áp, chờ chốt phạm vi.
- `tools/design_to_text.py` ghi «(logo)» ở chỗ có logo, nên số dòng `van-ban/` không dời khi chữ L bị thay.
- Phiếu `P-B60`, `P-B77`: dời số dòng trỏ vào HTML. `P-B59`, `P-B75` đang có PR mở nên không sửa: số dòng của chúng trong B1 lệch 2, trong A0 lệch 2 đến 5 (lùi lên).
- Chưa làm: logo và nút Thư viện trong mã (`app/src/app/Navbar.svelte` còn ô chữ L và icon riêng) và tệp icon của app (cần phiếu); tra trùng nhãn hiệu trước khi công bố.

### 22/12 tối · Hàng tab lớn thay ô Xem; kiểm kê vùng cần thu nhỏ

Canvas phiên bản `1797939879-0320`. Chép lại A0, A1.1, A1.2, A26, A27; `bang/` khớp canvas từng byte. Sinh lại `van-ban/`.

- **A0** (sửa theo neo, §8.3): thanh mục con ở đầu mọi nhóm Cài đặt luôn là hàng tab 44 px như nhóm Thư viện, bỏ nhánh dropdown khi từ 4 mục (Giao diện).
- **A26, A27:** Theo Chương, Kho sẵn sàng, Lịch đăng, Lần đăng (Tiến độ) và Phiên, Cột mốc, Mục tiêu, Tiến độ, Sản lượng (Hành trình viết) thành hàng tab dưới tiêu đề, thay ô «Xem».
- **A1.1 §4:** ngoại lệ 08/12 nối thêm mục con Cài đặt, Tiến độ, Hành trình viết; kiểu xem của cùng nội dung vẫn là bộ chọn. **A1.2 #111** ghi quyết định; F9 (Nhóm), A10 (Nhóm gói) chưa đổi.
- **A1.2 #112:** kiểm kê 17 vùng canvas, sơ đồ, bảng rộng chưa thu nhỏ được để xem tổng quát (7 trục và làn, 6 sơ đồ, 4 bảng); đề xuất bộ thu phóng chung; chưa áp, chờ chốt phạm vi.
- Phiếu `P-B40`, `P-B68`, `P-B69`, `P-B72`, `P-B73`, `P-B81`, `P-B86`: Mục lục đọc trỏ dòng A1.2, A26 đã dời. Tra cứu §A (A1.2), §C1 (A26, A27), dòng Thứ tự ghép A1.2 §4.

### 22/12 chiều · Ghép A22 vào A0; thêm A27 Mục tiêu theo kỳ, A28 Thuật ngữ bản dịch

Canvas phiên bản `1797934975-45c6`. Chép lại mọi bảng và `canvas.json` (sha256 `50cc3987…`); `bang/` khớp canvas từng byte (65 bảng). Sinh lại `van-ban/`.

- **A0 · ghép A22** (bản `1797929531-adb1`, P-T21 mục 3): trang Công cụ và kiểm tra phủ lên trang đang mở thay hộp Công cụ nâng cao (Phạm vi Truyện / Quyển, «Theo Truyện / Khác Truyện», 10 công cụ có mức và công tắc, xem trước Bật / Tắt / Đổi / Giữ có Hoàn tác); mọi lối bật công cụ (Thêm công cụ, Gắn cảnh ở Cơ bản, chip Bộ công cụ, ⋯ trang Truyện, Ngang / Làn ở tab Timeline, dải báo Wiki × Timeline) mở trang hoặc xem trước; ray ẩn Timeline, Ý tưởng khi mô-đun tắt. Cài đặt › Soạn thảo: Bộ định dạng vai trò, Tô vai trò, Mặc định cho Truyện mới (Bộ danh sách của Thư viện, Cách viết, Gói đặc thù, Tinh chỉnh). Cài đặt › Dữ liệu › Hoạt động và thống kê: khối Thống kê sử dụng. Trợ giúp: Thư viện chức năng, Phím tắt. Trang Cài đặt của Truyện. A1.2 #109; F5 lượt 15 (N3, N9: 13 việc xong, 9 việc một phần). Lần này gửi lại cả tệp A0 thay vì sửa theo neo (thiet-ke-man §8.3); canvas khớp bản giữ trước khi gửi, không ghi đè sửa đổi nào.
- **A27 Mục tiêu theo kỳ** (P-T21 mục 1, theo P-M29): Hành trình viết › Xem › Mục tiêu; thẻ theo kỳ luôn ghi chỉ tiêu, đơn vị, kỳ; ô ngày bảy cách hiện, bốn cách không tính là chưa đạt; Tạo mục tiêu, Đổi chỉ tiêu (đầu kỳ kế tiếp, hôm nay, ngày khác; kỳ bị cắt chia theo số ngày, làm tròn lên; một lần hẹn), Tạm dừng, Tiếp tục, Ghim, Lưu trữ.
- **A28 Thuật ngữ bản dịch** (P-T21 mục 2, theo P-M30): tab Thuật ngữ theo cặp ngôn ngữ; Đề xuất, Đã duyệt, Từ chối; mục mới luôn là đề xuất; gắn hồ sơ Wiki; tên lệch Wiki hiện cả hai; hồ sơ chưa có tên đích; không chép về Wiki; ẩn khi lang.term tắt.
- A1.0 thêm A27, A28; A1.2 #110. Tra cứu §C1 (A0, A27, A28), §B (hàng Cột công cụ), §A (dòng A1.2); §D đăng ký ở PR riêng.
- Phiếu `P-B40`, `P-B63`, `P-B74`, `P-B75`: Mục lục đọc trỏ dòng A0, A1.2 đã dời do ghép A22 và hàng #109, #110.
- **Chưa làm:** P-T21 mục 4–8; F1, F2, F4, F5 chưa có hàng cho A27, A28.

### 22/12 · Gộp bảng T thành A20–A26; A0 thêm Liền khung, tab Tìm kiếm và Cài đặt; quyết định #92–#108

Canvas phiên bản `1797928071-7cbb`. Chép lại mọi bảng và `canvas.json` (sha256 `d380752d…`); `bang/` khớp canvas từng byte (63 bảng). Sinh lại `van-ban/`.

- **Bảng T gộp thành bảng A** (theo khuôn bảng A: bản thử tương tác, bảng và đặc tả, nguyên tắc, lối vào và số thao tác, ca kiểm): `A20` Lưu trữ, xóa và khôi phục (T09 + T13); `A21` Cấu trúc Truyện (T10); `A22` Công cụ, Cài đặt và Mặc định cho Truyện mới (T11 + T12, gộp A10); `A23` Wiki và Mệnh đề trong Soạn thảo (T14 + T15); `A24` Bảng lệnh, cửa sổ, phiên bản và nhánh (T16 + T20); `A25` Timeline và thời gian (T17); `A26` Cần xử lý, Ý tưởng, Tiến độ và Hành trình viết (T18 + T19). Bỏ khỏi bản sao: `T09`, `T10`, `T11`, `T12`, `T15`, `T16`, `T20` và khung trống `Artboard-ayql` (canvas đã xóa). Thêm ghi chép nháp `P-doi-chieu-F-1812` (đối chiếu 5 phiếu T với F1–F9).
- **A0 · Soạn thảo:** tùy chọn «Khoảng cách giữa các khung» (Có khe / Liền khung): Liền khung chỉ cách nhau đường kẻ 1 px, bỏ bo góc và bóng; cũng bật được ở menu Bố cục của tab. Khung đang chọn không còn viền focus, thay bằng chấm màu nhấn ở đầu khung. Tab mở trong Soạn thảo (Wiki × Timeline, Timeline…) bỏ đường dẫn và tiêu đề lớn, chỉ giữ dòng phạm vi.
- **A0 · Tìm kiếm và Cài đặt mở thành tab Soạn thảo:** nút «Mở thành tab Soạn thảo» ở hai trang, nhóm «Trang ứng dụng» trong menu ＋ tab, thiết lập «Mở Tìm kiếm và Cài đặt vào» (Trang riêng / Tab Soạn thảo).
- **A0 · ray, thanh trạng thái, phím:** ray bỏ ô Mệnh đề (quyết định 18/12), thêm bảng Ý tưởng (ghi nhanh, Chương này / Cả Truyện, Gắn, Mở trong Thư viện); thanh trạng thái thêm Cần xử lý (mặc định bật), Mục tiêu, Ý tưởng (mặc định tắt), mục Ngôn ngữ chỉ hiện khi Truyện có bản dịch. Danh mục phím thêm Ctrl+U, Ctrl+K, Ctrl+Shift+I, Ctrl+Shift+O, Ctrl+Shift+K. «Công cụ nâng cao» đổi tên «Công cụ và kiểm tra» (A0, F9).
- **A1.2 #92–#108:** các mục đã chốt từ lượt rà 22/12, gồm: Liền khung (#98), Tìm kiếm và Cài đặt thành tab (#99), câu hỏi đã có đáp án trong đặc tả (#100: Arc và cảnh vào Lưu trữ theo 09 KHO-06, LT-05; gộp hồ sơ dưới 40 cần xác nhận lần hai; giới hạn ảnh theo `anh_byte_toi_da`, `anh_canh_toi_da`; `timeline_kind`…), Lịch sử cấu trúc hoàn tác qua phiên (#101), sao lưu ra gói (#102), trùng tên khi nhập có bốn lựa chọn Gộp, Đổi tên, Giữ cả hai, Hủy (#103), Viết tiếp qua Ctrl+P Enter (#105), lịch đăng theo đích (#108). Mỗi bảng A20–A26 có hai danh sách «Đã chốt theo đặc tả (rà 22/12)» và «Đã chốt 22/12 theo đề xuất».
- **F1–F6, F9, A11:** khoảng 45 chỗ trỏ bảng T đổi sang A20–A26; F5 ghi lượt 14; A11 bỏ «30 ngày» (cảnh vào Lưu trữ). Phiếu `P-A50`, `P-A51`, `P-A52`, `P-B57`, `P-B58`, `P-B60`, `P-B51`, `P-B40` và [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) (§A1, §C1, §D) sửa theo bản chép này.
- **Chưa làm:** A22 chưa ghép vào A0 (F5 N3); B4 chưa có các thiết lập mới; F4 chưa đo A20–A26; A8, F27 theo quyết định 18/12. A1.2 có thẻ lệch cân từ trước (không do lượt này).

### 17/12 tối · Bảng T vẽ lại từ mẫu nháp; A0 ghép Lưu trữ; dọn trang nháp

Canvas phiên bản `1797521026-cef4`. Chép 16 bảng đổi và `canvas.json` (sha256 `ec223b81…`); bỏ 6 bảng nháp `P-T08`, `P-T11`, `P-T12`, `P-T15`, `P-T16`, `P-T20` (PR mẫu #306, #307, #308, #310, #311, #313 đã đóng). `bang/` khớp canvas từng byte (63 bảng). Sinh lại `van-ban/`.

- **Bảng T vẽ lại (Trang tổng):** `T09` Xóa, lưu trữ và khôi phục; `T10` Chọn đích, xem trước và xác nhận; `T11` Bộ công cụ theo phạm vi; `T12` Cài đặt còn lại; `T15` Mệnh đề trong Soạn thảo; `T16` Bảng lệnh và cửa sổ; `T20` Phiên bản và nhánh. Mỗi bảng lấy luồng của mẫu P-T, dựng lại theo thiết kế chính: khung A0 chạy thử, 5 chủ đề, chỉ dùng điều khiển A1.1 §4; cuối bảng có «Lối vào, số thao tác và chỗ ghép vào A0», «Ghép vào A0», «Còn chờ chốt». `T11`, `T12`, `T16` thay bản tách 17/12 chiều. Chưa ghép A0, trừ T09.
- **A0 ghép T09:** Thư viện có nhóm **Lưu trữ** (lọc Loại, Truyện; 24 mục mỗi trang; Khôi phục kèm Hoàn tác; Xóa vĩnh viễn; hộp «Bến đợi» khi mục cha cũng đang lưu trữ), tab Lưu trữ ở trang chủ; lệnh Lưu trữ trong menu tài liệu và menu ⋯ của Thư viện báo toast có Hoàn tác, Mở Lưu trữ. Dòng A0 đổi: [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) §B, §C1 và phiếu P-T11 đã sửa.
- **Ba quyết định 17/12** (đã ghi ở repo): Thư viện 24 mục mỗi trang (A0 chọn 12/24/48, P10b «Tự chọn · 24»); `#` trong Bảng lệnh là tìm thẻ (A11 §1, §3; A3 F19); bỏ Ctrl+Alt+N khỏi danh mục phím của A0.
- **F5, A1.2:** bỏ số PR mẫu đã đóng; dòng nhóm ghi «mẫu cũ ở trang Thiết kế nháp, vẽ lại theo phiếu». Hai bảng này **chưa** cập nhật theo các bảng T mới (F5 N1, N2, N3, N5, N8, N9, N11; A1.2 §4 hàng 30); A1.2 #57 còn ghi «# Chương».
- **A1.0:** 6 trang, 62 bảng; Trang tổng 23 bảng; trang nháp còn ghi chép `P-kiem-tra-7-phieu`. Canvas có thêm «Page 7» với một khung trống (`Artboard-ayql`).

### 17/12 · Rà soát F5 và các trang F; đo lại F4; dọn canvas

Canvas phiên bản `1797472615-e7f8`. Chép lại mọi bảng và `canvas.json` (sha256 `9117b9c8…`); `bang/` lại khớp canvas từng byte. Thêm `T11`, `T12`, `T16` (trang tổng, tách từ mẫu nháp, chưa ghép A0) và 6 bảng nháp `P-T08`, `P-T11`, `P-T12`, `P-T15`, `P-T16`, `P-T20` (trang Thiết kế nháp, bản của PR #306, #313, #308, #307, #310, #311). Bỏ `A1-2-Quyet-dinh-va-lo-trinh-ban-sao`. Sinh lại `van-ban/`.

- **F5** (159 việc, 18 xong, 33 Chưa có): mỗi việc ghi ba dòng Đã có (bảng, trang, mục), Thiếu (loại phần thiếu), Cần làm. Rà với F2, F3, F4, F6, A1.2 §4 và các quyết định Wiki linh hoạt (17 §6.9, P-T04): thêm việc bỏ sót (nhãn «mới 17/12»), sửa nhãn và nội dung (nhãn «sửa 17/12»); Tìm toàn kho về Một phần (còn lượt rà chiều 15/12). Thêm 4 việc «Sửa lại» theo số đo F4 mới.
- **F4 đo lại 17/12** trên bộ chạy canvas, cùng cách đếm như 02/12; đích nhỏ tính theo vùng bấm thật. 44 màn A0: 4 Ngợp, 20 Dày, 20 Thoáng (trước 8 / 17 / 19). Cột Wiki theo thẻ đã rời ray, đo cột Mệnh đề thay. 16 khung mẫu đo lại; A19, T11, T12, T16 và bảng nháp không có khung từ 20 điều khiển.
- **F1, F2, F3, F6, F9:** trỏ thêm T11, T12, T16, A19; F3 bỏ M04, M05, ô Xóa trỏ mẫu A3 F24, §3 viết lại; F6 cột nhóm khớp F5, tiêu đề sửa; F9 danh mục 47 chức năng.
- **A1.0** dựng lại theo canvas: 6 trang, 63 bảng. **A1.2:** §4 thêm hàng 25–30 (B4, A15, A16–A17, A18, A19, T11/T12/T16), các hàng «còn: …» ghi nhóm F5; §1 thêm #88 (mức mặc định bản mẫu A0: Kết hợp), #89 (đổi tên trang, xóa bản sao), #90 (mã F27), #91 (Theo dõi).
- **A4:** bảng chọn biểu tượng đổi mã F24 thành F27 (F24 là Xóa và hoàn tác của A3).
- **A9, A0:** trường ghim lên khung tài liệu gọi là **Theo dõi** (nhóm «Đang theo dõi», nút «Theo dõi ở khung tài liệu», phím P). «Ghim» giữ cho revision, mốc ghim và lệnh ghim trên thanh định dạng.
- **Trang «Đã ghép vào A0»** đổi tên thành «Đã ghép và bảng nguồn»; bảng giữ nguyên chỗ.
- Số dòng trong [tra-cuu-thiet-ke.md](../quy-trinh/tra-cuu-thiet-ke.md) và P-T16 đã sửa theo bản chép này (A1.2 §4, §5; F5 nhóm N7).

### 16/12 chiều · Trang F theo B4, B5; biểu đồ Tìm kiếm; thanh theo chủ đề

Canvas phiên bản `1797408574-7b73`. Chép A0, A1.2, B5 và F1–F7, F9; sinh lại `van-ban/`. Các bảng khác và `canvas.json` vẫn khớp canvas.

- **F1–F7, F9 theo B4, B5:** Tìm toàn kho đã ghép A0 (F1, F2: Có chỗ, còn thiếu; F5 N10: Đã xong). Phục hồi toàn Thư viện, Nhập gói, Nhập tệp, Xuất Markdown trỏ tới B4 (Cài đặt › Dữ liệu); Phục hồi chỉ tạo kho mới, gói một Truyện đi qua Nhập gói (F6, F7 sửa theo). Xuất Word, EPUB, PDF vẫn Chưa có. F4 đo lại trang Tìm kiếm và thêm khung B4. Số đếm tổng quan của F1, F2, F4, F5, F6 tính lại; F5 chú giải thêm nhãn Đã xong.
- **A0, B5 · biểu đồ đoạn khớp (Tìm kiếm › Nâng cao):** cả dải là một nút; bấm chọn Chương có khớp gần nhất, rê hiện tên Chương, ←/→ đi qua các Chương có khớp, Home/End. Trước: 119 nút rộng khoảng 5 px. Màn Nâng cao 160 → 42 điều khiển, đích nhỏ 120 → 1.
- **A1.2 #87 và mục 5 · thanh theo chủ đề (chốt 16/12):** kiểu thanh đi kèm chủ đề, không có thiết lập riêng. Sáng, Tối: Đậm theo tông; Giấy ấm, Ngà, Đồng cỏ: Nhạt cùng nền (thanh một bậc tối hơn nền có đường kẻ, mục đang mở và logo là ô màu nhấn, toast màu chữ, nút chính màu nhấn). Mục 5 có lưới so 5 biến thể × 5 chủ đề, xem lớn và bảng tương phản.
- **A0 · năm chủ đề:** bộ `TOKENS` theo bản chốt; thêm biến `--logoInk`, `--railLine`, `--toast`, `--onToast`. Dải tiêu đề cửa sổ theo màu thanh. Các bảng khác chưa đổi màu thanh.

### 16/12 · F5 lô 1 · N7 Gọn màn Soạn thảo

Canvas phiên bản `1797405458-79fa`. Chỉ đổi A0 và F5; các bảng khác và `canvas.json` vẫn khớp canvas từng byte như lần 15/12.

- **A0** (sha256 `464d120b…`), vùng viết, số đo F4 làm chuẩn:
  - Bỏ hàng đầu trang khi có thanh tab: đường dẫn ở thanh tiêu đề cửa sổ, trạng thái lưu ở thanh trạng thái (lên hàng tab khi lỗi, đang lưu hoặc thanh trạng thái ẩn). Phiên bản, Chế độ viết, ⋯ lên hàng tab; 5 nút bố cục thành một dropdown. Thanh định dạng: dưới 1080 px chỉ còn biểu tượng, dưới 760 px ẩn Hoàn tác, Làm lại và lệnh ghim.
  - Mục lục: nút ⧉ chỉ hiện khi rê hoặc focus dòng; Quyển không chứa Chương đang mở thu thành một dòng.
  - Đơn giản: ẩn khay công cụ; thanh trạng thái còn trạng thái lưu (và lỗi sao lưu).
  - Tìm và thay: Phân biệt hoa thường, Cả từ vào menu ⋯; ô Thay mở bằng nút Thay… (Ctrl+H mở sẵn).
  - Menu Thêm: hai cột theo nhóm, nút ghim hiện khi rê hoặc focus; bỏ Tập trung (đã ở Chế độ viết, F11) và Hai trang giấy.
  - Wiki × Timeline: Góc nhìn, Qua mắt nhân vật, Cột gom vào nút Hiển thị. Mệnh đề: ô không còn là nút, bấm cả hàng để chọn người, cột bên hiện lịch sử.
  - Tab có từ 2 khung: cột công cụ đóng mặc định, nhớ riêng theo tab.
  - Số điều khiển nhìn thấy (trước → sau): Soạn thảo mở Tài liệu 82 → 65, đóng cột 48 → 43, menu Thêm 25 → 13, thanh tìm 10 → 6, Đơn giản 43 → 26, tab Tra cứu 89 → 50, tab Mệnh đề 58 → 40.
- **F5:** N7 đánh dấu xong 16/12, mỗi mục có ghi chú số đo.

### 15/12 · Đồng bộ toàn bộ canvas (B4, B5, N12, thanh cuộn)

Canvas phiên bản `1797323672-45cb`. Chép lại mọi bảng và `canvas.json` (sha256 `6422c2a7…`); `bang/` lại khớp canvas từng byte, có thêm `B4` và `B5`. Mục 15/12 trước (B4, B5 chưa có bản sao) đã xong. Thay đổi so với bản sao 11/12, ngoài các lượt đã ghi ở phiếu:

- **B4 · Cài đặt › Dữ liệu** (sha256 `422d88a1…`, [P-T05](../phieu/P-T05-thiet-ke-canvas-sao-luu-nhap-xuat.md)) và **B5 · Tìm toàn kho** (sha256 `5889e05a…`, [P-T06](../phieu/P-T06-thiet-ke-canvas-tim-toan-kho.md)): bản có lượt rà chiều 15/12 của TL.
- **A0** (sha256 `78f549f3…`): trang Tìm kiếm ghép lại từ B5 bản 15/12 sáng (chưa có phạm vi Thư viện và các điều kiện ẩn của lượt rà chiều; theo B5 khi khác nhau). Hộp Công cụ nâng cao còn 4 cỡ chữ, mỗi thẻ một dòng theo mức đang xem. Wiki × Timeline › Chủ thể thành dropdown có ô lọc; cột ngoài phạm vi rộng 26 px; kéo lưới thì thông báo và chú giải đứng yên. Cài đặt › Giao diện › Chung thêm **Thanh cuộn**: Gọn (mặc định), Hiện khi rê, Ẩn; chế độ Tương phản của Windows luôn hiện thanh.
- **F5 lô 1 · N12 quét quy tắc chung** (đánh dấu xong trên F5):
  - Đích bấm tối thiểu 24 px ở A0, A7–A9, A12–A18, B5: nới vùng bấm, giữ hình. A16, A17 bỏ chấm cách nhau dưới 24 px (giữ neo, chấm lớn), gộp nhãn cảnh sát nhau (4.1–4.3) và dấu sự kiện lặp. Còn lại chữ đã gán trường trong bài A15: đích trong dòng chữ, được miễn.
  - A8 Gắn với, Người nói, Người nhận thành dropdown có ô lọc và nhóm; bỏ cửa sổ danh sách giữa màn.
  - A6 bảng Timeline kéo được (quy tắc #71). A15 mục trống thu thành một dòng có «+ thêm» (Q-10). Trang-thai §5 bỏ nút chọn gốc.
- **Thanh cuộn gọn** ở mọi bảng trừ trang Đã ghép vào A0: 8 px, không mũi tên, màu theo chủ đề.
- Chưa đổi: `vi.json`, P10b (danh mục cài đặt, ở trang Đã ghép vào A0, chưa có dòng Thanh cuộn).

### 11/12 · Đồng bộ toàn bộ canvas

Canvas phiên bản `1796984890-b3ff`. Chép lại mọi bảng và `canvas.json` (sha256 `9c565e76…`); từ nay `bang/` khớp canvas từng byte. Phiếu đang làm không phải đọc lại, trừ chỗ ghi dưới.

- **A0** (sha256 `72d4bb09…`): gắn dải khung cửa sổ riêng theo A19 §1 (dải 36 px màu `--rail`, tiêu đề chỗ đang ở, ba nút Ẩn, Phóng to / Thu gọn, Đóng; Tập trung 1, 2 ẩn dải, chạm mép trên hiện lại). Thanh điều hướng bên trái thì dải bỏ dấu L, tiêu đề lùi vào `--navW` + 16 px. Phần bìa 2:3 và Cột / Lưới ở mục 09/12 dưới giữ nguyên.
- **A1.1, A1.2:** thêm ngoại lệ 08/12 vào quy tắc chọn một (A1.2 #70): hàng mục lớn (nhóm Thư viện, mục khác ở trang chủ Thư viện, mục của Truyện và Quyển) là điều hướng giữa các phần nên giữ hàng tab, cuộn ngang khi hẹp.
- **F5:** thay bằng bản đợt hai: 16 nhóm, 126 việc có nhãn mức (Chưa có 36, Toast 18, Bảng riêng 37, Một phần 12, Sửa đường 5, Sửa lại 17, Quyết định 1), thêm nhóm N15 Trang của mô-đun chưa có bảng. Câu "M03… đã gỡ khỏi canvas" trên F5 là trạng thái ngày 08/12; năm bảng này đã đưa lại ngày 09/12 (dòng dưới).
- **Mới ở trang Đã ghép vào A0:**
  - M03, M03b, M06, M07, M08: bảng nguồn chưa ghép, bản 02/12 trước khi chia lại mô-đun, chỉ để tham khảo (đưa lại ngày 09/12).
  - B1 Thư viện, B2 Chi tiết Truyện, B3 Chi tiết Quyển: trang tĩnh tách từ A0, dữ liệu mẫu, không có logic bấm thử. B2 gọi hai kiểu xem Quyển là "Bìa / Danh sách", A0 gọi "Cột / Lưới"; theo A0 khi khác nhau.

### 09/12 · Thư viện và trang Truyện (A0)

Canvas phiên bản `1796777652-0773`. Bản sao `bang/A0-Trang-tong.dc.html` chép lại từ canvas (sha256 `ee463c3a…`). Phần đổi sinh khi chạy nên `van-ban/A0-Trang-tong.md` gần như không đổi; chi tiết ghi ở đây. Phiếu nhận: [P-B20](../phieu/P-B20-thu-vien-va-trang-truyen-theo-canvas-0912.md).

- **Bìa tỉ lệ 2:3.** Thẻ Truyện trên Kệ: bìa theo tỉ lệ 2:3 thay cho cao cố định 118 px; lưới thẻ cột tối thiểu 156 px (trước 188 px), khoảng cách 18 px. Bìa lớn trang Truyện: 2:3 thay cho cao cố định 256 px.
- **Kiểu xem Quyển ở trang Truyện: Cột / Lưới.** Bộ chọn hai lựa chọn (nhóm radio "Kiểu xem Quyển") ở đầu mục Quyển, chỉ hiện khi Truyện có Quyển; mặc định Cột; nhớ lựa chọn.
  - **Cột:** mỗi Quyển có bìa nhỏ rộng 46 px, tỉ lệ 2:3, bên trái dòng tiêu đề. Bấm bìa mở trang Quyển; bấm tiêu đề mở hoặc thu danh sách Chương như trước.
  - **Lưới:** mỗi Quyển một thẻ (cột tối thiểu 150 px, khoảng cách 18 px). Bìa 2:3 có ba dòng: tên Truyện (nhỏ), "Quyển N" (lớn), tên Quyển hoặc "Chưa đặt tên". Dưới bìa: tên, dòng phụ, thanh tiến độ, chữ tiến độ, nút "+ Chương cuối Quyển N". Bấm bìa mở trang Quyển.
  - **Truyện chưa chia Quyển:** không có bộ chọn; bìa ghi "Một mạch", không bấm được (`aria-disabled`).
  - Bìa chưa có ảnh dùng màu chuyển của Truyện.
- **Hàng tab trong Thư viện không còn chuyển thành dropdown khi hẹp.** Ba hàng tab (nhóm Thư viện, mục khác trên Kệ, tab trang Truyện) luôn là hàng tab; hàng nhóm Thư viện cuộn ngang khi không đủ chỗ.

## Trang tổng

| Mã | Nội dung | HTML | Văn bản |
|---|---|---|---|
| A0 ⚙ | A0 · Trang tổng · navbar, thanh trạng thái, Thư viện kiểu Kệ (Truyện ở đầu, mục khác bên dưới) và trang Truyện, Timeline | [html](bang/A0-Trang-tong.dc.html) | [md](van-ban/A0-Trang-tong.md) (404 dòng) |
| A1.2 | A1.2 · Quyết định và lộ trình ghép · các chỗ đã chốt, hai cách trình bày Thư viện, thiết lập trong Cài đặt, thứ tự ghép | [html](bang/A1-2-Quyet-dinh-va-lo-trinh.dc.html) | [md](van-ban/A1-2-Quyet-dinh-va-lo-trinh.md) (244 dòng) |
| A6 | A6 · Mô phỏng gợi ý Wiki · chậu mai của ông Bảy · 5 nhân vật, 7 chương · phiên bản + nhóm + gợi ý theo lô · số liệu cần | [html](bang/A6-Mo-phong-goi-y.dc.html) | [md](van-ban/A6-Mo-phong-goi-y.md) (75 dòng) |
| A7 | A7 · Duyệt Wiki sau Chương · chậu cây vỡ ở Chương 20 · xuất hiện theo cảnh, hồ sơ mới, cập nhật, mệnh đề dùng chung, man | [html](bang/A7-Duyet-Wiki-sau-chuong.dc.html) | [md](van-ban/A7-Duyet-Wiki-sau-chuong.md) (80 dòng) |
| A8 | A8 · Mệnh đề không cần AI · chậu cây Ch.20–22, phù thủy, Đồ ma lệnh · danh sách và bộ lọc, lượt, ngụ ý, hai tầng, lồng, | [html](bang/A8-Menh-de.dc.html) | [md](van-ban/A8-Menh-de.md) (148 dòng) |
| A9 | A9 · Hồ sơ Wiki · kiểu Hiện đại (sửa tại chỗ, gõ nhanh, dòng thay đổi) và Cổ điển · 8 mục lớn, mục nhỏ tự tạo, khung tài | [html](bang/A9-Ho-so-Wiki.dc.html) | [md](van-ban/A9-Ho-so-Wiki.md) (130 dòng) |
| A10 | A10 · Trang chọn bộ công cụ · cách viết + 13 gói thể loại, cấu trúc, phát hành xếp lớp · tinh chỉnh 4 phần nền, 10 mô-đun có phụ thuộc | [html](bang/A10-Bo-cong-cu.dc.html) | [md](van-ban/A10-Bo-cong-cu.md) (62 dòng) |
| A13 | A13 · Phiên bản, nhánh và đăng tải · bản đồ Chương 12 (VI v1–v5 với 12 mốc gộp, nhánh C, EN v1–v3), bản chính chọn hoặc | [html](bang/A13-Phien-ban-va-luong-mo.dc.html) | [md](van-ban/A13-Phien-ban-va-luong-mo.md) (157 dòng) |
| A14 | A14 · Bộ định dạng vai trò · 11 ký hiệu (" ", nghiêng, - , Tên:, [ ], { }, \| \|, \ \, < >, *…*, / /) gán vai trò, 4 bộ có | [html](bang/A14-Bo-dinh-dang-vai-tro.dc.html) | [md](van-ban/A14-Bo-dinh-dang-vai-tro.md) (53 dòng) |
| A15 ⚙ | A15 · Soạn Wiki trong Soạn thảo · tab nhãn Wiki, Mục Wiki, Bản thảo / Điền trường, chuyển và sắp xếp mục giữa các khung, | [html](bang/A15-Soan-Wiki.dc.html) | [md](van-ban/A15-Soan-Wiki.md) (159 dòng) |
| A16 | A16 · Lịch hư cấu · bắt đầu từ “1”; nhiều bộ lịch theo khu vực; mốc thế giới và truyện bắt đầu; Cơ bản / Nâng cao; sự kiện lặp | [html](bang/A16-Lich-hu-cau.dc.html) | [md](van-ban/A16-Lich-hu-cau.md) (300 dòng) |
| A17 | A17 · Ba trường hợp thời gian · ×100 (nơi chốn), 1 = 100 ngày (lịch), trùng sinh (mạch kể) | [html](bang/A17-Thoi-gian-dac-biet.dc.html) | [md](van-ban/A17-Thoi-gian-dac-biet.md) (70 dòng) |
| A18 | A18 · Quan hệ Wiki × Wiki v3 · hai mức Cơ bản / Nâng cao · 16 họ, mạng, phả hệ, cấp bậc, cây kỹ năng, nơi chốn | [html](bang/A18-Quan-he-Wiki.dc.html) | [md](van-ban/A18-Quan-he-Wiki.md) (148 dòng) |
| A19 ⚙ | A19 · Khung cửa sổ riêng và sự cố (09/12) · thanh khung 36 px; P-B16 ba đường đóng, năm màn; P-B17 mở lần hai; màn Chưa mở kho; tham số `[cua_so]` | [html](bang/A19-Khung-cua-so-va-su-co.dc.html) | [md](van-ban/A19-Khung-cua-so-va-su-co.md) (187 dòng) |
| A20 ⚙ | A20 · Lưu trữ, xóa và khôi phục · gộp T09 + T13 theo khuôn bảng A: năm bản thử (Quyển và Lưu trữ, hồ sơ đang dùng, neo cần gắn lại, mở lại sau tắt đột ngột, hoàn tác cấu trúc) | [html](bang/A20-Luu-tru-xoa-khoi-phuc.dc.html) | [md](van-ban/A20-Luu-tru-xoa-khoi-phuc.md) (428 dòng) |
| A21 ⚙ | A21 · Cấu trúc Truyện · làm lại T10 theo khuôn bảng A: bốn bản thử (trang Quyển, trang Truyện, bản thảo, Kho ảnh) | [html](bang/A21-Cau-truc-Truyen.dc.html) | [md](van-ban/A21-Cau-truc-Truyen.md) (300 dòng) |
| A22 ⚙ | A22 · Công cụ, Cài đặt và mặc định cho Truyện mới · gộp T11 + T12 theo khuôn bảng A: ba bản thử (một danh sách công cụ cho mọi lối vào, Cài đặt › Soạn thảo có Mặc định cho Truyện mới, Cài đặt của Truyện) · đã ghép vào A0 22/12 | [html](bang/A22-Cong-cu-va-Cai-dat.dc.html) | [md](van-ban/A22-Cong-cu-va-Cai-dat.md) (426 dòng) |
| A23 ⚙ | A23 · Wiki và Mệnh đề trong Soạn thảo · gộp T14 + T15 theo khuôn bảng A: bốn bản thử (neo và Duyệt Wiki, rà cặp, soạn hồ sơ, tab Mệnh đề) | [html](bang/A23-Wiki-va-Menh-de.dc.html) | [md](van-ban/A23-Wiki-va-Menh-de.md) (271 dòng) |
| A24 ⚙ | A24 · Bảng lệnh, cửa sổ, phiên bản và nhánh · gộp T16 + T20 theo khuôn bảng A: bốn bản thử (Bảng lệnh, cột Phiên bản, khung Phụ và tab, bản đồ phiên bản) | [html](bang/A24-Lenh-cua-so-phien-ban.dc.html) | [md](van-ban/A24-Lenh-cua-so-phien-ban.md) (293 dòng) |
| A25 ⚙ | A25 · Timeline và thời gian · làm lại T17 theo khuôn bảng A: năm bản thử (tab Timeline, cảnh ở nơi viết, Timeline độc lập và đổi lịch, Wiki × Timeline, trục nhiều mạch) | [html](bang/A25-Timeline-va-thoi-gian.dc.html) | [md](van-ban/A25-Timeline-va-thoi-gian.md) (308 dòng) |
| A26 ⚙ | A26 · Cần xử lý, Ý tưởng, Tiến độ và Hành trình viết · gộp T18 + T19 theo khuôn bảng A: ba bản thử (Thư viện, Soạn thảo, Vào Cần xử lý) | [html](bang/A26-Theo-doi-quanh-Truyen.dc.html) | [md](van-ban/A26-Theo-doi-quanh-Truyen.md) (462 dòng) |
| A27 ⚙ | A27 · Mục tiêu theo kỳ · màn mới 22/12 theo P-M29: Hành trình viết › Xem › Mục tiêu, đổi chỉ tiêu, tạm dừng, ô ngày bảy cách hiện | [html](bang/A27-Muc-tieu-theo-ky.dc.html) | [md](van-ban/A27-Muc-tieu-theo-ky.md) (207 dòng) |
| A28 ⚙ | A28 · Thuật ngữ bản dịch · màn mới 22/12 theo P-M30: bảng theo cặp ngôn ngữ, Đề xuất / Đã duyệt / Từ chối, gắn hồ sơ Wiki, tên lệch Wiki | [html](bang/A28-Thuat-ngu-ban-dich.dc.html) | [md](van-ban/A28-Thuat-ngu-ban-dich.md) (192 dòng) |
| A29 ⚙ | A29 · Logo Lilikan · bản chính thức «Lili gáy sách», bản nhỏ, màu, khoảng trống; 12 mẫu đã xem | [html](bang/A29-Logo-Lilikan.dc.html) | [md](van-ban/A29-Logo-Lilikan.md) (64 dòng) |
| B4 ⚙ | B4 · Cài đặt › Dữ liệu (P-T05, gộp A20) · kho, sao lưu, phục hồi Toàn Thư viện, nhập gói và mục trùng, xuất Markdown, việc nền, bảng lỗi, đối chiếu | [html](bang/B4-Cai-dat.dc.html) | [md](van-ban/B4-Cai-dat.md) (322 dòng) |
| B5 ⚙ | B5 · Tìm toàn kho (P-T06) · Cơ bản và Nâng cao, kết quả theo Đoạn, Chương, Quyển có mẫu số, hồ sơ Wiki theo tên và bí danh, xem nhanh, đích khi mở theo P-C15 · đã ghép vào trang Tìm kiếm của A0 | [html](bang/B5-Tim-toan-kho.dc.html) | [md](van-ban/B5-Tim-toan-kho.md) (181 dòng) |

## Tổng quan

| Mã | Nội dung | HTML | Văn bản |
|---|---|---|---|
| A1.0 ⚙ | A1.0 · Mục lục · 6 trang, 66 bảng; các đầu mục trong từng trang (cập nhật 23/12) | [html](bang/A1-0-Muc-luc.dc.html) | [md](van-ban/A1-0-Muc-luc.md) (65 dòng) |
| A1.1 | A1.1 · Nền tảng chung · token màu 5 chủ đề, navbar, thanh trạng thái, 6 loại điều khiển, khối và thẻ thu gọn được | [html](bang/A1-1-Nen-tang-chung.dc.html) | [md](van-ban/A1-1-Nen-tang-chung.md) (174 dòng) |
| A3 | A3 · Form nhập liệu · ba tầng (phải điền · đoán sẵn · tùy chọn), bộ icon dùng chung, thành phần mới, 23 form (bản đầu A2 | [html](bang/A3-Form-thiet-ke-lai.dc.html) | [md](van-ban/A3-Form-thiet-ke-lai.md) (612 dòng) |
| A4 | A4 · Bộ icon gắn mục · 106 icon, 9 nhóm cho Timeline, Wiki, Ý tưởng · bảng chọn F27 · quy tắc | [html](bang/A4-Bo-icon.dc.html) | [md](van-ban/A4-Bo-icon.md) (163 dòng) |
| A11 | A11 · Các dạng cửa sổ · menu, popover có ô lọc, cửa sổ vừa, cửa sổ lớn (bộ duyệt 154 hồ sơ Wiki), bảng lệnh, xác nhận, x | [html](bang/A11-Cac-dang-cua-so.dc.html) | [md](van-ban/A11-Cac-dang-cua-so.md) (112 dòng) |
| A12 | A12 · Mẫu bộ chọn, bộ lọc · 11 mẫu chọn một (nút đoạn có icon, thẻ, Nhãn: giá trị, thanh nấc, ma trận, ô màu, bậc thang | [html](bang/A12-Mau-bo-chon.dc.html) | [md](van-ban/A12-Mau-bo-chon.md) (103 dòng) |
| Hệ thiết kế | Hệ thiết kế · token, chữ, thành phần | [html](bang/He-thiet-ke.dc.html) | [md](van-ban/He-thiet-ke.md) (56 dòng) |
| Trang | Trạng thái & ca khó · lỗi lưu, chỉ đọc, kho trống, khung phụ | [html](bang/Trang-thai.dc.html) | [md](van-ban/Trang-thai.md) (56 dòng) |
| Ke | Kế thừa từ Altair · giữ, đổi, bỏ | [html](bang/Ke-thua-Altair.dc.html) | [md](van-ban/Ke-thua-Altair.md) (104 dòng) |

## Đối chiếu lưu ý repo

| Mã | Nội dung | HTML | Văn bản |
|---|---|---|---|
| R1 | Đối chiếu thiết kế với lưu ý trong repo · đã sửa, đạt, còn mở | [html](bang/R1-Doi-chieu-luu-y.dc.html) | [md](van-ban/R1-Doi-chieu-luu-y.md) (50 dòng) |

## Luồng điều hướng

| Mã | Nội dung | HTML | Văn bản |
|---|---|---|---|
| F1 ⚙ | F1 · Sơ đồ điều hướng · từ thanh điều hướng tới từng màn hình, trạng thái và số thao tác | [html](bang/F1-So-do-dieu-huong.dc.html) | [md](van-ban/F1-So-do-dieu-huong.md) (83 dòng) |
| F2 ⚙ | F2 · Luồng thao tác chức năng · 79 chức năng, đường vào từng bước, hướng sửa | [html](bang/F2-Luong-thao-tac.dc.html) | [md](van-ban/F2-Luong-thao-tac.md) (31 dòng) |
| F3 ⚙ | F3 · Ma trận tạo, xem, sửa, xóa · 24 loại dữ liệu, thao tác còn thiếu và nơi đã thiết kế | [html](bang/F3-Ma-tran-CRUD.dc.html) | [md](van-ban/F3-Ma-tran-CRUD.md) (35 dòng) |
| F4 ⚙ | F4 · Mật độ màn hình · 44 màn A0 và 16 khung mẫu, đo lại 17/12 trên bộ chạy canvas: 4 Ngợp, 20 Dày, 20 Thoáng | [html](bang/F4-Mat-do-man-hinh.dc.html) | [md](van-ban/F4-Mat-do-man-hinh.md) (54 dòng) |
| F5 ⚙ | F5 · Nhóm việc · 159 việc (37 xong), 8 mục Chưa có; mỗi việc ghi Đã có (bảng, trang, mục), Thiếu (loại phần thiếu), Cần | [html](bang/F5-Nhom-viec.dc.html) | [md](van-ban/F5-Nhom-viec.md) (282 dòng) |
| F6 ⚙ | F6 · Phần chạm dữ liệu · đối chiếu tài liệu; mọi mục đã có quy tắc trong tài liệu, 9 mục chưa vẽ theo dõi ở F5 | [html](bang/F6-Du-lieu-chua-thiet-ke.dc.html) | [md](van-ban/F6-Du-lieu-chua-thiet-ke.md) (39 dòng) |
| F7 ⚙ | F7 · Xóa Quyển, lưu trữ Quyển, gộp hồ sơ, chuyển kho · quyết định 02/12 | [html](bang/F7-Xoa-Quyen-gop-ho-so.dc.html) | [md](van-ban/F7-Xoa-Quyen-gop-ho-so.md) (201 dòng) |
| F8 ⚙ | F8 · Các ca dữ liệu còn lại · đánh số theo loại Chương, xóa Chương, gỡ quan hệ, bỏ lịch, nhập tệp | [html](bang/F8-Ca-du-lieu-con-lai.dc.html) | [md](van-ban/F8-Ca-du-lieu-con-lai.md) (123 dòng) |
| F9 ⚙ | F9 · Thư viện chức năng · thống kê sử dụng, gửi về trang quản lý, nhật ký cá nhân | [html](bang/F9-Thu-vien-chuc-nang.dc.html) | [md](van-ban/F9-Thu-vien-chuc-nang.md) (73 dòng) |

## Đã ghép và bảng nguồn

| Mã | Nội dung | HTML | Văn bản |
|---|---|---|---|
| A5 | A5 · Wiki × Timeline · trạng thái, quan hệ, người biết theo mốc · góc nhìn Sự thật / Độc giả / POV / nhân vật · chạy thử · đã ghép vào A0 | [html](bang/A5-Wiki-x-Timeline.dc.html) | [md](van-ban/A5-Wiki-x-Timeline.md) (161 dòng) |
| Main ⚙ | Vỏ ứng dụng bản đầu · Thư viện kiểu Tủ sách đã thành tùy chọn trong A0 (giữ làm lịch sử) | [html](bang/Main.dc.html) | [md](van-ban/Main.md) (72 dòng) |
| L1 ⚙ | Vỏ ứng dụng tùy chỉnh · thiết lập đã chuyển vào Cài đặt của A0 (giữ làm bản xem trước) (chạy thử) | [html](bang/L1-Vo-tuy-chinh.dc.html) | [md](van-ban/L1-Vo-tuy-chinh.md) (8 dòng) |
| L2 ⚙ | Soạn thảo nhiều tab · đã ghép vào A0 (tab, 5 bố cục, khung Chính / Phụ / Tài liệu) (chạy thử) | [html](bang/L2-Studio-nhieu-tab.dc.html) | [md](van-ban/L2-Studio-nhieu-tab.md) (22 dòng) |
| Quy tắc bố cục | Quy tắc bố cục · thanh, vai trò khung, tab, chủ đề, kiểu trình bày, ngôn ngữ (thiết lập đã vào Cài đặt của A0) | [html](bang/L3-Quy-tac-bo-cuc.dc.html) | [md](van-ban/L3-Quy-tac-bo-cuc.md) (157 dòng) |
| T1 ⚙ | Bộ công cụ soạn thảo · đã ghép đủ vào A0 (thanh định dạng, Thêm có ghim, lưới Công cụ nâng cao) | [html](bang/T1-Bo-cong-cu.dc.html) | [md](van-ban/T1-Bo-cong-cu.md) (33 dòng) |
| T2 | Quy tắc bộ công cụ · tầng lệnh, ma trận, thu gọn, ghim, bàn phím | [html](bang/T2-Quy-tac-bo-cong-cu.dc.html) | [md](van-ban/T2-Quy-tac-bo-cong-cu.md) (107 dòng) |
| Cột công cụ ⚙ | Cột công cụ · đã ghép đủ vào A0 (ray, Bản thảo phụ, Timeline cột, Wiki theo thẻ, Thêm công cụ) | [html](bang/T3-Cot-cong-cu.dc.html) | [md](van-ban/T3-Cot-cong-cu.md) (42 dòng) |
| T4 | Quy tắc cột công cụ · 7 bảng, Timeline cột, phím tắt, cập nhật tài liệu | [html](bang/T4-Quy-tac-cot-cong-cu.dc.html) | [md](van-ban/T4-Quy-tac-cot-cong-cu.md) (63 dòng) |
| P10 ⚙ | P10 · Cài đặt bản trước · đã làm sạch vào A0 Trang tổng (chạy thử) | [html](bang/P10-Cai-dat.dc.html) | [md](van-ban/P10-Cai-dat.md) (36 dòng) |
| P10b | Danh mục cài đặt · nguyên tắc, khóa, nơi lưu, mốc, cập nhật tài liệu | [html](bang/P10b-Danh-muc-cai-dat.dc.html) | [md](van-ban/P10b-Danh-muc-cai-dat.md) (78 dòng) |
| M03 ⚙ | M03 · Ý tưởng · danh sách, ghi ý nhanh, ý tưởng cạnh bản văn · nguồn cho M1 (bản 02/12, chạy thử) | [html](bang/M03-Y-tuong.dc.html) | [md](van-ban/M03-Y-tuong.md) (49 dòng) |
| M03b ⚙ | M03b · Duyệt nhanh Ý tưởng · đưa ý thành hồ sơ Wiki hoặc bổ sung hồ sơ · nguồn cho M1 + M2 (bản 02/12, chạy thử) | [html](bang/M03b-Duyet-nhanh.dc.html) | [md](van-ban/M03b-Duyet-nhanh.md) (24 dòng) |
| M06 ⚙ | M06 · Tìm kiếm toàn kho · phạm vi, kết quả theo nguồn · bản cũ 02/12, đã thay bằng B5 (P-T06); chỉ để tham khảo | [html](bang/M06-Tim-kiem.dc.html) | [md](van-ban/M06-Tim-kiem.md) (27 dòng) |
| M07 ⚙ | M07 · Ngôn ngữ và đối chiếu bản dịch · nguồn cho M10 (bản 02/12, chạy thử) | [html](bang/M07-Ngon-ngu-doi-chieu.dc.html) | [md](van-ban/M07-Ngon-ngu-doi-chieu.md) (33 dòng) |
| M08 ⚙ | M08 · Hành trình viết · phiên viết, mục tiêu, sản lượng · nguồn cho M8 (bản 02/12, chạy thử) | [html](bang/M08-Hanh-trinh-viet.dc.html) | [md](van-ban/M08-Hanh-trinh-viet.md) (51 dòng) |
| B1 | B1 · Thư viện (kiểu Kệ) · tách từ A0, trang tĩnh, dữ liệu mẫu | [html](bang/B1-Thu-vien.dc.html) | [md](van-ban/B1-Thu-vien.md) (25 dòng) |
| B2 | B2 · Chi tiết Truyện · tách từ A0, trang tĩnh, dữ liệu mẫu | [html](bang/B2-Chi-tiet-truyen.dc.html) | [md](van-ban/B2-Chi-tiet-truyen.md) (40 dòng) |
| B3 | B3 · Chi tiết Quyển · tách từ A0, trang tĩnh, dữ liệu mẫu | [html](bang/B3-Chi-tiet-quyen.dc.html) | [md](van-ban/B3-Chi-tiet-quyen.md) (37 dòng) |

## Thiết kế nháp

Các mẫu P-T đã chỉnh lý thành bảng T (17/12 tối), rồi gộp vào A20–A26 ở Trang tổng (22/12); trang còn hai ghi chép đối chiếu và bảng nháp danh sách 29/12.

| Mã | Nội dung | HTML | Văn bản |
|---|---|---|---|
| Nháp 29/12 ⚙ | Danh sách kiểu mới · danh sách và trang đọc, trước và sau; đã áp vào A20, A21, A24–A26, A28 ngày 30/12 (A1.2 #121) | [html](bang/P-danh-sach-moi.dc.html) | [md](van-ban/P-danh-sach-moi.md) (51 dòng) |
| Ghi 18/12 | Ghi chép · đối chiếu 5 phiếu T với F1–F9 (18/12) | [html](bang/P-doi-chieu-F-1812.dc.html) | [md](van-ban/P-doi-chieu-F-1812.md) (39 dòng) |
| Ghi | Ghi chép · đối chiếu 7 phiếu T (17/12) | [html](bang/P-kiem-tra-7-phieu.dc.html) | [md](van-ban/P-kiem-tra-7-phieu.md) (26 dòng) |

## Còn lại

- Ảnh PNG từng bảng (cho AI đọc ảnh): chụp bằng trình xem canvas; làm khi cần, kèm ở `anh/`.
