# P-T04 · Thảo luận: dữ liệu Wiki linh hoạt (trường, ba cách nối, gói thư viện)

- **Làn** TL · **Bước** Đợt 3 (chuẩn bị) · **Cỡ** M · **Hạng** TL · **Trạng thái** xong · **Nhận** G2, G3, G4, G5
- **Cần có trước** —; **Mở khóa** P-M02 (phiếu khung Wiki), migration của M2, M3, M7, định dạng gói Wiki và mọi phiếu Wiki đợt 3

## Mục lục đọc

**6 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-T04`; không mở cả tệp. Đọc đủ 6/6 mục trước khi viết bài, ghi "Đã đọc 6/6" ở đầu bài vòng 1.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Phan-tich-Wiki-linh-hoat-va-goi-2026-12-10.md` | toàn tệp | 1–133 | 2.032 |
| 2 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 1.2. Mục Wiki | 40–70 | 591 |
| 3 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.2. Ba tầng và 16 họ | 203–229 | 662 |
| 4 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.5. Hệ cấp bậc và cây kỹ năng | 272–279 | 181 |
| 5 | `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md` | 4.8. Lược đồ dữ liệu | 306–325 | 211 |
| 6 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 542–587 | 609 |

Ngoài bảng, đọc theo góc nhìn của mình (không bắt buộc cả bốn): `docs/phat-trien/sqlite/README.md` và các tệp DDL `wiki_*`, `rel_*`, `moc_*` ở thư mục mô-đun; `docs/phat-trien/hop-dong/` (hợp đồng đọc Wiki); `docs/thiet-ke/` (bản sao canvas A9, A15, A18; có thể cũ, canvas gốc mới là chuẩn và tài khoản GPT không mở được).

## Mục tiêu

Chủ dự án muốn mục Wiki và trường thông tin **dùng lại được và linh hoạt** (gắn «thù hận», «bỏng», «tính cách» vào hồ sơ thay vì viết lại), có **gói thư viện Wiki** nạp sẵn, mà vẫn giữ nền ổn định. Bản phân tích 10/12 của Claude là **đề xuất chưa chốt**. Phiếu này đưa đề xuất ấy qua bốn góc nhìn độc lập để tìm chỗ sai, chỗ khó sửa về sau và chỗ đang làm quá, rồi TL tổng hợp thành bản đề xuất chốt cho chủ dự án. Kiểm bằng: sau vòng 2, mỗi câu hỏi Q1 đến Q8 có hoặc một phương án được cả bốn người chấp nhận kèm ví dụ số, hoặc đúng hai phương án đối lập kèm hệ quả của từng bên để chủ dự án chọn.

Đầu ra **không phải mã và không phải đặc tả**: là một bình luận duyệt của TL và, sau khi chủ dự án chốt, một PR TL sửa tài liệu.

## Nơi thảo luận và cách làm

Chỗ thảo luận là **issue #162** (không phải PR, để PR của phiếu gộp được). Mỗi bài là một bình luận, tiêu đề đúng mẫu để TL tìm được.

1. **Vòng 1 · độc lập.** Mỗi người đọc mục lục đọc rồi đăng **một** bình luận `## P-T04 · <G?> · vòng 1 · <góc nhìn>`. **Không đọc bình luận của người khác trước khi đăng**, để bốn bài không neo vào nhau. Đề xuất hạn: trong 12/12.
2. **Vòng 2 · phản biện chéo.** Đọc ba bài còn lại, đăng `## P-T04 · <G?> · vòng 2`. Đề xuất hạn: trong 13/12. Hạn do chủ dự án đặt, đổi được.
3. **TL duyệt.** Đăng `## Duyệt TL · P-T04`: mỗi câu Q1 đến Q8 một dòng (đồng thuận, bất đồng, đề xuất), danh sách phiếu đã viết bị ảnh hưởng, việc chờ chủ dự án. TL được hỏi lại một vòng ngắn nếu bài thiếu căn cứ.
4. **Chủ dự án chốt.** TL ghi quyết định vào tài liệu bằng PR TL riêng (sửa đặc tả 30/11, bản phân tích, danh mục mã, viết phiếu khung M02 và các phiếu sau).

## Góc nhìn mỗi tài khoản

Mỗi người **trả lời cả tám câu** (mỗi câu một đến hai dòng: chọn gì, vì sao) và **phân tích sâu** các câu thuộc góc nhìn của mình.

| Tài khoản | Góc nhìn | Phân tích sâu | Câu hỏi riêng phải trả lời |
|---|---|---|---|
| **G2** | Dữ liệu và migration | Q2, Q3, Q6, Q8 | Bảng định nghĩa trường cần những cột nào để đổi tên được mà không đổi kiểu; `rel_types.family_no` có `CHECK` 1 đến 16: dựng lại bảng hay giữ bảng loại tự đặt riêng; dòng nào trong DDL `wiki_attributes` hiện có phải đổi |
| **G3** | Gói, nhập, xuất | Q7, Q6 | Ánh xạ gói Wiki lên định dạng gói v2 (codec mô-đun, ID cố định, phiên bản gói); nạp lại gói không nhân đôi và không đè phần đã sửa; phiếu A15 đến A18 đã viết có chỗ nào phải đổi |
| **G4** | Tìm kiếm, Unicode, hợp đồng đọc | Q2, Q5 | Trường và tên tùy chọn vào chỉ mục thế nào khi đổi tên; tên theo ngôn ngữ và bí danh tiếng Việt có dấu; hợp đồng đọc Wiki (`wiki.v1`) cần thêm gì; ảnh hưởng tới P-C11, P-C12 |
| **G5** | Trải nghiệm và phạm vi | Q1, Q4, Q5 | Tác giả không dùng tính năng nâng cao có thấy gì thêm không; 8 mục (A9) hay 18 mục (A15) hiện ở đâu; cái gì chốt cùng Wiki đầu tiên, cái gì để sau; giao diện phình ở chỗ nào |

## Các câu hỏi

Lấy từ bản phân tích 10/12 §7, tách nhỏ cho dễ trả lời.

| # | Câu hỏi | Gợi ý trả lời |
|---|---|---|
| Q1 | **Ba cách nối** (Quan hệ, Mang theo thời gian, Trường thông tin) có đủ và không chồng nhau không? Đặc điểm (tính cách, cảm xúc) đi theo cách «mang» có dùng được ở Wiki cơ bản khi M7 chưa có không? | Cho một ví dụ «Benny» «thù hận» «Oder» và một ví dụ tính cách, nói mỗi cái nằm ở cách nối nào |
| Q2 | **Trường thông tin**: gắn chức năng vào kiểu trường, định nghĩa trường lưu riêng và hiển thị như trang Wiki; đổi tên được, không đổi kiểu, không xóa. Có đúng không? | Nêu cột của bảng định nghĩa, cái gì thành `attribute_code` |
| Q3 | **Họ quan hệ «Khác»**: thêm họ 17 (migration dựng lại bảng) hay cách khác? | Nêu hệ quả với `CHECK` hiện có và với mã họ trong gói |
| Q4 | **Trang giải thích, tùy chọn, bảng tra, hồ sơ con theo mẫu**: nhận hay bỏ, mỗi thứ vào đợt nào? | Mỗi thứ một dòng: nền (chốt cùng Wiki đầu), đợt 3, sau |
| Q5 | **8 mục lớn (A9) hay 18 mục theo nhãn (A15)**; mục tự tạo lưu ở đâu khi DDL chưa có chỗ | Nêu đúng bảng và cột cần thêm, hoặc nói cách không cần thêm |
| Q6 | **Giữ liên kết `ref`** trong giá trị JSON: bảng liên kết do Wiki quản lý, hay cách khác | Nêu điều gì hỏng nếu xóa hoặc gộp hồ sơ được trỏ tới |
| Q7 | **Gói thư viện Wiki**: ID cố định, số phiên bản, tham chiếu qua `scope_shared_refs`, sửa thì tạo bản riêng, cập nhật không nhân đôi | Viết một ca số: gói v1 nạp, người dùng sửa một mục, gói v2 đến |
| Q8 | **Thứ tự và phụ thuộc**: phần gắn không thời gian thuộc M2 (để M2 chạy độc lập), trạng thái theo thời gian thuộc M7; thứ tự migration; cái gì khó sửa về sau | Nêu bảng «chốt cùng Wiki đầu» của bản phân tích có thiếu gì |

## Mẫu bài nộp

Mỗi bài vòng 1 dùng khung này, tối đa khoảng 900 chữ:

- **Đã đọc** 6/6 mục (và các tệp ngoài bảng đã đọc).
- **Lập trường Q1 đến Q8**: mỗi câu một dòng `Qn: chọn <phương án>, vì <một lý do có căn cứ>`.
- **Phân tích sâu** các câu của góc nhìn mình: ít nhất **ba ca khó có số** (ví dụ: «hồ sơ A có 2 tính cách, đổi ở Chương 12; xóa mục tùy chọn đã dùng ở 3 hồ sơ → kết quả?»).
- **Chỗ bản phân tích có thể sai** hoặc mâu thuẫn với đặc tả, DDL, phiếu đã viết: ghi tệp và mục (không đoán).
- **Điều chưa biết** và cách biết (ai hoặc tài liệu nào trả lời được).

Bài vòng 2: với mỗi bài của người khác chỉ ghi **đồng ý ở đâu, phản đối ở đâu kèm ca số, và thay đổi lập trường nào của mình** (nếu có). Không viết lại bài vòng 1.

## Luật thảo luận

- **Có căn cứ.** Mỗi khẳng định về hiện trạng trích tệp và mục (hoặc tên bảng, cột). Điều suy ra từ thiết kế thì ghi «suy ra».
- **Có ví dụ số** như quy tắc bất biến của dự án: «đầu vào → kết quả».
- **Một phương án đối lập, không phải lời chê.** Phản đối kèm phương án thay thế và hệ quả của cả hai.
- **Không mở rộng phạm vi.** Đề xuất tính năng mới ngoài Q1 đến Q8 ghi một dòng cuối bài, không phân tích.
- **Không sửa repo, không mở PR mã.** Chỉ bình luận ở issue #162. Phát hiện lỗi tài liệu ghi trong bài, TL sửa sau.
- **Không tra cứu và không dán số y khoa** (thời gian lành thương, liều, hóa chất, vũ khí thật). Chỉ thảo luận cấu trúc dữ liệu. Số trong bản phân tích §5 là số tham khảo chưa kiểm.
- **Canvas.** Tài khoản GPT không mở được canvas gốc; dùng bản sao ở `docs/thiet-ke/` và ghi «theo bản sao, chưa đối chiếu canvas» khi dựa vào đó. Việc đối chiếu canvas là của tài khoản Claude.
- **Không xin thêm quyết định của chủ dự án trong bài.** Câu cần chủ dự án chọn để TL gom ở bình luận duyệt.

## Cách TL duyệt

Bình luận `## Duyệt TL · P-T04` gồm:

1. Bảng Q1 đến Q8: **đồng thuận** (cả bốn cùng chọn), **bất đồng** (nêu hai phương án và hệ quả), **đề xuất của TL** (một phương án, một lý do).
2. **Phiếu bị ảnh hưởng**: phiếu đã viết hoặc đang làm cần đổi (A15 đến A18, C11, C12, M-khung), ghi mục cần đổi; phiếu đang `dang_lam` thì ghi riêng để không đổi giữa chừng.
3. **Điều chốt cùng Wiki đầu tiên** (khó sửa về sau) và **điều để sau**, theo bảng của bản phân tích, có sửa.
4. **Một câu hỏi duyệt riêng** cho chủ dự án (đồng ý đề xuất, hay chọn phương án nào ở các câu bất đồng).

Bài không có ca số, hoặc lập trường không có căn cứ, TL ghi «chưa đủ» và xin một lượt bổ sung (không tính thành vòng).

## Phạm vi sửa

Không sửa tệp nào ngoài phần **Bàn giao** của phiếu này (TL điền kết quả). Bình luận thuộc issue #162. Sau khi chủ dự án chốt, TL sửa tài liệu bằng PR TL riêng; phiếu này không làm việc đó.

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi.

## Miền hỗ trợ

Phiếu thảo luận, không có mã nên không có miền mới. Quyết định chốt sau này phải ghi **trong miền** và **ngoài miền** cho từng tính năng nhận (ví dụ: gói Wiki nạp từ nguồn ngoài hay chỉ gói do dự án phát hành).

## Tiến độ

- [x] G2 vòng 1 (dữ liệu và migration)
- [x] G3 vòng 1 (gói, nhập, xuất)
- [x] G4 vòng 1 (tìm kiếm, Unicode, hợp đồng đọc)
- [x] G5 vòng 1 (trải nghiệm và phạm vi)
- [x] Vòng 2 của cả bốn
- [x] Duyệt TL
- [x] Chủ dự án chốt; TL ghi tài liệu

## Nghiệm thu

- [x] Bốn bài vòng 1 đúng mẫu, mỗi bài trả lời đủ Q1 đến Q8 và có ít nhất ba ca số ở góc nhìn của mình
- [x] Bốn bài vòng 2
- [x] Bình luận duyệt TL có bảng Q1 đến Q8, phiếu bị ảnh hưởng và câu hỏi cho chủ dự án
- [x] Mỗi câu có một phương án đồng thuận hoặc đúng hai phương án đối lập kèm hệ quả

## Không làm

Viết mã, migration, tài liệu đặc tả hay canvas; viết phiếu khung M02 (sau khi chốt); soạn nội dung gói Wiki (thương tích, tính cách, thuật ngữ); quyết định thay chủ dự án.

## Bàn giao

- Thảo luận: issue #162, hai vòng, bốn tài khoản (G2 đến G5), 8 bài. Bình luận duyệt TL: `## Duyệt TL · P-T04` (issue #162, 12/12). Quyết định TL: bình luận `## Quyết định TL · P-T04` cùng issue (chủ dự án đồng ý 12/12).
- Quyết định: họ 17 «Khác» chỉ hiển thị và tra cứu; lưu 18 mục theo nhãn, tám nhóm A9 chỉ để gom khi đọc; gói lượt đầu chỉ nhận gói dự án phát hành, gói rút mục thì giữ mục còn được dùng; xóa vĩnh viễn hồ sơ đang được trỏ tới theo KT-03 (để `purged_stub`, việc vào Cần xử lý, hộp xác nhận nêu số chỗ dùng).
- Tài liệu đã sửa: đặc tả 30/11 (§1.2, §4.2, §6), phân tích 10/12 (khối «Đã chốt 12/12», §4), 17 §7.2 (gói thư viện), `danh_muc_ma.toml` (`[m02.attribute]`, `[m03.relation]`, `wiki_ref_purged`).
- Phiếu mới: [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-M03](P-M03-ho-17-khac-cho-loai-quan-he.md), [P-M12](P-M12-gop-ho-so-va-xoa-vinh-vien-dich-ref-wiki.md).
- Còn lại: tài khoản Claude đối chiếu canvas A9 và A15 về 8 hay 18 mục (không chặn P-M02); phiếu sau Wiki đầu tiên: bảng tra, dự kiến, hồ sơ con theo mẫu, trang giải thích, codec gói Wiki, hợp đồng đọc chi tiết, chiếu tìm kiếm Wiki, M7 dùng đích `ref`.
