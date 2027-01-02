# Lilikan · Kế hoạch đợt 5 và 6: chia phiếu tạm

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** [15 §4](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) bước 10, 11 (chia thành phiếu); [Kế hoạch đợt 4](Lilikan-Ke-hoach-dot-4-2026-12-20.md) (phần để lại sau đợt 4); [docs/phieu](../phieu/README.md).
- **Bản sửa của** Không có. Viết theo lệnh chủ dự án 28/12 21:28 («kiểm các đợt sau của 5-6, mở hết toàn bộ các phiếu có thể mở»).

**Đợt 5** theo tài liệu gồm bước 10 (khung phụ, tính năng kết hợp), hiệu năng N7 và phát hành beta. **Đợt 6 chưa có trong tài liệu nào**: đây là tên TL đề xuất cho phần đã có đặc tả nhưng chưa xếp vào đợt nào. Chủ dự án chưa duyệt cách chia đợt 6, nên chưa phiếu nào của đợt 6 được viết.

Cỡ và số phiếu là ước lượng. Phiếu viết khi hết chặn, sau khi đọc lại mã lúc đó.

## 1. Đợt 5: đã viết, sẵn sàng

| Phiếu | Nội dung |
|---|---|
| [P-M93](../phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md) | Lõi: xác nhận tên trong bản văn trỏ tới hồ sơ Wiki (chờ [P-A79](../phieu/P-A79-neo-khi-chu-trich-lap.md)) |
| [P-M94](../phieu/P-M94-dua-y-tuong-vao-wiki.md) | Lõi: đưa một ý tưởng vào hồ sơ Wiki (chờ [P-A80](../phieu/P-A80-luu-y-tuong-bao-cho-neo.md)) |
| [P-C28](../phieu/P-C28-bo-do-kho-lon.md) | Bộ kho 20 triệu từ và bộ đo |

## 2. Đợt 5: đã viết, đang chờ phiếu trước

Viết trọn một lượt 28/12 22:40. Thứ tự và phụ thuộc: [Sơ đồ phiếu](Lilikan-So-do-phieu-dot-3-4-5-2026-12-28.md).

| Nhãn cũ | Phiếu | Nội dung |
|---|---|---|
| 10-1 | [P-K04](../phieu/P-K04-codec-lien-ket-ten-va-y-dua-vao-wiki.md) | Codec gói cho liên kết tên và ý đã đưa vào Wiki |
| 10-2 | [P-E45](../phieu/P-E45-lenh-lien-ket-ten-va-dua-y.md) | Lệnh Tauri liên kết tên và đưa ý vào Wiki |
| 10-3 | [P-T23](../phieu/P-T23-thiet-ke-hop-dua-vao-wiki.md) | Thiết kế hộp «Đưa vào Wiki» |
| 10-4 | [P-E46](../phieu/P-E46-dua-y-vao-wiki-tren-man.md) | Đưa ý vào Wiki trên màn |
| 10-5 | [P-E47](../phieu/P-E47-ten-wiki-trong-vung-viet.md) | Tên Wiki trong vùng viết |
| 10-6 | [P-K05](../phieu/P-K05-ung-vien-ten-wiki-trong-chuong.md) | Tìm ứng viên tên trong Chương |
| 10-6 | [P-E48](../phieu/P-E48-man-duyet-wiki-sau-chuong.md) | Màn Duyệt Wiki sau Chương |
| 10-7 | [P-E49](../phieu/P-E49-cong-cu-o-khung-phu.md) | Wiki, Ý tưởng, Timeline ở khung Phụ |
| PH-1 | [P-C29](../phieu/P-C29-dong-goi-cai-dat-windows.md) | Bộ cài Windows |
| PH-2 | [P-C30](../phieu/P-C30-nghiem-thu-ung-vien-beta.md) | Nghiệm thu ứng viên beta |

Chưa viết: tối ưu theo số đo (10-8), vì phải có kết quả của P-C28.

## 3. Đợt 6 (đề xuất)

| Nhóm | Nội dung | Phiếu ước lượng | Chờ |
|---|---|---|---|
| M5 bước 2 | Sự kiện dùng chung giữa các Truyện cùng thế giới (MD-327); nhiều lịch, nơi dùng theo khu vực, sự kiện lặp, thời gian đặc biệt; tuổi và ngày theo lịch; người tham gia và nơi của sự kiện, bảng `cal_event_participants` đã có (MD-406) | 5–7 | P-M89, P-M90 và lệnh lịch (P-E39) |
| M7 bước 2 | Mốc đang thử và chốt cả nhóm (TM-01, TM-02), nhân vật biết và tiết lộ, xem theo đối tượng (TL-08); ô chọn sự kiện, giờ, đoạn văn khi ghi (phần màn của P-K01, P-K02); «Có gì đổi?» ở cột Duyệt Wiki sau khi viết xong Chương, sau P-E48 và P-E43 (MD-90) | 5–7 | P-M85, P-E43 |
| M3 bước 2 | Nhắc khi quan hệ «phải cùng sống» mà một bên đã mất (`must_coexist` nay chỉ được lưu, MD-218), làm cùng quy tắc `moc.absent_appears`; quan hệ nâng cao: sư môn, bậc con (tầng 1 đến 9), nối hai hệ bậc, mạng toàn Truyện; tới lúc đó Bộ công cụ ghi «chưa có trong bản này» (P-F62) | 4–6 | P-E38, P-F24 |
| M4 bước 3 | Làn góc nhìn (TL-06), kiểu xem Ngang; tô màu theo loại cảnh, mốc mở và khép của Arc (MD-219, 221); tới lúc đó Bộ công cụ ghi «chưa có trong bản này» (P-F62) ở `tl.multi` | 3–4 | P-F26, P-F27 |
| Chẩn đoán | Tạo gói chẩn đoán, xem trước phần đưa vào rồi mới lưu tệp; công tắc tắt và nút xóa tệp báo lỗi (MD-180) | 1–2 | P-F28 |
| M6 nâng cao | Mệnh đề lồng, phụ thuộc, lượng từ, Đánh giá (8C-3c); loại «Quên, thôi tin» (MD-82); «Nền» đã tách sang P-K03 | 3–4 | P-M91, P-M86 |
| M8 bước 2 | Sản lượng theo tháng, năm; chuỗi ngày viết (mặc định tắt, có ngày nghỉ); xuất nhật ký (MD-113, MD-115) | 2–3 | P-F49, P-F51 |
| M9 bước 2 | Lịch đăng theo từng nơi, gỡ và đăng lại (MD-125, TD-03, mức Nâng cao). Tới lúc đó Bộ công cụ ghi «chưa có trong bản này» (P-F62) ở «Lịch đăng» | 2–3 | P-F57 |
| N6 bước 2 | Gợi ý công cụ đúng lúc (có «Để sau», «Bỏ gợi ý này»), mức kiểm tra trong Bộ công cụ, ô ghi lý do khi bỏ qua một việc (MD-164), «Lưu thành Bộ của tôi» (MD-138) | 2–3 | P-F62 |
| N6 bước 3 | Đổi phím tắt (chủ dự án chốt để đợt 6, 30/12 14:09): hộp Gán phím (P-B77 đã dựng mẫu) và lệnh đọc, ghi `local_keybindings` (MD-142); giãn dòng, bề rộng cột chữ, phóng to cả giao diện (MD-141); độ dài Chương dự kiến riêng cho mỗi Truyện; ngưỡng riêng cho Kiểm tra trong lúc viết (MD-169) | 2–3 | P-F33, P-E57 |
| M2 bước 3 | Một ảnh đại diện cho mỗi hồ sơ, dùng lại hộp đổi ảnh bìa (MD-312); Bộ lọc «Chưa nhắc tới» ở danh sách Wiki, chỉ tính tên đã xác nhận (MD-205, sau P-E48); Phần trang soạn hồ sơ đang ẩn vì lõi chưa ghi được: trích dẫn (có «Bỏ trích dẫn» và Hoàn tác, không trích trùng, HD-160), mục nhỏ viết tại chỗ sửa và xóa được ở cả hai cách soạn (HD-159), Tách thành hồ sơ, Ẩn trường (mỗi loại một dòng đếm, HD-162), đổi tên trường và đổi tên lựa chọn, giữ nguyên giá trị (HD-386) | 2–3 | P-E31, P-E53 |
| M10 bước 2 | Nối cảnh, đoạn của bản gốc với bản dịch; hai khung cuộn theo nhau (MD-132, NDO-05, mức Nâng cao); tạo bản dịch cho cả Truyện một lượt | 2–3 | P-F59 |
| N5 bước 2 | Tìm cảnh theo Arc, góc nhìn, nhân vật (TK-04 đến TK-07; ô tìm theo tên đã có ở P-F82); tìm trong bản cũ của Chương (MD-239, 241); hồ sơ Wiki ở phạm vi «Mọi Truyện» (sau P-K19, P-U11) | 2–3 | P-G08, P-F82 |
| Ghi chú trong Cần xử lý | Sau P-G01: Cần xử lý có nguồn «Ghi chú», đọc các ghi chú chưa xong của cả Truyện, bấm thì mở đúng đoạn; không tính vào số ở thanh trạng thái (MD-163) | 1 | P-G01, P-F67 |
| Lần đăng của bản dịch | Ghi và xem lần đăng theo từng ngôn ngữ: hộp ghi, màn Tiến độ, lượt xuất. Tới lúc đó «Ghi lần đăng…» ở khung bản dịch mờ kèm lý do (P-F05 ca 5c) | 1 | P-F57, P-F58, P-C30 |
| Lưu trữ nhiều mục một lượt | Chọn nhiều Chương, hay nhiều bản thảo ngoài Truyện, rồi cất trong một lượt ghi, một Hoàn tác (MD-449; P-T25 đã chốt thanh lệnh của nhóm có «Lưu trữ»). Lõi trước, rồi thêm vào thanh lệnh ở P-E91 và P-F08 | 1 | P-E91, P-F08 |
| Xuất Word | Một tệp cho cả Quyển hay Truyện, sau beta và trước bản bán đầu (chủ dự án chốt 30/12 14:09); EPUB, PDF theo A1.2 #106 | 2 | P-C30 |
| Nhập bản dịch, bản đã biên tập từ tệp | Cùng bước ghép này nhận cả bản đã biên tập của chính Chương đó (câu 68): mỗi Chương có một phiên bản mới, bản đang có giữ nguyên, rồi So sánh để xem đã sửa gì. Tệp có sẵn 40 Chương tiếng Anh vào đúng 40 Chương đang có, làm bản dịch của từng Chương: ghép theo số và thứ tự, xem trước, sửa được từng cặp, Chương đã có bản dịch thì hỏi. Sau beta và trước bản bán đầu, cùng nhịp với Xuất Word (câu 56, MD-352) | 1–2 | P-G35, P-G90, P-C30 |
| Mục tiêu viết chọn phần tính | Khi tạo, sửa mục tiêu có hai lựa chọn «Tính cả hồ sơ Wiki», «Tính cả bản dịch», cùng mặc định tắt (câu 65, 66); mục tiêu đặt trước đó giữ cách tính cũ. Sau beta | 1 | P-U13, P-G21 |
| Tên gõ nhầm | Ở mục Từ khóa Wiki của Kiểm tra: «“Hanh” gần giống Hạnh · đoạn 1», bấm để tới, có Bỏ qua; chỉ tiếng viết hoa giữa câu, chưa có trong Wiki, gặp dưới ba lần, khác một chữ hay một dấu (MD-281); «Hoà» với «Hòa» chỉ khác cách đặt dấu, không phải gõ nhầm | 1 | P-E48, P-F79 |
| Chuyển đoạn sang Chương khác | Đã viết [P-G45](../phieu/P-G45-chuyen-doan-sang-chuong-khac.md): cảnh, tên, ý, ghi chú đi theo đoạn. Sau beta và trước bản bán đầu (chủ dự án chốt 30/12 22:42) | 1 | P-A99, P-C30 |
| Ý tưởng theo Quyển | Chọn Quyển khi ghi ý, lọc ý theo Quyển, tab Ý tưởng ở trang Quyển (TH dòng 115, 09 dòng 618). Lõi có sẵn từ P-M17, chưa có lệnh. Trước đó gắn tag là lối tạm (MD-198) | 1 | P-F41 |
| Bước 11 | Nhánh, vòng lặp, định dạng bổ sung, nền tảng mới, Git hoặc AI | chưa ước lượng | quyết định sản phẩm |

## 4. Chờ chủ dự án chốt

1. Bản đầu có gồm giao diện tiếng Anh, tìm trong mọi Truyện hay không. **Đã chốt 30/12 14:09:** bản đầu nhập được `.docx`, `.md`, `.txt` (P-G34, P-G35, P-F66); xuất Word làm sau bản beta, trước bản bán đầu, viết phiếu khi beta xong. **Phần còn lại, đã chốt 2/1 10:07:** cả hai làm **trước beta**: giao diện tiếng Anh ([P-U05](../phieu/P-U05-chon-ngon-ngu-giao-dien.md) đến [P-U10](../phieu/P-U10-soat-giao-dien-tieng-anh.md)), tìm trong mọi Truyện ([P-U11](../phieu/P-U11-tim-trong-moi-truyen.md)).
2. Cách phát hành: bộ cài có ký số hay không, có tự cập nhật hay không. **Đã chốt 29/12 16:04:** bản thử chưa ký số, chưa tự cập nhật; ký trước khi phát hành công khai (P-C29).
3. Cách chia đợt 6 ở mục 3 và thứ tự các nhóm.
4. Thế nào là «đáp án mâu thuẫn» trong Mệnh đề (kiểm tra `prop.answer_conflict`).
5. Xóa vĩnh viễn ở Lưu trữ: có trong bản đầu hay không. **Đã chốt 2/1 10:07:** không có ở bản beta; mục bỏ đi nằm ở Lưu trữ, không mất gì. Kèm theo đó, mức dừng phát hành beta: còn lỗi làm mất chữ, kho không mở được, hoặc bản sao lưu không phục hồi được, hoặc mất, sai dữ liệu đã ghi (Wiki, quan hệ, Timeline…) mà không Hoàn tác được thì chưa phát hành; lỗi chỉ hiện sai trên màn ghi vào danh sách đã biết.
6. Bộ danh sách của Thư viện, Cài đặt của Truyện, màu theo vai trò, **gán nhãn đoạn và tỷ lệ thoại, suy nghĩ, thông tin ở Kiểm tra** (P-B78, mới có bản mẫu; HD-123, MD-170): có trong bản đầu hay không. TL đề xuất để đợt 6; có thì cần phiếu lõi (cột màu của nhãn loại, cờ ẩn của loại cảnh, chỗ ghi Truyện đang tham chiếu) rồi phiếu nối.
7. Đang viết lại dở (v2 mới có vài câu) thì bản nào được xuất, tìm, đếm chữ. TL đề xuất giữ chốt 02/12 (bản có chữ mới nhất), thêm ô đánh dấu sẵn «Giữ v1 làm bản chính tới khi tôi đổi» ở hộp Tạo phiên bản.
8. Lưu một phiên bản có tên cho cả Truyện, ví dụ «Nháp 1». TL đề xuất có, sau bản đầu.
9. Ý tưởng mức Nâng cao (IDEA-09): «Lưu bộ lọc này…», «Chọn nhiều ý…», Ưu tiên, gợi ý tên trong ý: sau bản đầu (HD-139).
10. Mức Cơ bản có đặt mục tiêu viết theo tuần và theo phút không (P-F51, trái chốt 24/12 ở A1.2 #118). **Đã chốt 31/12 08:53:** có; mặc định vẫn là số tiếng mỗi ngày.
11. Bản đầu có lệnh xóa toàn bộ nhật ký viết không (P-F51). **Đã chốt 31/12 08:53:** có, hỏi lại trước khi xóa (P-G60).
12. Đưa «Duyệt nhanh, vòng đời» của ý về mức Cơ bản không, vì Truyện mới nào cũng bật sẵn (P-F55). TL đề xuất có.
13. Ghi lần đăng có lựa chọn «Chưa rõ bản» cho Chương đăng từ trước không, đổi chốt 22/12 (P-F57). **Đã chốt 31/12 10:05:** có.
14. Bản đầu có ghi được nhiều nơi đăng cùng lúc không (P-F57). **Đã chốt 31/12 10:05:** có (P-G64); lịch đăng, gỡ và đăng lại vẫn để sau.
15. Thuật ngữ do chính tác giả gõ có cần bấm Duyệt lần nữa không, đổi chốt 22/12 (A1.2 #110). TL đề xuất: hộp Thêm có «Thêm và duyệt» và «Để Đề xuất»; sửa ghi chú, hồ sơ thì giữ Đã duyệt. **Đã chốt** ở câu 44.
16. Bản đầu có xuất được cả Truyện theo bản dịch không. TL đề xuất có: ô «Ngôn ngữ» ở hộp Xuất, Chương chưa dịch thì nêu tên và bỏ qua.
17. **Đã chốt 30/12 14:09:** lấy lại Quyển vừa cất thì hồ sơ, ý, cảnh dự kiến về lại Quyển (P-G33).
18. **Đã chốt 30/12 15:41:** cảnh chưa ghi giờ vẫn là việc trong Cần xử lý khi bật Thời gian thế giới hoặc Lịch; tắt thì không. Bật rồi thì chỉ tính cảnh viết từ lúc bật, phần trước chỉ vào khi tác giả bấm quét (P-G39, P-E40).
19. **Đã chốt 30/12 21:05: có, chỉ là danh mục** (P-F70). Bản đầu có trang «Thư viện chức năng» ở Trợ giúp hay không: mọi chức năng, một câu, nơi mở, chỗ bật (KHUNG-06, chốt 02/12; MD-175). TL đề xuất có, chỉ là danh mục; đếm số lần dùng để đợt 6.
20. **Đã chốt 30/12 21:05: chặn trước bản beta** (P-G42, Phần 2). Có chặn WebView2 gửi báo cáo sập tới Microsoft không (MD-179). Nay theo lựa chọn chẩn đoán của Windows trên máy; bản chụp lúc sập có thể lẫn chữ đang viết. TL đề xuất chặn trước bản beta; không chặn thì trang «Dữ liệu của bạn» phải nói thẳng.
21. **Đã chốt 30/12 21:05: theo đề xuất** (P-F39, ca 12, 13). Tìm trong Chương đang viết xong thì có lối về câu đang viết không (19:14 30/12). Chốt 22/12 giữ con trỏ ở chỗ khớp khi bấm Esc. TL đề xuất giữ như vậy, thêm dòng «← Về chỗ đang viết» sau khi đóng thanh tìm, mất khi gõ hoặc bấm; dùng chung với P-F39.
22. **Đã chốt 30/12 22:42: có, một lần** (P-E78, ca 9 đến 11). Bản sao lưu nằm cùng ổ với bản đang viết thì nhắc ở dòng nhắc của Thư viện từ ngày thứ ba, ẩn được và không hiện lại.
23. **Đã chốt 30/12 22:42: có, sau beta** (P-G45). Lệnh «Chuyển đoạn đã chọn sang Chương khác», cảnh và liên kết đi theo (MD-194).
24. Gắn đoạn vừa viết vào một cảnh dự kiến có sẵn có ở mức Cơ bản không (MD-58). Lõi đã ở P-F67 Phần 2; còn lối bấm ở thanh nổi. TL đề xuất có; chia một cảnh ra nhiều phần vẫn ở Nâng cao.
25. Bản đầu có ghi được «cảnh này xảy ra trước cảnh kia» mà không cần ngày giờ không (MD-62). TL đề xuất có.
26. Có cho xếp thứ tự các con trong mỗi cặp cha mẹ, để app chọn đúng «bác» hay «chú», không (MD-52). **Đã chốt 31/12 08:03:** có, không bắt buộc; chưa xếp thì hiện cả hai từ (P-G56).
27. Hồ sơ Dùng chung có nhận quan hệ, cấp bậc, mệnh đề, dữ kiện theo mốc không. **Đã chốt 31/12 08:03:** bản beta chưa, ô chọn mờ kèm «Sao chép để chỉnh riêng»; lõi viết phiếu sau beta.
28. Nhập gói có liên kết dịch mà ở máy này hai đầu đã cùng ngôn ngữ (P-G24). **Đã chốt 31/12 08:03:** vẫn nhận, ghi rõ ở bản xem trước (P-G28).
29. Chọn gói thể loại hay cách viết có bật sẵn Thời gian thế giới thì có nhắc giờ từng cảnh ngay không (P-G39 ca 2). **Đã chốt 31/12 08:03:** tự bật thì nhắc ngay; bật theo gói thì chỉ nhắc từ lúc ghi giờ cho cảnh đầu tiên (P-G39).
30. Sửa lịch sau khi đã ghi ngày: có cho chọn «Giữ ngày đã ghi» không (P-F31). **Đã chốt 31/12 08:03:** có; mặc định vẫn là cảnh không dời (P-F31).
31. **Đã chốt 31/12 07:59:** không có số ngày mặc định. Dài bao nhiêu cũng là nhảy, 30 phút cũng vậy; Lilikan chỉ tự gắn khi hai đầu đều chắc chắn; tác giả tự đánh dấu và tự đặt quy ước (P-G53).
32. Một câu hỏi của mệnh đề có hai đáp án cuối (hai hung thủ) thì người mới biết một đã tính là biết chưa (MD-230). Nay là rồi. **Đã chốt 31/12 08:03:** chưa tính là biết: «Biết một phần», biết đủ mới là «Biết» và mới gợi ý «Sáng tỏ» (P-G54).
33. Bí mật nhân vật đã biết từ trước nhưng tới Chương sau mới kể thì tính biết từ lúc nào (MD-74; P-E51, P-F34). **Đã chốt 31/12 08:03:** từ lúc nhân vật thật sự biết; chỉ Độc giả tính từ Chương kể (P-F34).
34. Dời một Chương lên trước lúc nhân vật nhận món đồ dùng trong Chương đó, app có báo không (P-G13). **Đã chốt 31/12 08:03:** có, một việc gộp cho cả Chương, chỉ xét hồ sơ có tên đã xác nhận (P-G55).
35. Chương hồi tưởng đọc trạng thái theo lúc việc xảy ra hay theo số Chương (P-K01). **Đã chốt 31/12 08:03:** cảnh có giờ thì theo lúc xảy ra; chưa có giờ thì theo số Chương, có dấu báo (P-K01 Phần 2).
36. Sức khỏe và Đồ mang theo có bật sẵn «Nhiều điều cùng lúc» không (P-G14). **Đã chốt 31/12 08:03:** có (P-G14).
37. Tên riêng trùng chữ thường («Lan» khớp cả lần, lăn, lan can; «Hạnh» khớp cả «hạnh phúc»): có lựa chọn «Phân biệt hoa thường» và nút «Chỉ đúng «Lan»» không (P-G16, P-F43). **Đã chốt 31/12 08:03:** có, mặc định như nay (P-G57).
38. Gõ nhiều từ thì tìm cả đoạn có đủ các từ mà không liền nhau không (P-G16, P-F43). **Đã chốt 31/12 08:03:** có, cụm liền nhau đứng trước; trong nháy kép thì đúng nguyên cụm (P-G57).
39. Đang viết v2 mà đặt v1 làm bản chính thì chỗ viết có chuyển sang v1 không (P-F46 ca 12; luật nay là có, 09 dòng 282). **Đã chốt 31/12 08:03:** không dời: đặt bản chính chỉ đổi bản để đọc, xuất, đếm (P-F46).
40. Đã đặt quy ước nhảy thời gian («hơn 2 ngày») thì khoảng ngắn mà chắc chắn («30 phút sau») có còn nhãn không (P-G53 ca 4b). **Đã chốt 31/12 10:05:** không; có quy ước thì chỉ khoảng dài hơn quy ước mới có nhãn; để trống thì mọi khoảng chắc chắn đều có.
41. Đổi «Mặc định cho Truyện mới» có đổi luôn công cụ của Thư viện (Wiki Dùng chung, ý ở Thư viện, Timeline độc lập, Hành trình viết) không (MD-259, P-F62 hàng 11). Nay là có, mà màn ghi «Chỉ áp cho Truyện tạo sau này». TL đề xuất không: ở Thư viện thì Wiki, Ý tưởng, Timeline luôn dùng được, Hành trình viết có một công tắc riêng ở Cài đặt. **Đã chốt 31/12 16:06:** không, theo đề xuất (P-F62 hàng 9b, 11).
42. Kiểu ngoặc kép (“ ” hay " ") đặt cho từng Truyện hay cho cả máy (MD-265, P-E57). Tài liệu 04 và 10 ghi theo tác phẩm, bảng P10b ghi theo máy. TL đề xuất theo từng Truyện, Truyện mới lấy mặc định của máy; bản beta có thể chỉ có một lựa chọn cho cả máy, miễn là nói rõ. **Đã chốt 31/12 16:06:** theo từng Truyện, Truyện mới lấy mặc định của máy (P-G69).
43. Truyện có đặt được số của Chương đầu tiên không, ví dụ bắt đầu từ 41 (MD-270). Nay số luôn liền từ 1. TL đề xuất có: một ô ở Cài đặt của Truyện, mặc định 1, điền sẵn khi nhập bản thảo vào Truyện mới; tên tệp xuất, Tiến độ, lần đăng theo số đó. Bản beta có thể chỉ có câu báo ở bản xem trước (P-F66 ca 2c). **Đã chốt 31/12 16:06:** có, mặc định 1 (P-G69).
44. Thuật ngữ tác giả tự gõ có phải bấm Duyệt lần nữa không. **Đã chốt 31/12 16:06:** không; hộp Thêm có nút chính «Thêm và duyệt», nút phụ «Để Đề xuất» (P-F76 ca 6b). Sửa ghi chú hay gắn hồ sơ cũng không phải duyệt lại (P-K53 ca 1).
45. Đưa một Quyển lên trước hay xuống sau thì các Chương bên trong có đi theo không (MD-302). TL đề xuất có: xem trước số Chương đổi, có Hoàn tác (P-E91 và một phiếu lõi). **Đã chốt 1/1 07:20:** có, theo đề xuất (P-G80, P-E91 Phần 2).
46. Có đánh dấu được cả một Quyển là ngoại truyện không (MD-303). TL đề xuất có, sau beta: Quyển đó không chiếm số, Chương mới trong đó tự là ngoại truyện. **Đã chốt 1/1 07:20:** có, sau beta (P-G81).
47. Sao chép một hồ sơ Dùng chung để chỉnh riêng trong Truyện đang dùng nó: các tên đã nối trong Truyện đó có chuyển sang bản riêng không (MD-308). Nay thì không, nên Truyện có hai Ông Sáu và không gộp được. TL đề xuất có: chuyển hết trong Truyện đó và thôi dùng bản chung ở đó, hộp nói trước số chỗ, có Hoàn tác; Truyện khác giữ nguyên. Nên chốt trước khi có người nhận P-E38, P-F24, P-E42. **Đã chốt 1/1 07:20:** có, chỉ trong Truyện đó, nói trước số chỗ, có Hoàn tác (P-G82, P-E38).
48. Một người mất thì họ hàng bên người đó còn được gọi như cũ không: thím, mẹ chồng, bố vợ (MD-319). Nay hôn nhân kết thúc là hết. TL đề xuất: qua đời thì còn, chia tay thì hết như nay; khi đặt «Đến» cho vợ chồng, hỏi «Chia tay» hay «Một người mất». **Đã chốt 1/1 07:20:** «qua đời thì còn, chấm dứt mới hết»; ở màn là «Chấm dứt» và «Một người qua đời», áp cả cho cha mẹ nuôi (P-G83, P-E38).
49. Có cho ghi hai nhân vật gọi nhau là gì, đổi theo Chương, không (MD-321). TL đề xuất có, không bắt buộc, để đợt 6. **Đã chốt 1/1 07:20:** có, không bắt buộc, đợt 6 (P-K26).
50. Có cho đặt một cảnh dự kiến vào giữa hai Chương đã viết không (báo cáo mục đích 1/1 3:13). Nay cảnh dự kiến chỉ thuộc Quyển, luôn đứng sau Chương cuối. TL đề xuất có, sau bản beta: thêm «Đứng sau Chương…», không bắt buộc, để trống thì như nay; cần thêm một cột. **Đã chốt 1/1 07:20:** có, không bắt buộc, sau beta (P-K27).
51. Sự kiện chỉ biết năm («Vỡ đê», năm 812) thì app có nhớ là chỉ biết năm không (báo cáo mục đích 1/1 4:17). Chốt 28/12 là không nhớ cách nhập; nay app đọc thành 1 tháng 1 lúc 0 giờ, báo trái thứ tự và ghi «trước truyện» khi chưa đủ căn cứ. TL đề xuất có, làm như cảnh ở P-G07, cho cả hai mốc gốc; một phiếu lõi trước màn Sự kiện. **Đã chốt 1/1 07:20:** có, xong trước màn Sự kiện (P-G84).
52. Chương hồi tưởng có giờ thì «ai biết gì» (Mệnh đề) có tính theo lúc xảy ra, như đã chốt cho Dữ kiện theo mốc, không (MD-331). TL đề xuất có, với nhân vật; Độc giả vẫn tính theo thứ tự kể; cảnh chưa có giờ thì theo số Chương, có dấu. Phiếu lõi M6 sau P-K01, để sau bản beta. **Đã chốt 1/1 07:20:** có, với nhân vật; Độc giả theo thứ tự kể; sau beta (P-K28).
53. Nhận một hồ sơ hay ý tưởng từ gói thì bản trong kho bị thay hẳn, không lấy lại được (HD-435). App có nên giữ bản cũ để lấy lại không? TL đề xuất có, sau bản beta: trước lượt nhập có mục loại này bị thay thì tạo một bản sao lưu của Truyện. Trước mắt P-F98 nói rõ trên màn. **Đã chốt 1/1 07:20:** có, sau beta (P-G85); trước mắt P-F98.
54. Mốc tự lưu cũ hơn 180 ngày có bỏ hết không (đối chiếu mục đích 1/1 8:17). Luật đang định: 30 ngày đầu mỗi ngày một mốc, tới 180 ngày mỗi tuần một mốc, sau đó không giữ. Phiên bản có tên, bản đã đăng, mốc tác giả giữ thì luôn còn. TL đề xuất sau 180 ngày vẫn giữ mỗi tháng một mốc, trong trần dung lượng đã định. Chốt trước khi P-G70 chạy. **Đã chốt 1/1 20:08:** có giữ thêm, mỗi tháng một mốc, không có hạn; P-G70 ca 1b.
55. Ngừng tay bao lâu thì thôi tính là đang viết (đối chiếu mục đích 1/1 9:14, MD-346). Nay một phút: hai giờ sửa bài theo nhịp đọc hai phút, sửa mười giây chỉ được ghi 9 phút, trong khi mục tiêu theo phút dành cho người đang sửa. TL đề xuất ba phút. Chốt trước bản beta, vì đổi sau thì phút của tháng cũ và tháng mới khác nghĩa. **Đã chốt 1/1 20:08:** 3 phút là mặc định, tác giả chỉnh được từ 1 đến 10 phút; P-G98.
56. Có cho nhập bản dịch có sẵn từ tệp vào đúng các Chương đang có không, và lúc nào (đối chiếu mục đích 1/1 11:15, MD-352). Nay tệp luôn thành Chương mới, nên 40 Chương tiếng Anh phải chép dán từng Chương. TL đề xuất có, sau beta và trước bản bán đầu, cùng nhịp với xuất Word. **Đã chốt 1/1 20:08:** có, như đề xuất; bảng đợt 6, dòng «Nhập bản dịch từ tệp».
57. Bản thảo để ngoài Truyện có dịch được không, và bật ở đâu (đối chiếu mục đích 1/1 12:12, MD-357). Chốt 31/12 về công cụ ở cấp Thư viện chưa kể Đối chiếu bản dịch, nên sau P-F62 sẽ không còn lối bật. TL đề xuất có: một công tắc «Dịch bản thảo ngoài Truyện» ở Cài đặt › Công cụ, mặc định tắt; ai đang bật nhờ gói Dịch thì giữ là bật. Nên chốt trước khi P-F62 có người nhận. **Đã chốt 1/1 15:11:** có, như đề xuất; P-F62 hàng 11f, P-F58 hàng E.
58. Nhập gói, Chương chỉ sửa ở máy kia mà máy này không chạm: có chọn sẵn «Nhận từ gói» không (đối chiếu mục đích 1/1 14:20, MD-363). Nay mọi mục chọn sẵn «Giữ trong kho», nên bấm Nhập luôn thì chữ viết tối qua ở máy kia không vào. TL đề xuất có, chỉ cho Chương và bản thảo; cả hai máy cùng sửa, hồ sơ Wiki và ý tưởng vẫn chọn sẵn Giữ. P-G94 làm phần biết bên nào mới hơn. **Đã chốt 1/1 15:11:** có, như đề xuất; P-G94 ca 3b.
59. Nhập gói, **bản dịch** chỉ sửa ở máy kia: có chọn sẵn «Nhận từ gói» như Chương không (báo cáo định kỳ 1/1 15:30, mục 5). Câu 58 mới nói tới Chương và bản thảo; từ P-G90, bản dịch là một mục riêng nên sẽ chọn sẵn «Giữ». TL đề xuất có, cùng luật với Chương, vì bản dịch cũng có lịch sử. **Đã chốt 1/1 20:08:** có, như đề xuất; P-G94 ca 3f.
60. Đang viết Chương 80, mở Chương 12 chỉ để xem rồi đóng app; lần sau mở app thì vào đâu (đối chiếu mục đích 1/1 21:13, MD-381). Nay vào Chương 12, con trỏ sẵn sàng, không nói gì, nên câu gõ ngay lọt vào Chương 12. TL đề xuất vào Chương 80, tab của Chương 12 vẫn còn bên cạnh; ca 11d của P-F39 làm dù chọn cách nào. **Đã chốt 1/1 22:39:** «vẫn mở chương 80 nhé. mở lại chương 12 nếu trước đó mở trong khung phụ hoặc tag khác.»; P-F39 ca 11d đến 11g.
61. «Gom vào Quyển…» khi Quyển đã có Chương: Chương được gom đứng đâu (đối chiếu mục đích 2/1 0:10). Chốt 23/12 (P-B79) là luôn đứng sau Chương cuối của Quyển, khi đó chỉ xét Chương viết sau. Nay viết 8 Chương ngoài Quyển, tạo Quyển 1, viết Chương 9 trong đó rồi gom: Chương 9 thành Chương 1, tám Chương đầu thành 2 đến 9. TL đề xuất giữ thứ tự kể: Chương đứng trước Quyển thì vào đầu Quyển, đứng sau thì vào cuối, xen giữa thì giữ chỗ; chọn sẵn Quyển gần nhất thay vì Quyển cuối danh sách. Chỉ sửa màn. **Đã chốt 2/1 10:07:** theo đề xuất ([P-K51](../phieu/P-K51-gom-vao-quyen-giu-thu-tu-ke.md)).
62. Duyệt Wiki: một lần bấm có được nhận mọi chỗ khớp chắc của **một** hồ sơ trong Chương đang mở không (đối chiếu mục đích 29/12 23:15, nhắc lại 1/1 và 2/1). Nay 17 §6.9 ghi bản đầu không có xác nhận hàng loạt, nên Chương nhắc Ông Sáu 20 lần phải bấm 20 lần. TL đề xuất có: nút «Nhận 20 chỗ», xem được từng câu trước khi ghi, có Hoàn tác; tên trùng hai hồ sơ luôn hỏi riêng; không có nút nhận cho mọi hồ sơ cùng lúc. Nên chốt trước khi P-E48 mở. Chỗ ở đầu câu, như «Mai tính tiếp», không nằm trong nút này mà có nút riêng. **Đã chốt 2/1 10:07:** theo đề xuất (P-E48).
63. Dàn ý lập ở Timeline độc lập có đưa vào Truyện được không, và lúc nào (đối chiếu mục đích 2/1 5:26, MD-401). Nay 30 cảnh ghi trước khi có Truyện phải gõ lại từng cảnh. TL đề xuất có: «Đưa vào Truyện…» chép các cảnh vào «Chưa phân bổ», giữ thứ tự, tóm tắt, loại và Arc, bản gốc ở lại, có Hoàn tác; làm sau beta và trước bản bán đầu. Ở beta, hộp «Timeline mới» chỉ mời tạo Truyện trước (P-G68 hàng 14). **Đã chốt 2/1 10:07:** theo đề xuất ([P-K52](../phieu/P-K52-dua-timeline-doc-lap-vao-truyen.md)).
64. Cảnh đứng ngay trước một đoạn hồi tưởng có phải là việc «thiếu giờ cuối» không (đối chiếu mục đích 2/1 6:17). Đặc tả 09 nói có; đã thử 40 cảnh xen kẽ hai mạch, cảnh nào cũng có giờ đầu, mà ra 20 việc. TL đề xuất không: cuối để trống, dòng nhỏ vẫn ghi «Cảnh sau sớm hơn», việc chỉ còn là cảnh chưa có giờ đầu. Nên chốt trước khi P-G39 có người nhận. **Đã chốt 2/1 10:07:** theo đề xuất (P-G39 Bất biến 4).
65. Mục tiêu viết có tính được cả chữ và phút ở hồ sơ Wiki không (đối chiếu mục đích 2/1 11:17, MD-427). Nay không, nên người dựng thế giới trước khi viết không đặt được mục tiêu nào chạy. TL đề xuất có, làm sau beta: lựa chọn «Tính cả hồ sơ Wiki» khi tạo mục tiêu, mặc định tắt; ở beta hộp nói rõ phần nào không tính (P-U13). **Đã chốt 2/1 17:16:** có, sau beta, mặc định tắt.
66. Chữ gõ ở bản dịch có tính vào mục tiêu viết không (đối chiếu mục đích 2/1 13:12, MD-435). Nay có, cộng chung với chữ bản gốc. TL đề xuất không tính theo mặc định, vì mục tiêu thường để kịp Chương mới; khi tạo mục tiêu có lựa chọn «Tính cả bản dịch», cùng chỗ với câu 65, làm sau beta. **Đã chốt 2/1 17:16:** không tính theo mặc định, có lựa chọn «Tính cả bản dịch», sau beta.
67. Bấm «+ Tạo Truyện» có mở hộp hỏi cách viết và gói thể loại trước không (đối chiếu mục đích 2/1 14:14, MD-436). Nay không: bấm là vào trang Truyện. Bảng A10 có vẽ bước chọn, còn A0 và đặc tả 09 thì tạo ngay. TL đề xuất không mở hộp: Truyện tạo ngay theo mặc định, muốn thêm gói thì vào Bộ công cụ, ở đó ô Gói mở sẵn (P-F62 hàng 8). **Đã chốt 2/1 17:16:** tạo ngay, không hộp. Chủ dự án thêm: trang Truyện mới có danh sách việc nên làm trước khi viết, kèm lối tắt tới các cấu hình của Truyện ([P-K55](../phieu/P-K55-viec-truoc-khi-viet.md)).
68. Có cho nhập bản đã biên tập từ tệp vào đúng các Chương đang có, thành phiên bản mới của từng Chương không, và lúc nào (đối chiếu mục đích 2/1 16:25, MD-445). Nay tệp luôn thành Chương mới, nên 25 Chương biên tập trả về phải dán từng Chương. TL đề xuất có, sau bản beta và trước bản bán đầu, làm chung với «Nhập bản dịch từ tệp» vì cùng bước ghép tệp với Chương; bản đang có giữ nguyên. **Đã chốt 2/1 17:16:** có, sau beta và trước bản bán đầu, chung với «Nhập bản dịch từ tệp».
69. Có cho kiểm tra cả Truyện một lượt không, và lúc nào (đối chiếu mục đích 2/1 19:12). Nay cột Kiểm tra chỉ xem một Chương đang mở, nên viết xong 60 Chương phải mở đủ 60 Chương mới biết Chương nào có câu quá dài hay nhiều chỗ lặp. TL đề xuất có, sau bản beta: một danh sách Chương kèm số chỗ cần xem, bấm thì mở Chương đó với cột Kiểm tra; chỉ chạy khi tác giả bấm, không đưa vào Cần xử lý, không chấm điểm.
