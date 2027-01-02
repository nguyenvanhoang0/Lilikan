# Lilikan · Phiếu việc

- **Tạo lúc** 2026-12-03 16:55 (UTC+07:00)
- **Ảnh hưởng đến** [SO_HUU.toml](../../SO_HUU.toml) (làn), [quy trình phiếu](../quy-trinh/phieu-viec.md); [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §4 bước 0–4 và [Chia nhóm lưu trữ](../phat-trien/Lilikan-Chia-nhom-luu-tru-SQLite-2026-12-02.md) §11 S0–S4 được chia thành các phiếu dưới.
- **Bản sửa của** Không có.

Người nhận đổi Trạng thái và Nhận ở dòng đầu tệp phiếu, trong PR của phiếu. Điều kiện chuyển trạng thái (kể cả Miền hỗ trợ, Bất biến và Bảng ca để sang `san_sang`) ở [phieu-viec.md](../quy-trinh/phieu-viec.md) mục Trạng thái.

## Làn và người nhận gợi ý

| Làn | Phạm vi | Gợi ý |
|---|---|---|
| A | Lõi lưu trữ Rust (N1–N4) | Một tài khoản AI làm liên tục: đây là đường găng |
| B | Giao diện: vỏ, UI, editor, đấu luồng | Claude (đọc được canvas thiết kế) |
| C | Cấu hình, bộ ghi phiên, tìm kiếm, sinh kiểu, CI | Một tài khoản AI |
| D | Dữ liệu mẫu, hợp đồng đọc, sau này mô-đun M1–M10 | Tài khoản AI thứ ba hoặc thứ tư khi kích hoạt |

## Danh sách

Trạng thái và người nhận **chỉ ghi trong tệp phiếu** (quyết định 08/12): PR của phiếu không sửa tệp này, nên các PR song song không còn xung đột ở đây. Xem trạng thái hiện tại và phiếu nhận được ngay:

```sh
python3 tools/check_phieu_doc.py --status
```

Bảng dưới sinh từ dòng đầu các tệp phiếu. Thêm hay sửa phiếu thì chạy `python3 tools/check_phieu_doc.py --fix`; CI báo lỗi khi bảng cũ. Dấu `Cơ chế`, `UI/UX`: xem [phieu-viec.md](../quy-trinh/phieu-viec.md).

<!-- bang-phieu: sinh bằng `python3 tools/check_phieu_doc.py --fix`, không sửa tay -->

| Phiếu | Kết quả | Làn | Bước | Cỡ | Hạng | Dấu | Cần có trước |
|---|---|---|---|---|---|---|---|
| [P-A01](P-A01-khung-luu-tru.md) | Lõi mở được năm tệp SQLite và chạy đủ dãy migration v0 | A | S0 | M | — | — | — |
| [P-A02](P-A02-so-doi-tuong-luu-tru-su-kien.md) | Sổ đối tượng, Lưu trữ và sự kiện nền chạy đúng bất biến | A | S1 | M | — | — | P-A01 |
| [P-A03](P-A03-cau-truc-thu-vien.md) | Truyện, Quyển, Chương tạo tức thì và đánh số theo Truyện | A | S2 | M | — | — | P-A02 |
| [P-A04](P-A04-vong-ghi-ban-van.md) | Ghi và mở Doc theo revision, không mất chữ khi ngắt | A | S2 | M | — | — | P-A02 |
| [P-A05](P-A05-phien-ban-va-lich-su.md) | Phiên bản, bản chính và khôi phục mốc | A | S2 | M | — | — | P-A04 |
| [P-A06](P-A06-viec-nen-va-anh.md) | Việc nền chạy lại được và kho byte ảnh theo hash | A | S1 | M | — | — | P-A02 |
| [P-A07](P-A07-hang-ghi-va-kiem-migration.md) | Một luồng ghi, đọc song song và từ chối migration bị sửa | A | S0 | M | — | — | P-A01 |
| [P-A08](P-A08-don-lich-su-va-so-sanh.md) | Dọn lịch sử tự động theo tham số và so sánh hai mốc | A | S2 | M | — | — | P-A05, P-A09 |
| [P-A09](P-A09-mo-kho-va-viet-tiep.md) | Mở kho, trạng thái kho và điểm Viết tiếp | A | S2 | M | — | — | P-A04, P-A07, P-A11 |
| [P-A10](P-A10-tach-kho-theo-may.md) | Kho chẩn đoán và thống kê mở theo máy, lỗi không chặn mở kho | A | S0 | M | — | — | P-A07, P-C05 |
| [P-A11](P-A11-don-dep-lan-a.md) | Dọn dẹp làn A: mở tệp theo MHT-02, đọc TOML bằng thư viện, mục Nên sửa đợt đầu | A | S1 | M | — | — | P-A02, P-A07 |
| [P-A12](P-A12-chuong-co-doc-trong.md) | Chương mới có Doc trống trong cùng giao dịch | A | S2 | S | — | — | P-A03, P-A04, P-C02 |
| [P-A13](P-A13-chuong-tra-doc-id.md) | Danh sách Chương trả `doc_id` | A | S2 | S | — | — | P-A12 |
| [P-A14](P-A14-dong-ho-va-diem-ngat-cho-bo-thu-rust.md) | Đồng hồ và điểm ngắt điều khiển được cho bộ thử lõi Rust | A | S2 | M | Cơ chế | Cơ chế (N0) | — |
| [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md) | Chụp bộ tệp và hợp đồng bộ tệp | A | Đợt 2 (2a) | M | Cơ chế | Cơ chế (N1) | P-T01, P-T02 |
| [P-A16](P-A16-sao-luu-cuoi-phien-va-tao-bu.md) | Sao lưu cuối phiên, tạo bù đầu phiên | A | Đợt 2 (2b) | M | Cơ chế | Cơ chế (N1, N4, N7) | P-A15, P-A21, P-A23, P-A22 |
| [P-A17](P-A17-dung-lai-sqlite-trong-va-thu-muc-kho.md) | Dựng lại SQLite trống và thư mục kho | A | Đợt 2 (2b) | M | Cơ chế | Cơ chế (N1, N8) | P-A15, P-D03, P-A21, P-A23 |
| [P-A18](P-A18-nhap-goi-co-xem-truoc.md) | Nhập gói: kiểm và xem trước, chưa ghi | A | Đợt 2 (2c) | M | Cơ chế | Cơ chế (N1, N9) | P-A15, P-A17 |
| [P-A19](P-A19-xuat-chuong-markdown.md) | Xuất Chương ra Markdown | A | Đợt 2 (2c, làm sớm vì không phụ thuộc phiếu nào) | S | Thường | — | P-T01, P-T03 |
| [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md) | Hệ tệp giả lập lỗi cho bộ thử lõi Rust | A | S2 | M | Cơ chế | Cơ chế (N1, N4) | P-T02 |
| [P-A22](P-A22-moc-commit-seq-ben-cua-workspace.md) | Mốc `commit_seq` bền của Workspace | A | Đợt 2 (2b) | M | Cơ chế | Cơ chế (N1) | P-A21 |
| [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md) | Ánh xạ lỗi tệp và thử lại khóa chia sẻ của bộ tệp | A | Đợt 2 (2b) | S | Cơ chế | Cơ chế (N1) | P-A21 |
| [P-A24](P-A24-sieu-du-lieu-phien-ban-anh.md) | Giữ siêu dữ liệu phiên bản ảnh trong bộ tệp v2 | A | Đợt 2 (2b) | S | Thẳng | — | P-A15 |
| [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md) | Nhập gói: vùng tạm, hòa giải trùng và ghi dữ liệu có biên nhận | A | Đợt 2 (2c) | M | Cơ chế | Cơ chế (N1, N9) | P-A15, P-A17, P-A18 |
| [P-A26](P-A26-nhap-goi-thu-lai-huy-don-va-moc.md) | Nhập gói: thử lại, hủy, dọn vùng tạm, lỗi hệ tệp và mốc Workspace | A | Đợt 2 (2c) | S | Cơ chế | Cơ chế (N1, N9) | P-A25, P-A21, P-A22, P-A23 |
| [P-A27](P-A27-don-dep-lan-a-dot-2.md) | Dọn dẹp làn A đợt 2: điểm ngắt tệp tạm, nền ca đường dài, tách tệp thử quá dài | A | Đợt 2 (dọn dẹp) | S | Thẳng | — | P-A14, P-A21, P-A24 |
| [P-A28](P-A28-nhap-goi-zip-doc-an-toan-va-tran-ti-le-nen.md) | Nhập gói ZIP: đọc theo luồng và kiểm giới hạn | A | Đợt 2 (2c) | M | Cơ chế | Cơ chế (N1, N9) | P-A18 |
| [P-A29](P-A29-tao-hoac-mo-lai-muc-trong.md) | Thêm Truyện, Quyển, Chương, Bản thảo: tạo-hoặc-mở lại mục trống | A | Đợt 2 (dọn nền) | M | Cơ chế | Cơ chế (N2, N6) | P-A03, P-A04, P-A12 |
| [P-A30](P-A30-them-ban-thao-trong-quyen.md) | Thêm Bản thảo trong Quyển: chỗ chứa, vị trí và mở lại | A | Đợt 2 (dọn nền) | M | Cơ chế | Cơ chế (N2, N3) | P-A29 |
| [P-A31](P-A31-xac-nhan-va-thu-hoi-tien-do-chuong.md) | Lõi dự án xác nhận và thu hồi tiến độ Chương theo đúng ngôn ngữ và revision | A | Đợt 3 (7E) | M | Thường | — | — |
| [P-A32](P-A32-diem-noi-vong-doi-quyen.md) | Xóa, Lưu trữ và hoàn tác Quyển đưa cảnh dự kiến về Truyện trong cùng giao dịch | A | Đợt 3 (7C) | M | Cơ chế | — | P-M20 |
| [P-A33](P-A33-neo-van-ban-tao-doc-gan-lai.md) | Soạn thảo: tạo neo văn bản, đọc lần gắn hiện hành và gắn lại có lịch sử | A | Đợt 3 (7C) | M | Cơ chế | — | — |
| [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md) | Thư viện: tham chiếu Dùng chung và ghi dấu nguồn khi sao chép | A | Đợt 3 (7A, 7B) | M | Thường | — | — |
| [P-A35](P-A35-gio-cong-bo-the-he-sao-luu.md) | Thế hệ sao lưu trả giờ công bố | A | Đợt 2 (2d) | S | Thường | — | — |
| [P-A36](P-A36-nhap-zip-qua-vung-tam.md) | Nhập gói ZIP đi hết đường vùng tạm và ghi | A | Đợt 2 (2c) | S | Cơ chế | — | P-A25, P-A26, P-A28 |
| [P-A37](P-A37-dau-nguon-va-tham-chieu-dung-chung-qua-goi.md) | Dấu nguồn và tham chiếu Dùng chung đi qua sao lưu và phục hồi | A | Đợt 3 (3a) | S | Cơ chế | — | P-A44, P-A34 |
| [P-A38](P-A38-thu-tu-revision-qua-goi.md) | Thứ tự revision của Doc giữ nguyên qua sao lưu và phục hồi | A | Đợt 3 (3a) | M | Cơ chế | — | P-A15, P-A17, P-A25 |
| [P-A39](P-A39-xuat-markdown-hoi-truoc-khi-thay-tep.md) | Xuất Markdown hỏi trước khi thay tệp đã có | A | Đợt 2 (2d) | S | Cơ chế | — | — |
| [P-A40](P-A40-loi-thieu-codec-co-ly-do.md) | Sao lưu thiếu codec báo rõ mô-đun nào | A | Đợt 2 (2c) | S | Thẳng | — | — |
| [P-A41](P-A41-mo-lai-kho-ngay-sau-khi-dong.md) | Mở lại kho ngay sau khi đóng không báo vault.locked | A | Đợt 2 (2c) | S | Cơ chế | — | — |
| [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) | Nhập gói nạp cả nhóm bản ghi của một mô-đun | A | Đợt 3 (3a) | M | Cơ chế | — | — |
| [P-A43](P-A43-dinh-danh-ban-ghi-theo-loai-trong-goi.md) | Định danh bản ghi trong gói theo loại | A | Đợt 3 (3a) | S | Cơ chế | — | — |
| [P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md) | Đối tượng ngoài gói khi nạp: dòng giữ chỗ và nối lại | A | Đợt 3 (3a) | M | Cơ chế | — | — |
| [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md) | Nhập gói: bản ghi không có dòng sổ đi theo quyết định của đối tượng cha | A | Đợt 3 (3a) | M | Cơ chế | — | P-A42 |
| [P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md) | Nhập gói: bản ghi con khác khi cha giống, và đổi tham chiếu trong trường lồng | A | Đợt 3 (3a) | M | Cơ chế | — | P-A45 |
| [P-A47](P-A47-do-neo-khi-luu-doc.md) | Soạn thảo: dò neo bị chạm khi lưu Doc và mở việc Cần gắn lại | A | Đợt 3 (7C) | M | Cơ chế | Cơ chế (N3) | P-M21, P-A33 |
| [P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md) | Nhập gói: «Lấy bản gói» cho bản ghi mô-đun có dòng `objects` riêng đã có ở máy | A | Đợt 3 (3a) | S | Cơ chế | — | P-A46 |
| [P-A49](P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md) | Đổi tên Truyện, Quyển, Chương, Bản thảo và đặt ảnh bìa (lõi) | A | Đợt 3 (3e) | S | Thường | — | P-A03, P-A29 |
| [P-A50](P-A50-kho-anh-nhap-liet-ke-doc.md) | Kho ảnh: nhập, liệt kê và đọc ảnh (lõi) | A | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N1) | P-A06, P-A24 |
| [P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md) | Danh sách bản thảo và Tạo Chương từ bản thảo trong Truyện (lõi) | A | Đợt 3 (3e) | M | Thường | — | P-A49, P-A29, P-A30 |
| [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) | Dời bản thảo độc lập vào Truyện, giữ ID và lịch sử (lõi) | A | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N4) | P-A51 |
| [P-A53](P-A53-tao-bu-sao-luu-khong-sot-khong-trung.md) | Tạo bù sao lưu: không bỏ sót phạm vi, không đẩy mất thế hệ cũ (lõi) | A | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N1) | P-A16, P-A22 |
| [P-A54](P-A54-chup-du-so-va-nhom-luu-tru-cua-codec.md) | Gói mang đủ dòng sổ và nhóm Lưu trữ của đối tượng do codec kéo thêm | A | Đợt 3 (3e) | S | Cơ chế | Cơ chế (N1) | P-A44, P-A45, P-A48 |
| [P-A55](P-A55-so-khop-truoc-nhap-va-id-nguon-khi-sao-chep.md) | Nhập gói: so khớp trước khi ghi và ID gốc khi Sao chép | A | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N1) | P-A46, P-A48 |
| [P-A56](P-A56-kiem-neo-nguon-va-giu-ban-kho-cho-codec.md) | Nhập gói: kiểm bộ neo nguồn và cho codec biết Doc giữ bản kho | A | Đợt 3 (3e) | S | Cơ chế | Cơ chế (N1) | P-A55 |
| [P-A57](P-A57-gioi-han-sao-chep-va-tham-chieu-tuy-chon.md) | Nhập gói: giới hạn Sao chép theo từng cha và tham chiếu tùy chọn đổi ID theo bản sao | A | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N1) | P-A45, P-A46, P-A55, P-A56 |
| [P-A58](P-A58-sao-chep-truyen-mang-du-ban-ghi-con.md) | Nhập gói: Sao chép Truyện mang đủ mốc Tiến độ, bản ghi con và nhóm Lưu trữ riêng | A | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N1) | P-A43, P-A45, P-A54 |
| [P-A59](P-A59-ngon-ngu-va-quyen-cua-ban-thao.md) | Bản thảo mới lấy ngôn ngữ của chỗ chứa, phiên viết theo thiết lập của Quyển (lõi) | A | Đợt 3 (3e) | S | Thường | — | P-A30, P-A51 |
| [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) | Lưu trữ, khôi phục Chương và Quyển, báo mô-đun khi mạch kể đổi | A | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N2) | P-A03 |
| [P-A61](P-A61-viet-tiep-mo-ban-dang-viet.md) | Viết tiếp mở lại đúng bản và đoạn đang viết | A | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N6, N10) | P-A08, P-A09 |
| [P-A62](P-A62-so-truoc-nhap-biet-doc-giu-ban-may.md) | Nhập gói: lúc so trước khi ghi biết Doc nào giữ bản máy | A | Đợt 3 (3e) | S | Cơ chế | Cơ chế (N1) | P-M35 |
| [P-A63](P-A63-hoan-tac-dat-chuong-ngoai-quyen.md) | Hoàn tác khôi phục Chương trả đúng Quyển cũ | A | Đợt 3 (3e) | S | Thường | — | P-A60 |
| [P-A64](P-A64-xem-truoc-goi-du-du-lieu.md) | Xem trước nhập gói: đủ số, tên và mốc sửa cho màn | A | Đợt 3 (3g) | M | Thường | — | P-M76, P-A62, P-A67, P-A68 |
| [P-A65](P-A65-doi-nhieu-chuong-va-hoan-tac-nhan.md) | Dời nhiều Chương trong một lượt, hoàn tác được; hoàn tác nhãn Chương | A | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N0, N2) | P-A60, P-B79 |
| [P-A66](P-A66-xoa-quyen-con-ban-thao.md) | Xóa và Lưu trữ Quyển còn bản thảo: bản thảo đi theo, hoàn tác được | A | Đợt 3 (3g) | S | Cơ chế | Cơ chế (N0, N2) | P-A60, P-A63 |
| [P-A67](P-A67-nhap-goi-cau-hinh-theo-lua-chon.md) | Nhập gói: cấu hình của Truyện khác nhau thì theo lựa chọn Giữ hay Lấy | A | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N1) | — |
| [P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md) | Nhập được gói có Arc, cảnh, hồ sơ hay ý tưởng đang ở Lưu trữ | A | Đợt 3 (3g) | S | Cơ chế | Cơ chế (N1) | P-A54, P-A58, P-M49 |
| [P-A69](P-A69-doc-nhan-moi-chuong-mot-luot.md) | Đọc nhãn mọi Chương và loại Chương của Truyện trong một lượt | A | Đợt 3 (3g) | S | Thường | — | P-B88 |
| [P-A70](P-A70-khoa-trung-sau-hoan-tac-doi.md) | Hoàn tác dời Chương không để hai Chương trùng khóa thứ tự | A | Đợt 3 (3g) | S | Cơ chế | Cơ chế (N2) | P-A65 |
| [P-A71](P-A71-nhap-lai-sau-khi-huy-giua-chung.md) | Hủy nhập gói giữa chừng rồi nhập lại bằng lượt mới | A | Đợt 3 (3g) | S | Cơ chế | Cơ chế (N1) | P-A62, P-A67, P-A68 |
| [P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md) | Cần xử lý: đọc danh sách và đánh dấu xong, bỏ qua, mở lại | A | Đợt 3 (3g) | M | Thường | — | P-B81 |
| [P-A73](P-A73-danh-dau-viec-cua-truyen-luu-tru.md) | Đánh dấu việc của Truyện ở Lưu trữ thì báo đang ở Lưu trữ | A | Đợt 3 (3g) | S | Thường | — | P-A72 |
| [P-A74](P-A74-lenh-luu-tru-va-khoi-phuc.md) | Lệnh đọc trang Lưu trữ, Lưu trữ và khôi phục Chương, Quyển, bản thảo | A | Đợt 3 (3g) | M | Cơ chế | — | P-A60, P-A63, P-A66, P-A72 |
| [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md) | Sao chép cả Truyện: ID con bên trong bản ghi mô-đun cũng đổi | A | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N1) | P-M79, P-A46, P-A58, P-A71, P-M76 |
| [P-A76](P-A76-so-sanh-hai-moc-bo-qua-id-doan.md) | So sánh hai mốc: bỏ đoạn chỉ khác ID, trả cả đoạn không đổi | A | Đợt 3 (3g) | S | Thường | — | P-A08, P-B82 |
| [P-A77](P-A77-dong-kho-nhanh-tren-windows.md) | Đóng kho không chậm vì bước thả kết nối bản làm việc trên Windows | A | Đợt 3 (dọn CI) | S | Cơ chế | Cơ chế (N1) | P-A41, P-C23 |
| [P-A78](P-A78-luu-dieu-da-bo-qua-khi-kiem-tra.md) | Lưu điều tác giả đã bỏ qua ở cột Kiểm tra | A | Đợt 3 (nối màn) | M | Thường | Schema | P-B98 |
| [P-A79](P-A79-neo-khi-chu-trich-lap.md) | Neo theo đúng chữ khi chữ trích lặp trong cùng một đoạn | A | Đợt 5 (10) | S | Cơ chế | Cơ chế (N3) | — |
| [P-A80](P-A80-luu-y-tuong-bao-cho-neo.md) | Sửa ý tưởng thì neo trên nội dung ý được dò lại | A | Đợt 5 (10) | S | Cơ chế | Cơ chế (N3) | — |
| [P-A81](P-A81-hoan-tac-khoi-phuc-quyen.md) | Hoàn tác được lượt khôi phục một Quyển | A | Đợt 3 (nối màn) | S | Cơ chế | Cơ chế (N0) | P-A74 |
| [P-A82](P-A82-luu-chu-khi-quyen-vao-luu-tru.md) | Chữ đang gõ vẫn lưu được khi Quyển chứa nó vào Lưu trữ | A | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N4, N6) | — |
| [P-A83](P-A83-xem-truoc-khi-luu-tru.md) | Đọc trước số bản thảo, ghi chú đi cùng khi lưu trữ Chương, Quyển | A | Đợt 3 (nối màn) | S | Thường | — | P-A74 |
| [P-A84](P-A84-diem-noi-chung-cua-lenh.md) | Điểm nối chung: lệnh dời, Lưu trữ, khôi phục báo cho mọi mô-đun | A | Đợt 4 (lệnh) | M | Cơ chế | Cơ chế (N1, N2) | P-A81 |
| [P-A85](P-A85-ten-viec-la-va-ban-moi-nhat-sau-khi-don.md) | Cần xử lý ẩn tên của việc loại lạ; bản mới nhất không lùi về chữ cũ | A | Đợt 3 (dọn lỗi) | S | Thường | — | P-A72, P-A69 |
| [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md) | Lấy bản gói cho một Chương thì các chỗ nối trong gói đi theo | A | Đợt 5 (nhập gói) | M | Cơ chế | Cơ chế (N1, N10) | P-A79, P-K04, P-E45 |
| [P-A87](P-A87-goi-co-y-tuong-gan-vao-canh.md) | Gói có ý tưởng gắn vào cảnh phải phục hồi và nhập được | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N1, N10) | P-A75, P-K11 |
| [P-A88](P-A88-loc-y-theo-dich.md) | Lọc danh sách ý tưởng theo Chương hay bản thảo đang mở | A | Đợt 3 (7A) | S | Thường | Hợp đồng | P-E06 |
| [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md) | Nhập gói: lựa chọn chéo nhau bị từ chối trước khi ghi gì | A | Đợt 4 (8C) | L | Cơ chế | Cơ chế (N1) | P-M86, P-K11, P-M99, P-A84, P-M88 |
| [P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) | Xuất một Truyện thành một tệp gói .zip, có nút ở Cài đặt | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1, N10), UI/UX | P-A87 |
| [P-A92](P-A92-tu-sao-luu-ca-thu-vien.md) | Tự sao lưu cả Thư viện, không chỉ từng Truyện | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1) | P-A53, P-B61 |
| [P-A93](P-A93-chuyen-thu-muc-kho.md) | Chuyển thư mục kho sang chỗ khác: lõi, và «Chuyển kho…» ở Cài đặt | A | Đợt 5 (phát hành) | L | Cơ chế | Cơ chế (N1), UI/UX | P-E90 |
| [P-A94](P-A94-markdown-trong-noi-sao-luu.md) | Nơi sao lưu tự nói được: tệp «Đọc trước» và bản Markdown của mỗi Truyện | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1) | P-E75, P-G29 |
| [P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md) | Xóa Quyển trên kho thật; xóa, lưu trữ Quyển có hai lựa chọn: nâng mức công cụ, cho hồ sơ và ý tưởng đi theo | A | Đợt 5 (10) | L | Cơ chế | Cơ chế (N2, N6), UI/UX | P-M87, P-E33, P-G33 |
| [P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) | Chương mới đứng đúng cuối Quyển, và Quyển đổi chỗ được trong danh sách | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N2) | — |
| [P-A97](P-A97-ban-thao-doi-duoc-va-giu-thu-tu.md) | Bản thảo trong Truyện dời được, đưa nhiều bản một lượt, giữ thứ tự tác giả xếp (lõi) | A | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N2) | P-A52, P-A66 |
| [P-A99](P-A99-chia-chuong-loi.md) | Chia một Chương thành hai: lõi, giữ lịch sử và mọi thứ gắn vào chữ | A | Đợt 3 (3g) | L | Cơ chế | Cơ chế (N2, N3), Hợp đồng | P-A84, P-G36, P-A96 |
| [P-B01](P-B01-dung-vo-tauri-svelte.md) | Cửa sổ Tauri 2 + Svelte 5 chạy được, gọi một lệnh lõi | B | 2 | M | — | — | — |
| [P-B02](P-B02-bo-ui-chung.md) | Token, chủ đề, kiểu trình bày và trang catalog | B | 2 | M | — | — | P-B01 |
| [P-B03](P-B03-vo-app-thu-vien.md) | Navbar, Thư viện, trang Truyện và Quyển trên dữ liệu mẫu | B | 2 | M | — | — | P-B06, P-B07, P-D01 |
| [P-B04](P-B04-editor-toi-thieu.md) | Editor Tiptap gõ tiếng Việt ổn định, xuất nội dung có cấu trúc | B | 3 | M | — | — | P-B01 |
| [P-B05](P-B05-dau-luong-viet.md) | Adapter Tauri thật và vòng tự lưu | B | 4 | M | — | — | P-A03, P-A04, P-A07, P-A09, P-C05, P-C01, P-B03, P-B04, P-A10, P-A12, P-C06 |
| [P-B06](P-B06-thanh-phan-co-ban.md) | Thành phần cơ bản: nút, trường, danh sách, tab và các trạng thái | B | 2 | M | — | — | P-B02 |
| [P-B07](P-B07-lop-phu-va-bo-chon.md) | Lớp phủ và bộ chọn: dropdown, dialog, menu | B | 2 | M | — | — | P-B02 |
| [P-B08](P-B08-co-lap-bo-thu-catalog.md) | Bộ thử Playwright không làm nhau đỏ khi chạy song song | B | 2 | S | — | — | — |
| [P-B09](P-B09-bo-dau-o-bo-chon.md) | Ô lọc và nhảy chữ đầu của bộ chọn không phân biệt dấu | B | 2 | S | — | — | P-B07 |
| [P-B10](P-B10-noi-giao-dien-luong-viet.md) | Nối giao diện luồng viết: Thư viện → viết → lưu → đóng → Viết tiếp | B | 4 | M | — | — | P-B05, P-A13, P-C09 |
| [P-B11](P-B11-phuc-hoi-tao-kho.md) | Phục hồi tạo kho khi tiến trình bị ngắt | B | 4 | M | — | — | P-B05 |
| [P-B12](P-B12-noi-bo-ghi-phien-va-trang-thai-khung.md) | Nối bộ ghi phiên và trạng thái khung qua adapter | B | 4 | M | — | — | P-B10 |
| [P-B13](P-B13-huy-dong-vo-hieu-yeu-cau-cho.md) | Hủy đóng vô hiệu yêu cầu đóng đang chờ | B | 4 | S | — | — | P-B10 |
| [P-B14](P-B14-tin-hieu-thao-tac-editor-cho-nhat-ky.md) | Tín hiệu thao tác editor cho nhật ký | B | 4 | M | — | — | P-B12 |
| [P-B15](P-B15-phat-hien-ranh-gioi-theo-tick.md) | Phát hiện ranh giới chỉ theo tick | B | 4 | S | — | — | P-B14 |
| [P-B16](P-B16-giao-dien-sap-khong-ket-cua-so.md) | Giao diện sập không làm kẹt cửa sổ và kho | B | 4 | M | Đầu nhóm | Cơ chế (N0, N13) | P-B10, P-B13, P-C10 |
| [P-B17](P-B17-mo-lai-kho-dang-mo-dua-cua-so-cu.md) | Mở Lilikan lần hai đưa cửa sổ đang mở lên trước | B | 4 | S | Cơ chế | Cơ chế (N13) | P-B16 |
| [P-B18](P-B18-diem-viet-tiep-khop-ban-luu.md) | Điểm Viết tiếp khớp bản đã lưu khi tiến trình bị ngắt | B | 4 | S | Cơ chế | Cơ chế (N0, N3) | P-B10 |
| [P-B19](P-B19-dong-ho-va-giu-lenh-cho-bo-thu-giao-dien.md) | Đồng hồ và giữ lệnh điều khiển được cho bộ thử giao diện | B | 4 | S | Cơ chế | Cơ chế (N0) | — |
| [P-B20](P-B20-thu-vien-va-trang-truyen-theo-canvas-0912.md) | Thư viện và trang Truyện theo canvas 09/12 | B | 4 | S | Thường | UI/UX | P-B10 |
| [P-B21](P-B21-man-su-co-theo-a19.md) | Màn sự cố theo canvas A19 | B | 4 | M | Thường | UI/UX | P-B16, P-B17 |
| [P-B22](P-B22-man-chua-mo-kho-theo-a19.md) | Màn Chưa mở kho theo canvas A19 | B | 4 | M | Thường | UI/UX | P-B17 |
| [P-B23](P-B23-khung-cua-so-rieng.md) | Khung cửa sổ riêng theo canvas A19 | B | 4 | M | Thường | UI/UX | P-B16 |
| [P-B24](P-B24-lenh-tauri-nhap-xuat-sao-luu.md) | Lệnh Tauri nhập, xuất, sao lưu và hộp chọn tệp | B | Đợt 2 (2c) | M | Thường | — | P-A36, P-M34, P-M15, P-A16, P-A17, P-A18, P-A25, P-A26, P-A19, P-C13 |
| [P-B25](P-B25-editor-go-dinh-dang-dan-hoan-tac.md) | Editor Việt–Anh: gõ, định dạng, dán và hoàn tác trên Chương thật | B | Đợt 2 (2d) | M | Thường | — | P-B04, P-B05, P-B10, P-B31 |
| [P-B26](P-B26-cai-dat-du-lieu-kho-sao-luu-phuc-hoi-theo-b4.md) | Cài đặt › Dữ liệu: kho, sao lưu và phục hồi theo canvas B4 | B | Đợt 2 (2d) | M | Thường | UI/UX | P-T05 |
| [P-B27](P-B27-man-tim-kiem-co-ban-nang-cao-theo-b5.md) | Màn Tìm kiếm Cơ bản và Nâng cao theo canvas B5 | B | Đợt 2 (2d) | M | Thường | UI/UX | P-T06, P-C12, P-C15 |
| [P-B28](P-B28-noi-man-sao-luu-lenh-that.md) | Nối màn Cài đặt › Dữ liệu với lệnh thật | B | Đợt 2 (2d) | S | Thường | UI/UX | P-B24, P-B26, P-A35, P-A40 |
| [P-B29](P-B29-noi-man-tim-lenh-that.md) | Nối màn Tìm kiếm với lệnh thật và mở đích kết quả | B | Đợt 2 (2d) | S | Thường | UI/UX | P-B27, P-C18, P-C15 |
| [P-B30](P-B30-sua-ca-3-and-5-chap-chon-khi-gui-lai-den-cham.md) | Ca "P-B19 3 and 5" không đỏ chập chờn khi lượt gửi lại đến chậm | B | 4 | S | Thẳng | — | — |
| [P-B31](P-B31-phong-chu-viet-dau-chong.md) | Chữ Việt có dấu chồng hiện đúng trong vùng viết: đóng gói phông Source Serif 4 | B | 4 | S | Thường | UI/UX | — |
| [P-B32](P-B32-on-dinh-ca-3-and-5-lan-hai.md) | Ca "P-B19 3 and 5" ổn định trên CI Linux và Windows: có bằng chứng trước, sửa sau | B | 4 | S | Thường | — | P-B30 |
| [P-B33](P-B33-on-dinh-ca-dong-cua-so-b16-tren-windows.md) | Các ca đóng cửa sổ native của P-B16 không đỏ chập chờn trên Windows | B | 4 | S | Cơ chế | Cơ chế (N0) | — |
| [P-B34](P-B34-mo-thu-hai-khi-dung-lai-cua-so-chinh.md) | Lượt mở thứ hai đến lúc P-B16 dựng lại cửa sổ chính vẫn có hạn 3 giây | B | 4 | S | Cơ chế | Cơ chế (N13) | P-B17 |
| [P-B35](P-B35-duong-thoat-sau-het-han-ghi-ket-cuc-cham-tren-windows.md) | Đường thoát sau hạn ghi kết cục chậm trên Windows | B | 4 | S | Cơ chế | Cơ chế (N0) | P-B33 |
| [P-B36](P-B36-man-4c-mo-kho-khac-khi-chua-co-ban-lam-viec.md) | Màn 4c: Mở kho khác… khi chưa có bản làm việc | B | 4 | S | Thường | UI/UX | P-B22 |
| [P-B37](P-B37-on-dinh-ca-hai-tien-trinh-reopen-tren-windows.md) | Các ca hai tiến trình `reopen` (P-B17, P-B34) không đỏ chập chờn trên Windows | B | Đợt 2 (2b) | S | Cơ chế | Cơ chế (N0) | — |
| [P-B38](P-B38-thanh-cuon-gon-va-che-do-thanh-cuon.md) | Thanh cuộn gọn 8 px và ba chế độ Thanh cuộn | B | Đợt 2 (2d) | S | Thường | UI/UX | P-B02 |
| [P-B39](P-B39-bo-chon-co-o-loc-nhom-va-chon-nhieu.md) | Bộ chọn dropdown có ô lọc, nhóm và chọn nhiều | B | Đợt 2 (2d) | M | Thường | UI/UX | P-B07 |
| [P-B40](P-B40-mau-thanh-theo-chu-de.md) | Màu thanh điều hướng, dải tiêu đề và toast theo chủ đề | B | Đợt 2 (2d) | S | Thường | UI/UX | P-B02 |
| [P-B41](P-B41-lenh-tauri-y-tuong.md) | Lệnh Tauri của Ý tưởng (phần ghi nhanh, thẻ, vòng đời) | B | Đợt 3 (7A) | M | Thường | — | P-M32, P-M45, P-B24, P-M16, P-M17 |
| [P-B42](P-B42-lenh-tauri-wiki.md) | Lệnh Tauri của Wiki (phần hồ sơ, tên và bí danh) | B | Đợt 3 (7B) | M | Thường | — | P-M45, P-B24, P-M18, P-M19, P-M34 |
| [P-B43](P-B43-lenh-tauri-timeline.md) | Lệnh Tauri của Timeline (phần cảnh dự kiến và Arc) | B | Đợt 3 (7C) | M | Thường | — | P-M45, P-M35, P-B24, P-M20, P-M21 |
| [P-B44](P-B44-lenh-tauri-hanh-trinh-viet.md) | Lệnh Tauri của Hành trình viết (phiên, ghi chú, cột mốc, ghim) | B | Đợt 3 (7D) | M | Thường | — | P-M29, P-M23, P-M31, P-C17 |
| [P-B45](P-B45-lenh-tauri-doi-chieu-ban-dich.md) | Lệnh Tauri của Đối chiếu bản dịch | B | Đợt 3 (3c) | S | Thường | — | P-M38, P-B24, P-M25 |
| [P-B46](P-B46-noi-trang-y-tuong.md) | Trang Ý tưởng trên kho thật: ghi, sửa, thẻ, vòng đời, Lưu trữ | B | Đợt 3 (7A) | M | Thường | UI/UX | P-C26, P-B68, P-B41, P-B97 |
| [P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) | Danh sách và trang hồ sơ Wiki trên kho thật (phần đọc) | B | Đợt 3 (7B) | M | Thường | UI/UX | P-B65, P-M73, P-B91, P-B97 |
| [P-B48](P-B48-noi-timeline-canh.md) | Nối Timeline: cảnh ở nơi đang viết | B | Đợt 3 (7C) | M | Thường | UI/UX | P-B95, P-M72, P-B43, P-B64, P-B71 |
| [P-B49](P-B49-noi-hanh-trinh-viet.md) | Hành trình viết trên kho thật: Phiên và Cột mốc | B | Đợt 3 (7D) | M | Thường | UI/UX | P-C26, P-B72, P-B44, P-B97 |
| [P-B50](P-B50-noi-doi-chieu-ban-dich.md) | Tạo, gắn và liệt kê bản dịch (lõi và lệnh) | B | Đợt 3 (7F) | M | Cơ chế | Cơ chế (N3), Hợp đồng | P-B95, P-B56, P-B45, P-B86, P-M74 |
| [P-B51](P-B51-sao-chep-va-xuat-chuong-tu-soan-thao.md) | Sao chép toàn Chương và xuất Markdown từ Soạn thảo | B | Đợt 2 (2d) | S | Thường | UI/UX | P-B24, P-A39, P-B26 |
| [P-B52](P-B52-on-dinh-ca-tauri-windows-b17-b33-b34.md) | Các ca Tauri b17, b33, b34 không đỏ chập chờn trên Windows | B | Đợt 2 (ổn định CI) | M | Cơ chế | — | — |
| [P-B53](P-B53-on-dinh-ca-b40-mep-thanh-windows.md) | Ca B40 mép thanh không đỏ chập chờn trên Windows | B | Đợt 2 (2c) | S | Thường | — | — |
| [P-B54](P-B54-vong-doi-worker-tim-kiem.md) | Vòng đời worker cập nhật chỉ mục Tìm kiếm của phiên | B | Đợt 2 (2d) | M | Cơ chế | — | P-A41, P-B29 |
| [P-B55](P-B55-lenh-tauri-tien-do.md) | Lệnh Tauri của Tiến độ và đăng kỳ | B | Đợt 3 (7E) | M | Thường | — | P-M36, P-B24, P-M24, P-M37, P-M39 |
| [P-B56](P-B56-lenh-tauri-phien-ban.md) | Năm lệnh Tauri của phiên bản, khôi phục mốc giữ được neo cảnh | B | Đợt 3 (7) | S | Cơ chế | Cơ chế (N3, N4) | P-A05, P-A08, P-A61 |
| [P-B57](P-B57-doi-ten-tai-cho.md) | Đổi tên tại chỗ: Truyện, Quyển, Chương và bản thảo | B | Đợt 3 (3e) | M | Thường | UI/UX | P-A49 |
| [P-B58](P-B58-anh-bia-xem-day-du-va-doi-anh.md) | Ảnh bìa: bấm để xem đầy đủ và đổi ảnh | B | Đợt 3 (3e) | M | Thường | UI/UX | P-A50, P-A49, P-B57 |
| [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md) | Tạo nháp và danh sách bản thảo | B | Đợt 3 (3e) | M | Thường | UI/UX | P-A59, P-A51 |
| [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md) | Đưa bản thảo vào Truyện và Tạo Chương từ bản thảo | B | Đợt 3 (3e) | M | Thường | UI/UX | P-B59, P-A52 |
| [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) | Sao lưu tự động khi rời phiên viết và tạo bù khi mở kho | B | Đợt 3 (3e) | M | Cơ chế | Cơ chế (N1), UI/UX | P-A53, P-B28 |
| [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md) | Quy ước đăng ký màn và chữ theo mô-đun | B | Đợt 3 (3f) | M | Thường | UI/UX | — |
| [P-B63](P-B63-tab-va-bo-cuc-khung-soan-thao.md) | Soạn thảo: thanh tab và bố cục khung | B | Đợt 3 (3f) | M | Thường | UI/UX | — |
| [P-B64](P-B64-cot-cong-cu-va-bang-ghi-chu.md) | Soạn thảo: cột công cụ và bảng Ghi chú | B | Đợt 3 (3f) | M | Thường | UI/UX | — |
| [P-B65](P-B65-wiki-danh-sach-va-trang-ho-so.md) | Wiki: danh sách và trang hồ sơ | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B66](P-B66-wiki-tao-va-soan-ho-so.md) | Wiki: tạo và soạn hồ sơ | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B67](P-B67-wiki-doi-ten-gop-luu-tru-ho-so.md) | Wiki: đổi tên, gộp và lưu trữ hồ sơ đang dùng | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B68](P-B68-trang-y-tuong.md) | Trang Ý tưởng | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B69](P-B69-ghi-y-nhanh-duyet-nhanh-y-tuong-canh-ban-van.md) | Ghi ý nhanh, Duyệt nhanh và Ý tưởng cạnh bản văn | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B70](P-B70-tab-timeline-va-cot-arc.md) | Tab Timeline và cột Arc | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md) | Cảnh ở nơi đang viết và Timeline độc lập | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B72](P-B72-hanh-trinh-viet.md) | Hành trình viết | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B73](P-B73-trang-tien-do-va-ghi-lan-dang.md) | Trang Tiến độ và Ghi lần đăng | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B74](P-B74-tim-va-thay-trong-chuong.md) | Tìm và thay trong Chương đang viết | B | Đợt 3 (3f) | M | Cơ chế | UI/UX, Cơ chế (N3) | P-B04, P-B25 |
| [P-B75](P-B75-thanh-dinh-dang-va-chen-ky-hieu.md) | Thanh định dạng và chèn ký hiệu | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B04, P-B25 |
| [P-B76](P-B76-viet-tiep-va-thanh-trang-thai.md) | Thẻ Viết tiếp và thanh trạng thái | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md) | Cài đặt: giao diện, phím tắt và trợ giúp | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B90, P-B62 |
| [P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md) | Cài đặt soạn thảo và mặc định cho Truyện mới | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) | Dời, gom Chương và thứ tự kể | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B80](P-B80-luu-tru-xoa-khoi-phuc.md) | Lưu trữ, xóa và khôi phục | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md) | Cần xử lý và gắn lại đoạn | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B82](P-B82-cot-phien-ban-va-so-sanh.md) | Cột Phiên bản, so sánh và đặt bản chính | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B83](P-B83-bang-lenh-va-mo-nhanh.md) | Bảng lệnh và Mở nhanh | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B84](P-B84-bo-cong-cu-cua-truyen.md) | Bộ công cụ của Truyện | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B85](P-B85-man-nhap-goi-va-xuat-markdown.md) | Màn nhập gói và xuất Markdown | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B86](P-B86-doi-chieu-ban-dich-o-khung-phu.md) | Đối chiếu bản dịch ở khung Phụ | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B62 |
| [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) | Đăng ký nguồn tìm của Ý tưởng và Wiki vào chỉ mục của app | B | Đợt 3 (7A) | S | Thường | — | P-C11, P-M16, P-M18, P-B54 |
| [P-B88](P-B88-lenh-xac-nhan-moc-tien-do.md) | Lệnh Tauri xác nhận và thu hồi mốc Xong nháp, Đã biên tập | B | Đợt 3 (7E) | S | Thường | — | P-A31 |
| [P-B89](P-B89-ca-thay-cua-so-va-duoi-thoat-tauri-windows.md) | Tauri Windows: hết đỏ chập chờn ở lúc thay cửa sổ (b34) và đuôi thoát (b33) | B | Đợt 3 (dọn CI) | M | Cơ chế | Cơ chế (N0) | P-B52 |
| [P-B90](P-B90-chu-de-sang.md) | Chủ đề Sáng là lựa chọn riêng | B | Đợt 3 (3f) | S | Thường | UI/UX | — |
| [P-B91](P-B91-muc-mac-dinh-cua-wiki.md) | Mọi Truyện trong app có đủ trường và mục mặc định của Wiki | B | Đợt 3 (7B) | S | Thường | — | P-M02, P-B42 |
| [P-B92](P-B92-thay-logo-va-nut-thu-vien.md) | Logo chính thức thay chữ L, logo là nút Thư viện | B | Đợt 3 (3f) | S | Thường | UI/UX | P-B90 |
| [P-B93](P-B93-cong-bo-loi-trang-nguyen-tu.md) | Bộ thử Tauri: công bố lỗi trang một lần, đủ nội dung (b37) | B | Đợt 3 (dọn CI) | S | Thường | — | — |
| [P-B94](P-B94-menu-hop-thoai-va-lenh-can-hai-tinh-nang.md) | Menu mờ hết vẫn đóng được bằng Esc, hộp thoại không kéo focus | B | Đợt 3 (3f) | S | Thường | UI/UX | — |
| [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) | Soạn thảo thật chạy trong tab và khung | B | Đợt 3 (3g) | M | Cơ chế | UI/UX, Cơ chế (N0, N6) | P-B63 |
| [P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) | Bảng lệnh và Mở nhanh chạy thật trong Soạn thảo | B | Đợt 3 (3g) | M | Thường | UI/UX | P-B95, P-B83 |
| [P-B97](P-B97-xuat-markdown-that.md) | Xuất Markdown cả Truyện, Quyển, Chương trên kho thật | B | Đợt 3 (3g) | S | Thường | UI/UX | P-B85 |
| [P-B98](P-B98-kiem-tra-trong-luc-viet.md) | Kiểm tra trong lúc viết: lượng chữ, từ lặp, câu và đoạn dài, từ khóa Wiki | B | Đợt 3 (3f) | M | Thường | UI/UX | P-B64, P-B71, P-B81 |
| [P-B99](P-B99-hai-khung-phu-khi-du-cho.md) | Soạn thảo: chỉ mở hai khung phụ khi đủ chỗ, không đủ thì hỏi | B | Đợt 3 (3f) | S | Thường | UI/UX | P-B63 |
| [P-C01](P-C01-sinh-ts-lenh-va-ma.md) | Sinh chữ ký lệnh và hằng mã TypeScript từ các tệp TOML | C | 0 | S | — | — | — |
| [P-C02](P-C02-cau-hinh-theo-pham-vi.md) | Giá trị hiệu lực theo Thư viện → Truyện → Quyển và bật tắt mô-đun | C | S3 | M | — | — | P-A02 |
| [P-C03](P-C03-bo-ghi-phien.md) | Bộ ghi phiên ở journal.sqlite3 chạy cả khi tắt Hành trình viết | C | S3 | M | — | — | P-A01 |
| [P-C04](P-C04-tim-kiem-co-ban.md) | Tìm ngoại tuyến có dấu và không dấu trên bản văn đã lưu | C | S3 | M | — | — | P-A04 |
| [P-C05](P-C05-bo-ghi-chan-doan.md) | Bộ ghi chẩn đoán tối thiểu cho HP-01 và SD-02 | C | S3 | M | — | — | P-A01 |
| [P-C06](P-C06-sqlite-va-kiem-trong-ci.md) | SQLite đã sửa WAL-reset, Playwright và bộ thử Node chạy trong CI, kiểm tên kiểu lệnh | C | 3 | S | — | — | — |
| [P-C07](P-C07-phuc-hoi-khoang-chua-do.md) | Khoảng chưa đo được khép đúng sau khi ứng dụng bị ngắt | C | S3 | S | — | — | P-C03 |
| [P-C08](P-C08-tim-theo-ban-chinh.md) | Tìm kiếm theo bản chính sau khi đổi bản chính | C | S3 | S | — | — | P-A05, P-C04 |
| [P-C09](P-C09-sinh-tham-so-ts.md) | Sinh tham số mặc định sang TypeScript | C | 1 | S | — | — | — |
| [P-C10](P-C10-ghi-bu-ket-cuc-lan-chay.md) | Ghi bù kết cục của lần chạy bị ngắt và mốc Thư viện của HP-01 | C | S3 | S | Đầu nhóm | Cơ chế (N0, N8) | P-C05, P-A10 |
| [P-C11](P-C11-cap-nhat-fts5-sau-khi-ghi.md) | Cập nhật FTS5 sau khi ghi: bộ chạy nền và chỗ đăng ký bộ chiếu | C | Đợt 2 (2a) | M | Cơ chế | Cơ chế (N1, N7) | P-T01, P-T02, P-C04, P-C08 |
| [P-C12](P-C12-tim-co-dau-khong-dau-dung-unicode.md) | Tìm có dấu và không dấu đúng Unicode | C | Đợt 2 (2b) | M | Cơ chế | Cơ chế (N3) | P-C11, P-T03, P-D05 |
| [P-C13](P-C13-khoi-phuc-va-dung-lai-chi-muc.md) | Khôi phục và dựng lại chỉ mục | C | Đợt 2 (2c) | S | Cơ chế | Cơ chế (N1, N7) | P-C11, P-A21, P-A23 |
| [P-C15](P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md) | Mở đúng bản và đoạn từ kết quả tìm | C | Đợt 2 (2c) | S | Thường | — | P-C12, P-D04 |
| [P-C16](P-C16-on-dinh-ca-tien-trinh-con-c10-tren-windows.md) | Các ca tiến trình con của P-C10 không đỏ chập chờn trên Windows | C | S3 | S | Thường | — | — |
| [P-C17](P-C17-tong-phien-da-chot-va-do-phu.md) | Bộ ghi phiên giữ tổng thời gian viết đã chốt kèm căn cứ độ phủ | C | Đợt 3 (7D) | M | Cơ chế | — | P-M23 |
| [P-C18](P-C18-tim-loc-loai-ban-thao-va-so-dem.md) | Tìm kiếm: lọc Loại bản thảo trước giới hạn và trả số đếm toàn phạm vi | C | Đợt 2 (2d) | S | Thường | — | — |
| [P-C19](P-C19-on-dinh-ca-loi-windows-m01-n5.md) | Hai ca lõi m01_idea và n5_search không đỏ chập chờn trên Windows | C | Đợt 2 (2c) | S | Cơ chế | — | — |
| [P-C20](P-C20-tong-phien-theo-pham-vi.md) | Bộ ghi phiên giữ tổng thời gian đã chốt theo từng phạm vi | C | Đợt 3 (7D) | S | Cơ chế | — | P-C17 |
| [P-C21](P-C21-ci-chay-du-bo-thu-khi-mot-tep-thu-do.md) | CI chạy đủ bộ thử Rust khi một tệp thử đỏ | C | Đợt 3 (dọn CI) | S | Thẳng | — | — |
| [P-C22](P-C22-tach-job-tauri-windows-va-dem-goi-linux.md) | CI: tách bộ thử Tauri Windows thành job riêng, đệm gói hệ thống Linux | C | Đợt 3 (dọn CI) | S | Thẳng | — | P-C21 |
| [P-C23](P-C23-rut-ngan-bo-thu-loi-windows.md) | Rút ngắn bộ thử lõi trên Windows | C | Đợt 3 (dọn CI) | M | Cơ chế | Cơ chế (N1) | — |
| [P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md) | Truyện mới mặc định theo cách viết Kết hợp | C | Đợt 3 (bước 2) | S | Cơ chế | Cơ chế (N6) | P-C02 |
| [P-C25](P-C25-doi-cong-cu-xem-truoc-hoan-tac.md) | Đổi từng công cụ: xem trước, áp và hoàn tác trong lõi | C | Đợt 3 (bước 2) | M | Cơ chế | Cơ chế (N6) | P-C24 |
| [P-C26](P-C26-doc-tinh-nang-va-thu-vien-cho-man.md) | Màn đọc được tính năng đang bật, kho chỉ đọc và mã Thư viện | C | Đợt 3 (bước 4) | S | Thường | — | P-C02, P-B97 |
| [P-C27](P-C27-truyen-trong-nhan-mac-dinh-moi.md) | Mở lại Truyện còn trống thì nhận mặc định hiện hành | C | Đợt 3 (bước 2) | S | Cơ chế | Cơ chế (N2, N6) | P-C24, P-A29 |
| [P-C28](P-C28-bo-do-kho-lon.md) | Bộ kho lớn mẫu và bộ đo: tìm kiếm, mở kho, mở Chương trên 20 triệu từ | C | Đợt 5 (phát hành) | M | Thường | — | P-C13, P-D04 |
| [P-C29](P-C29-dong-goi-cai-dat-windows.md) | Bộ cài Windows chạy được trên máy sạch | C | Đợt 5 (phát hành) | M | Cơ chế | — | — |
| [P-C30](P-C30-nghiem-thu-ung-vien-beta.md) | Nghiệm thu ứng viên beta theo luồng viết thật | C | Đợt 5 (phát hành) | M | Thường | — | P-U17, P-U16, P-U13, P-U12, P-U10, P-U11, P-U04, P-U03, P-K36, P-U02, P-U01, P-G98, P-G59, P-F95, P-C42, P-G94, P-G88, P-C47, P-G72, P-F66, P-C28, P-E20, P-E26, P-B52, P-C29, P-E76, P-B54, P-A92, P-E33, P-A87, P-E25, P-E71, P-E94, P-E93, P-C39, P-E75, P-C36, P-C35, P-E90, P-G41, P-E78, P-G43, P-E28, P-G42, P-G40, P-G16, P-E97, P-F70, P-E87, P-G75, P-G11, P-G74, P-A90, P-F88, P-G65, P-F89 |
| [P-C31](P-C31-muc-tieu-chi-tinh-chu-go.md) | Mục tiêu viết chỉ tính chữ gõ, không tính chữ dán | C | Đợt 3 (7D) | S | Cơ chế | Cơ chế (N6), Schema | P-C17, P-M29 |
| [P-C32](P-C32-nhat-ky-viet-o-ho-so-wiki.md) | Nhật ký viết ghi riêng chữ gõ ở hồ sơ Wiki, Sản lượng đọc được hai cách | C | Đợt 3 (7D) | M | Cơ chế | Cơ chế (N6), Schema | P-K07, P-M95 |
| [P-C33](P-C33-ca-thu-con-thieu-sau-khi-gop.md) | Bổ sung ca thử còn thiếu ở lõi | C | Đợt 3 (dọn bộ thử) | M | Thường | — | — |
| [P-C34](P-C34-ca-thu-con-thieu-o-adapter-va-app.md) | Bổ sung ca thử còn thiếu ở adapter và app | C | Đợt 3 (dọn bộ thử) | S | Thường | — | P-B47, P-E06 |
| [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) | Tìm từ hay gặp ra nhóm kết quả đầu trong 200 ms ở kho lớn | C | Đợt 5 (10-8, hiệu năng) | M | Cơ chế | Cơ chế (N5) | P-C28 |
| [P-C36](P-C36-mo-kho-lon-nhanh.md) | Mở kho 20 triệu từ không chờ kiểm tệp chỉ mục | C | Đợt 5 (10-8, hiệu năng) | S | Cơ chế | Cơ chế (N1, N5) | P-C28, P-B54, P-B87 |
| [P-C38](P-C38-dong-app-dung-luc-ghi-chi-muc.md) | Đóng app đúng lúc đang ghi chỉ mục: dưới 500 ms | C | Đợt 5 (10-8, hiệu năng) | S | Cơ chế | Cơ chế (N5) | P-B54 |
| [P-C39](P-C39-danh-sach-giay-phep-phan-mem.md) | Trợ giúp hiện đủ giấy phép của phần mềm mã nguồn mở đang dùng | C | Đợt 5 (phát hành) | S | Thường | — | — |
| [P-C40](P-C40-thiet-lap-cua-truyen-ghi-duoc.md) | Ghi được thiết lập riêng của Truyện; hoàn tác đổi công cụ không bị chặn oan (lõi và lệnh) | C | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N6), Hợp đồng | — |
| [P-C42](P-C42-bo-thu-giao-dien-chay-tren-ban-da-goi.md) | Bộ thử giao diện chạy trên bản đã đóng gói, không qua máy chủ dựng | C | Đợt 3 (hạ tầng) | L | Thường | CI | — |
| [P-C43](P-C43-bo-kiem-ranh-gioi-chan-that.md) | Bộ kiểm ranh giới chặn được vi phạm thật; danh sách lệnh khớp hợp đồng; gom bốn chỗ mã chép đôi | C | Đợt 3 (dọn lỗi) | M | Thường | Hợp đồng | — |
| [P-C44](P-C44-bon-cho-quy-tac-chep-doi-o-loi.md) | Lõi: tiến độ theo đúng tài liệu, ba cảnh cuối không tải cả Truyện, một hàm đếm tiếng; Sản lượng của Truyện có cả chữ đã gõ ở nháp | C | Đợt 3 (dọn mã) | L | Cơ chế | Cơ chế (N2, N3, M8), Hợp đồng | — |
| [P-C45](P-C45-chia-doi-job-loi-rust.md) | CI: chia job Lõi Rust thành hai phần chạy song song | C | Đợt 3 (dọn CI) | S | Thẳng | CI | P-C22, P-C23 |
| [P-C46](P-C46-nhap-goi-khong-quet-ca-kho.md) | Nhập gói: kho lớn không phải quét cả kho sau mỗi lô; bản thảo đã thành Chương ở máy khác được hỏi ngay (lõi) | A | Đợt 5 (10-8) | M | Cơ chế | Cơ chế (N1) | P-A68, P-G28 |
| [P-C47](P-C47-so-kho-ben-va-sao-luu-moi-phan.md) | Mất điện không làm app quên kho; sửa Wiki, Timeline cũng được tự sao lưu | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1), UI/UX | P-E97 |
| [P-C48](P-C48-don-not-ba-import-nguoc.md) | Dời nốt ba chỗ import ngược, bỏ hai hàm cấu hình không ai gọi | C | Đợt 5 (dọn lỗi) | S | Thẳng | — | P-F46, P-C43 |
| [P-C49](P-C49-tim-luot-gui-lai-va-dem-cau-lenh.md) | Tìm lượt gửi lại trong sổ sự kiện bằng một hàm có chỉ mục; bộ thử đếm câu lệnh đếm thật | C | Đợt 5 (dọn lỗi) | M | Cơ chế | Cơ chế (N1) | P-E62 |
| [P-C50](P-C50-don-sau-cac-dot-01-01.md) | Dọn sau các đợt gộp 1/1: xuất gói có câu riêng, tìm gói đúng chỗ, bốn ca thử bắt được lỗi cũ | C | Đợt 5 (dọn lỗi) | M | Thường | UI/UX | P-A90, P-G82, P-F98, P-G84, P-G61, P-G69, P-G80, P-F44, P-G65 |
| [P-C51](P-C51-pr-chi-chay-ca-lien-quan.md) | CI: PR chỉ chạy ca giao diện liên quan; ca lặp theo chủ đề và cỡ màn chạy đủ ở đợt gộp | C | Đợt 3 (dọn CI) | M | Thường | CI | — |
| [P-C52](P-C52-ca-rust-cham-nhat.md) | Bộ thử Rust: ca chậm nhất chạy nhanh hơn, ca kiểm trùng thì gộp | C | Đợt 3 (dọn CI) | M | Thường | CI | — |
| [P-C53](P-C53-don-sau-cac-dot-02-01.md) | Dọn sau các đợt 2/1: Hành trình viết giữ chữ và giữ danh sách, Thuật ngữ giữ con trỏ | C | Đợt 5 (dọn lỗi) | M | Thường | UI/UX | P-F49, P-G91 |
| [P-C54](P-C54-don-man-nhap-xuat.md) | Dọn màn nhập, xuất: quay lại danh sách gói, chọn Truyện tại chỗ, hai mốc giờ dễ so | B | Đợt 5 (dọn lỗi) | S | Thường | UI/UX | P-C50 |
| [P-C55](P-C55-sqlite-bot-khoa-bo-nho.md) | SQLite bớt khóa bộ nhớ chung, bộ thử lõi chạy nhanh hơn; lỗi «locking protocol» được thử lại thay vì báo hỏng | A | Đợt 3 (dọn CI) | S | Thường | CI | — |
| [P-C56](P-C56-ci-uu-tien-dot-gop.md) | CI chạy đợt gộp và phiếu đã Đạt trước, phiếu thường nhường chỗ | C | Đợt 3 (dọn CI) | M | Thường | CI | — |
| [P-D01](P-D01-bo-du-lieu-mau-vo.md) | Bộ dữ liệu mẫu cho vỏ và gallery | D | 2 | S | — | — | P-B01 |
| [P-D02](P-D02-trait-hop-dong-doc.md) | Trait Rust của wiki.v1, timeline.v1, lich.v1 và bản giả | D | S4 | M | — | — | — |
| [P-D03](P-D03-mau-vong-sqlite-bo-tep.md) | Mẫu vòng SQLite ↔ bộ tệp | D | Đợt 2 (2a) | S | Thường | — | P-T01, P-T02 |
| [P-D04](P-D04-bo-truy-van-tim-mau.md) | Bộ truy vấn tìm mẫu có đáp án độc lập | D | Đợt 2 (2c) | S | Thường | — | P-C12 |
| [P-D05](P-D05-bo-chuoi-unicode-mau.md) | Bộ chuỗi Unicode mẫu dùng chung cho bộ thử | D | Đợt 2 | S | Thường | — | P-T03 |
| [P-D06](P-D06-du-lieu-mau-dot-3.md) | Bộ dữ liệu mẫu đợt 3 cho vỏ giao diện và bộ thử | D | Đợt 3 (3a) | S | Thường | — | — |
| [P-D07](P-D07-du-lieu-mau-dot-4.md) | Bộ dữ liệu mẫu đợt 4 cho vỏ giao diện và bộ thử | D | Đợt 4 (4-D) | S | Thường | — | P-M41, P-M42, P-M43, P-M46 |
| [P-D08](P-D08-du-lieu-mau-the-gioi-dot-4.md) | Dữ liệu mẫu đợt 4: nơi chốn, cấp bậc, kỹ năng và giới tính | D | Đợt 4 (4-D) | S | Thường | — | P-M53, P-M60, P-M54, P-D07, P-M55 |
| [P-E01](P-E01-danh-sach-timeline-that.md) | Danh sách Timeline ở Thư viện và tạo Timeline trên kho thật | B | Đợt 3 (7C) | S | Thường | UI/UX | P-B43, P-B71 |
| [P-E02](P-E02-tao-quyen-va-doi-chuong-that.md) | Tạo Quyển và dời Chương trên kho thật | B | Đợt 3 (bước 4) | M | Thường | UI/UX | P-B79 |
| [P-E03](P-E03-cai-dat-giao-dien-that.md) | Cài đặt giao diện chạy thật: chủ đề, thanh cuộn, số mục mỗi trang | B | Đợt 3 (bước 4) | M | Thường | UI/UX | P-B77 |
| [P-E04](P-E04-noi-bo-cong-cu.md) | Bộ công cụ chạy thật: bật tắt Wiki, Timeline và các mô-đun khác | B | Đợt 3 (bước 4) | M | Thường | UI/UX | P-C26, P-B84, P-C25 |
| [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) | Tạo hồ sơ Wiki, đổi tên, tên khác, nhãn và Lưu trữ trên kho thật | B | Đợt 3 (7B) | M | Thường | UI/UX | P-C26, P-B47 |
| [P-E06](P-E06-noi-dung-va-the-y-tuong.md) | Ý tưởng: nơi dùng, đổi tên và bỏ thẻ trên kho thật | B | Đợt 3 (7A) | M | Thường | UI/UX | P-B46 |
| [P-E07](P-E07-noi-muc-tieu-viet.md) | Mục tiêu viết mỗi ngày trên kho thật | B | Đợt 3 (7D) | M | Thường | UI/UX | P-B49 |
| [P-E08](P-E08-so-chuong-khi-doi-ban-thao-va-quyen-con-lai.md) | Số Chương báo trước đúng trên kho thật; báo khi Quyển trống còn lại | B | Đợt 3 (3g) | S | Thường | UI/UX | P-E02 |
| [P-E09](P-E09-noi-trang-tien-do.md) | Trang Tiến độ và Ghi lần đăng trên kho thật | B | Đợt 3 (7E) | M | Cơ chế | UI/UX | P-B73, P-B55, P-M62, P-M80, P-B97 |
| [P-E10](P-E10-noi-man-can-xu-ly.md) | Màn Cần xử lý trên kho thật | B | Đợt 3 (3g) | M | Thường | UI/UX | P-A73, P-B81, P-A72, P-B97 |
| [P-E11](P-E11-gom-chuong-va-nhan-chuong.md) | Gom Chương vào Quyển và nhãn Chương trên kho thật | B | Đợt 3 (bước 4) | M | Thường | UI/UX | P-E02, P-B79, P-A65, P-A69, P-A70, P-B88, P-C26 |
| [P-E12](P-E12-thuat-ngu-ban-dich.md) | Thuật ngữ bản dịch: bảng theo cặp ngôn ngữ trên kho thật | B | Đợt 3 (7F) | M | Thường | UI/UX | P-M30, P-B86, P-B97, P-C26 |
| [P-E13](P-E13-sua-hinh-tim-kiem.md) | Sửa hình màn Tìm kiếm: chỗ khớp thấy rõ, focus, ô «Trong», dải mật độ | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | P-B27, P-B29 |
| [P-E14](P-E14-sua-hinh-su-co-va-chua-mo-kho.md) | Sửa hình màn Sự cố và Chưa mở kho | B | Đợt 3 (sửa hình) | S | Thường | UI/UX | P-B21, P-B22, P-B36, P-B92 |
| [P-E15](P-E15-sua-hinh-trang-truyen-va-ke.md) | Sửa hình trang Truyện và thẻ Kệ | B | Đợt 3 (sửa hình) | S | Thường | UI/UX | P-B20, P-B57, P-B58 |
| [P-E16](P-E16-sua-hinh-cai-dat-du-lieu.md) | Sửa hình Cài đặt › Dữ liệu: thẻ sao lưu nêu lý do lỗi, hộp Dựng lại bộ tệp | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | P-B26, P-B61 |
| [P-E17](P-E17-sua-hinh-vung-viet-va-thanh-phan-chung.md) | Sửa hình vùng viết và thành phần chung: thụt đầu dòng, Picker, menu ⋯, thẻ việc nền | B | Đợt 3 (sửa hình) | S | Thường | UI/UX | P-B25, P-B39, P-B51, P-B85 |
| [P-E18](P-E18-sua-hinh-khung-cua-so.md) | Khung cửa sổ: thanh cuộn nằm dưới dải khung, ba nút 46 × 36 px | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | P-B95, P-B23, P-B38 |
| [P-E19](P-E19-timeline-va-arc-that.md) | Timeline của Truyện và Arc trên kho thật | B | Đợt 3 (7C) | M | Thường | UI/UX | P-B70, P-B43, P-M49, P-E01, P-C26 |
| [P-E20](P-E20-noi-trang-luu-tru.md) | Nối trang Lưu trữ với kho thật, hiện đúng số từng Chương | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-A74, P-B80, P-B62 |
| [P-E21](P-E21-man-menh-de.md) | Màn Mệnh đề: danh sách, bảng ai biết gì, thêm mệnh đề | B | Đợt 4 (8C) | M | Thường | UI/UX | P-B62, P-D07, P-M67 |
| [P-E22](P-E22-man-bo-lich.md) | Màn Bộ lịch: tạo từ mẫu, sửa con số ở mức Cơ bản | B | Đợt 4 (8B) | M | Thường | UI/UX | P-B62, P-D07, P-M46 |
| [P-E23](P-E23-man-gan-gio-va-truc-the-gioi.md) | Hộp Gắn thời gian cho cảnh và Timeline theo thời gian thế giới | B | Đợt 4 (8B) | M | Thường | UI/UX | P-B62, P-D07, P-B70 |
| [P-E24](P-E24-man-wiki-x-timeline.md) | Màn Wiki × Timeline: dữ kiện của hồ sơ theo từng Chương | B | Đợt 4 (9) | M | Thường | UI/UX | P-B62, P-D07, P-M59 |
| [P-E25](P-E25-noi-cot-phien-ban.md) | Cột Phiên bản, so sánh và khôi phục trên kho thật | B | Đợt 3 (nối màn) | M | Cơ chế | UI/UX, Cơ chế (N3) | P-B95, P-B82, P-B56, P-A76, P-B48 |
| [P-E26](P-E26-noi-viet-tiep.md) | Viết tiếp và thanh trạng thái trong Soạn thảo thật | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-B95, P-B76, P-E07 |
| [P-E27](P-E27-noi-kiem-tra-khi-viet.md) | Kiểm tra trong lúc viết chạy trên bản văn thật | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-B98, P-C26, P-A78, P-B48 |
| [P-E28](P-E28-noi-man-nhap-goi.md) | Nhập gói có xem trước và chọn cách xử lý trên kho thật | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-A64, P-B85, P-B24, P-A75, P-M88 |
| [P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) | Ghi ý nhanh và bảng Ý tưởng cạnh bản văn trên kho thật | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-B95, P-B69, P-B46, P-E06, P-B48, P-E60, P-A88 |
| [P-E30](P-E30-noi-gop-ho-so-wiki.md) | Xem trước ảnh hưởng, gộp hồ sơ Wiki và hoàn tác trên kho thật | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-B67, P-M82, P-M83, P-K12, P-E05, P-G32 |
| [P-E31](P-E31-noi-trang-soan-ho-so.md) | Trang soạn hồ sơ Wiki: mục và trường trên kho thật | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-B66, P-M81, P-K07, P-E05, P-K18 |
| [P-E33](P-E33-luu-tru-tu-trang-truyen.md) | Lưu trữ Chương, bản thảo và cả Quyển từ trang Truyện | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-A74, P-B80, P-A83, P-E20, P-E11 |
| [P-E34](P-E34-noi-san-luong.md) | Sản lượng của Hành trình viết trên kho thật: ngày «Chưa đo», hai cách xem | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-C32 |
| [P-E35](P-E35-chuan-bi-chuong-va-goi-ngu-canh.md) | Chuẩn bị chương: gói bản gốc kèm ngữ cảnh cho người dịch, biên tập | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-F58, P-M30, P-M74, P-E12, P-B50 |
| [P-E36](P-E36-lenh-tauri-quan-he.md) | Lệnh Tauri của Quan hệ, cây gia đình và nơi chốn | B | Đợt 4 (8A) | M | Thường | — | P-M42, P-M52, P-M71, P-M54, P-M84, P-G05, P-G06 |
| [P-E37](P-E37-man-quan-he-cua-ho-so.md) | Tab Quan hệ của hồ sơ: danh sách, mạng quan hệ, thêm và gỡ | B | Đợt 4 (8A) | M | Thường | UI/UX | P-B62, P-D08 |
| [P-E38](P-E38-noi-man-quan-he.md) | Quan hệ, cây gia đình và cấp bậc chạy trên kho thật | B | Đợt 4 (nối màn) | L | Thường | UI/UX | P-K45, P-G83, P-B47, P-E37, P-E65, P-G06, P-E36, P-E64, P-E62, P-G78, P-G82, P-G13, P-K41 |
| [P-E39](P-E39-lenh-tauri-lich.md) | Lệnh Tauri của Lịch và giờ của cảnh | B | Đợt 4 (8B) | M | Thường | — | P-M46, P-M97, P-M99, P-A84 |
| [P-E40](P-E40-noi-man-lich.md) | Bộ lịch, Gắn thời gian và trục thế giới trên kho thật | B | Đợt 4 (nối màn) | M | Thường | UI/UX | P-G39, P-E10, P-E22, P-E19, P-E23, P-E39, P-G07, P-G10 |
| [P-E41](P-E41-lenh-tauri-menh-de.md) | Lệnh Tauri của Mệnh đề | B | Đợt 4 (8C) | M | Thường | — | P-M91, P-M40, P-M41, P-M67, P-M86, P-A84, P-G09 |
| [P-E42](P-E42-noi-man-menh-de.md) | Màn Mệnh đề trên kho thật | B | Đợt 4 (nối màn) | L | Thường | UI/UX | P-E21, P-E20, P-B48, P-E50, P-E65, P-E41 |
| [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) | Lệnh Tauri của Dữ kiện theo mốc | B | Đợt 4 (9) | M | Thường | — | P-G79, P-M47, P-M58, P-M63, P-K06, P-A84, P-K13, P-M85, P-G14, P-K24, P-G71 |
| [P-E44](P-E44-noi-wiki-x-timeline.md) | Wiki × Timeline trên kho thật | B | Đợt 4 (nối màn) | M | Thường | UI/UX | P-G77, P-E43, P-B47, P-E24, P-F68, P-G13 |
| [P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) | Lệnh Tauri xác nhận tên trong bản văn và đưa ý vào Wiki | B | Đợt 5 (10) | M | Thường | — | P-K04 |
| [P-E46](P-E46-dua-y-vao-wiki-tren-man.md) | Đưa một ý tưởng vào hồ sơ Wiki từ màn Ý tưởng | B | Đợt 5 (10) | M | Thường | UI/UX | P-K54, P-K50, P-T23, P-E61, P-E29, P-E45, P-E31 |
| [P-E47](P-E47-ten-wiki-trong-vung-viet.md) | Tên Wiki trong vùng viết: gạch dưới, xem nhanh, đổi hồ sơ | B | Đợt 5 (10) | M | Thường | UI/UX | P-B95, P-B47, P-G03, P-E45 |
| [P-E48](P-E48-man-duyet-wiki-sau-chuong.md) | Duyệt Wiki sau khi viết xong một Chương, có gợi ý tên hay gặp mà chưa có hồ sơ | B | Đợt 5 (10) | L | Thường | UI/UX, Hợp đồng | P-F67, P-G66, P-E47, P-E31, P-K05 |
| [P-E49](P-E49-cong-cu-o-khung-phu.md) | Mở Wiki, Ý tưởng, Timeline ở khung Phụ; cột công cụ nhớ thứ tự, bề rộng, bảng đang mở | B | Đợt 5 (10) | L | Thường | UI/UX | P-E53, P-B95, P-E19, P-B47, P-B96, P-F14, P-E68 |
| [P-E50](P-E50-diem-ket-thuc-menh-de.md) | Điểm kết thúc của mệnh đề và mẫu câu hỏi, trên dữ liệu mẫu | B | Đợt 4 (8C) | M | Thường | UI/UX | P-E21 |
| [P-E51](P-E51-nen-tren-man-menh-de.md) | Mệnh đề: lượt «Nền» trên màn; dời Chương làm đổi ai biết, ai nói dối thì có một việc | B | Đợt 4 (nối màn) | M | Cơ chế | Cơ chế (N1), Hợp đồng, UI/UX | P-K03, P-E41, P-G62, P-E42 |
| [P-E52](P-E52-lenh-tauri-duyet-nhanh.md) | Lệnh Tauri của Duyệt nhanh ý tưởng | B | Đợt 3 (nối màn) | S | Thường | — | P-M26, P-B46 |
| [P-E53](P-E53-viet-bai-o-muc-ho-so.md) | Viết bài ở từng mục của hồ sơ Wiki trên kho thật | B | Đợt 3 (nối màn) | M | Cơ chế | Cơ chế (N3), UI/UX | P-B95, P-E60, P-K08, P-E31 |
| [P-E55](P-E55-vien-nut-phu-du-tuong-phan.md) | Viền nút phụ đủ tương phản ở sáu chủ đề | B | Đợt 3 (sửa hình) | S | Thường | UI/UX | P-E14 |
| [P-E56](P-E56-don-loi-nho-tren-man.md) | Dọn các lỗi nhỏ trên màn đã nối kho thật | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-B97, P-E01, P-B74, P-E10 |
| [P-E57](P-E57-cai-dat-soan-thao-that.md) | Cài đặt soạn thảo chạy thật: phông, cỡ chữ, độ dài Chương dự kiến | B | Đợt 3 (nối màn) | S | Thường | UI/UX | P-B78, P-E03, P-E26 |
| [P-E58](P-E58-thay-hang-loat-khong-tinh-chu-go.md) | Thay hàng loạt không tính là chữ gõ | B | Đợt 3 (dọn lỗi) | S | Thẳng | — | P-B74, P-C31 |
| [P-E60](P-E60-cong-dong-chung-cho-moi-man.md) | Đóng cửa sổ hay đổi màn thì mọi màn đang có chữ chưa lưu đều được chờ | B | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N3) | P-B46, P-E09 |
| [P-E61](P-E61-duyet-nhanh-that.md) | Duyệt nhanh ý ngay trên danh sách bằng G, S, A | B | Đợt 3 (nối màn) | L | Thường | UI/UX, Hợp đồng | P-T25, P-E06, P-B69, P-B46, P-E52, P-F73 |
| [P-E62](P-E62-lenh-tauri-cap-bac-va-ky-nang.md) | Lệnh Tauri của Cấp bậc và Cây kỹ năng | B | Đợt 4 (8A) | M | Thường | — | P-M54, P-M55, P-M96, P-E36, P-G48 |
| [P-E63](P-E63-lenh-tauri-su-kien-va-moc-goc.md) | Lệnh Tauri của Sự kiện và mốc gốc | B | Đợt 4 (8B) | M | Thường | — | P-M90, P-E39 |
| [P-E64](P-E64-gia-dinh-bac-ky-nang-noi-chon-tren-mau.md) | Tab Quan hệ: cây gia đình, cấp bậc, cây kỹ năng, nơi chốn trên dữ liệu mẫu | B | Đợt 4 (8A) | L | Thường | UI/UX | P-M71, P-E37 |
| [P-E65](P-E65-lenh-danh-sach-canh-theo-thu-tu-ke.md) | Lệnh đọc mọi cảnh của Truyện theo thứ tự kể | B | Đợt 4 (nối màn) | S | Thường | — | P-A84 |
| [P-E68](P-E68-soan-thao-nho-bo-cuc.md) | Soạn thảo nhớ bố cục tab và khung khi mở lại app | B | Đợt 5 (10) | M | Cơ chế | UI/UX, Cơ chế (N3), Hợp đồng | P-B95, P-B96, P-E84 |
| [P-E70](P-E70-don-giao-dien-sau-duyet-29-12.md) | Dọn các lỗi nhỏ sau duyệt ngày 29/12: Viết tiếp, cảnh, thẻ xuất, thuật ngữ, phím cuộn, Tìm và thay | B | Đợt 3 (dọn lỗi) | M | Thường | — | P-E26, P-B48, P-E17, P-E12, P-E18, P-E56 |
| [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) | Mở kho: nhận ra thư mục có bản sao lưu, lần đầu không bật hộp chọn | B | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1) | P-B22, P-B36 |
| [P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md) | Thư viện theo thiết kế: Kệ tìm và sắp được, thẻ đủ thông tin, đầu trang có «Viết tiếp» và ⋯ | B | Đợt 3 (sửa hình) | L | Thường | UI/UX, Hợp đồng | — |
| [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) | Chọn kho xong là có nơi sao lưu, và app nói đúng truyện nằm ở đâu | B | Đợt 5 (phát hành) | M | Cơ chế | UI/UX | — |
| [P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) | Ổ chứa kho chưa cắm vẫn mở được Truyện và viết tiếp | B | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1), UI/UX | P-B22, P-B24 |
| [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md) | Lần đầu mở app: có sẵn kho, viết được ngay | B | Đợt 5 (phát hành) | S | Cơ chế | UI/UX | P-E71, P-E75 |
| [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md) | Hết nháy: ảnh bìa đứng yên, «Đang tải…» không chớp, mở màn nào cũng một nhịp | B | Đợt 3 (dọn lỗi) | L | Cơ chế | UI/UX | — |
| [P-E81](P-E81-tro-lai-dung-cho-dang-viet.md) | «Trở lại vùng viết» về đúng Chương đang viết | B | Đợt 3 (dọn lỗi) | M | Cơ chế | UI/UX | — |
| [P-E82](P-E82-sap-lai-trang-truyen.md) | Trang Truyện: «Viết tiếp» và mô tả, Quyển trước, menu ⋯ và tab gọn; Quyển lưu được mô tả | B | Đợt 3 (sửa hình) | L | Cơ chế | Cơ chế (N2, N1), Schema, Hợp đồng, UI/UX | P-T25, P-F73 |
| [P-E84](P-E84-mo-chuong-bat-ky-canh-ban-van.md) | Đặt Chương bất kỳ cạnh Chương đang viết | B | Đợt 3 (3g) | S | Thường | UI/UX | P-B95, P-B96 |
| [P-E85](P-E85-chuong-truoc-sau-trong-soan-thao.md) | Đi lại trong Soạn thảo: sang Chương kế ngay ở cuối bài, mục lục của Chương | B | Đợt 3 (3g) | M | Thường | UI/UX | P-B96, P-A96 |
| [P-E87](P-E87-che-do-tap-trung.md) | Chế độ Tập trung: F11 cất mọi thanh, chỉ còn trang giấy | B | Đợt 3 (3g) | M | Thường | UI/UX | P-B96, P-E18, P-E93, P-F03 |
| [P-E90](P-E90-noi-lai-thu-muc-kho.md) | Nối lại hoặc dựng lại thư mục kho, báo sao lưu tạm dừng khi đang viết | B | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1), UI/UX | P-E76, P-E75 |
| [P-E91](P-E91-sap-lai-trang-quyen.md) | Trang Quyển theo thiết kế: tab, menu ⋯ đủ lệnh, chọn nhiều Chương rồi dời | B | Đợt 3 (sửa hình) | L | Thường | UI/UX | P-K43, P-E82, P-T25, P-F06, P-E33, P-F73, P-A96, P-G80 |
| [P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) | Lưu lỗi thoáng qua thì tự thử lại; chép được chữ khi chưa lưu được | B | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N3), UI/UX | — |
| [P-E94](P-E94-bao-loi-sao-luu-dung-truyen.md) | Thanh trạng thái báo đúng lỗi và giờ sao lưu của Truyện đang viết | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-E26 |
| [P-E95](P-E95-lay-lai-doan-vua-xoa-trong-ngay.md) | Lấy lại đoạn lỡ xóa trong hôm nay: các mốc mỗi 10 phút | B | Đợt 5 (10) | M | Cơ chế | Cơ chế (N4), UI/UX | P-E25 |
| [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) | Tự sao lưu: ngừng gõ 10 phút thì chụp, không có chữ mới thì không chụp lại | B | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1, N7) | P-B61, P-G15 |
| [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) | Hành trình viết và Thuật ngữ bản dịch là tab trong Soạn thảo | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | P-E12, P-B96 |
| [P-F01](P-F01-bam-giay-trong-la-viet-duoc.md) | Tờ giấy trong Soạn thảo: bấm chỗ trống là viết được, đứng giữa, chỉ có viền, cuối bài có khoảng trống | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | — |
| [P-F03](P-F03-don-soan-thao-sau-doi-chieu.md) | Dọn Soạn thảo và thêm định dạng ở thanh nổi, menu chuột phải | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | — |
| [P-F05](P-F05-menu-tai-lieu-du-lenh.md) | ⋯ của tài liệu trong Soạn thảo có đổi tên, tìm, phiên bản, tiến độ, chuyển Quyển, lưu trữ | B | Đợt 3 (3g) | M | Thường | UI/UX | P-C44, P-E33, P-E25, P-F03, P-F63 |
| [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) | Truyện chưa chia Quyển cũng xếp lại được Chương; Chương ngoài Quyển đặt được vào giữa mạch | B | Đợt 3 (3g) | M | Thường | UI/UX | — |
| [P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md) | Soạn thảo có gạch chân, gạch ngang, liên kết và xóa định dạng | B | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N3), UI/UX | P-F03 |
| [P-F08](P-F08-xep-va-doi-nhieu-ban-thao.md) | Chọn nhiều bản thảo để đưa vào Truyện một lượt, và xếp bản thảo theo thứ tự của mình | B | Đợt 3 (3g) | M | Thường | UI/UX | P-G44, P-T25, P-A97, P-F73, P-G75 |
| [P-F10](P-F10-tab-va-khung-noi-ro-trang-thai.md) | Tab và khung trong Soạn thảo: bố cục nói rõ vì sao không đổi, còn lối về, nhớ Liền khung | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-B95, P-B99 |
| [P-F11](P-F11-ghi-y-khong-mat-chu.md) | «Ghi ý»: gõ được ngay, lỡ đóng không mất chữ, mở được từ mọi màn | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-E06, P-E29 |
| [P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md) | Ý ở Thư viện đưa vào Truyện được, và gắn được vào nháp rời | B | Đợt 3 (nối màn) | M | Thường | UI/UX, Hợp đồng | P-E06 |
| [P-F13](P-F13-ngoai-truyen-so-rieng.md) | Ngoại truyện có số riêng, không làm nhảy số Chương chính | B | Đợt 3 (3g) | L | Cơ chế | Cơ chế (N2), UI/UX, Hợp đồng | — |
| [P-F14](P-F14-cot-cong-cu-va-cot-timeline.md) | Cột công cụ nhớ chỗ, không bóp vùng viết; cột Timeline sửa, xóa được cảnh và nói đang xem Chương nào | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-B48, P-E19 |
| [P-F15](P-F15-goi-ho-so-khi-dang-viet.md) | Đang viết, gõ «@ông sáu» là ra hồ sơ, đọc ngay ở khung bên | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-B47, P-B96 |
| [P-F16](P-F16-ho-so-dung-chung-vao-truyen.md) | Hồ sơ Dùng chung đưa được vào Truyện, và hồ sơ đặt nhầm Truyện sửa được | B | Đợt 3 (nối màn) | M | Thường | UI/UX, Hợp đồng | P-E05, P-K08 |
| [P-F17](P-F17-tag-cua-ho-so-wiki.md) | Hồ sơ Wiki gắn được tag, danh sách lọc theo tag | B | Đợt 3 (nối màn) | M | Thường | UI/UX, Hợp đồng | P-E05 |
| [P-F18](P-F18-trang-truyen-co-tab.md) | Trang Truyện có tab: khung tab, Cần xử lý, Tiến độ | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-E60 |
| [P-F19](P-F19-trang-ung-dung-thanh-tab.md) | Tìm kiếm và Cài đặt mở được thành tab trong Soạn thảo | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-F39, P-F10 |
| [P-F20](P-F20-don-thanh-trang-thai-va-dai-mo-lai.md) | Dải báo khi mở lại biết tự hết, thanh trạng thái không bị tên dài đẩy mất số tiếng; Chương đã vào Lưu trữ thì có nút mở | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX, Hợp đồng | P-E60 |
| [P-F21](P-F21-doi-ten-ho-so-thay-chu-trong-bai.md) | Đổi tên hồ sơ thì thay được chữ trong bản văn, có xem trước và Hoàn tác | B | Đợt 5 (10) | M | Cơ chế | Cơ chế (N3), UI/UX, Hợp đồng | P-E05, P-G03, P-E45 |
| [P-F22](P-F22-thanh-dieu-huong-ro-dang-o-dau.md) | Thanh điều hướng: thấy rõ đang ở đâu, focus nhìn được, nút chưa dùng được nói vì sao | B | Đợt 3 (dọn lỗi) | S | Thường | UI/UX | — |
| [P-F23](P-F23-cua-so-nho-co-va-cho-dung.md) | Cửa sổ mở đủ rộng, nhớ cỡ và chỗ đứng của lần trước | B | Đợt 3 (dọn lỗi) | M | Thường | Cửa sổ | — |
| [P-F24](P-F24-nhap-he-bac-va-ky-nang.md) | Tạo hệ bậc và ghi ai lên bậc | B | Đợt 4 (nối màn) | M | Thường | UI/UX | P-K45, P-E38, P-E62, P-K41 |
| [P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md) | Các hộp nhập còn lại cũng được chờ khi đóng cửa sổ hay đổi màn | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-E60 |
| [P-F26](P-F26-timeline-canh-nam-dung-chuong.md) | Timeline: cảnh đã viết nằm dưới Chương của nó, bấm Chương hay cảnh thì mở đúng chỗ | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX, Hợp đồng | P-E65 |
| [P-F27](P-F27-xep-canh-du-kien-va-gan-arc.md) | Timeline: dàn ý xếp lại được; dọn lỗi nhỏ ở cảnh, Arc và thẻ ý tưởng | B | Đợt 3 (nối màn) | L | Thường | UI/UX, Hợp đồng | P-F26 |
| [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md) | Hộp hỏi khi chưa lưu, màn sự cố và màn lỗi mở kho: nút đúng, nói đúng, đưa đúng chỗ | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-E76 |
| [P-F29](P-F29-ho-so-nhac-toi-o-chuong-nao.md) | Hồ sơ cho biết được nhắc tới ở Chương nào, bấm thì tới đúng chỗ | B | Đợt 5 (10) | M | Thường | Hợp đồng, UI/UX | P-F26, P-E45 |
| [P-F30](P-F30-nhap-cay-ky-nang.md) | Tạo cây kỹ năng, đặt điều kiện, ghi ai học được và mất gì | B | Đợt 4 (nối màn) | M | Thường | UI/UX | P-F24, P-G89 |
| [P-F31](P-F31-doi-ten-thang-them-bot-thang.md) | Lịch: đổi tên từng tháng, mùa, thứ; thêm bớt tháng | B | Đợt 4 (nối màn) | M | Thường | UI/UX | P-G87, P-E40, P-G10 |
| [P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md) | Tìm kiếm nói thật khi mới hiện một phần, có dấu đang tìm, Ctrl+Shift+F và phím không mất chỗ | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | — |
| [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md) | Cài đặt chung: tìm ra mọi việc, đủ phím tắt, đặt lại được từng mục; thụt đầu dòng và kiểu xem mặc định | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX | P-E57 |
| [P-F34](P-F34-menh-de-sua-sau-khi-tao.md) | Mệnh đề: thêm nghi phạm về sau, đủ tám loại việc, Độc giả chọn sẵn, mở đúng cảnh | B | Đợt 4 (nối màn) | M | Thường | UI/UX | P-E42 |
| [P-F36](P-F36-ho-so-hien-gia-tri-tai-chuong-dang-viet.md) | Hồ sơ mở từ Chương hiện giá trị tại Chương đó, không phải giá trị nền | B | Đợt 4 (nối màn) | M | Thường | UI/UX | P-E43, P-F15 |
| [P-F37](P-F37-giao-do-va-hang-chu-giu-o-luoi.md) | «Chuyển cho…» ở Quan hệ, và lưới Wiki × Timeline hiện ai sở hữu, ai đang giữ | B | Đợt 4 (nối màn) | S | Thường | UI/UX | P-K45, P-E38, P-E44, P-G13 |
| [P-F38](P-F38-viet-tu-y-nay.md) | «Viết từ ý này»: mở bản thảo mới có sẵn chữ của ý | B | Đợt 3 (nối màn) | M | Cơ chế | Cơ chế (N3), UI/UX, Hợp đồng | P-F12, P-G75 |
| [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) | Kết quả Tìm kiếm mở cạnh Chương đang viết khi đủ chỗ | B | Đợt 3 (dọn lỗi) | L | Cơ chế | Cơ chế (N3), UI/UX | P-E81 |
| [P-F41](P-F41-tab-wiki-y-tuong-o-trang-truyen.md) | Wiki và Ý tưởng của đúng Truyện ở trang Truyện, Wiki của đúng Quyển ở trang Quyển | B | Đợt 3 (nối màn) | L | Thường | UI/UX | P-E05, P-E29, P-F18 |
| [P-F42](P-F42-thanh-phan-chung-cong-tac-o-nhap-dai-bao.md) | Công tắc, ô nhập, dải báo thấy rõ; Cài đặt › Dữ liệu nói đúng trạng thái sao lưu | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX | — |
| [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md) | Tìm kiếm: chọn được Truyện để tìm, đọc được đoạn trước và sau, có lối sang Ý tưởng và Wiki | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX, Hợp đồng | P-F32, P-G16, P-E73 |
| [P-F44](P-F44-khep-phien-luon-co-moc.md) | Khép phiên viết thì luôn có mốc cuối phiên, kể cả khi mọi chữ đã tự lưu | B | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N3) | P-E25, P-E93 |
| [P-F45](P-F45-trang-y-tuong-bao-loi-tai-cho.md) | Trang Ý tưởng: lỗi báo ngay tại chỗ, đổi vòng đời lỗi thì trả lại giá trị cũ, thẻ và cột gọn | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX | P-B46, P-E06, P-E29 |
| [P-F46](P-F46-cot-phien-ban-luot-hai.md) | Bản cũ: mở lại đúng bản đã đăng, viết bản mới từ đây, so một mốc, đóng thì về Chương, đổi tên | B | Đợt 3 (nối màn) | M | Cơ chế | Cơ chế (N3, N4), UI/UX | P-E25, P-G19, P-F69 |
| [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md) | Ghi được đã gửi bản nào của Chương cho ai, mở lại đúng bản đó | B | Đợt 5 (10) | M | Cơ chế | Cơ chế (N1), UI/UX, Hợp đồng | P-G52, P-F46 |
| [P-F49](P-F49-hanh-trinh-viet-quay-lai-sau-khi-nghi.md) | Hành trình viết: quay lại sau khi nghỉ, phiên ghi đủ bài, ghi chú lúc dừng, cột mốc ghim hiện ở Thư viện | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-E34, P-G20 |
| [P-F51](P-F51-muc-tieu-theo-ky.md) | Mục tiêu viết theo kỳ, tạm nghỉ được; tắt được việc ghi giờ viết | B | Đợt 5 (10) | L | Cơ chế | Cơ chế (N6), UI/UX | P-E99 |
| [P-F53](P-F53-gan-nguon-cho-ho-so.md) | Gắn nguồn cho hồ sơ và cho từng trường, ngay từ chữ đang bôi | B | Đợt 5 (10) | S | Thường | UI/UX | P-E47, P-K20 |
| [P-F54](P-F54-danh-sach-wiki-tim-lai-duoc.md) | Danh sách Wiki: quay lại đúng hồ sơ vừa đọc, xếp được, có «Bỏ lọc», sang trang thì về đầu | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX | P-E05 |
| [P-F57](P-F57-ghi-lan-dang-dung-ban.md) | Ghi lần đăng đúng bản, sửa được, ghi nhiều Chương một lượt; Tiến độ đếm đúng | B | Đợt 3 (nối màn) | L | Thường | UI/UX | P-G22, P-F18, P-F73 |
| [P-F58](P-F58-noi-mo-va-tao-ban-dich.md) | Mở bản dịch cạnh Chương, tạo và đánh dấu bản dịch, trên kho thật | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-F62, P-G90, P-B50, P-G24, P-G25 |
| [P-F59](P-F59-noi-ra-ban-dich.md) | Rà bản dịch: biết khi nào bản gốc đã đổi, xem đúng chỗ đổi, đánh dấu đã rà | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-F58, P-K33, P-F46 |
| [P-F60](P-F60-dich-ca-truyen.md) | Dịch cả Truyện: thấy Chương nào đã dịch, cần rà; tra và ghi thuật ngữ ngay chỗ đang dịch | B | Đợt 5 (10) | M | Thường | UI/UX | P-F59, P-F03, P-E99, P-F76 |
| [P-F61](P-F61-soan-thao-mo-khi-chua-co-chuong.md) | Mở Hành trình viết, Thuật ngữ từ trang Truyện: vào Soạn thảo dù chưa mở Chương nào | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | P-E99 |
| [P-F62](P-F62-bo-cong-cu-noi-that.md) | Bộ công cụ nói thật: phần nào chưa có, gói thêm những gì, bật riêng cho Quyển thì dùng được | B | Đợt 3 (nối màn) | L | Cơ chế | Cơ chế (N6), Hợp đồng, UI/UX | P-E04 |
| [P-F63](P-F63-soan-thao-sat-mep-bot-tang.md) | Soạn thảo sát mép, bớt một tầng: thanh trên ghi chỗ đang viết, nút lệnh về hàng tab | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | — |
| [P-F65](P-F65-trang-luu-tru-xem-duoc-chu.md) | Trang Lưu trữ: xem chữ trước khi lấy lại, có Arc; nháp rời ở Thư viện cất được | B | Đợt 3 (nối màn) | S | Thường | UI/UX | P-F73, P-G30, P-G31 |
| [P-F66](P-F66-hop-nhap-ban-thao-tu-tep.md) | Nhập bản thảo từ Word, Markdown, văn bản: chọn tệp, xem trước, chỉnh, chọn đích | B | Đợt 5 (phát hành) | M | Thường | UI/UX | P-G67, P-G69, P-G35 |
| [P-F67](P-F67-can-xu-ly-mo-dung-cho.md) | Cần xử lý: mỗi việc nói rõ chuyện gì, mở đúng chỗ, gắn lại được cảnh, lọc theo Quyển | B | Đợt 3 (nối màn) | L | Cơ chế | Cơ chế (N3), Hợp đồng, UI/UX | P-G37, P-F73, P-G36 |
| [P-F68](P-F68-wiki-x-timeline-khung-ben-va-keo.md) | Wiki × Timeline: khung Tại mốc đứng cạnh lưới, kéo được, xem riêng một Quyển, Enter là ghi | B | Đợt 4 (sửa hình) | M | Thường | UI/UX | P-E24 |
| [P-F69](P-F69-phien-ban-va-so-sanh-doc-duoc.md) | Phiên bản và So sánh đủ rộng để đọc, phím chạy ngay; «bản chính» chỉ còn một nghĩa | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX | P-E25, P-B82 |
| [P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md) | Tìm ra chức năng bằng Bảng lệnh; Trợ giúp đủ mục, đọc được khi kho chưa mở, giấy phép đúng | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-B96, P-C39 |
| [P-F71](P-F71-don-sau-dot-1478.md) | Dọn lỗi nhỏ sau đợt gộp 30/12: nơi sao lưu, về Timeline, chỗ tô kẹt, mốc «Đã đăng» sót | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | — |
| [P-F73](P-F73-khung-danh-sach-va-trang-doc.md) | Khung «danh sách và trang đọc» dùng chung; danh sách Timeline là nơi dùng đầu tiên | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | — |
| [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) | Ngoài vùng gõ, Ctrl+Z hoàn tác lượt dời, lưu trữ, đổi tên vừa làm; Chương mới vào đúng Quyển | B | Đợt 3 (nối màn) | M | Thường | UI/UX | P-E33, P-E20 |
| [P-F75](P-F75-phim-ngoac-va-tu-dong-dong-ngoac.md) | Đang bôi chữ mà gõ dấu ngoặc thì bọc chữ đó; không bôi thì có luôn dấu đóng | B | Đợt 3 (nối màn) | M | Cơ chế | Cơ chế (N3), Danh mục, UI/UX | P-F03 |
| [P-F76](P-F76-thuat-ngu-danh-sach-va-trang-doc.md) | Thuật ngữ theo kiểu danh sách và trang đọc; hồ sơ Wiki có «Tên theo ngôn ngữ» | B | Đợt 3 (sửa hình) | M | Thường | UI/UX | P-E99, P-F73 |
| [P-F77](P-F77-don-sau-dot-1500.md) | Dọn lỗi nhỏ sau đợt gộp #1500: Bảng lệnh khi đọc hồ sơ lỗi, việc «Cần gắn lại» sót, chỗ cũ của cảnh nhập từ gói | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX, Hợp đồng | — |
| [P-F78](P-F78-sau-man-giu-khung-khi-dang-tai.md) | Sáu màn giữ khung khi đang tải hay đọc lỗi; thanh điều hướng không đẩy lệch cửa sổ | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | — |
| [P-F79](P-F79-cot-kiem-tra-di-toi-tung-cho.md) | Cột công cụ: Kiểm tra đi tới từng chỗ lặp, có độ dài dự kiến; Timeline đọc lỗi vẫn có lối về | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX | P-E27 |
| [P-F80](P-F80-gio-cho-chuong-chua-chia-canh-va-doi-ca-chuoi.md) | Giờ cho Chương chưa chia cảnh; đổi giờ một cảnh thì dời được các cảnh sau | B | Đợt 4 (8B) | M | Thường | UI/UX, Hợp đồng | P-E40, P-F14 |
| [P-F82](P-F82-tim-canh-o-timeline.md) | Timeline có ô «Tìm cảnh» theo tên và tóm tắt | B | Đợt 3 (nối màn) | M | Thường | UI/UX, Hợp đồng | P-F27, P-F43 |
| [P-F84](P-F84-chia-chuong-tai-con-tro.md) | «Chia Chương tại con trỏ…» trong Soạn thảo | B | Đợt 3 (3g) | M | Thường | UI/UX | P-K46, P-A99 |
| [P-F88](P-F88-don-sau-cac-dot-31-12.md) | Dọn sau các đợt gộp 31/12: phục hồi gặp gói hỏng thì chọn được gói khác, lần đầu mở app không để lại thư mục trống, các ca thử còn thiếu | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX | P-F63, P-E78, P-G43, P-E28, P-F07 |
| [P-F89](P-F89-dang-viet-o-khung-phu.md) | Viết ở khung phụ rồi đưa bản thảo vào Truyện: gõ tiếp được, không mất chữ | B | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N3) | — |
| [P-F90](P-F90-bao-viec-moi-khi-doi-va-dong-nhieu-viec.md) | Dời Chương xong biết ngay sinh ra việc gì; đóng nhiều việc ở Cần xử lý một lượt | B | Đợt 3 (nối màn) | M | Cơ chế | Cơ chế (N2), Hợp đồng, UI/UX | P-F67, P-E91 |
| [P-F91](P-F91-khung-viet-gon-va-thanh-tim-mot-hang.md) | Khung viết gọn: đầu khung và thanh Tìm một hàng, thanh nổi đi theo chữ, tab nói đúng đang mở gì | B | Đợt 3 (sửa hình) | L | Thường | UI/UX | — |
| [P-F94](P-F94-don-sau-dot-1680.md) | Dọn sau đợt #1680: ô độ dài Chương, khung bản cũ khi mở lại, tự sao lưu khi rút ổ | B | Đợt 3 (dọn lỗi) | L | Thường | UI/UX | P-G02, P-G67, P-E79 |
| [P-F95](P-F95-hop-khong-lam-mat-chu-va-con-tro.md) | Hộp gửi lỗi không mất chữ, đóng hộp thì con trỏ về đúng chỗ | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-F25, P-F46 |
| [P-F96](P-F96-lich-dat-ngay-va-lay-tu-truyen-khac.md) | Lịch: «Đặt ngày cho lúc này…», và lấy lịch đã chỉnh từ Truyện khác | B | Đợt 5 | M | Thường | UI/UX, Hợp đồng | P-E40, P-F31 |
| [P-F97](P-F97-luu-tru-noi-dung-muc-dang-an.md) | Lưu trữ nói đúng: mục bị ẩn không báo «đã được lấy lại», mở đúng tab, đếm đủ Arc | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | — |
| [P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md) | Nhập gói nói thật: hồ sơ và ý tưởng nhận từ gói thay hẳn bản trong kho | B | Đợt 3 (dọn lỗi) | S | Thường | UI/UX | — |
| [P-F99](P-F99-mo-tu-cho-gan-toi-ban-dang-viet.md) | Bấm cảnh, tên hay ý đã gắn vào chữ: mở đúng bản đang viết, không mở bản chính | B | Đợt 3 (dọn lỗi) | S | Thường | UI/UX | P-F29, P-F67, P-F46 |
| [P-G01](P-G01-ghi-chu-gan-doan.md) | Ghi chú gắn đoạn: ghi, xem, đánh dấu xong ngay cạnh bản văn | A | Đợt 3 (3g) | L | Cơ chế | Cơ chế (N3), UI/UX, Hợp đồng | P-B64, P-G36 |
| [P-G02](P-G02-tim-y-bang-vai-tu-roi.md) | Tìm ý tưởng bằng vài từ rời nhau | A | Đợt 3 (7A) | M | Thường | Hợp đồng, UI/UX | P-A88, P-C35 |
| [P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) | Tên nhân vật đã xác nhận: chữ trở về thì liên kết trở về | A | Đợt 5 (10) | M | Cơ chế | Cơ chế (N3), Hợp đồng | P-M93 |
| [P-G05](P-G05-quan-he-gia-dinh-theo-moc.md) | Quan hệ: ghi được cha mẹ nuôi, gia đình và xưng hô theo mốc, thêm «bạn» và «anh chị em» (lõi) | D | Đợt 4 (8A) | M | Thường | Hợp đồng | — |
| [P-G06](P-G06-quan-he-ket-thuc-truoc-truyen.md) | Quan hệ đã kết thúc trước khi truyện bắt đầu (lõi) | D | Đợt 4 (8A) | M | Cơ chế | Cơ chế (N1, N8), Schema, Hợp đồng | P-M84, P-G05 |
| [P-G07](P-G07-lich-chi-ghi-toi-bac-da-biet.md) | Giờ của cảnh: chỉ biết ngày thì không coi là 0:00 (lõi) | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N5) | P-E39 |
| [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md) | Tìm kiếm đếm đủ số đoạn từng Chương và tải được phần còn lại | C | Đợt 5 (10-8) | M | Cơ chế | Cơ chế (N7), Hợp đồng | P-F32, P-C35 |
| [P-G09](P-G09-mot-canh-nhieu-viec-cua-menh-de.md) | Một cảnh ghi được nhiều sự việc của một mệnh đề, và giữ câu đã nói (lõi) | D | Đợt 4 (8C) | M | Cơ chế | Cơ chế (N1) | P-K16 |
| [P-G10](P-G10-nhan-lich-dung-nam-dung-ten-bac.md) | Nhãn lịch: chỉ tới bậc đã biết, đúng năm và đúng tên bậc (lõi) | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N5), Hợp đồng | P-G07 |
| [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) | Bản làm việc hỏng hoặc mất thì phục hồi được bản sao lưu ngay trên máy này | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1), UI/UX | P-E71, P-F28 |
| [P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md) | Giao đồ trong một bước, và dời Chương làm mất khoảng quan hệ thì có báo (lõi, lệnh) | D | Đợt 4 (8A) | M | Cơ chế | Cơ chế (N1), Hợp đồng | P-E36, P-G48, P-G62 |
| [P-G14](P-G14-nhieu-dieu-cung-luc-va-chi-trong-chuong-nay.md) | Dữ kiện theo mốc: nhiều điều cùng lúc, và «Chỉ trong Chương này» (lõi) | D | Đợt 4 (9) | M | Cơ chế | Cơ chế (N1), Schema, Hợp đồng | P-M85 |
| [P-G15](P-G15-ngung-go-chi-giu-ban-moi-nhat-trong-ngay.md) | Sao lưu: quá năm bản thì dọn bản tự động trùng ngày trước, bản cuối các ngày trước còn nguyên (lõi) | A | Đợt 5 (phát hành) | S | Cơ chế | Cơ chế (N1) | — |
| [P-G16](P-G16-tim-ra-ten-chuong-va-hai-cach-dat-dau.md) | Tìm kiếm: ra theo tên Chương, «Hòa» và «Hoà» là một, mất điện xong vẫn thấy đủ chữ (lõi) | C | Đợt 5 (10-8) | L | Cơ chế | Cơ chế (N3, N5, N7) | P-B87 |
| [P-G18](P-G18-so-sanh-ban-dan-ve.md) | So sánh hiểu được bản dán về: đoạn giống nhau thì ghép với nhau (lõi) | C | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N3, N7) | — |
| [P-G19](P-G19-doi-ten-va-bo-phien-ban-vua-tao.md) | Phiên bản đổi tên được, tạo nhầm thì hoàn tác được (lõi và lệnh) | C | Đợt 3 (nối màn) | M | Cơ chế | Cơ chế (N1), Hợp đồng | — |
| [P-G20](P-G20-phien-dang-viet-va-phien-gan-nhat.md) | Hành trình viết đọc được phiên đang mở, phiên gần nhất và số tiếng từng bài (lõi) | D | Đợt 3 (7E) | S | Cơ chế | Cơ chế (N1, N7), Hợp đồng | — |
| [P-G21](P-G21-ghi-viec-da-lam-ngoai-soan-thao.md) | Ghi việc đã làm ngoài Soạn thảo: dàn ý, tra tư liệu, viết trên giấy | D | Đợt 5 (10) | M | Cơ chế | Cơ chế (N1), UI/UX, Hợp đồng | P-F49 |
| [P-G22](P-G22-lan-dang-dung-ban-va-sua-duoc.md) | Lần đăng: ghi đúng bản lúc đăng, sửa và bỏ được lần ghi nhầm, ghi nhiều Chương một lượt (lõi) | C | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N3, N7), Hợp đồng | — |
| [P-G24](P-G24-doi-ngon-ngu-tai-lieu.md) | Đổi được ngôn ngữ của một tài liệu (lõi và lệnh) | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N3), Hợp đồng | — |
| [P-G25](P-G25-ban-dich-thuoc-chuong.md) | Bản dịch của một Chương thuộc về Chương đó, và đọc được Chương nào đã dịch, cần rà (lõi) | D | Đợt 3 (nối màn) | L | Cơ chế | Cơ chế (N2, N7), Hợp đồng | P-B50 |
| [P-G26](P-G26-chi-muc-loi-de-lai-dau.md) | Chỉ mục tìm lỗi thì để lại dấu, tự thử lại, không chặn mở kho | B | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N5, N6), Hợp đồng | — |
| [P-G27](P-G27-nguon-tim-theo-cong-cu.md) | Tắt một công cụ thì Tìm kiếm không trả nội dung của công cụ đó (lõi) | B | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N5) | P-B87 |
| [P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md) | Nhập gói: nhận được Chương đã viết thêm rồi đổi tên hay đổi chỗ ở máy khác (lõi) | A | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N1) | P-A64 |
| [P-G29](P-G29-tep-xuat-mang-so-chuong.md) | Xuất Markdown: tên tệp mang đúng số Chương, Chương chưa tên vẫn nhận ra được (lõi) | A | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N1) | — |
| [P-G30](P-G30-luu-tru-doc-duoc-va-du-loai.md) | Lưu trữ: đọc được chữ, nhận ra mục chưa tên, có cả Arc (lõi và lệnh) | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N1, N2), Hợp đồng | P-A74, P-A83 |
| [P-G31](P-G31-luu-tru-ca-truyen.md) | Lưu trữ cả một Truyện và lấy lại nguyên vẹn (lõi và lệnh) | A | Đợt 3 (dọn lỗi) | L | Cơ chế | Cơ chế (N1, N2), Hợp đồng | P-A74, P-G30 |
| [P-G32](P-G32-xem-truoc-va-gop-ho-so-lenh.md) | Wiki: xem trước, gộp và hoàn tác gộp hồ sơ qua lệnh thật (lõi và lệnh) | D | Đợt 3 (nối màn) | M | Cơ chế | Cơ chế (N0), Hợp đồng | P-B67, P-M82, P-M83, P-K12 |
| [P-G33](P-G33-lay-lai-quyen-du-moi-thu.md) | Lấy lại Quyển vừa cất: hồ sơ, ý tưởng, cảnh dự kiến về lại Quyển (lõi) | A | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N2) | P-A32, P-A60, P-M87 |
| [P-G34](P-G34-doc-tep-word-va-tach-chuong.md) | Nhập bản thảo: đọc Word, Markdown, văn bản thuần và tách Chương (lõi, chưa ghi kho) | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N9) | P-A28, P-B25 |
| [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md) | Nhập bản thảo: xem trước và ghi các Chương vào Truyện (lõi và lệnh) | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1, N9), Hợp đồng | P-G34 |
| [P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) | Sửa câu chữ trong cảnh không làm cảnh mất chỗ gắn (lõi) | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N3) | P-A47, P-G03 |
| [P-G37](P-G37-can-xu-ly-khong-mo-lai-viec-da-xong.md) | Cần xử lý: việc đã xong không tự mở lại, biết việc thuộc Chương nào và vì sao (lõi và lệnh) | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N2), Hợp đồng | P-A72, P-M69, P-A84 |
| [P-G39](P-G39-thieu-gio-chi-tinh-tu-luc-bat.md) | Cảnh chưa ghi giờ: chỉ thành việc khi bật giờ, tính từ lúc bật; phần cũ quét bằng tay (lõi và lệnh) | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N2, N6), Hợp đồng | P-M89, P-E39, P-G07 |
| [P-G40](P-G40-moc-cu-hong-khong-chan-mo-app.md) | Một mốc cũ của một Chương bị hỏng vẫn mở được app để viết | A | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N3), UI/UX | — |
| [P-G41](P-G41-luu-loi-de-lai-dau.md) | Lưu, sao lưu, phục hồi lỗi thì để lại một dòng để tìm nguyên nhân | A | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N0) | P-G26 |
| [P-G42](P-G42-giao-dien-khong-dung-duoc-tu-mo-lai.md) | Giao diện không dựng được hay bị treo thì tự mở lại, không để màn trắng | A | Đợt 3 (dọn lỗi) | L | Cơ chế | Cơ chế (N0, N13), UI/UX | P-B16, P-B17, P-B21 |
| [P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) | Phục hồi bản sao lưu cạnh kho đang mở; mở kho khác, đổi qua lại | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N1), UI/UX | P-E71, P-E76 |
| [P-G44](P-G44-sao-chep-ban-thao-hoan-tac-tao-chuong.md) | Sao chép bản thảo sang nơi khác; hoàn tác «Tạo Chương từ bản thảo» | A | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N0, N2), Hợp đồng | P-A97 |
| [P-G45](P-G45-chuyen-doan-sang-chuong-khac.md) | Chuyển đoạn đã chọn sang Chương khác, cảnh và liên kết đi theo | A | Đợt 6 (sau beta) | L | Cơ chế | Cơ chế (N2, N3, N10), Hợp đồng, UI/UX | P-C30, P-A99 |
| [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) | Nhập gói: nhập lại gói có lượt gộp hồ sơ, gói đã gỡ giờ cảnh, và kết quả trả đúng Truyện đích (lõi) | A | Đợt 4 (8C) | M | Cơ chế | Cơ chế (N1) | P-M88, P-M99 |
| [P-G47](P-G47-ten-khac-chi-khac-dau-va-ten-song-qua-tach-doan.md) | Tên trong Wiki: ghi được tên chỉ khác dấu; tên đã xác nhận còn chỗ khi tách, nối, dời đoạn (lõi) | A | Đợt 5 (10) | M | Cơ chế | Cơ chế (N3) | P-G36 |
| [P-G48](P-G48-bac-va-ky-nang-chi-trong-chuong-nay.md) | Bậc và kỹ năng «Chỉ trong Chương này» (lõi) | D | Đợt 4 (9) | M | Cơ chế | Cơ chế (N1), Schema | P-M54, P-M55, P-M96 |
| [P-G49](P-G49-lenh-cham-kho-khong-dung-luong-cua-so.md) | Lệnh chạm kho không làm cửa sổ đứng: chạy ngoài luồng chính | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N2, N3) | — |
| [P-G50](P-G50-cho-dung-cua-mot-ho-so.md) | Hồ sơ Wiki cho biết đang được dùng ở đâu | D | Đợt 4 (9) | M | Thường | UI/UX, Hợp đồng | P-F29, P-E30 |
| [P-G51](P-G51-trang-treo-that-thi-dung-lai-cua-so.md) | Trang treo thật thì có cứu được không: đo trên WebView2, không được thì dựng lại cửa sổ | A | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N6) | P-G42 |
| [P-G52](P-G52-xuat-dung-ban-dang-hien.md) | Xuất Markdown ở Soạn thảo lấy đúng bản đang hiện, và nói rõ là bản nào | A | Đợt 3 (dọn lỗi) | M | Thường | Hợp đồng, UI/UX | P-F63 |
| [P-G53](P-G53-khoang-nhay-thoi-gian.md) | Khoảng nhảy thời gian: Lilikan chỉ tự gắn khi chắc chắn, tác giả tự đánh dấu và tự quy ước | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N1), Schema, Hợp đồng, UI/UX | P-E40, P-G39 |
| [P-G54](P-G54-biet-mot-phan-khi-nhieu-dap-an.md) | Mệnh đề có hai đáp án cùng đúng: biết một là «Biết một phần» | D | Đợt 4 (8C) | M | Cơ chế | Cơ chế (N1), Schema, Hợp đồng, UI/UX | P-E42 |
| [P-G55](P-G55-doi-chuong-ma-trang-thai-khac-truoc.md) | Dời Chương mà điều dùng trong đó khác trước thì có một việc cho cả Chương | D | Đợt 4 (9) | M | Cơ chế | Cơ chế (N2), Hợp đồng | P-E43, P-G62, P-G13, P-G71 |
| [P-G56](P-G56-thu-tu-cac-con-va-xung-ho.md) | Xếp thứ tự các con để app chọn đúng «bác» hay «chú» | D | Đợt 4 (8A) | M | Cơ chế | Cơ chế (N1), Schema, Hợp đồng, UI/UX | P-E38 |
| [P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md) | Tìm kiếm: chỉ đúng «Lan», và tìm đoạn có đủ các từ dù không liền nhau | C | Đợt 5 (10-8) | M | Cơ chế | Cơ chế (N5), Hợp đồng, UI/UX | P-K19, P-U11, P-G08, P-F39, P-F43 |
| [P-G59](P-G59-sao-luu-khi-ban-cu-khong-doc-duoc.md) | Sao lưu: một bản cũ không đọc được vẫn tạo được bản mới; hỏi trạng thái không đọc lại mọi gói | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1, N7), Hợp đồng | — |
| [P-G60](P-G60-xoa-toan-bo-nhat-ky-viet.md) | Xóa được toàn bộ nhật ký viết trên máy này | D | Đợt 5 (10) | M | Cơ chế | Cơ chế (N0, N6), Hợp đồng, UI/UX | P-G65, P-F51 |
| [P-G61](P-G61-chuong-da-sua-sau-khi-dang.md) | Tiến độ biết Chương nào đã sửa sau khi đăng, sau khi sẵn sàng; đặt nhãn nhiều Chương một lượt (lõi và lệnh) | D | Đợt 3 (7E) | M | Cơ chế | Cơ chế (N2), Hợp đồng | — |
| [P-G62](P-G62-diem-goi-truoc-khi-doi-chuong.md) | Mô-đun đọc được trạng thái ngay trước khi mạch kể đổi (điểm gọi ở lõi) | A | Đợt 4 (9) | S | Cơ chế | Cơ chế (N2) | — |
| [P-G63](P-G63-canh-giu-cho-bon-ca-con-lai.md) | Cảnh không nhảy chỗ: Enter ở đầu đoạn giữ ID, và bốn ca còn lại của cảnh giữ chỗ | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N3) | P-G36 |
| [P-G64](P-G64-nhieu-noi-dang-cung-luc.md) | Một Truyện đăng ở nhiều nơi: ghi, xem và đếm riêng từng nơi | D | Đợt 3 (7E) | M | Cơ chế | Cơ chế (N2), Hợp đồng, UI/UX | P-F57, P-G61 |
| [P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) | Phục hồi kho trên máy mới thì có lại nhật ký viết | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1), Hợp đồng | P-G43 |
| [P-G66](P-G66-bon-cho-nho-o-loi.md) | Lõi: mất điện lúc thay chỉ mục vẫn tìm đủ chữ; sửa đáp án không đổi thứ tự; hai chỗ còn coi «Hòa», «Hoà» là khác nhau | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N1, N5) | P-E41, P-E36, P-G16 |
| [P-G67](P-G67-tach-chuong-hieu-nhieu-kieu-trinh-bay.md) | Đọc bản thảo Word: hiểu tên Chương ở dòng dưới, «Chap 1», «[Chương 1]», nhiều tệp nhiều Chương; nhớ số Chương trong tệp | A | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N1) | P-G34 |
| [P-G68](P-G68-timeline-doc-lap-doi-ten-cat-xoa.md) | Timeline độc lập: dời, xóa cảnh chạy được; đổi tên, cất và lấy lại cả Timeline | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N2), Hợp đồng, UI/UX | P-F27 |
| [P-G69](P-G69-hop-cai-dat-cua-truyen.md) | Cài đặt của Truyện: kiểu ngoặc kép và số của Chương đầu tiên theo từng Truyện | B | Đợt 5 (phát hành) | M | Cơ chế | Cơ chế (N6, N2), Hợp đồng, UI/UX | P-E57 |
| [P-G70](P-G70-don-lich-su-chay-that.md) | Lịch sử tự lưu được dọn thật: kho không phình mãi, không khựng lúc viết | A | Đợt 5 (10) | M | Cơ chế | Cơ chế (N4, N1) | P-G86, P-E95 |
| [P-G71](P-G71-ban-ghi-ke-ben-khi-go-sua-cat.md) | Dữ kiện theo mốc: gỡ, sửa hay cất Chương thì bản ghi kề bên không bị bỏ quên (lõi) | D | Đợt 4 (9) | L | Cơ chế | Cơ chế (N1), Hợp đồng | P-G14 |
| [P-G72](P-G72-phuc-hoi-du-buoi-viet-cuoi.md) | Phục hồi trên máy mới có đủ buổi viết cuối: lấy cả gói Truyện mới hơn gói Toàn Thư viện | A | Đợt 5 (phát hành) | L | Cơ chế | Cơ chế (N1), Hợp đồng, UI/UX | P-A92, P-G43, P-E28 |
| [P-G73](P-G73-giu-ban-truoc-khi-nang-cap-kho.md) | Lên bản app mới: giữ một bản của kho trước khi đổi định dạng | A | Đợt 5 (sau bản beta đầu) | M | Cơ chế | Cơ chế (N1), Hợp đồng, UI/UX | P-G11 |
| [P-G74](P-G74-chuong-dau-cua-quyen-trong.md) | Viết Quyển 2 trước rồi mới viết Quyển 1: Chương của Quyển 1 vẫn kể trước (lõi) | D | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N2), Hợp đồng, UI/UX | P-A96, P-F06 |
| [P-G75](P-G75-nhap-co-y-tuong-vao-truyen-duoc.md) | Nháp đã ghi ý vẫn đưa được vào Truyện, và ý theo bài khi thành Chương | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N2, M1), UI/UX | — |
| [P-G76](P-G76-kiem-cheo-luc-nhap-cho-menh-de-va-ban-dich.md) | Nhập gói: kiểm chéo cả mệnh đề và bản dịch trước khi ghi; màn nhập kể mục bị kéo theo | A | Đợt 4 (8C) | M | Cơ chế | Cơ chế (N1, M6), Hợp đồng, UI/UX | P-G90, P-A89, P-G46 |
| [P-G77](P-G77-cat-chuong-giu-moc-bac-ky-nang-quan-he.md) | Cất Chương thì mốc của bậc, kỹ năng và quan hệ cũng được lo (lõi, lệnh) | D | Đợt 4 (9) | M | Cơ chế | Cơ chế (N1), Hợp đồng | P-K45, P-G13, P-G71 |
| [P-G78](P-G78-me-ke-em-chong-co-ten-goi.md) | Mẹ kế, em chồng, em vợ có tên gọi; người không có từ thì có đường đi (lõi) | D | Đợt 4 (8A) | M | Cơ chế | Cơ chế (N1), Hợp đồng | — |
| [P-G79](P-G79-du-kien-gia-tri-chung-va-chi-trong-chuong.md) | Dữ kiện theo mốc: món có sẵn không biến mất, đổi được «Chỉ trong Chương này» sau khi ghi (lõi) | D | Đợt 4 (9) | M | Cơ chế | Cơ chế (N1, M2), Hợp đồng | P-G71 |
| [P-G80](P-G80-doi-quyen-thi-chuong-di-theo.md) | Dời một Quyển thì các Chương bên trong đi theo (lõi và lệnh) | D | Đợt 3 (sửa hình) | M | Cơ chế | Cơ chế (N2), Hợp đồng | P-A96 |
| [P-G81](P-G81-quyen-ngoai-truyen.md) | Đánh dấu cả một Quyển là ngoại truyện | B | Đợt 6 (sau beta) | M | Cơ chế | Cơ chế (N2), Hợp đồng, UI/UX | P-F13, P-C30 |
| [P-G82](P-G82-ban-rieng-nhan-cho-noi-cua-truyen.md) | Sao chép hồ sơ Dùng chung để chỉnh riêng: các tên đã nối trong Truyện chuyển sang bản riêng (lõi và lệnh) | D | Đợt 4 (nối màn) | M | Cơ chế | Cơ chế (N10), Hợp đồng | P-F16, P-K04 |
| [P-G83](P-G83-qua-doi-thi-con-ho-hang.md) | Vợ chồng, cha mẹ nuôi: qua đời thì họ hàng vẫn gọi như cũ, chấm dứt mới hết (lõi và lệnh) | D | Đợt 4 (8A) | M | Cơ chế | Cơ chế (N5, N10), Hợp đồng | P-G06, P-G78 |
| [P-G84](P-G84-su-kien-chi-biet-nam.md) | Sự kiện chỉ biết năm thì app nhớ là chỉ biết năm (lõi và lệnh) | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N5), Hợp đồng | P-G07, P-E63, P-G10 |
| [P-G85](P-G85-giu-ban-truoc-khi-nhap-goi.md) | Nhập gói thay hồ sơ, ý tưởng: tự giữ một bản của Truyện trước, lấy lại được | A | Đợt 6 (sau beta) | M | Cơ chế | Cơ chế (N1), Hợp đồng, UI/UX | P-C30, P-A90, P-F98 |
| [P-G86](P-G86-giu-moc-truoc-khi-khoi-phuc.md) | Khôi phục bản cũ thì bản vừa bị thay luôn còn; «Giữ mốc này» để một mốc không bị dọn | A | Đợt 5 (10) | M | Cơ chế | Cơ chế (N1, N4), Hợp đồng, UI/UX | P-E95, P-F46 |
| [P-G87](P-G87-sua-lich-doi-ten-thang-giu-ngay.md) | Sửa lịch: tên từng tháng, thêm bớt tháng trong một lượt, và giữ được ngày đã ghi của cảnh (lõi và lệnh) | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N1, N5), Hợp đồng | P-G10, P-G84 |
| [P-G88](P-G88-lan-dang-giu-so-chuong.md) | Lần đăng nhớ số Chương lúc đăng (lõi và lệnh) | D | Đợt 5 (phát hành) | S | Cơ chế | Cơ chế (N2), Schema, Hợp đồng | P-G22 |
| [P-G89](P-G89-ba-cho-nho-timeline-quan-he.md) | Năm chỗ nhỏ ở lõi Timeline và Quan hệ: chèn cảnh sau khi xóa Quyển, chuyển loại quan hệ, mở cây gia đình | D | Đợt 4 (dọn lỗi) | M | Cơ chế | Cơ chế (N2, N1) | — |
| [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md) | Bản dịch đi theo khi đưa nháp vào Truyện, và là một mục riêng khi nhập gói (lõi) | D | Đợt 3 (nối màn) | L | Cơ chế | Cơ chế (N2, N7) | P-G75, P-G28, P-G25 |
| [P-G91](P-G91-lay-thuat-ngu-tu-truyen-khac.md) | Bảng Thuật ngữ: «Lấy từ Truyện khác…» | D | Đợt 5 (10) | S | Thường | Hợp đồng, UI/UX | P-F76 |
| [P-G92](P-G92-kho-hong-mot-phan.md) | Kho chỉ hỏng một phần: một Chương, hay riêng nhật ký viết, thì không phải thay cả kho | A | Đợt 5 (10) | M | Cơ chế | Cơ chế (N1, N4), Hợp đồng, UI/UX | P-G73, P-G60, P-G11, P-G65 |
| [P-G93](P-G93-danh-sach-muc-tieu-viet.md) | Danh sách Mục tiêu viết: nhiều mục tiêu, đo theo phiên, Chương, tháng, ghim và lấy lại | B | Đợt 5 (10) | M | Thường | UI/UX | P-F51 |
| [P-G94](P-G94-nhap-goi-biet-ben-nao-moi-hon.md) | Nhập gói biết bên nào mới hơn; Chương mới của gói đứng liền nhau, không xen vào Chương mới ở máy này | A | Đợt 5 (trước beta) | M | Cơ chế | Cơ chế (N1), Hợp đồng, UI/UX | P-F98, P-G46, P-A86 |
| [P-G95](P-G95-kiem-tra-xep-dung-va-noi-du.md) | Cột Kiểm tra: chỗ lặp sát nhau đứng đầu, sửa một chỗ không báo «hết» khi còn chỗ khác | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-F79 |
| [P-G96](P-G96-ghi-da-dang-lai-nhieu-chuong.md) | Đăng lại 30 Chương đã sửa thì ghi một lượt; chữ vừa nhập chính là chữ đã đăng | D | Đợt 3 (7E) | M | Thường | Hợp đồng, UI/UX | P-F57, P-G61 |
| [P-G97](P-G97-man-chua-mo-kho-viec-nen-lam.md) | Kho hỏng hay chưa mở được: nút chính là việc nên làm, không phải «Thử lại» vô ích | B | Đợt 3 (dọn lỗi) | S | Thường | UI/UX | P-F42, P-F88, P-G65 |
| [P-G98](P-G98-ngung-tay-bao-lau-thi-thoi-tinh.md) | Ngừng tay 3 phút mới thôi tính là đang viết, tác giả chỉnh được | D | Đợt 5 (trước beta) | M | Cơ chế | Cơ chế (N6), Hợp đồng, UI/UX | P-F51 |
| [P-G99](P-G99-tim-kiem-khop-ten-khong-che-ket-qua.md) | Tìm kiếm: dòng khớp tên không che kết quả; đoạn kề cũng tô; bản thảo đếm đúng | B | Đợt 3 (dọn lỗi) | M | Thường | UI/UX | P-G08 |
| [P-K01](P-K01-du-kien-theo-moc-the-gioi.md) | Dữ kiện có hiệu lực theo phút thế giới và theo sự kiện | D | Đợt 4 (9) | L | Cơ chế | Cơ chế (N0), Schema | P-K02, P-M98, P-M85, P-G14, P-G71 |
| [P-K02](P-K02-du-kien-theo-doan-van.md) | Dữ kiện bắt đầu ở giữa Chương, gắn với đoạn văn (lõi) | D | Đợt 4 (9) | L | Cơ chế | Cơ chế (N3, N10), Hợp đồng | P-M85, P-G36, P-G14, P-G71 |
| [P-K03](P-K03-menh-de-bat-dau-o-nen.md) | Mệnh đề và lượt bắt đầu ở «Nền», trước Chương đầu | D | Đợt 4 (8C) | M | Cơ chế | Cơ chế (N0), Schema | P-M91, P-M92, P-M86 |
| [P-K04](P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) | Gói sao lưu mang liên kết tên trong bản văn và ý đã đưa vào Wiki | D | Đợt 5 (10) | M | Cơ chế | Cơ chế (N10) | P-M94, P-A75, P-M93, P-M88 |
| [P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md) | Tìm tên hồ sơ có thể có trong một Chương để tác giả duyệt | D | Đợt 5 (10) | M | Cơ chế | Cơ chế (N3) | P-M93, P-K04, P-E45, P-K14 |
| [P-K06](P-K06-sua-va-hoan-tac-du-kien-theo-moc.md) | Sửa một bản ghi theo mốc và hoàn tác đúng một lượt ghi | D | Đợt 4 (9) | M | Cơ chế | Cơ chế (N0) | P-M47, P-M63 |
| [P-K07](P-K07-bai-viet-cua-muc-wiki.md) | Bài viết của từng mục hồ sơ Wiki: mỗi mục một Doc | D | Đợt 3 (7B) | M | Cơ chế | Cơ chế (N3), Schema | P-M81 |
| [P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) | Bài viết của mục Wiki đi qua sao lưu, nhập gói, sao chép; lệnh cho màn | D | Đợt 3 (7B) | M | Cơ chế | Cơ chế (N1, N10) | P-A75, P-K07, P-K11, P-C32, P-M88 |
| [P-K09](P-K09-gop-ho-so-co-bai-viet.md) | Gộp hai hồ sơ Wiki đều có bài viết, và hoàn tác | D | Đợt 3 (7B) | M | Cơ chế | Cơ chế (N0) | P-K08 |
| [P-K10](P-K10-loc-menh-de-theo-nguoi-biet.md) | Lọc danh sách mệnh đề theo người biết đúng, tin sai | D | Đợt 4 (8C) | S | Thường | — | P-M91, P-M67 |
| [P-K11](P-K11-sao-chep-rieng-y-co-noi-dung.md) | Nhập gói, chọn Sao chép riêng một ý: bản sao có nội dung riêng | D | Đợt 3 (dọn lỗi) | S | Cơ chế | Cơ chế (N1) | P-A75 |
| [P-K12](P-K12-loai-cua-muc-can-xem-khi-gop.md) | Gộp hồ sơ: mỗi mục cần xem lại ghi rõ là loại gì | D | Đợt 3 (dọn lỗi) | S | Thường | Hợp đồng | P-M55 |
| [P-K13](P-K13-doc-tu-dien-truong-qua-wiki-v1.md) | Hợp đồng đọc Wiki trả được định nghĩa trường | D | Đợt 4 (9) | S | Cơ chế | Hợp đồng | — |
| [P-K14](P-K14-codec-dau-goi-y-va-chuong-da-duyet.md) | Gói sao lưu mang dấu «Để sau» và Chương đã duyệt Wiki | D | Đợt 5 (10) | S | Cơ chế | Cơ chế (N10) | P-K04 |
| [P-K16](P-K16-ghi-chu-cua-menh-de.md) | Mệnh đề có ghi chú của tác giả, đi theo sao lưu và nhập gói | D | Đợt 4 (8C) | S | Cơ chế | Cơ chế (N1) | P-M86, P-K03 |
| [P-K17](P-K17-codec-lich-nhanh.md) | Sao lưu và Lấy bản gói với 10.000 sự kiện không chậm | D | Đợt 4 (9) | S | Cơ chế | Cơ chế (N1) | P-M99 |
| [P-K18](P-K18-tom-tat-va-truong-goi-y.md) | Hồ sơ Wiki: ghi được dòng tóm tắt, và mỗi mục gợi ý sẵn trường hay dùng (lõi) | D | Đợt 3 (7B) | M | Thường | Hợp đồng, Schema | P-M81 |
| [P-K19](P-K19-tim-ho-so-theo-noi-dung.md) | Tìm hồ sơ bằng điều đã ghi trong hồ sơ, không chỉ bằng tên | D | Đợt 3 (7B) | M | Thường | Hợp đồng | P-K08, P-B87, P-C35, P-G02 |
| [P-K20](P-K20-nguon-cua-ho-so.md) | Hồ sơ nhớ được lấy từ đoạn nào của Chương nào | D | Đợt 5 (10) | M | Cơ chế | Cơ chế (N3, N10), Hợp đồng | P-M93, P-K08, P-K04, P-E45 |
| [P-K22](P-K22-gop-ho-so-giu-du-truong.md) | Gộp hai hồ sơ: một bên có thì bổ sung, hai bên khác nhau thì tác giả chọn (lõi và hộp Gộp) | A | Đợt 3 (dọn lỗi) | L | Cơ chế | Cơ chế (N0), Hợp đồng, UI/UX | P-B67, P-G32, P-K09, P-E30 |
| [P-K23](P-K23-nguon-cua-du-kien.md) | Dữ kiện theo Chương nhớ được lấy từ đoạn nào (lõi và lệnh) | A | Đợt 5 (10) | S | Cơ chế | Cơ chế (N3), Hợp đồng | P-E43, P-K02, P-M85, P-K20, P-A99 |
| [P-K24](P-K24-goi-mang-dinh-nghia-truong-dang-dung.md) | Gói Truyện mang cả định nghĩa của trường đang có bản ghi theo Chương (lõi) | A | Đợt 4 (9) | S | Cơ chế | Cơ chế (N1, M2) | P-G14 |
| [P-K25](P-K25-viec-can-xem-sau-khi-gop-ho-so.md) | Gộp hồ sơ xong, mỗi chỗ cần xem lại là một việc ở Cần xử lý | A | Đợt 3 (dọn lỗi) | M | Cơ chế | Cơ chế (N0, N2), Hợp đồng, UI/UX | P-K22, P-F67 |
| [P-K26](P-K26-hai-nhan-vat-goi-nhau.md) | Ghi hai nhân vật gọi nhau là gì, đổi được theo Chương (lõi và lệnh) | D | Đợt 6 (sau beta) | M | Cơ chế | Cơ chế (N10), Hợp đồng | P-G83, P-C30, P-A99 |
| [P-K27](P-K27-canh-du-kien-dung-sau-chuong.md) | Đặt một cảnh dự kiến vào giữa hai Chương đã viết | D | Đợt 6 (sau beta) | M | Cơ chế | Cơ chế (N2, N10), Hợp đồng, UI/UX | P-C30 |
| [P-K28](P-K28-menh-de-o-chuong-hoi-tuong.md) | Chương hồi tưởng: «ai biết gì» tính theo lúc chuyện xảy ra (lõi) | D | Đợt 6 (sau beta) | M | Cơ chế | Cơ chế (N5), Hợp đồng | P-K01, P-C30 |
| [P-K29](P-K29-goi-khong-sot-bang.md) | Bản sao lưu không sót bảng nào: tag ý tưởng chưa dùng cũng đi theo, bảng mới quên phần gói thì bộ thử đỏ | A | Đợt 5 (10) | M | Cơ chế | Cơ chế (N1, M1) | — |
| [P-K30](P-K30-kiem-goi-theo-luong.md) | Kho rất lớn: kiểm gói sao lưu và gói nhập không chiếm hơn một GB bộ nhớ | A | Đợt 6 (sau beta) | M | Cơ chế | Cơ chế (N1) | P-G72, P-C30, P-A90, P-G65 |
| [P-K32](P-K32-bo-qua-nho-dung-can-cu.md) | Đã bỏ qua một mâu thuẫn thì mâu thuẫn khác của cùng dữ kiện vẫn được báo | D | Đợt 4 (9) | S | Cơ chế | Cơ chế (N2, N1) | P-F77, P-G13 |
| [P-K33](P-K33-trang-thai-ban-dich-mot-luat.md) | Bản dịch cần rà hay không: danh sách và khung đọc trả lời như nhau | D | Đợt 3 (nối màn) | S | Thường | Hợp đồng | — |
| [P-K35](P-K35-khung-ben-di-theo-bai.md) | Mở lại một bài thì các khung bên của bài đó mở lại theo | B | Đợt 6 (sau beta) | M | Cơ chế | Cơ chế (N3), UI/UX | P-F39, P-C30 |
| [P-K36](P-K36-thuoc-tinh-la-thi-chi-doc.md) | Bài viết bằng bản app mới hơn: thuộc tính lạ cũng mở chỉ đọc, không bị bỏ lặng lẽ | B | Đợt 5 (trước beta) | S | Thường | — | — |
| [P-K37](P-K37-chuong-moi-sau-chuong-nay.md) | «Chương mới sau Chương này»: chèn một Chương vào giữa bằng một lệnh | A | Đợt 3 (3g) | M | Thường | Hợp đồng, UI/UX | — |
| [P-K38](P-K38-nhap-goi-chuong-vao-quyen-da-xoa.md) | Nhập gói: Chương của Quyển đã xóa và Chương mang nhãn «Sẵn sàng» không làm hỏng cả lượt | A | Đợt 4 (dọn lỗi) | M | Cơ chế | Cơ chế (N1, N2) | P-C46, P-G46 |
| [P-K39](P-K39-y-de-danh-cho-canh-hien-luc-viet.md) | Ý để dành cho một cảnh chưa viết hiện ngay ở cột Timeline lúc viết tới đó | D | Đợt 4 (nối màn) | M | Thường | Hợp đồng, UI/UX | — |
| [P-K40](P-K40-ban-truoc-cua-y-tuong.md) | Lỡ sửa đè một ý: có «Bản trước…» để lấy lại | D | Đợt 4 (nối màn) | M | Thường | Hợp đồng, UI/UX | P-E53, P-F38 |
| [P-K41](P-K41-ban-rieng-keo-theo-ky-nang-thuat-ngu.md) | Sao chép hồ sơ Dùng chung để chỉnh riêng: kỹ năng đi theo, Hoàn tác không bỏ rơi thuật ngữ (lõi) | D | Đợt 4 (dọn lỗi) | M | Cơ chế | Cơ chế (N10) | — |
| [P-K42](P-K42-ho-so-wiki-luot-ba.md) | Hồ sơ Wiki lượt ba: lấy lại trường lỡ xóa, thứ tự mục theo tác giả, tag có ô lọc | B | Đợt 4 (nối màn) | M | Thường | UI/UX | P-F54 |
| [P-K43](P-K43-nhan-gan-vao-ban-chinh.md) | Đặt nhãn cả lượt và đặt nhãn từng Chương cùng gắn vào bản chính | A | Đợt 3 (nối màn) | S | Thường | Hợp đồng | — |
| [P-K44](P-K44-nhap-lai-goi-khong-bao-khac.md) | Nhập gói: hai máy cùng chữ thì không báo khác, nhập lại thì không báo «đã lấy» (lõi) | A | Đợt 5 (dọn lỗi) | M | Cơ chế | Cơ chế (N1) | P-G46, P-A86 |
| [P-K45](P-K45-quan-he-hieu-moc-canh.md) | Quan hệ hiểu mốc ở giữa Chương: bậc, nơi ở, người giữ đồ tính đúng khi ghi từ một cảnh (lõi) | D | Đợt 4 (dọn lỗi) | M | Cơ chế | Cơ chế (N10), Hợp đồng | — |
| [P-K46](P-K46-canh-keo-sang-chuong-sau.md) | Chia Chương giữa một cảnh: Chương sau nói cảnh còn tiếp, không báo «Chưa gắn cảnh» | D | Đợt 3 (nối màn) | M | Thường | Hợp đồng, UI/UX | — |
| [P-K47](P-K47-nhap-goi-lan-dang-va-ho-so-da-gop.md) | Nhập gói: lần đăng của Chương hai máy khác chữ, và hồ sơ chọn Giữ không bị gộp | D | Đợt 3 (nối màn) | M | Cơ chế | Cơ chế (N1) | P-G90, P-G46, P-A86 |
| [P-K48](P-K48-neo-canh-cat-dan.md) | Neo cảnh: cắt cuối cảnh này, đầu cảnh kia rồi dán, hoàn tác và nối đoạn trong một lượt lưu | A | Đợt 3 (nối màn) | S | Cơ chế | Cơ chế (N3) | P-G63 |
| [P-K49](P-K49-luoi-va-tai-moc-doc-theo-gio.md) | Lưới và khung Tại mốc nói đúng khi đọc theo giờ xảy ra | B | Đợt 4 (nối màn) | S | Thường | UI/UX | P-K01, P-E44, P-F36 |
| [P-K50](P-K50-go-luot-dua-y-vao-wiki.md) | Gỡ một lượt đưa ý vào Wiki khi đưa nhầm hồ sơ (lõi và lệnh) | A | Đợt 5 (10) | S | Thường | Hợp đồng | — |
| [P-K51](P-K51-gom-vao-quyen-giu-thu-tu-ke.md) | «Gom vào Quyển…» giữ nguyên thứ tự kể | B | Đợt 5 (trước beta) | S | Thường | UI/UX | — |
| [P-K52](P-K52-dua-timeline-doc-lap-vao-truyen.md) | «Đưa vào Truyện…»: chép cảnh ở Timeline độc lập vào một Truyện | D | Đợt 6 (sau beta) | M | Cơ chế | Cơ chế (N6), Hợp đồng, UI/UX | P-C30, P-G68 |
| [P-K53](P-K53-thuat-ngu-di-cung-ho-so.md) | Thuật ngữ đi cùng hồ sơ: sửa ghi chú không mất Đã duyệt, đổi tên thì nhắc, tra được bằng tên bản dịch | D | Đợt 5 (10) | M | Thường | Hợp đồng, UI/UX | P-K19 |
| [P-K54](P-K54-hoan-tac-dung-nhu-cu-o-loi.md) | Lõi: bỏ đáp án, khôi phục Chương rồi Hoàn tác thì mọi thứ đúng như cũ; ý đưa vào hồ sơ nhớ mục đã nhận | D | Đợt 4 (lõi) | M | Cơ chế | Cơ chế (N2), Hợp đồng | — |
| [P-K55](P-K55-viec-truoc-khi-viet.md) | Truyện mới có danh sách «Trước khi viết»: mỗi dòng là một lối tắt tới đúng chỗ đặt | B | Đợt 5 | M | Thường | UI/UX | P-E82, P-F62, P-U13 |
| [P-K56](P-K56-xoa-canh-giu-luot-menh-de.md) | Lõi: xóa cảnh thì chọn được giữ hay không nhắc các lượt mệnh đề, một lượt ghi, một Hoàn tác | D | Đợt 4 (lõi) | M | Cơ chế | Cơ chế (M4, M6), Hợp đồng | P-K54 |
| [P-K57](P-K57-goi-ban-moi-hon-khong-bi-don.md) | Sao lưu: gói do bản Lilikan mới hơn tạo không bị gọi là hỏng và không bị dọn; một tệp phụ hỏng không chặn sao lưu | A | Đợt 5 (dọn lỗi) | S | Cơ chế | Cơ chế (N1) | P-G59 |
| [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md) | Wiki: từ điển trường trong cơ sở dữ liệu, mục con của hồ sơ, giá trị trỏ hồ sơ khác | D | Đợt 3 (7B) | M | Đầu nhóm | Cơ chế (N10, N8) | P-T04 |
| [P-M03](P-M03-ho-17-khac-cho-loai-quan-he.md) | Quan hệ: họ 17 «Khác» cho loại quan hệ tự đặt | D | Đợt 3 (7B) | S | Cơ chế | Cơ chế (N8) | P-T04 |
| [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md) | Wiki: gộp hồ sơ chuyển đích `ref`, xóa vĩnh viễn để dấu và việc cần xử lý | D | Đợt 3 (7B) | M | Cơ chế | Cơ chế (N10) | P-M02 |
| [P-M13](P-M13-nap-ho-so-wiki-tu-goi-v2.md) | Nạp hồ sơ Wiki cơ bản từ gói v2 | D | Đợt 2 (2b) | S | Thẳng | — | P-D03, P-A02 |
| [P-M14](P-M14-nap-ho-so-wiki-dong-so-co-san-va-bo-doc-chat.md) | Nạp hồ sơ Wiki: dòng sổ có sẵn và bộ đọc chặt | D | Đợt 2 (2b) | S | Thẳng | — | P-M13 |
| [P-M15](P-M15-dau-wiki-dung-chung-cho-sao-luu.md) | Dấu Wiki Dùng chung cho sao lưu | D | Đợt 2 (2c) | S | Thẳng | — | P-A16 |
| [P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md) | Ý tưởng: ghi nhanh, sửa, gắn tag, xem danh sách và tìm lại | D | Đợt 3 (7A) | M | Thường | — | — |
| [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) | Ý tưởng: vòng đời, lượt dùng có trạng thái riêng, đặt theo Quyển, Dùng chung và sao chép | D | Đợt 3 (7A) | M | Thường | — | P-M16, P-A34 |
| [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md) | Wiki: tạo hồ sơ, tên và bí danh, nhãn loại, Lưu trữ và tìm qua bí danh | D | Đợt 3 (7B) | M | Thường | — | P-M02, P-M12 |
| [P-M19](P-M19-hop-dong-doc-wiki-v1-that.md) | Hợp đồng đọc Wiki v1 chạy trên dữ liệu thật thay bản giả | D | Đợt 3 (7B) | S | Thường | — | P-M18, P-M12 |
| [P-M20](P-M20-timeline-canh-du-kien-arc.md) | Timeline: cảnh dự kiến theo Truyện hoặc Quyển và Arc phủ lên thứ tự kể | D | Đợt 3 (7C) | M | Thường | — | — |
| [P-M21](P-M21-timeline-phan-canh-co-neo.md) | Timeline: phần cảnh có neo Dàn ý hoặc Bản văn, tách cảnh và hàng Cần gắn lại | D | Đợt 3 (7C) | M | Cơ chế | — | P-M20, P-A33 |
| [P-M22](P-M22-hop-dong-doc-timeline-v1-that.md) | Hợp đồng đọc Timeline v1 chạy trên dữ liệu thật thay bản giả | D | Đợt 3 (7C) | M | Thường | — | P-M20, P-M21 |
| [P-M23](P-M23-hanh-trinh-phien-ghi-chu-cot-moc.md) | Hành trình viết: danh sách phiên, ghi chú phiên, cột mốc và ghim | D | Đợt 3 (7D) | M | Thường | — | — |
| [P-M24](P-M24-tien-do-dich-dang-lan-dang-kho-chuong.md) | Tiến độ và đăng kỳ: đích đăng, ghi lần đăng và kho Chương chờ đăng | D | Đợt 3 (7E) | M | Thường | — | P-A31 |
| [P-M25](P-M25-doi-chieu-lien-ket-ban-dich-ban-nguon.md) | Đối chiếu bản dịch: liên kết phiên bản dịch với mốc nguồn và báo Cần rà | D | Đợt 3 (7F) | M | Thường | — | — |
| [P-M26](P-M26-y-tuong-duyet-the.md) | Ý tưởng: duyệt thẻ có hàng đợi, lưu vị trí theo máy và hoàn tác | D | Đợt 3 (7A) | M | Cơ chế | — | P-M17 |
| [P-M27](P-M27-wiki-sao-chep-va-tham-chieu-theo-pham-vi.md) | Wiki theo phạm vi: tham chiếu hồ sơ Dùng chung và sao chép thành hồ sơ riêng | D | Đợt 3 (3b) | M | Cơ chế | — | P-M34, P-M18, P-A34 |
| [P-M29](P-M29-hanh-trinh-muc-tieu-theo-ky.md) | Hành trình viết: mục tiêu theo kỳ, tạm dừng và đổi chỉ tiêu giữ kỳ cũ | D | Đợt 3 (7D) | M | Thường | — | P-C17 |
| [P-M30](P-M30-doi-chieu-thuat-ngu-va-goi-ngu-canh.md) | Đối chiếu bản dịch: thuật ngữ đã duyệt, tên Wiki theo ngôn ngữ và gói ngữ cảnh duyệt tay | D | Đợt 3 (7F) | M | Thường | — | P-M38, P-A46, P-A45, P-M33, P-M25, P-M19 |
| [P-M31](P-M31-so-ghi-chu-ben-theo-phien.md) | Hành trình viết: số ghi chú không bị cấp lại sau khi xóa | D | Đợt 3 (7D) | S | Thường | — | P-M23 |
| [P-M32](P-M32-codec-y-tuong-trong-goi.md) | Ý tưởng đi qua sao lưu và phục hồi: codec gói của M1 | D | Đợt 3 (3a) | M | Cơ chế | — | P-A34 |
| [P-M33](P-M33-wiki-v1-ho-so-lien-ket-trong-doc.md) | Hợp đồng đọc Wiki v1: hồ sơ có liên kết trong một Doc | D | Đợt 3 (7F) | S | Thường | — | P-M19, P-A33 |
| [P-M34](P-M34-codec-goi-wiki.md) | Wiki đi qua sao lưu và phục hồi: codec gói của M2 | D | Đợt 2 (2c) | M | Cơ chế | — | P-M02, P-M13, P-M14, P-M15, P-M18 |
| [P-M35](P-M35-codec-goi-timeline.md) | Timeline đi qua sao lưu và phục hồi: codec gói của M4 | D | Đợt 3 (7C) | M | Cơ chế | — | P-A55, P-A56, P-A46, P-M34, P-A44, P-A42, P-M20, P-A32 |
| [P-M36](P-M36-codec-goi-tien-do-dang-ky.md) | Tiến độ và đăng kỳ đi qua sao lưu và phục hồi: codec gói của M9 | D | Đợt 3 (7E) | M | Cơ chế | — | P-A48, P-A46, P-A42, P-A45, P-M24 |
| [P-M37](P-M37-tien-do-dem-theo-muc-da-dat.md) | Tiến độ: đếm theo mức đã đạt và lần đăng chưa gắn bản | D | Đợt 3 (7E) | S | Thường | — | P-M24 |
| [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md) | Liên kết bản dịch đi qua sao lưu và phục hồi: codec gói của M10 | D | Đợt 3 (3a) | S | Cơ chế | — | P-A40, P-A42, P-M25 |
| [P-M39](P-M39-tien-do-trung-gio-dang.md) | Tiến độ: lần đăng trùng giờ chọn đúng sự kiện mới nhất | D | Đợt 3 (7E) | S | Thẳng | — | P-M37 |
| [P-M40](P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md) | Mệnh đề: tạo mệnh đề, đáp án có phiên bản, người tham gia và danh sách | D | Đợt 4 (8C) | M | Thường | — | P-M19 |
| [P-M41](P-M41-menh-de-luot.md) | Mệnh đề: lượt theo cảnh hoặc Chương, loại lượt và người trong lượt | D | Đợt 4 (8C) | M | Cơ chế | — | P-M40, P-M22 |
| [P-M42](P-M42-quan-he-truc-tiep.md) | Quan hệ: quan hệ trực tiếp, thái độ hai nửa cạnh và khoảng tồn tại | D | Đợt 4 (8A) | L | Cơ chế | — | P-M03, P-M19 |
| [P-M43](P-M43-ddl-du-kien-theo-moc-bo-sung.md) | Dữ kiện theo mốc: bổ sung DDL (cột biên thiếu, ràng buộc chế độ, dòng thế giới) | D | Đợt 4 (9) | S | Cơ chế | — | — |
| [P-M44](P-M44-timeline-v1-thu-tu-cung-doan-va-presence.md) | Timeline v1: thứ tự hai cảnh cùng đoạn khác revision, thứ tự và lọc của `presence` | D | Đợt 3 (7C) | S | Thường | — | P-M22 |
| [P-M45](P-M45-module-off-khi-tinh-nang-tat.md) | Tính năng tắt trả `module.off` ở Ý tưởng, Wiki, Timeline, Hành trình viết | D | Đợt 3 | S | Thường | — | — |
| [P-M46](P-M46-lich-hu-cau-co-ban.md) | Lịch hư cấu: lịch từ mẫu, chỉnh con số và quy đổi vị trí ↔ phút thế giới | D | Đợt 4 (8B) | M | Đầu nhóm | Cơ chế (N5) | — |
| [P-M47](P-M47-trang-thai-theo-moc.md) | Dữ kiện theo mốc: ghi và tra trạng thái của hồ sơ theo Chương và cảnh | D | Đợt 4 (9) | M | Cơ chế | Cơ chế (N5) | P-M43, P-M22, P-M19 |
| [P-M48](P-M48-codec-wiki-ho-so-khong-nhan.md) | Codec Wiki: sao lưu và phục hồi hồ sơ không có nhãn loại | D | Đợt 3 (7B) | S | Cơ chế | Cơ chế (N1) | P-M34, P-M18 |
| [P-M49](P-M49-luu-tru-arc.md) | Lưu trữ và khôi phục Arc, đọc Arc theo Quyển | D | Đợt 3 (7C) | M | Thường | — | P-M35, P-M20 |
| [P-M50](P-M50-ky-xong-nhap-theo-lan-dau.md) | Mục tiêu theo Chương: xác nhận lại không dời Chương sang kỳ khác | D | Đợt 3 (7E) | S | Thường | — | P-M29 |
| [P-M51](P-M51-doc-moc-cua-ban-thao-da-doi.md) | Đăng và đối chiếu bản dịch dùng được mốc viết trước khi dời bản thảo | D | Đợt 3 (7F) | S | Cơ chế | Cơ chế (N1, N10) | P-A52 |
| [P-M52](P-M52-go-quan-he-va-loai-quan-he.md) | Gỡ quan hệ và xóa loại quan hệ, có xem trước và khôi phục | D | Đợt 4 (8A) | M | Thường | Schema | P-M42 |
| [P-M53](P-M53-cay-noi-chon.md) | Cây nơi chốn: nằm trong, giáp, ai và tổ chức nào ở đâu | D | Đợt 4 (8A) | S | Thường | — | P-M42 |
| [P-M54](P-M54-thang-cap-bac.md) | Thang cấp bậc lớn và bậc của hồ sơ theo mốc | D | Đợt 4 (8A) | M | Thường | Schema | P-M42, P-M22 |
| [P-M55](P-M55-cay-ky-nang.md) | Cây kỹ năng tổng và kỹ năng đã học theo mốc | D | Đợt 4 (8A) | M | Thường | Schema | P-M54 |
| [P-M56](P-M56-hop-dong-doc-rel-v1.md) | Hợp đồng đọc Quan hệ `rel.v1` chạy trên dữ liệu thật | D | Đợt 4 (8A) | S | Thường | — | P-M42 |
| [P-M57](P-M57-gop-ho-so-chuyen-quan-he-va-du-kien.md) | Gộp hồ sơ chuyển cả quan hệ và dữ kiện theo mốc, hoàn tác được | D | Đợt 4 (8A) | M | Cơ chế | Cơ chế (N10, N0) | P-M42, P-M47, P-M12 |
| [P-M58](P-M58-lich-su-thay-doi-du-kien.md) | Lịch sử thay đổi của dữ kiện theo mốc | D | Đợt 4 (9) | S | Thường | — | P-M47 |
| [P-M59](P-M59-hop-dong-doc-moc-v1.md) | Hợp đồng đọc Dữ kiện theo mốc `moc.v1` chạy trên dữ liệu thật | D | Đợt 4 (9) | S | Thường | — | P-M58, P-M47 |
| [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md) | Trường Giới tính có sẵn, để trống được, cho hồ sơ Wiki | D | Đợt 4 (8A) | S | Thường | Schema | P-M02 |
| [P-M61](P-M61-khoi-phuc-noi-dung-da-go.md) | Ý tưởng: khôi phục nơi dùng đã gỡ | D | Đợt 3 (3f) | S | Thường | — | P-M17 |
| [P-M62](P-M62-thu-hoi-moc-khong-dich.md) | Thu hồi được nhãn đăng không đích sau khi bật lại Đăng kỳ | D | Đợt 3 (7F) | S | Thường | — | P-B88 |
| [P-M63](P-M63-giu-ban-ghi-da-go.md) | Bản ghi theo mốc đã gỡ vẫn ở Lịch sử và lấy lại được | D | Đợt 4 (9) | S | Thường | Schema | P-M58, P-M47 |
| [P-M64](P-M64-loc-menh-de-theo-chuong-dang-chua-canh.md) | Lọc mệnh đề theo Chương đang chứa cảnh bắt đầu | D | Đợt 4 (8C) | S | Thường | — | P-M41 |
| [P-M65](P-M65-gop-ho-so-chuyen-menh-de.md) | Gộp hồ sơ chuyển cả người và đáp án trong Mệnh đề | D | Đợt 4 (8C) | S | Thường | — | P-M41, P-M57 |
| [P-M66](P-M66-timeline-bao-canh-doi-cho.md) | Timeline báo mô-đun khi cảnh đổi chỗ, Lưu trữ hoặc khôi phục | D | Đợt 4 (4-S) | S | Cơ chế | Cơ chế (N0, N10) | P-A60, P-B43 |
| [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md) | Bảng câu trả lời theo người: ai biết gì, ai nói dối | D | Đợt 4 (8C) | M | Cơ chế | Cơ chế (N0, N11) | P-M41 |
| [P-M68](P-M68-quan-he-tai-moc.md) | Quan hệ có hiệu lực tại mốc: ai sở hữu, ai đang giữ | D | Đợt 4 (9) | M | Thường | — | P-M47, P-M56 |
| [P-M69](P-M69-doi-moc-anh-huong-du-kien.md) | Dời Chương, cảnh thì báo dữ kiện theo mốc bị ảnh hưởng | D | Đợt 4 (9) | M | Thường | — | P-M66, P-M63, P-A60 |
| [P-M70](P-M70-luot-menh-de-mat-canh.md) | Lượt mệnh đề mất cảnh: nổi lên, ẩn được, tự về khi khôi phục | D | Đợt 4 (8C) | M | Cơ chế | Schema, Cơ chế (N8, N10) | P-M66, P-M41, P-A60 |
| [P-M71](P-M71-cay-gia-dinh-va-xung-ho.md) | Cây gia đình và xưng hô tự tính | D | Đợt 4 (8A) | M | Thường | — | P-M42, P-M60 |
| [P-M72](P-M72-canh-cua-chuong-va-canh-tu-vung-chon.md) | Cảnh của Chương đang viết, và tạo cảnh từ đoạn đang chọn | D | Đợt 3 (7C) | S | Thường | — | P-M21, P-B43 |
| [P-M73](P-M73-lenh-doc-wiki-day-du.md) | Lệnh đọc Wiki trả đủ dữ liệu cho danh sách và trang hồ sơ | D | Đợt 3 (7B) | M | Thường | — | P-B42, P-M48 |
| [P-M74](P-M74-luot-ra-ban-dich.md) | Lượt rà bản dịch: ghi mốc của cả bản gốc lẫn bản dịch | D | Đợt 3 (7F) | S | Thường | Schema | P-M25, P-M38, P-B45 |
| [P-M75](P-M75-luu-tru-va-ghim-muc-tieu.md) | Mục tiêu viết: Lưu trữ, ghim và đọc danh sách | D | Đợt 3 (7D) | S | Thường | Schema | P-M29, P-M23 |
| [P-M76](P-M76-nhap-goi-lay-ban-goi-timeline.md) | Nhập gói: «Lấy bản gói» và «Giữ» chạy được với Timeline | D | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N1) | P-A62, P-M35, P-M49 |
| [P-M77](P-M77-bi-danh-cua-ho-so-da-gop.md) | Tên khác của hồ sơ gồm cả bí danh của hồ sơ đã gộp vào | D | Đợt 3 (7B) | S | Thường | — | P-M73 |
| [P-M78](P-M78-bao-canh-chi-doc-chuong-bi-dong-toi.md) | Lời báo cảnh chỉ đọc chữ của Chương bị động tới | D | Đợt 4 (4-S) | S | Cơ chế | Cơ chế (N0, N10) | P-M66 |
| [P-M79](P-M79-sao-chep-truyen-co-ho-so-wiki.md) | Sao chép Truyện mang theo hồ sơ Wiki, không ghi vào Truyện gốc | D | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N1) | P-M34, P-M48, P-A58 |
| [P-M80](P-M80-lan-dang-ghi-sau-la-moi-nhat.md) | Hai lần đăng cùng ngày: lần ghi sau là mới nhất | D | Đợt 3 (7E) | S | Cơ chế | Cơ chế (N5) | P-M36, P-M39, P-B55 |
| [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md) | Lệnh ghi mục và trường của hồ sơ Wiki | D | Đợt 3 (7B) | M | Thường | — | P-B42, P-M73 |
| [P-M82](P-M82-gop-ho-so-chuyen-gia-tri-quan-he.md) | Gộp hồ sơ giữ được giá trị theo mốc của quan hệ trùng | D | Đợt 4 (9) | S | Cơ chế | Cơ chế (N1) | P-M57, P-M68 |
| [P-M83](P-M83-hoan-tac-gop-moi-nhat-truoc.md) | Chỉ hoàn tác được lượt gộp mới nhất vào cùng một hồ sơ | D | Đợt 3 (7B) | S | Thường | — | P-M57, P-M65 |
| [P-M84](P-M84-codec-goi-quan-he.md) | Quan hệ đi qua sao lưu, phục hồi và nhập gói: codec của M3 | D | Đợt 4 (8A) | M | Cơ chế | — | P-M42, P-M52, P-A46, P-A48, P-A54, P-A68, P-A75 |
| [P-M85](P-M85-codec-goi-du-kien-theo-moc.md) | Dữ kiện theo mốc đi qua sao lưu, phục hồi và nhập gói: codec của M7 | D | Đợt 4 (9) | M | Cơ chế | — | P-M63, P-M68, P-A46, P-A48, P-A75, P-M84 |
| [P-M86](P-M86-codec-goi-menh-de.md) | Mệnh đề đi qua sao lưu, phục hồi và nhập gói: codec của M6 | D | Đợt 4 (8C) | M | Cơ chế | — | P-M41, P-M65, P-M70, P-A46, P-A48, P-A54, P-A68, P-M91, P-A75 |
| [P-M87](P-M87-ho-so-wiki-theo-quyen.md) | Hồ sơ Wiki đặt được theo Quyển, danh sách tại Quyển đọc cả nguồn của Truyện | D | Đợt 3 (7B) | M | Thường | — | P-M79, P-M17, P-M34, P-B42, P-B47 |
| [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) | Nhập gói: «Lấy bản gói» chạy được với hồ sơ Wiki và ý tưởng | D | Đợt 3 (3g) | M | Cơ chế | Cơ chế (N1) | P-M79, P-A48, P-A55, P-A68, P-M76, P-A75 |
| [P-M89](P-M89-gio-cua-canh.md) | Giờ đầu, giờ cuối của cảnh và việc Cần xử lý khi thiếu giờ | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N5) | P-M46, P-M22, P-M66, P-M78, P-A60 |
| [P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) | Sự kiện của thế giới truyện, thứ tự trước sau và mốc gốc của Truyện | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N5) | P-M46, P-M66 |
| [P-M91](P-M91-dong-menh-de-va-goi-y-dong.md) | Đóng mệnh đề tại một cảnh, gợi ý đóng và báo cần mở lại | D | Đợt 4 (8C) | M | Cơ chế | Cơ chế (N0), Schema | P-M67, P-M70 |
| [P-M92](P-M92-hop-dong-doc-prop-v1.md) | Hợp đồng đọc Mệnh đề `prop.v1` và bên cung cấp thật | D | Đợt 4 (8C) | M | Thường | — | P-M91, P-M64, P-M67, P-M59 |
| [P-M93](P-M93-lien-ket-ten-wiki-trong-ban-van.md) | Xác nhận tên trong bản văn trỏ tới hồ sơ Wiki, liên kết đi theo khi sửa chữ | D | Đợt 5 (10) | M | Cơ chế | Cơ chế (N3), Schema | P-M33, P-A79 |
| [P-M94](P-M94-dua-y-tuong-vao-wiki.md) | Đưa một ý tưởng vào hồ sơ Wiki, ghi một lần và giữ nguồn | D | Đợt 5 (10) | M | Cơ chế | Cơ chế (N0, N10), Schema | P-A80, P-M02, P-M19, P-M81 |
| [P-M95](P-M95-so-tieng-theo-ngay.md) | Số tiếng và số phút viết theo từng ngày cho mục Sản lượng | D | Đợt 3 (7D) | M | Thường | — | P-M23, P-M29, P-B44 |
| [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md) | Gói sao lưu mang thang cấp bậc và cây kỹ năng | D | Đợt 4 (8A) | M | Cơ chế | Cơ chế (N10) | P-M55, P-M84 |
| [P-M97](P-M97-bo-lich-dang-dung.md) | Bỏ một lịch đang dùng mà không mất giờ của cảnh | D | Đợt 4 (8B) | S | Cơ chế | Cơ chế (N0) | P-M89 |
| [P-M98](P-M98-lich-v1-tren-du-lieu-that.md) | Hợp đồng đọc Lịch `lich.v1` chạy trên dữ liệu thật | D | Đợt 4 (8B) | M | Thường | — | P-M89, P-M90 |
| [P-M99](P-M99-codec-goi-lich.md) | Gói sao lưu mang lịch, giờ của cảnh, sự kiện và mốc gốc | D | Đợt 4 (8B) | M | Cơ chế | Cơ chế (N10) | P-M89, P-M90, P-A75 |
| [P-T01](P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md) | PR tệp dùng chung: mã, tham số, lỗi, lệnh, khóa chữ và khoảng migration cho đợt 2 | TL | Đợt 2 | M | TL | — | — |
| [P-T02](P-T02-bat-bien-ca-n1-va-n4.md) | Bất biến, bảng ca và dòng MHT cho N1 (nhiều bản sao dữ liệu) và N4 (hệ tệp Windows) | TL | Đợt 2 | M | TL | — | — |
| [P-T03](P-T03-bat-bien-ca-n3-unicode-viet.md) | Bất biến, bảng ca và dòng MHT cho N3 (văn bản Unicode và tiếng Việt) | TL | Đợt 2 | M | TL | — | — |
| [P-T04](P-T04-thao-luan-du-lieu-wiki-linh-hoat.md) | Thảo luận: dữ liệu Wiki linh hoạt (trường, ba cách nối, gói thư viện) | TL | Đợt 3 (chuẩn bị) | M | TL | — | — |
| [P-T05](P-T05-thiet-ke-canvas-sao-luu-nhap-xuat.md) | Thiết kế trên canvas: sao lưu, phục hồi, nhập gói và xuất | TL | Đợt 2 (2b) | S | TL | UI/UX (thiết kế trên canvas) | — |
| [P-T06](P-T06-thiet-ke-canvas-tim-toan-kho.md) | Thiết kế trên canvas: Tìm toàn kho | TL | Đợt 2 (2c) | S | TL | UI/UX (thiết kế trên canvas) | P-C12 |
| [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md) | Thiết kế trên canvas: Tìm kiếm mức Chuyên sâu | TL | Đợt 6 (cùng N5 bước 2) | M | TL | UI/UX (thiết kế trên canvas) | P-T06, P-M19, P-M22, P-M56, P-M59, P-M92, P-M98 |
| [P-T08](P-T08-thiet-ke-chot-muc-mac-dinh-a0.md) | Thiết kế trên canvas: Chốt mức mặc định của bản mẫu A0 | TL | Thiết kế F5 (Lô 0) | S | TL | UI/UX (thiết kế trên canvas) | — |
| [P-T09](P-T09-thiet-ke-xoa-luu-tru-khoi-phuc.md) | Thiết kế trên canvas: Xóa, Lưu trữ và Khôi phục cho mọi loại | TL | Thiết kế F5 (Lô 1) | S | TL | UI/UX (thiết kế trên canvas) | P-T08 |
| [P-T10](P-T10-thiet-ke-hop-chon-dich-xem-truoc.md) | Thiết kế trên canvas: Hộp chọn đích, xem trước và xác nhận | TL | Thiết kế F5 (Lô 2) | M | TL | UI/UX (thiết kế trên canvas) | P-T08 |
| [P-T11](P-T11-thiet-ke-ghep-a10-bo-cong-cu.md) | Thiết kế trên canvas: Ghép A10: Bộ công cụ, Công cụ và kiểm tra | TL | Thiết kế F5 (Lô 2) | S | TL | UI/UX (thiết kế trên canvas) | — |
| [P-T12](P-T12-thiet-ke-cai-dat-con-lai.md) | Thiết kế trên canvas: Cài đặt còn lại | TL | Thiết kế F5 (Lô 2) | S | TL | UI/UX (thiết kế trên canvas) | — |
| [P-T13](P-T13-thiet-ke-he-qua-day-chuyen.md) | Thiết kế trên canvas: Hệ quả dây chuyền và định danh | TL | Thiết kế F5 (Lô 2) | S | TL | UI/UX (thiết kế trên canvas) | P-T08, P-T09 |
| [P-T14](P-T14-thiet-ke-ghep-wiki-ho-so-goi-y.md) | Thiết kế trên canvas: Ghép Wiki: hồ sơ và gợi ý | TL | Thiết kế F5 (Lô 3) | L | TL | UI/UX (thiết kế trên canvas) | P-T08, P-T11 |
| [P-T15](P-T15-thiet-ke-ghep-menh-de.md) | Thiết kế trên canvas: Mệnh đề: ghép bảng A8 vào A0 | TL | Thiết kế F5 (Lô 3) | S | TL | UI/UX (thiết kế trên canvas) | — |
| [P-T16](P-T16-thiet-ke-bang-lenh-va-cua-so.md) | Thiết kế trên canvas: Bảng lệnh và cửa sổ | TL | Thiết kế F5 (Lô 3) | S | TL | UI/UX (thiết kế trên canvas) | — |
| [P-T17](P-T17-thiet-ke-timeline-va-thoi-gian.md) | Thiết kế trên canvas: Timeline và thời gian | TL | Thiết kế F5 (Lô 4) | M | TL | UI/UX (thiết kế trên canvas) | P-T11 |
| [P-T18](P-T18-thiet-ke-cac-trang-con-trong.md) | Thiết kế trên canvas: Các trang còn trống: Cần xử lý, Ý tưởng, Tiến độ | TL | Thiết kế F5 (Lô 4) | L | TL | UI/UX (thiết kế trên canvas) | P-T11 |
| [P-T19](P-T19-thiet-ke-trang-mo-dun-chua-co-bang.md) | Thiết kế trên canvas: Trang của mô-đun chưa có bảng | TL | Thiết kế F5 (Lô 4) | M | TL | UI/UX (thiết kế trên canvas) | P-T11 |
| [P-T20](P-T20-thiet-ke-phien-ban-va-nhanh.md) | Thiết kế trên canvas: Phiên bản và nhánh | TL | Thiết kế F5 (Lô 4) | S | TL | UI/UX (thiết kế trên canvas) | — |
| [P-T21](P-T21-thiet-ke-chinh-hop-sau-moi-lo.md) | Thiết kế trên canvas: Chỉnh hợp các bảng sau mỗi lô | TL | Thiết kế F5 (một lượt cuối, sau Lô 4) | M | TL | UI/UX (thiết kế trên canvas) | P-T13, P-T14, P-T17, P-T18, P-T19, P-T08, P-T12, P-T15, P-T16, P-T20 |
| [P-T22](P-T22-duyet-no-hinh-lo-1.md) | Duyệt nợ hình lô 1 (14 dòng của sổ nợ hình) | TL | Duyệt hình theo lô | M | TL | — | — |
| [P-T23](P-T23-thiet-ke-hop-dua-vao-wiki.md) | Thiết kế hộp «Đưa vào Wiki» trên canvas | TL | Đợt 5 (10) | M | TL | — | P-M94 |
| [P-T24](P-T24-thiet-ke-man-su-kien.md) | Thiết kế màn Sự kiện của thế giới truyện trên canvas | TL | Đợt 4 (8B) | M | TL | — | P-M90 |
| [P-T25](P-T25-danh-sach-va-trang-doc.md) | Thiết kế trên canvas: áp kiểu danh sách mới vào các bảng | TL | Đợt 3 (sửa hình) | L | TL | UI/UX (thiết kế trên canvas; chỉ Claude 1 nhận) | — |
| [P-U01](P-U01-phuc-hoi-xong-khong-cuop-con-tro.md) | Phục hồi xong khi đang viết thì không mất chữ; lượt lỗi giữ đúng bản đã chọn | B | Đợt 5 (trước beta) | M | Thường | UI/UX | P-F42, P-F88 |
| [P-U02](P-U02-bao-loi-ca-khi-app-sap.md) | «Sao chép báo lỗi» kể cả lần app sập, treo hay tắt đột ngột | C | Đợt 5 (trước beta) | S | Thường | UI/UX | P-F88 |
| [P-U03](P-U03-thay-kho-hong-lay-lai-chu-moi-hon.md) | Thay kho hỏng: chữ viết sau bản sao lưu được xuất ra để lấy lại | A | Đợt 5 (trước beta) | M | Cơ chế | Cơ chế (N1), UI/UX | P-G72 |
| [P-U04](P-U04-tim-kiem-ra-nhap-roi.md) | Tìm kiếm ra cả nháp rời, nói là Chương mấy, và nhớ nơi đã chọn | C | Đợt 5 (trước beta) | M | Thường | UI/UX | — |
| [P-U05](P-U05-chon-ngon-ngu-giao-dien.md) | Chọn ngôn ngữ giao diện Việt, Anh: hạ tầng chữ, số nhiều, ngày giờ và ô ở Cài đặt | C | Đợt 5 (trước beta) | L | Thường | UI/UX | — |
| [P-U06](P-U06-chu-do-loi-sinh-theo-ngon-ngu.md) | Chữ do lõi và vỏ Windows sinh ra: mẫu quan hệ, trường hồ sơ, tên tệp, màn lỗi, bộ cài có bản Anh | A | Đợt 5 (trước beta) | M | Thường | Hợp đồng | — |
| [P-U07](P-U07-ban-anh-khung-va-vung-viet.md) | Bản tiếng Anh cho khung app, Thư viện và vùng viết | B | Đợt 5 (trước beta) | L | Thường | UI/UX | — |
| [P-U08](P-U08-ban-anh-cai-dat-va-du-lieu.md) | Bản tiếng Anh cho Cài đặt, sao lưu, nhập xuất, Lưu trữ và Hành trình viết | B | Đợt 5 (trước beta) | L | Thường | UI/UX | — |
| [P-U09](P-U09-ban-anh-wiki-quan-he-timeline.md) | Bản tiếng Anh cho Wiki, Quan hệ, Timeline, Lịch, Mệnh đề và Ý tưởng | B | Đợt 5 (trước beta) | L | Thường | UI/UX | — |
| [P-U10](P-U10-soat-giao-dien-tieng-anh.md) | Mở giao diện tiếng Anh cho bản phát hành: soát mọi màn, sửa chỗ tràn chữ | B | Đợt 5 (trước beta) | L | Thường | UI/UX | P-U15, P-U05, P-U06, P-U07, P-U08, P-U09 |
| [P-U11](P-U11-tim-trong-moi-truyen.md) | Tìm trong mọi Truyện một lượt | C | Đợt 5 (trước beta) | L | Cơ chế | Cơ chế (N5), Hợp đồng, UI/UX | P-U04 |
| [P-U12](P-U12-doi-phien-ban-khong-mat-cho-noi.md) | Đổi qua lại giữa các phiên bản: tên, cảnh đã nối về đủ, và trở lại là đúng bản đang viết | A | Đợt 5 (trước beta) | M | Cơ chế | Cơ chế (N3, N4), UI/UX | — |
| [P-U13](P-U13-muc-tieu-viet-dung-truyen.md) | «Mục tiêu viết…» đặt đúng Truyện đang viết, và sửa được số ngay hôm nay | B | Đợt 5 (trước beta) | S | Thường | UI/UX | — |
| [P-U14](P-U14-menh-de-de-doc-khong-mat-chu.md) | Mệnh đề lượt hai: mở cột bên vẫn đọc được bảng, Esc không mất chữ, câu đúng khi Chương ở Lưu trữ | B | Đợt 5 (dọn lỗi) | M | Thường | UI/UX | — |
| [P-U15](P-U15-lich-tieng-anh.md) | Lịch ở Truyện tiếng Anh: tên bậc, thứ, tháng và cả nhãn ngày đều là tiếng Anh | A | Đợt 5 (trước beta) | M | Thường | Hợp đồng | P-U06 |
| [P-U16](P-U16-mo-trang-moi-tu-dau-trang.md) | Mở sang trang khác thì hiện từ đầu trang, không từ giữa danh sách | C | Đợt 5 (trước beta) | S | Thường | UI/UX | — |
| [P-U17](P-U17-khung-ban-khac-noi-ro-va-khong-mat-chu.md) | Khung đang mở bản khác: «Sửa ở đây» không lặng lẽ đưa chữ sang bài kia, dải báo nằm trong đúng khung | B | Đợt 5 (trước beta) | M | Thường | UI/UX | — |
| [P-W01](P-W01-khung-web.md) | Khung web chạy được, có bộ kiểm và dùng chung màu với app | W | Web đợt 1 (1a) | M | Thường | — | — |
| [P-W02](P-W02-mau-trang-chu-ke-sach.md) | Mẫu trang chủ · Kệ sách | W | Web đợt 1 (1a) | M | Thường | — | — |
| [P-W03](P-W03-mau-trang-chu-trang-viet.md) | Mẫu trang chủ · Trang viết | W | Web đợt 1 (1a) | M | Thường | — | — |
| [P-W04](P-W04-mau-trang-chu-mot-buoi-toi.md) | Mẫu trang chủ · Một buổi tối viết truyện | W | Web đợt 1 (1a) | M | Thường | — | — |
| [P-W05](P-W05-noi-dung-tieng-viet.md) | Nội dung tiếng Việt cho mọi trang của đợt 1 | W | Web đợt 1 (1a) | M | Thường | — | — |
| [P-W06](P-W06-anh-man-hinh-that.md) | Ảnh màn hình thật của app ở năm chủ đề | W | Web đợt 1 (1a) | S | Thường | — | — |
| [P-W07](P-W07-trang-chu.md) | Trang chủ theo mẫu được chọn | W | Web đợt 1 (1b) | M | Thường | — | P-W01, P-W05, P-W06, P-W02, P-W04, P-W03 |
| [P-W08](P-W08-doi-chu-de-va-o-go-thu.md) | Đổi năm chủ đề và ô gõ thử ngay trên trang | W | Web đợt 1 (1b) | M | Thường | — | P-W01, P-W07 |
| [P-W09](P-W09-trang-tinh-nang-va-hoi-dap.md) | Trang Tính năng và trang Hỏi đáp | W | Web đợt 1 (1b) | M | Thường | — | P-W01, P-W05, P-W06, P-W07 |
| [P-W10](P-W10-trang-tai-va-huong-dan.md) | Trang Tải, hướng dẫn cài và bắt đầu viết | W | Web đợt 1 (1b) | M | Thường | — | P-W01, P-W05 |
| [P-W11](P-W11-trang-du-lieu-lien-he-giay-phep.md) | Trang Dữ liệu của bạn, Liên hệ và Giấy phép | W | Web đợt 1 (1b) | S | Thường | — | P-W01, P-W05 |
| [P-W12](P-W12-ra-hoan-thien.md) | Rà toàn trang: điện thoại, trợ năng, tốc độ, chia sẻ | W | Web đợt 1 (1c) | M | Thường | — | P-W07, P-W08, P-W09, P-W10, P-W11 |
| [P-W13](P-W13-dua-len-mang.md) | Đưa web lên mạng và quy trình cập nhật | W | Web đợt 1 (1c) | S | Thường | — | P-W12 |

<!-- het-bang-phieu -->

## Nhật ký đợt đầu (đóng băng 08/12, không ghi thêm)

`P-A01`, `P-C01`, `P-B01`, `P-D02` không phụ thuộc nhau và không sửa chung tệp: bốn tài khoản nhận cùng lúc được (`P-C01` không sửa `.github/`, CI tự chạy mọi `tools/check_*.py`). Kế đó: sau P-A01 thì P-A02, P-A07, P-C03, P-C05 song song (P-A07 giữ nguyên API giao dịch); sau P-B01 thì P-B02, P-B04, P-D01; sau P-B02 thì P-B06 và P-B07 song song (khác thư mục, catalog tự gom).

```
P-A01 ─┬─ P-A02 ─┬─ P-A03 ───────────────────────┐
       │         ├─ P-A04 ─┬─ P-A05 ─ P-A08      │
       │         │         ├─ P-A09 ─────────────┤
       │         │         └─ P-C04              │
       │         ├─ P-A06                        │
       │         └─ P-C02                        │
       ├─ P-A07 ─ (cùng P-A04 mở P-A09) ─────────┤
       ├─ P-C03                                  │
       └─ P-C05 ─────────────────────────────────┤
P-C01 ───────────────────────────────────────────┼─ P-B05 (luồng viết)
P-B01 ─┬─ P-B02 ─┬─ P-B06 ─┬─ P-B03 ─────────────┤
       │         └─ P-B07 ─┤                     │
       ├─ P-D01 ───────────┘                     │
       └─ P-B04 ─────────────────────────────────┘
P-D02 (độc lập, mở khóa mô-đun M3, M5, M6, M7 ở đợt sau)
```

Phiếu thêm 05/12 ([Xử lý duyệt đợt 2](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md)): P-A10 (sau P-A07, P-C05) và P-C06 (bắt đầu ngay) cùng mở khóa P-B05; P-A11 (sau P-A02, P-A07) mở khóa P-A09.

Phiếu thêm 06/12 ([Xử lý duyệt đợt 3](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md)): P-A12 (sau P-A03, P-A04, P-C02; thêm điểm nối nhận mặc định khi tạo Truyện) mở khóa P-B05; P-B08 (bắt đầu ngay) sửa bộ thử chập chờn của P-B02; P-B09 (sau P-B07).

Đóng 06/12 tối: P-A03 (#49), P-A04 (#46), P-A06 (#44), P-A10 (#50), P-C02 (#48), P-C07 (#51), P-B06 (#43), P-B07 (#47), P-B08 (#53) đã gộp. Mở khóa P-A05, P-A09, P-A12, P-C04, P-B03, P-B09.

Đóng 07/12: P-A12 (#57), P-C04 (#60), P-B09 (#59) đã gộp. Thêm P-C08 (sau duyệt lại PR #64: N5 bỏ qua `doc.main_changed`). P-A08 cần thêm P-A09 (A05-B1).

Đóng 07/12 sáng: P-A09 (#61), P-A05 (#64), P-B03 (#58) đã gộp; #67 sửa biên dịch bộ thử N4 sau khi gộp A05 cùng A09. Mở khóa P-A08, P-C08, P-B05.

Tách 07/12: P-B05 thu về adapter Tauri và vòng tự lưu (PR #69); phần giao diện sang P-B10. Thêm P-A13 (`doc_id` ở danh sách Chương), P-C09 (sinh tham số sang TS), cả hai bắt đầu ngay.

Tách 08/12 (sau duyệt vòng 4 PR #93): R4-01 (mốc neo mở theo thứ tự nhận) sang P-B15; miền tạm thời ở MHT-04 và 17 §6.6 bất biến 10. Gộp P-B14 (#93); P-B15 gộp (#98), miền tạm thời của R4-01 hết hiệu lực.

**Phiếu UI/UX (quyết định 08/12):** mọi phiếu có phần giao diện (màn hình, thành phần, token, chữ giao diện, tương tác) ghi dấu **UI/UX** ở dòng đầu, do tài khoản Claude mở được canvas gốc «Lilikan · Thiết kế UI/UX» nhận làm và duyệt, và lấy canvas làm chuẩn; trong chế độ khung tạm (11/12, đang hiệu lực) tài khoản nào cũng nhận ([phien-code](../quy-trinh/phien-code.md) §1). Các phiếu UI đã xong (P-B02, P-B03, P-B06, P-B07, P-B10) chưa đối chiếu canvas; chủ dự án đang thiết kế lại một số phần trước khi mở phiếu khớp thiết kế.

Trạng thái 08/12 sáng: 37/38 phiếu `xong`, không còn PR mở; CI main 5/5 (`ae1bc52`). Đóng thêm từ 07/12 chiều: P-B11 (#80), P-B10 (#81), P-B13 (#87), P-B12 (#86). Luồng viết bước 4 (Thư viện → viết → tự lưu → đóng → Viết tiếp) chạy đủ trên main.
Còn lại:
- **P-B14** (`san_sang` từ 08/12: hợp đồng `cfg_activity_mark` và quy tắc đếm bản 1 đã chốt): phiên viết, quãng viết, cụm gõ, số đếm của nhật ký.
- **Người kiểm trên Windows** của P-B10, chạy trên main: tạo Truyện, Chương, gõ, đóng rồi mở lại vào đúng chỗ; dừng tiến trình giữa lúc gõ rồi mở lại; kiểm dòng SD-02 và HP-01 trong `diagnostics.sqlite3`.
- **Phiếu dọn TL**: gom các mục Nên sửa còn để lại ở bình luận quyết định của các PR #69, #71, #73, #74, #80, #81, #86, #87 (chưa tạo).

Tách 07/12 đêm (sau duyệt vòng 1 PR #86): quãng viết và số đếm theo thao tác editor từ P-B12 sang P-B14 (cần chốt hợp đồng); thêm `[phien] nhip_quan_sat`, `lech_ranh_gioi`.

Tách 07/12 đêm (sau duyệt vòng 4 PR #81): R4-01 (hủy đóng không vô hiệu yêu cầu đóng đang chờ) sang P-B13; gộp P-B10 (#81). Mở khóa P-B12, P-B13 (sẵn sàng).

Tách 07/12 tối (sau duyệt vòng 1 PR #81): nối bộ ghi phiên và trạng thái khung `local_panes` từ P-B10 sang P-B12; bất biến kết phiên ở 17 §5.2. MHT-06 làm rõ: chỉ gửi lại `op_id` trong cùng một lần chạy ứng dụng.

Tách 07/12 chiều (sau duyệt vòng 5 PR #69): phục hồi tạo kho khi tiến trình bị ngắt (C8, C11) sang P-B11; cho tới khi P-B11 gộp, ca này ngoài miền của P-B05 (MHT-05). P-B05 làm thêm một vòng chỉ cho C10 và bộ nhớ vòng lưu.

Đóng 07/12 chiều: P-C09 (#73), P-A13 (#74), P-C08 (#70), P-A08 (#71), P-B05 (#69) đã gộp. Mở khóa P-B10, P-B11 (sẵn sàng).

Đợt 2 (bước 5–6: sao lưu và gói, nhập xuất, tìm ngoại tuyến) đã có phiếu trong bảng trên. Mô-đun 7A–7F viết từng phiếu khi tới đợt 3 để bám đúng mã thật (P-M02, P-M03, P-M12 đã có).
