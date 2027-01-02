<!-- Sinh từ bang/B5-Tim-toan-kho.dc.html bằng tools/design_to_text.py; không sửa tay -->

Lilikan · B5 Tìm toàn kho
B5 · Tìm toàn kho · P-T06 · vẽ lại 15/12/2026 theo 17 §6.9, P-C15 và phân tích 14/12 · rà lại chiều 15/12 theo hợp đồng
## Tìm toàn kho · Cơ bản và Nâng cao
Khung trên là trang Tìm kiếm chạy thử. Thử Mức Nâng cao, «＋ Thêm điều kiện», đổi «Kết quả theo» Đoạn, Chương, Quyển, chọn Chương 7 có 14 đoạn khớp, bấm hồ sơ Ông Sáu rồi «Tìm chỗ nhắc tên và bí danh». Đổi chủ đề, trạng thái chỉ mục và tình huống của đích ở bên phải, rồi bấm «Mở ở đoạn này» hoặc «Mở bản chính hiện tại». Mức Chuyên sâu (quan hệ, cảnh, mốc, mệnh đề) ở P-T07; mục 6 ghi ranh giới.
Chủ đề
Chỉ mục
Tình huống đích
(logo)Tìm kiếm — Lilikan
(logo)
## Tìm kiếm
Trở lại vùng viết · Chương 12
Ông Sáutên và 2 bí danh: chú Sáu, ông lái đò
Trong
Điều kiện
✕
Không có mục khớp
＋ Thêm điều kiện
Quan hệ, có mặt trong cảnh, khoảng mốc, Lịch và Mệnh đề thuộc mức Chuyên sâu (P-T07), chờ hợp đồng đọc của M3, M5, M7. Trạng thái Chương, Bản (mọi bản đã lưu) và Thẻ chưa có dữ liệu để lọc đúng nên ẩn ở v0.
Bỏ hết điều kiện
Kết quả theo
Sắp xếp
…
Mỗi trang
Mọi thay đổi đã lưu
1
### Bốn cấp của một truy vấn
17 §6.9
Mọi kết quả nói rõ đủ bốn cấp: tìm gì, trong đâu, khớp thế nào, đếm theo gì. Dòng bốn cấp nằm trên danh sách, đổi theo từng thao tác; không cấp nào ngầm định.
Tìm«ông Sáu» theo chữPhạm viMùa gió chướng · bản chính hiện tạiKhớpCó dấu, cả cụmKết quảĐoạn khớp, gom theo Chương · Hồ sơ Wiki theo ID

| Cấp | B5 vẽ | Nguồn |
|---|---|---|
| Phạm vi tìm | Dropdown «Trong»: Truyện đang mở (mặc định), Quyển, Chương, Thư viện (bản thảo độc lập), Toàn kho. Điều kiện Nâng cao thu hẹp thêm. | search_query.scope; Toàn kho Cần chốt |
| Cấp dữ kiện | Bản thảo (chữ trong chỉ mục) và Hồ sơ Wiki (tên, bí danh). Quan hệ, cảnh, mốc, mệnh đề không có ở mức này. | N5; wiki.v1.find_by_name |
| Cấp khớp | Có dấu hoặc không dấu theo truy vấn, đổi một chạm. «Tìm chỗ nhắc tên và bí danh» là khớp chữ, ghi rõ «chưa xác nhận». | 09 (câu đã sửa 14/12); bo_dau.py v1 |
| Cấp kết quả | Đơn vị đếm là đoạn khớp. Hiện theo Đoạn, Chương hoặc Quyển; số lần trong một đoạn chỉ hiện ở xem nhanh. | 17 §6.9: đếm duy nhất theo ID, có mẫu số |

2
### Cơ bản và Nâng cao
Hai mức của vòng này
Nút đoạn «Mức» ở đầu trang như A16, A18. Cơ bản: ô tìm, «Trong», cách khớp, kết quả gom theo Chương. Nâng cao thêm thanh điều kiện, cấp kết quả, sắp xếp, dải mật độ, cỡ trang. Mức Chuyên sâu để P-T07.

| Phần | Mức | Gồm |
|---|---|---|
| Ô tìm, «Trong», cách khớp, chỉ mục | Cơ bản | Gõ có dấu thì khớp có dấu; không dấu thì khớp mọi dấu. Đường đổi cách khớp ngay cạnh nhãn. |
| Kết quả | Cơ bản | Hồ sơ Wiki (nếu có) rồi Bản thảo gom theo Chương, thứ tự trong Truyện, 25 mục mỗi trang. |
| «＋ Thêm điều kiện» | Nâng cao | Mỗi điều kiện là một chip: bấm để sửa, ✕ để bỏ. Đã thêm thì mục trong menu ghi «Đã thêm». |
| Kết quả theo | Nâng cao | Đoạn, Chương, Quyển (nút đoạn ba mục). |
| Sắp xếp | Nâng cao | Thứ tự trong Truyện, Độ khớp, Nhiều đoạn nhất; mục không hợp với cấp kết quả thì ẩn. |
| Dải mật độ, cỡ trang | Nâng cao | Mỗi vạch một Chương, cao theo số đoạn; bấm vạch tới Chương đó. 25, 50, 100 mục mỗi trang; cỡ trang là lựa chọn của giao diện, không phải tham số lõi. |
| Quan hệ, có mặt, mốc, Lịch, mệnh đề, ai biết | Chuyên sâu · P-T07 | Không vẽ. Menu «Thêm điều kiện» ghi một dòng chỉ chỗ. |

#### Danh sách «＋ Thêm điều kiện»

| Điều kiện | Kiểu | Cơ chế, chủ | Ghi chú |
|---|---|---|---|
| Truyện | Ô chọn nhiều | Chỉ mục N5 | Chỉ khi Trong = Toàn kho. Gồm Wiki Dùng chung và bản thảo độc lập. |
| Nguồn | Ô chọn nhiều | N5; M2 | Bản thảo, Hồ sơ Wiki. |
| Loại bản thảo | Ô chọn nhiều | N5 | Chương, Nháp. Nháp đếm riêng, không vào mẫu số Chương. |
| Trạng thái Chương | Ô chọn nhiều | M1 (Doc) | Ẩn khỏi menu ở v0 (15/12): chưa có dữ liệu để lọc đúng. Mẫu số vẫn không gồm Chương Lưu trữ. Cần chốt |
| Bản | Nút đoạn | N5 | Ẩn khỏi menu ở v0 (15/12): chỉ mục chỉ có bản chính, tìm luôn trên bản chính hiện tại. Cần chốt |
| Nhãn hồ sơ | Ô chọn nhiều, có ô lọc | M2 qua wiki.v1 | Đọc từ danh mục loại Wiki của kho, có nhãn tự tạo (mẫu: Công pháp). Chỉ lọc Hồ sơ Wiki. |
| Thẻ | Ô chọn nhiều | M2 | Ẩn khỏi menu ở v0 (15/12): wiki.v1 chưa trả thẻ. Cần chốt |

Đổi Mức không xóa điều kiện. Về Cơ bản thì điều kiện vẫn giữ, không áp, và băng trên kết quả báo «Đang có N điều kiện Nâng cao» kèm nút «Về Nâng cao». Điều kiện không có nguồn dữ liệu thì không hiện; không có mục nào «sắp có».
3
### Kết quả và số đếm
Đoạn khớp, có mẫu số
Một Chương nhắc ông Sáu 20 lần không làm danh sách dài 20 dòng, và 200 Chương có ông Sáu vẫn đọc được. Đơn vị đếm thống nhất là đoạn khớp; số chỗ khớp trong một đoạn chỉ hiện ở xem nhanh.
##### Dòng đếm
«Bản thảo: 348 đoạn trong 96 Chương và 1 nháp (trên 119 Chương của phạm vi) · Hồ sơ Wiki: 3». Mẫu số là số Chương chưa Lưu trữ trong phạm vi. Khi chỉ lọc Nháp, dòng đếm không ghi «trên X Chương» (P-C18). Toàn kho ghi thêm số Truyện có khớp. Thiếu dữ liệu ghi «không áp», không ghi 0.
##### Hồ sơ Wiki theo ID
Ông Sáu ở Wiki Dùng chung dùng trong 2 Truyện vẫn là một dòng. Ở Toàn kho, Lão Sáu (Đồ ma lệnh) khớp bí danh «ông Sáu» nên hiện riêng, ghi «khớp bí danh». Hai ID khác nhau không gộp.
##### Kết quả theo Chương
Mỗi Chương một dòng ghi «N đoạn» và đoạn trích đầu. Chọn dòng thì 5 đoạn đầu hiện dưới, kèm «Hiện thêm 10 đoạn · còn N». Gom theo Quyển khi sắp theo thứ tự; Quyển thu gọn được.
##### Kết quả theo Đoạn và Quyển
Đoạn: danh sách phẳng, phân trang theo đoạn. Quyển: mỗi Quyển một dòng «N đoạn · m / x Chương có khớp»; chọn thì hiện các Chương, bấm một Chương thì chuyển sang theo Chương ở đúng Chương đó.
##### Xem nhanh
‹ Đoạn k / N › đi qua các đoạn khớp trong Chương (← →); ↑ ↓ sang kết quả khác. Đoạn đang xem có nền; nhiều chỗ khớp trong đoạn thì ghi «2 chỗ khớp trong đoạn này».
##### Hai nút mở
«Mở ở đoạn này» (chính) mở đúng mốc trong kết quả, theo P-C15. «Mở bản chính hiện tại» (đường dẫn) mở bản đang có, chế độ tip. Hồ sơ Wiki: «Mở hồ sơ» và «Tìm chỗ nhắc tên và bí danh».
Mở ở đoạn này
Mở bản chính hiện tại
Bí mật được lọc trước khi đếm (17 §6.9). Hồ sơ Wiki chỉ áp ở phạm vi Truyện và Toàn kho; ở Quyển, Chương và Thư viện dòng đếm ghi «Hồ sơ Wiki: không áp ở phạm vi Quyển» (hoặc Chương, Thư viện).
4
### Trạng thái
Chỉ mục, rỗng, cách khớp, đích khi mở
Đổi «Chỉ mục» và «Tình huống đích» ở đầu bảng để xem từng trạng thái trên khung.

| Chỉ mục | Khung hiện | Nguồn |
|---|---|---|
| Đã cập nhật | Chip «Chỉ mục đã cập nhật · 20:31» | search_meta.built_utc_ms Cần chốt |
| Đang cập nhật | Băng: kết quả có thể chưa có thay đổi vừa lưu, tự làm mới khi xong | updating = true |
| Dựng lại sau phục hồi | Thay kết quả bằng khung chờ, có thanh chạy | việc nền search_index_rebuild |
| Chưa có chỉ mục | Khung rỗng, nút «Dựng chỉ mục» | generation rỗng |

#### Đích khi mở (P-C15)

| Tình huống | «Mở ở đoạn này» (mốc trong kết quả) | «Mở bản chính hiện tại» (tip) |
|---|---|---|
| Bình thường | khop: mở thẳng, con trỏ ở đoạn khớp | khop |
| Bản chính đã đổi | khop, ghi «Đang mở mốc cũ», chỉ đọc; nút «Mở bản chính hiện tại» | da_doi: mở chỗ gần nhất còn chữ khớp |
| Chương đã xóa (xóa mềm) | bi_xoa | bi_xoa |
| Mốc cũ đã dọn | ban_cu_da_don; nút «Mở bản chính hiện tại» | da_doi |
| Doc đã dời, mốc cũ đứt | lỗi notfound.object: «Không mở được mốc của đoạn này» | da_doi |

Chỉ chế độ tip trả da_doi. Chữ cho tác giả không hiện mã; mã chỉ ở bảng này.
#### Rỗng và cách khớp
##### Không có kết quả
Ghi đủ truy vấn, phạm vi và số điều kiện. Nút theo việc còn làm được: «Tìm Toàn kho», «Bỏ hết điều kiện», «Tìm không dấu».
Tìm Toàn kho
Bỏ hết điều kiện
##### Chưa gõ
Nút ✕ trong ô tìm xóa truy vấn. Khung hướng dẫn cách khớp và nói tên hồ sơ Wiki hiện ở đầu kết quả.
##### Cách khớp
Nhãn «Khớp có dấu · vì truy vấn có dấu» và đường «Tìm không dấu «ong Sau»». Không dấu thì «ông sau» cũng khớp; đoạn đó ghi «không dấu» ở xem nhanh.
##### Tên và bí danh
Từ hồ sơ Ông Sáu: ô tìm thành thẻ «Ông Sáu · tên và 2 bí danh». Nhãn «Khớp chữ tên và bí danh · chưa xác nhận»; đoạn khớp bí danh ghi «bí danh». Không phải neo đã xác nhận.
5
### Đối chiếu dữ liệu
Cần chốt trước khi dựng
Mỗi dòng: thứ khung hiện, dữ liệu đã có, việc còn thiếu.

| Khung hiện | Dữ liệu hiện có | Trạng thái | Đề xuất |
|---|---|---|---|
| Giờ cập nhật chỉ mục | updating; không có giờ | Cần chốt | Thêm search_meta.built_utc_ms (phiếu P-T06 trên main). |
| «N đoạn trong M Chương (trên X)» | Lệnh trả từng đoạn khớp | Cần chốt | Trả thêm tổng số đoạn khớp, số Chương có khớp và số Chương của phạm vi trong cùng lần gọi (TL đặt tên trường); không thì số đếm sai khi vượt giới hạn trả về. Rủi ro tim_p95 200 ms → P-C15 hoặc P-B27. |
| Lọc Loại bản thảo (Chương, Nháp) và Truyện | search_query chỉ nhận truy vấn, phạm vi, giới hạn | Cần chốt | Lọc ở lõi, trước khi cắt giới hạn, để số đếm đúng. Chưa kịp thì ẩn hai điều kiện này; Nguồn (Bản thảo, Hồ sơ Wiki) vẫn giữ vì hai lệnh riêng. |
| Thư viện · Bản thảo độc lập | search_query.scope nhận ngữ cảnh Thư viện | Đủ | Thêm vào «Trong» để tìm riêng bản thảo ngoài Truyện. |
| Toàn kho | Mỗi lần tìm một ngữ cảnh | Đã chốt 2/1: làm trước beta, tên trên màn là «Mọi Truyện» ([P-U11](../../phieu/P-U11-tim-trong-moi-truyen.md)) | Gộp nhiều ngữ cảnh và xếp chung. Đề xuất TL 15/12: chưa làm ở đợt này vì bí mật và quyền đọc tính theo từng ngữ cảnh; giữ ở mục cuối, ghi «Cần chốt». |
| «Đoạn 12» | segment_key | Cần chốt | Số thứ tự đoạn trong Doc, tính từ vị trí khối. |
| Vùng tô trong đoạn | match_utf16: vùng tô sáng đầu tiên, gộp khi chồng nhau (#209) | Đủ | Tô đúng một vùng mỗi đoạn. |
| «2 chỗ khớp trong đoạn này» | Chưa có số lần khớp | Cần chốt | Hẹp nhất: bỏ dòng này ở v0. Giữ thì lõi phải trả thêm độ lệch UTF-16 của từng chỗ khớp. |
| Hồ sơ Wiki theo tên, bí danh | wiki.v1.find_by_name | Đủ | Chỉ khớp tên và bí danh đã xác nhận; một hồ sơ có thể trả nhiều dòng nên giao diện gộp theo ID; tối đa 20 mục mặc định. Dòng ghi lý do khớp (tên, bí danh). |
| Nhãn hồ sơ | wiki_type_catalog | Đủ | Danh sách động; nhãn tự tạo hiện cùng. |
| Thẻ hồ sơ | Chưa có trong wiki.v1 | Cần chốt | Đã ẩn điều kiện Thẻ ở v0 và bỏ dòng Thẻ khỏi xem nhanh; thêm thẻ vào profiles_list khi M2 mở hợp đồng. |
| Trạng thái Chương | Thuộc Doc (M1) | Cần chốt | Đã ẩn điều kiện ở v0. Muốn bật lại: chỉ mục mang trạng thái Chương; lọc sau khi tìm làm số đếm sai khi vượt giới hạn. |
| Mọi bản đã lưu | Chỉ mục chỉ có bản chính | Cần chốt | Đã ẩn điều kiện Bản ở v0. Muốn bật lại cần chỉ mục bản đã lưu. |
| Đích khi mở | resolve_search_target (P-C15) | Đủ | Bốn trạng thái target_status và lỗi notfound.object. |

6
### Ranh giới với P-T07
Hai ví dụ
Câu hỏi về quan hệ, có mặt, mốc không phải tìm chữ. B5 chỉ chỉ chỗ; P-T07 vẽ khi M3, M5, M7 có hợp đồng đọc.
##### «Các cặp nhân vật yêu nhau»
Quan hệ «yêu» thuộc họ 7 (Thái độ và tình cảm), là nửa cạnh: A yêu B không kéo theo B yêu A. Kết quả là «Cặp quan hệ» với ba lựa chọn: hai chiều, một chiều, chưa ghi phía kia. «Vợ chồng» thuộc họ 5, đối xứng, là câu hỏi khác. Bí mật lọc trước khi đếm. Cần hợp đồng đọc M3.
##### «Các nhân vật trong một tổ chức»
Quan hệ «thành viên của» thuộc họ 6 (Nhân vật → Tổ chức). Hai lối vào: mục động Thành viên trong hồ sơ tổ chức (không phụ thuộc công tắc Tìm kiếm toàn kho) và trang Tìm kiếm. Lựa chọn: hiện tại, từng thuộc, tại Chương N; gồm tổ chức con. Đếm duy nhất: 8 + 5 − 3 = 10. Gián điệp chưa lộ không được đếm.

| Phần | Mức | Chờ |
|---|---|---|
| TK-05 lọc theo quan hệ (không theo mốc) | Nâng cao theo N5, nhưng ẩn trong v0 | Hợp đồng đọc M3 |
| «tại Chương N», «từng thuộc», có mặt trong cảnh | Chuyên sâu · P-T07 | M3, M5; timeline.v1.presence đã có |
| TK-06, TK-07, Mệnh đề, ai biết, tiết lộ | Chuyên sâu · P-T07 | M3, M7; P-T07 trạng thái cho |

Hôm nay: gõ «ông Sáu» → chọn hồ sơ → «Tìm chỗ nhắc tên và bí danh» (khớp chữ, chưa xác nhận).
Khi M3 có hợp đồng: hồ sơ tổ chức có mục Thành viên; trang Tìm kiếm thêm nhóm điều kiện Quan hệ.
P-T07: câu hỏi theo mốc, cặp quan hệ, mệnh đề.
7
### Chỗ chỉnh so với bản 14/12
Kèm lý do
Theo 17 §6.9, P-C15, phân tích tìm kiếm 14/12 §7 và bốn lỗi ghi trong P-T06.

| Bản 14/12 | Bản 15/12 | Lý do |
|---|---|---|
| Đếm «lần» | Đếm đoạn khớp, có mẫu số | 17 §6.9: đếm duy nhất, ghi mẫu số; số lần trong đoạn để ở xem nhanh. |
| Mặc định Toàn kho ở đầu | Mặc định Truyện đang mở; Toàn kho ở cuối, ghi «Cần chốt» | Gộp nhiều ngữ cảnh chưa có hợp đồng. |
| Tìm theo «Mục Wiki» bằng nút đoạn | Hồ sơ Wiki tự hiện theo tên, bí danh; «Tìm chỗ nhắc tên và bí danh» từ hồ sơ | TK-02 dùng wiki.v1.find_by_name; khớp chữ phải ghi «chưa xác nhận». |
| Khung bộ lọc Nâng cao mở sẵn | «＋ Thêm điều kiện», mỗi điều kiện một chip | Ít chỗ hơn; điều kiện không có nguồn thì không hiện. |
| Khoảng mốc trên trục sai | Bỏ khỏi B5 | Lỗi 1 của P-T06; mốc là Chuyên sâu. |
| «Loại mục» trộn nhãn M2 với M3, M7 | Nhãn hồ sơ đọc từ danh mục loại Wiki | Lỗi 2 của P-T06. |
| Mục Timeline sai chủ | Bỏ; ẩn khi chưa có hợp đồng | Lỗi 3 của P-T06. |
| «Có mặt cùng» | Bỏ, chuyển P-T07 | Lỗi 4 của P-T06; có mặt khác nhắc tên. |
| Một nút «Mở ở đoạn này» | Thêm «Mở bản chính hiện tại»; bảng 5 tình huống | P-C15: mặc định mở mốc trong kết quả, tip khi yêu cầu. |
| «Gom theo» Quyển, Truyện, không gom | «Kết quả theo» Đoạn, Chương, Quyển | Cấp kết quả là một trong bốn cấp của truy vấn. |
| (15/12 sáng) Bản thảo độc lập chỉ tìm qua Toàn kho | Thêm «Trong» Thư viện · Bản thảo độc lập | Lõi đã có phạm vi Thư viện. |
| (15/12 sáng) «Thêm điều kiện» có Trạng thái Chương, Bản, Thẻ | Ẩn ba điều kiện ở v0, ghi rõ trong menu | Chưa có dữ liệu để lọc đúng; lọc sau khi cắt giới hạn làm số đếm sai (17 §6.9). |
| (15/12 sáng) «Hệ thống hoặc quy tắc» chép tay | «Hệ thống, quy tắc» theo danh mục loại Wiki | Nhãn đọc từ wiki_type_catalog, không chép chữ cứng. |
| (15/12 sáng) Vùng tô «Cần chốt», có dòng «2 chỗ khớp» | Vùng tô «Đủ» (match_utf16); dòng «2 chỗ khớp» thành Cần chốt riêng | Hợp đồng đã trả vùng tô đầu tiên; số lần khớp thì chưa. |

