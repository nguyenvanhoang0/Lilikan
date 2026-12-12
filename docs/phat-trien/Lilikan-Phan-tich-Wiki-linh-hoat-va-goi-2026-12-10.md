# Lilikan · Phân tích Wiki linh hoạt, trường dữ liệu và gói thư viện

- **Tạo lúc** 2026-12-10 09:50 (UTC+07:00)
- **Ảnh hưởng đến** Đã chốt 12/12 theo thảo luận P-T04 (xem khối dưới); phần còn lại vẫn là đề xuất. Khi được duyệt: [Đặc tả 30/11](Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md) §1.2 (mục Wiki, trường) và §4 (họ quan hệ); [DDL](sqlite/README.md) (migration mới của M2, M3, M7); `sqlite/danh_muc_ma.toml` (mã trường, họ quan hệ); `hop-dong/` (hợp đồng đọc Wiki); canvas A9, A15, A18; [09](../hien-hanh/README.md) (phụ thuộc mô-đun).
- **Bản sửa của** Không có.

Ghi lại cuộc trao đổi ngày 10/12 giữa chủ dự án và Claude. Mục 2 là hướng chủ dự án nêu. Từ mục 3 trở đi là **đề xuất của Claude, chưa chốt**. Đối chiếu trên `main` tại `1bf97c5`.

## Đã chốt 12/12 (P-T04)

Thảo luận bốn tài khoản (G2 dữ liệu, G3 gói, G4 tìm kiếm, G5 phạm vi) ở issue #162, hai vòng, TL duyệt, chủ dự án đồng ý ngày 12/12. Quyết định đã vào đặc tả 30/11 §6 (dòng 12/12), §1.2, §4.2 và 17 §7.2.

| Mục §7 | Kết quả |
|---|---|
| 1. Ba cách nối | Nhận; đặc điểm gắn nền ở M2, theo Chương ở M7 |
| 2. Trường | Định nghĩa lưu riêng trong cơ sở dữ liệu (bảng mới của M2, phiếu P-M02); mã bất biến, đổi tên được, ẩn thay xóa |
| 3. Họ «Khác» | Họ 17 chỉ hiển thị và tra cứu; DDL kiểm `family_no ≥ 1`, danh mục họ ở `danh_muc_ma.toml` (P-M03) |
| 4. Trang giải thích, tùy chọn, bảng tra, hồ sơ con | ID tùy chọn chốt cùng Wiki đầu; trang giải thích đợt 3 sau M02; bảng tra, dự kiến, hồ sơ con theo mẫu để sau |
| 5. Tám hay 18 mục | Lưu 18 mục theo nhãn; tám nhóm A9 chỉ để gom khi đọc; mục con riêng ở `wiki_sections`. Còn một việc: tài khoản Claude đối chiếu canvas A9, A15 (bản sao A15 ghi 8 ở dòng «Thứ tự mục») |
| Đích `ref` | Khóa ngoại có kiểu tới `objects`; gộp chuyển đích; xóa vĩnh viễn để `purged_stub` theo KT-03 (P-M12) |
| Gói | ID mục cố định, nguồn phát hành, phiên bản; lượt đầu chỉ nhận gói dự án phát hành |

Sửa so với bản đề xuất: §4 dưới đây nói mục tự tạo «chưa có chỗ lưu»; thực tế `wiki_section_catalog` đã chứa mục tự tạo theo phạm vi, phần thiếu là mục con riêng của hồ sơ. `wiki_attributes` là bảng **giá trị**, từ điển trường hiện nằm trong mã.

## 1. Hiện trạng

- Phần nền (Truyện, Quyển, Chương, Doc, phiên bản) có bảng và lệnh ghi trong lõi.
- Wiki và các mô-đun khác có DDL và đặc tả, `crates/lilikan-core/src/modules/` còn là khung rỗng. Giao diện chưa có màn Wiki.
- `sqlite/kiem_tra.py`: 1878 mục đạt, 0 lỗi. Kết quả này không chứng minh thiết kế đủ cho các nhu cầu dưới đây.
- Dữ liệu giả: phần nền nên sinh qua lệnh của lõi; mô-đun hiện chỉ chèn được bằng SQL. Bộ mẫu `sqlite/du_lieu_mau/workspace.sql` mới phủ 78/169 bảng của `workspace.sqlite3`.
- Wiki cơ bản (hồ sơ, loại, bí danh, mục, thẻ) đủ để tạo dữ liệu thử. Chưa có từ điển mã trường (`attribute_code`).

## 2. Hướng chủ dự án nêu

- Gắn mục Wiki dùng lại được (cảm xúc, vũ khí, tính cách, quan hệ, nhân vật khác, trạng thái) vào hồ sơ thay vì viết lại. Ví dụ «Benny» «thù hận» «Oder», mỗi phần là một trang Wiki.
- Có gói thư viện Wiki sẵn, người dùng chọn gói để nạp: bộ phận và cơ quan cơ thể, tính cách và ma trận tính cách, thuật ngữ ngành và nghề.
- Mục trong gói chỉ để tham chiếu; trạng thái thuộc hồ sơ sử dụng, neo theo Chương; trạng thái cũng có thể là mục Wiki.
- Có tùy chọn trên mục (vd. cấp bỏng) và dự kiến (vd. thời gian hồi phục theo thể trạng); mọi thứ đều tùy chọn.
- Gói mẫu có thể kèm số dự kiến từ tài liệu thật; phần này chỉ dành cho tác giả quan tâm.

## 3. Mô hình đề xuất

### 3.1. Ba cách nối

| Cách | Dùng cho | Chỗ lưu hiện có |
|---|---|---|
| Quan hệ | Hai hồ sơ liên quan: thuộc, sở hữu, sư đồ, thù hận, phụ thuộc | `rel_types`, `rel_relations`, `rel_spans` (M3) |
| Mang theo thời gian | Trạng thái, tính cách, cảm xúc | `moc_fact_states`, giá trị kiểu `ref` (M7, cần M2 và M4) |
| Trường thông tin | Giá trị đơn hoặc tính ra: giới tính, tuổi | `wiki_attributes` (M2) |

- Mục tham chiếu nói «nó là gì», hồ sơ sử dụng nói «chuyện gì xảy ra với tôi, từ lúc nào». Neo gồm hồ sơ dùng, `context_id` (nhánh) và khoảng Chương, cảnh hoặc đoạn.
- 16 họ quan hệ không có họ cho «hồ sơ mang một đặc điểm»; vì vậy tính cách, cảm xúc đi theo cách «mang», không ép vào Quan hệ.
- Liên kết `ref` nằm trong JSON, cơ sở dữ liệu không giữ. Cần cách giữ liên kết trước khi người dùng có dữ liệu.

### 3.2. Phần đi kèm

- **Trang giải thích** (tùy chọn) cho loại quan hệ, hệ và bậc, lễ hội, mục tự tạo. Loại quan hệ vẫn giữ luật riêng. Một bảng liên kết do Wiki quản lý, gắn được cả mục con (một bậc trong hệ). `rel_skill_nodes.profile_id` đã làm đúng kiểu này cho kỹ năng.
- **Tùy chọn trên trang**: danh sách hoặc dải số, mỗi lựa chọn có ID riêng. Cấp bậc dùng `rel_ranks`. Không mượn hệ bậc cho thương tích vì `rel_rank_holdings` chỉ có mốc bắt đầu.
- **Bảng tra** tối đa hai chiều, kết quả là chữ hoặc khoảng số, chưa làm công thức. Dự kiến chỉ gợi ý, tác giả ghi đè được, app không tự kết thúc trạng thái. Nhắc quá hạn cần Lịch.
- **Vị trí** trên dòng gắn («Bỏng, ở: Cánh tay trái»). Chỉ tạo **hồ sơ con theo mẫu** khi bộ phận có chuyện riêng; ẩn khỏi danh sách chính; nối bằng «là phần của» (họ 11). Mục mẫu dùng chung không mang trạng thái.
- **Quan hệ tự đặt**: thêm họ «Khác», chỉ hiển thị và tra cứu, không suy luận.

### 3.3. Tuổi, giới tính, sự kiện thường niên

- Sự kiện lặp đã có `cal_recurring`.
- Giới tính là trường có tùy chọn, đổi theo Chương được.
- Tuổi tính từ ngày sinh theo cách đếm (tròn, mụ…), bộ lịch và góc nhìn (thân xác, đã trải, giấy tờ, người khác tưởng). Chưa thấy chỗ chọn cách đếm. Chưa có ngày sinh thì cho gõ thẳng.
- Lớp «ai nghĩ thế nào» dùng cơ chế «Ai biết, ai tin sai», không làm riêng từng trường.

## 4. Mục và trường: cứng hay linh hoạt

Đọc từ canvas A9, A15, đặc tả 30/11 và DDL; chưa có mã nên là suy ra từ thiết kế. Đổi tên mục có sẵn hiện chỉ đổi chữ, mã mục giữ nguyên. Hai bảng canvas trên chưa vẽ thao tác đổi tên.

| Nhóm | Mục |
|---|---|
| Gắn chức năng | Tổng quan, Quan hệ, Ai biết gì, Hành trình và dấu vết, Nguồn và ghi chú, Thang bậc, Vị trí và địa lý |
| Lẫn cả hai | Tình trạng, Chỉ số và năng lực, Chủ sở hữu, Dân cư và cai quản, Cơ cấu và chức vụ |
| Gần như chỉ là chữ | Tính cách và động cơ, Tập tính và môi trường, Đặc tính và công dụng, Mục tiêu và quy tắc, Định nghĩa và cách dùng, Quy tắc và giới hạn |

Đề xuất:

- Gắn chức năng vào **kiểu trường**, không vào tên mục. Mục chỉ là khung chứa, đổi tên, gộp, tạo mới tùy ý.
- **Trường nhìn như Wiki, lưu riêng**: bảng định nghĩa trường (mã, tên, kiểu giá trị, tùy chọn, chức năng, đổi theo mốc), trang giải thích gắn tùy chọn. Gói mang theo được định nghĩa trường. Trường gắn chức năng đổi tên được, không đổi kiểu, không xóa. Danh sách Wiki chính không liệt kê trường.
- Bảng định nghĩa này chính là từ điển cho `attribute_code`.

Hai chỗ lệch: A9 ghi tám mục lớn, A15 và đặc tả dùng 18 mục theo nhãn (đã chốt 12/12: lưu 18, tám nhóm chỉ để gom khi đọc). Mục tự tạo theo phạm vi đã có ở `wiki_section_catalog` (`builtin = 0`); mục con riêng của hồ sơ (tên, mục cha, cờ ẩn) chưa có chỗ lưu, P-M02 thêm vào `wiki_sections`.

## 5. Gói thư viện Wiki

Chưa thấy thiết kế gói Wiki trong repo.

- Nhãn (loại hồ sơ) nói nó là gì; gói nói nó từ đâu. Một gói chứa nhiều nhãn.
- Nạp vào Thư viện, Truyện tham chiếu (`scope_shared_refs`); sửa trong Truyện thì tạo bản riêng.
- ID cố định và số phiên bản gói, cập nhật không nhân đôi, không đè phần đã sửa. Chọn được từng nhóm; mục chưa dùng thì ẩn.
- Gói chuyên sâu không nạp sẵn; bảng tra và dự kiến là tính năng Nâng cao, tắt thì ẩn, giữ dữ liệu.
- Nội dung tự viết hoặc dùng nguồn cho phép phân phối lại, ghi nguồn. `wiki_citations` chưa gắn được tới từng ô bảng tra.
- Tính cách dựng trên Big Five hoặc bộ tự viết; MBTI là nhãn hiệu đã đăng ký.
- Chất độc, thuốc, vũ khí thật chỉ mô tả ở mức kể chuyện, không có liều lượng hay cách chế.
- Thử đầu tiên: một gói thuật ngữ nhỏ. Tiếp theo: thương tích, di chuyển (đã có `rel_route_costs`), tu luyện.

Số tham khảo cho gói thương tích (cần người kiểm trước khi đưa vào gói; y khoa phân theo độ sâu, các nguồn không hoàn toàn thống nhất; chưa tìm được số theo «thể trạng»):

| Độ sâu bỏng | Thời gian lành | Nguồn |
|---|---|---|
| Nông | 5–10 ngày | [StatPearls](https://www.ncbi.nlm.nih.gov/books/NBK539773/) |
| Một phần, nông | trong khoảng 3 tuần | [AAPM&R](https://now.aapmr.org/wp-content/uploads/2017/03/Pediatric-Burns-Table-1.pdf) |
| Một phần, sâu | 3–8 tuần | [AAPM&R](https://now.aapmr.org/wp-content/uploads/2017/03/Pediatric-Burns-Table-1.pdf) |
| Toàn bộ lớp da | trên 8 tuần, cần ghép da | [AAPM&R](https://now.aapmr.org/wp-content/uploads/2017/03/Pediatric-Burns-Table-1.pdf) |

## 6. Mức ảnh hưởng và thứ tự

Nền và phiếu đợt 2 gần như không bị ảnh hưởng. DDL chủ yếu thêm bằng migration mới. Đặc tả, canvas và công làm Wiki bị ảnh hưởng vừa đến lớn.

- Trạng thái theo thời gian thuộc M7 (cần M2, M4). Muốn gắn đặc điểm ở Wiki cơ bản thì phần gắn không thời gian phải thuộc M2, để mô-đun vẫn chạy độc lập.
- `rel_types.family_no` có `CHECK ... BETWEEN 1 AND 16`: họ «Khác» cần migration dựng lại bảng.
- Giao diện dễ phình nếu hiện cùng lúc tùy chọn, bảng tra, hồ sơ con, gói.

| Chốt cùng Wiki đầu tiên (khó sửa về sau) | Để sau |
|---|---|
| Từ điển trường, chức năng theo kiểu trường | Bảng tra, dự kiến |
| Trường trỏ hồ sơ khác, được giữ liên kết | Hồ sơ con theo mẫu |
| ID cố định cho tùy chọn và mục gói | Gói chuyên sâu |
| Chỗ lưu mục tự tạo | Trang giải thích |

Thứ tự: chốt từ điển trường và ba cách nối → sửa đặc tả, canvas → migration → định dạng gói và gói thử → mã Wiki cơ bản. Wiki thuộc đợt 3, đợt 2 chưa cần đổi việc.

## 7. Việc chờ chủ dự án chốt

1. Ba cách nối ở §3.1, và đặc điểm có dùng được ở Wiki cơ bản không.
2. Chức năng gắn theo kiểu trường; định nghĩa trường lưu riêng, hiển thị như trang Wiki.
3. Họ quan hệ «Khác».
4. Trang giải thích, tùy chọn, bảng tra, hồ sơ con: có nhận không, vào đợt nào.
5. Tám mục lớn (A9) hay 18 mục theo nhãn (A15).
