# P-E47 · Tên Wiki trong vùng viết: gạch dưới, xem nhanh, đổi hồ sơ

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 8 (TL 29/12). TL sửa 31/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0430.md). TL sửa 31/12 theo mô phỏng [#1663](https://github.com/nguyenvanhoang0/Lilikan/pull/1663). TL sửa 1/1 theo [đối chiếu mục đích 1/1 0:24](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0024-ho-so-wiki.md). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md). TL sửa 2/1 theo [đối chiếu mục đích 3:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0320-ten-trong-ban-van.md), MD-395, MD-396. TL sửa 2/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0430.md). [đối chiếu mục đích 2/1 13:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1312-ban-dich.md), MD-434. TL sửa 2/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1430.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #1663 đã duyệt 31/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937) ([P-G03](P-G03-lien-ket-ten-gan-lai-va-noi-nhac-toi.md) đã gộp #1323) ([P-E45](P-E45-lenh-lien-ket-ten-va-dua-y.md) đã gộp #1475); **Mở khóa** [P-E48](P-E48-man-duyet-wiki-sau-chuong.md)

## Mục lục đọc

**9 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E47`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A23-Wiki-va-Menh-de.md` | dòng 9–56 | 9–56 | 543 |
| 2 | `docs/phieu/P-M93-lien-ket-ten-wiki-trong-ban-van.md` | dòng 32–64 | 32–64 | 881 |
| 3 | `app/src/lib/editor/DocEditor.svelte` | dòng 1–229 | 1–229 | 809 |
| 4 | `app/src/app/DocPane.svelte` | dòng 230–265 | 230–265 | 186 |
| 5 | `app/src/app/DocPane.svelte` | dòng 810–840 | 810–840 | 112 |
| 6 | `app/src/lib/editor/create-editor.ts` | dòng 50–70 | 50–70 | 246 |
| 7 | `app/src/lib/editor/create-editor.ts` | dòng 370–385 | 370–385 | 42 |
| 8 | `app/src/lib/editor/link.ts` | dòng 1–25 | 1–25 | 120 |
| 9 | `docs/phieu/P-E45-lenh-lien-ket-ten-va-dua-y.md` | dòng 71–92 | 71–92 | 378 |

## Mục tiêu

Trong Chương 12, «Ông Sáu» đã xác nhận có gạch liền; đưa con trỏ vào thấy thẻ tóm tắt. Bôi «Alex», Ctrl+Shift+K, chọn hồ sơ. Gõ, xóa, hoàn tác quanh tên: gạch đi đúng theo chữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Gõ «Alex» rồi bôi, gắn ngay khi chưa kịp tự lưu | gắn được, không báo `conflict.stale` |
| 3 | Có emoji đứng trước tên trong cùng đoạn | gạch đúng dưới tên |
| 4 | Bản thảo rời ở Thư viện; vùng chọn qua hai đoạn | lệnh mờ kèm lý do |
| 5 | Tạo hồ sơ trong hộp, lượt gắn lỗi, Thử lại | một hồ sơ, một liên kết |
| 6 | Ctrl+Shift+K khi không bôi chữ | đứng trong tên đã gắn thì mở «Đổi hồ sơ»; không đứng trong tên đã gắn thì lấy theo thứ tự: chỗ khớp tên hồ sơ mà lõi đang trả và chứa con trỏ, **bỏ** chỗ có lý do `longer_name` hay `lowercase` (có hồ sơ «Lan», con trỏ ở «Lan Anh» thì lấy «Lan Anh»); chuỗi tiếng viết hoa liền nhau quanh con trỏ kèm từ xưng hô ngay trước, bỏ tiếng đầu câu nếu là từ thường («Rồi |Hạnh đi» lấy «Hạnh»); một tiếng. «Ông |Sáu» lấy «Ông Sáu», «Hạ |Vy» lấy «Hạ Vy»; hộp ghi rõ cụm đang lấy; đứng ở khoảng trắng thì lệnh mờ kèm lý do |
| 7 | Hồ sơ «Ông Sáu» ở Dùng chung mà Truyện này chưa dùng; gõ «@ông sáu», hoặc gắn tên trong hộp (MD-309) | trong Truyện không có hồ sơ khớp thì tra thêm Dùng chung: một dòng «Ông Sáu · Dùng chung, Truyện này chưa dùng», bấm thì đọc được, kèm «Dùng trong Truyện này». Ở hộp có «Tạo hồ sơ…» thì dòng này đứng **trên** dòng tạo. Nay «@» đáp «Không có kết quả khớp» |
| 8 | Đang ở **bản dịch**, Ctrl+Shift+K, dù có bôi «Heart Sword» hay không (ca 6 chỉ áp ở bản gốc) | mờ, lý do «Chưa nối tên ở bản dịch»; không mời «Tạo hồ sơ «Heart Sword»» |

## Phạm vi sửa

`docs/phat-trien/sqlite/tu_xung_ho.json` (mới), `tools/gen_ts.py` nếu cần sinh cho giao diện; `app/src/lib/editor/` (lớp hiển thị, không ghi vào nội dung Doc), `app/src/lib/features/wiki-links/` (mới), `app/src/lib/features/command-palette/` (ca 7, nguồn của «@»), `app/src/lib/features/wiki-browse/` (chỉ dời hàm), `app/src/lib/workspace/` (chỗ nhận hàm), `app/src/app/DocPane.svelte` (chỉ chỗ gắn), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Ca 7 dùng phép tra của `findUnusedShared` (`wiki-browse/new-profile.ts`), dời hàm đó ra `app/src/lib/workspace/`. Hoàn tác «Dùng trong Truyện này» theo ca 4a của [P-E48](P-E48-man-duyet-wiki-sau-chuong.md). Luật danh sách của Truyện giữ nguyên.
- Chưa có màn mẫu: dựng phần gắn vào Soạn thảo ở `wiki-links/`, không đăng ký màn mới. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Gạch là lớp hiển thị, không vào nội dung, không vào lịch sử hoàn tác, không ra khi sao chép hay xuất.
- Giữa hai lượt lưu, gạch dời theo chữ ngay trong khung; sau lưu thì theo lõi.
- Phiếu này chỉ vẽ nét **đã xác nhận**, để sẵn lớp cho nét thứ hai; gạch chấm cho ứng viên ở [P-E48](P-E48-man-duyet-wiki-sau-chuong.md).
- **Tạo hồ sơ ngay trong hộp Ctrl+Shift+K:** dòng «Tạo hồ sơ «Alex»» kèm chọn loại, tạo xong thì gắn luôn vào chữ đang bôi, không rời Soạn thảo. Hai lượt ghi, mỗi lượt một `op_id`; lượt gắn lỗi thì Thử lại chỉ gửi lượt đó.
- **Gửi liên kết trên bản vừa lưu:** chọn hồ sơ xong thì chờ lượt lưu của khung, lấy mốc vừa lưu và tính lại vị trí rồi mới gửi. Vị trí theo ký tự Unicode như P-E45 bàn giao, không theo vị trí của trình soạn.
- Hai nét khác nhau rõ; nhãn đọc rõ cho trình đọc màn hình. Ctrl+K giữ nghĩa Liên kết.
- **Tên mất chỗ:** không có nút, không có con số ở khung bài. Chỗ mới của cùng tên vốn được hỏi ở cột Duyệt Wiki ([P-E48](P-E48-man-duyet-wiki-sau-chuong.md)). Bỏ hẳn một cảnh 14 tên là sửa bình thường, không phải lỗi phải báo. Lõi giữ neo cũ như nay, chữ trở về thì liên kết trở về.
- Ctrl+Shift+K lưu chữ đang gõ xong mới hỏi `wiki_candidate_list`: mốc cũ bị từ chối. Danh sách từ thường và từ xưng hô đặt ở **một** tệp dữ liệu `docs/phat-trien/sqlite/tu_xung_ho.json` (giao diện và lõi cùng nhúng, như `bo_dau_mau.json`); [P-E48](P-E48-man-duyet-wiki-sau-chuong.md) đọc lại đúng tệp đó.
- Wiki tắt: không gạch, không gọi lệnh.
- Đang ghép Telex, VNI ở trong tên: không vẽ lại giữa chừng.
- **Thẻ xem nhanh** mở khi rê chuột hay khi con trỏ đứng trong tên; có «Mở hồ sơ», «Đổi hồ sơ…», «Bỏ liên kết». Bấm một lần chỉ đặt con trỏ, như chữ thường (A23 cho bấm là mở hồ sơ: ghi Chỗ lệch). Lấy chữ bằng `wiki_profile_get`, nhớ theo hồ sơ: từ tóm tắt của hồ sơ, trống thì dòng đầu của bài ở Tổng quan ([P-K18](P-K18-tom-tat-va-truong-goi-y.md)).
- «+ Tạo hồ sơ» từ chữ đang bôi thì nhớ đoạn đó làm nguồn của hồ sơ, khi [P-K20](P-K20-nguon-cua-ho-so.md) đã gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Chương 20.000 tiếng, 500 liên kết.
- **Ngoài miền:** liên kết ở bản dịch; tự xác nhận hàng loạt.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu; hoàn tác, làm lại quanh tên.
- [ ] Sửa ngay trong tên rồi lưu: gạch mất, khung bài không báo gì; hoàn tác thì gạch trở lại.
- [ ] Sao chép, xuất Markdown không mang dấu vết.
- [ ] 500 liên kết: độ trễ gõ không tăng thấy rõ; ghi số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Tìm ứng viên ([P-K05](P-K05-ung-vien-ten-wiki-trong-chuong.md)).

## Bàn giao

Điền trước khi mở PR.
