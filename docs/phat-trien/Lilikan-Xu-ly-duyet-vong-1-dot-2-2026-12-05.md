# Lilikan · Xử lý kết quả duyệt vòng 1, đợt 2

- **Tạo lúc** 2026-12-05 14:37 (UTC+07:00)
- **Ảnh hưởng đến** Duyệt vòng 1 của [PR #22](https://github.com/nguyenvanhoang0/Lilikan/pull/22) (P-C05), [#23](https://github.com/nguyenvanhoang0/Lilikan/pull/23) (P-C03), [#24](https://github.com/nguyenvanhoang0/Lilikan/pull/24) (P-A02), [#25](https://github.com/nguyenvanhoang0/Lilikan/pull/25) (P-A07), [#26](https://github.com/nguyenvanhoang0/Lilikan/pull/26) (P-B02): phân mức lại, hướng sửa và đề xuất trả lời 35 câu hỏi. [duyet-pr.md](../quy-trinh/duyet-pr.md) §7 và [phieu-viec.md](../quy-trinh/phieu-viec.md) mục Miền hỗ trợ (sửa cùng PR). Mục Miền hỗ trợ của P-A03, P-A04, P-A06, P-C02, P-B06, P-B07 (sửa cùng PR). Đề xuất MHT-04, MHT-05 cho [mien-ho-tro.md](../quy-trinh/mien-ho-tro.md), chờ chủ dự án chốt.
- **Bản sửa của** Không có.

**Đã chốt 05/12:** chủ dự án đồng ý mọi đề xuất ở mục 3–5, gồm MHT-04, MHT-05. Quyết định đã ghi vào tài liệu sở hữu: 17 §6.4 và §6.6, Chia nhóm §6, Thiết kế SQLite §3, `loi.toml`, `quy-uoc-ma.md`, `mien-ho-tro.md`, Tổng hợp quyết định XII. Phiếu mở thêm: P-A10, P-A11, P-C06; quy ước bộ thử (N10) ghi thẳng vào `quy-uoc-ma.md`. Còn mở: bề rộng cửa sổ hẹp của P-B07.

Năm lượt duyệt vòng 1 báo 16 lỗi Chặn và 35 câu hỏi. Tài liệu này đối chiếu từng mục với đặc tả và với các cách dự án đã dùng, rồi đề xuất xử lý. Mục 3–5 là đề xuất; chủ dự án đánh dấu đồng ý hoặc sửa từng dòng. Mục 6 đã áp dụng trong PR này.

## 1. Kết quả đối chiếu

| Nhóm | Số mục | Xử lý |
|---|---|---|
| Lỗi Chặn đứng vững, hướng sửa có sẵn trong đặc tả hoặc DDL | 11 | Người làm sửa theo hướng ở mục 3 |
| Lỗi Chặn nằm ngoài phạm vi phiếu | 1 | Mở phiếu mới (C05-1 → phiếu tách kho theo máy) |
| Lỗi Chặn mà cách sửa phụ thuộc câu hỏi chưa trả lời | 3 | Chuyển thành Câu hỏi; đề xuất trả lời ở mục 4 |
| Lỗi Chặn thiếu căn cứ trong đặc tả | 1 | Hạ xuống Nên sửa (C03-8) |
| Câu hỏi đã có câu trả lời trong tài liệu | 6 | Trả lời bằng trích dẫn, không cần quyết định mới |
| Câu hỏi giải được bằng cách đã dùng trước đây | 10 | Áp lại cách cũ |
| Câu hỏi cần quyết định mới | 19 | Đề xuất ở mục 4; 6 câu chỉ cần xác nhận cách PR đã chọn |

So với nhận định ban đầu (6 lỗi trùng câu hỏi), đối chiếu tài liệu đổi hai chỗ: C05-3 và A02-1 có hướng sửa ghi rõ trong đặc tả (17 §6.4, LT-06), nên vẫn là Chặn; C03-8 không có căn cứ (17 §6.6 chỉ đòi tính lại "trong phần còn đủ biên").

## 2. Các cách đã dùng trước đây

| Mã | Cách | Đã dùng ở |
|---|---|---|
| **K1** | Thu hẹp miền: khai dòng MHT, ngoài miền thì từ chối rõ ràng | P-D02 (MHT-01), P-A01 (MHT-02) |
| **K2** | Một nguồn: sinh từ TOML hoặc đọc TOML bằng thư viện, không chép tay | P-C01, MHT-03 |
| **K3** | Tài liệu sở hữu là nguồn: DDL, `so_chu_so_huu.toml`, danh mục quyết định | Luật cứng ở `AGENTS.md` |
| **K4** | Phân mức lại: đặc tả mơ hồ là Câu hỏi; ngoài miền là Nên sửa | Vòng 3–5 P-D02 |
| **K5** | Ngoài phạm vi phiếu: mở phiếu mới, không chặn PR | Playwright vào CI, phiếu TL dọn dẹp |
| **K6** | Sửa theo nhóm bất biến: mỗi bất biến một bộ thử | P-A01, `phien-code.md` §6 |
| **K7** | Dùng lại mẫu đã có trong mã | Wrapper sinh thay bản viết tay (P-B01) |
| **K8** | Thêm mã, số qua danh mục bằng PR TL, không tự đặt | `danh_muc_ma.toml`, `loi.toml` |

## 3. Lỗi Chặn

| Mã | Vấn đề | Kết luận | Cách | Hướng sửa |
|---|---|---|---|---|
| C05-1 | N1 mở `diagnostics.sqlite3` trong thư mục kho; tệp hỏng chặn mở kho | **Ngoài phạm vi P-C05** → phiếu mới | K5, K3 | 17 §6.4 đặt kho chẩn đoán và `usage.sqlite3` theo máy, ở vùng dữ liệu ứng dụng. Mở phiếu làn A: N1 chỉ mở ba tệp của kho (workspace, journal, index); chẩn đoán và thống kê mở riêng, lỗi không chặn kho. Làm trước P-B05. |
| C05-2 | Req/Res tên `DiagMarkReq` thay vì `CfgDiagMarkReq`, wrapper ra `unknown` | Chặn | K2 | Đổi tên theo Hợp đồng §2, sinh lại wrapper. Đề xuất thêm: `check_generated_ts.py` báo lỗi khi một lệnh có kiểu Rust cùng tiền tố nhưng khác tên chuẩn (mục 5, N9). |
| C05-3 | Hợp đồng SD-02 không mang được mốc quan sát | Chặn, hướng có sẵn | K3 | 17 §6.4: "mốc ... được ghép thành một mẫu theo lượt trong bộ nhớ", kho chẩn đoán "nhận mã mẫu ngẫu nhiên và bản tóm tắt đã ghép". Req nhận mẫu đã ghép (đường mở, mốc yêu cầu, tới lúc sửa được, tới hành động có ích đầu, kết quả). P-B05 ghép trong bộ nhớ. |
| C05-4 | Dọn `diag_runs` theo tuổi kéo theo xóa mẫu còn hạn | Chặn (mất dữ liệu do PR) | K6 | Dọn mẫu theo tuổi của mẫu; chỉ xóa dòng phiên khi không còn mẫu tham chiếu. |
| C03-1 | Lùi đồng hồ tạo phiên thời lượng âm | Chặn | K1 (đề xuất MHT-04) | 17 §6.4: thời lượng đo bằng đồng hồ đơn điệu; 17 §6.6: tách khoảng khi đổi đồng hồ. |
| C03-2 | Đổi Doc rồi quay lại tính thành viết liên tục | Chặn | K3 | DDL journal v0 và 17 §6.6: đổi Doc thì sang quãng mới. Thêm tín hiệu đổi Doc vào API. |
| C03-3 | Tách phiên ở 4 giờ làm rơi cặp gõ | **→ Câu hỏi** C03-Q5 | K4 | Trả lời đề xuất ở mục 4. |
| C03-4 | Bật lại mất dấu khoảng chưa đo | Chặn | K3 | Nghiệm thu P-C03 và 17 §6.6 "Khoảng tắt được ghi là chưa đo". Nếu DDL v0 chưa có chỗ ghi, người làm hỏi ở Bàn giao trước khi thêm bảng. |
| C03-5 | Ứng dụng bị ngắt để lại phiên chưa khép | Chặn | K6 | 17 §6.6: khép theo mốc cuối đã biết, mốc thiếu ghi là ước lượng. Khi bộ ghi khởi động, khép mọi phiên còn mở theo dấu vết bền cuối. |
| C03-6 | Doc đổi Truyện giữa phiên, dòng đếm mất Truyện lúc viết | Chặn, ưu tiên thấp | K3 | 17 §6.6 "Giữ phạm vi tại lúc làm". Dòng đếm mang phạm vi của giao dịch. |
| C03-7 | Gộp quãng làm mất phân bố theo giờ | **→ Câu hỏi** C03-Q3 | K4 | Chỉ xảy ra sau 12 tháng; trả lời đề xuất ở mục 4. |
| C03-8 | Mất múi giờ của tổng sau khi gộp | **→ Nên sửa** | K4 | 17 §6.6 chỉ đòi tính lại theo múi giờ khác "trong phần còn đủ biên"; tổng sau khi gộp không có yêu cầu này. |
| A02-1 | Xóa vĩnh viễn không gọi bộ dọn của mô-đun | Chặn, hướng có sẵn | K3, K7 | LT-06 và Chia nhóm §6: "N1 gọi trực tiếp bộ dọn của mọi mô-đun đã cài trong cùng giao dịch". Dùng lại mẫu `restore` nhận bộ kiểm: `purge` nhận danh sách bộ dọn. Hiện chưa có mô-đun nào; bộ thử dùng bộ dọn giả, gồm ca bộ dọn lỗi thì hoàn tác cả lượt. |
| A02-2 | Bên nhận kẹt ở `rebuild_needed` | **→ Câu hỏi** A02-Q3, rồi Chặn theo hướng chốt | K4 | Thiếu API là lỗi thật; cách hoàn tất đối chiếu là quyết định mới (mục 4, N3). |
| A07-1 | Hai `Vault::open` trong cùng tiến trình tạo hai hàng ghi, lượt thứ hai `db.busy` | Chặn | K1 (đề xuất MHT-05) | 17 §5.2: "Một tiến trình app giữ quyền ghi cho một kho". Mở lần hai trong cùng tiến trình trả lại đúng đối tượng đang giữ hàng ghi. |
| B02-1 | Bộ thử xóa đệ quy thư mục có thể chứa tệp có sẵn | Chặn (mất dữ liệu do PR) | K6 | Mỗi lượt chạy tạo thư mục tạm tên riêng và chỉ xóa thư mục đó. Đề xuất quy ước chung ở mục 5, N10. |

## 4. Câu hỏi

Cột **Nguồn** cho biết câu trả lời lấy từ đâu: tài liệu (trả lời có sẵn), K* (cách cũ) hoặc **Mới** (cần chủ dự án quyết).

### P-C05 (PR #22)

| Câu | Đề xuất trả lời | Nguồn |
|---|---|---|
| Q1 Tệp chẩn đoán và điểm nối | Theo 17 §6.4: kho chẩn đoán theo máy, tách khỏi đường mở kho. Phiếu mới (C05-1). Adapter đăng ký `cfg_diag_mark` thuộc P-B05. | Tài liệu, K5 |
| Q2 Ba mốc HP-01 | Giữ ba dòng và `ready_ms` theo DDL v0, không đổi DDL. | K3 |
| Q3 Mốc khởi động, sau ngủ | Adapter cấp mốc khởi động tiến trình. Phân nhóm "trở lại sau ngủ" cần tín hiệu hệ điều hành, giao P-B05; P-C05 chỉ phân nhóm lúc mở tiến trình. | Mới |
| Q4 Nguồn SD-02 | P-B05 ghép trong bộ nhớ và gửi mẫu hoàn chỉnh (17 §6.4). SD-09 (30 giây) để phiếu đo sau. | Tài liệu |
| Q5 Thiết lập, `accepted` | Thiết lập có hiệu lực ngay cho mẫu mới. `accepted` mô tả đúng yêu cầu đó. | Mới |
| Q6 Ngân sách sau nâng cấp | 17 §6.4: "Hạn chế ghi khi đạt ngân sách, dọn theo lô ngoài lúc viết", tức là làm cả hai. Đo dung lượng đỉnh tính cả WAL. | Tài liệu |

### P-C03 (PR #23)

| Câu | Đề xuất trả lời | Nguồn |
|---|---|---|
| Q1 Ai sở hữu tổng ngày | `so_chu_so_huu.toml`: `act_daily_totals` thuộc `n6`. N6 giữ tổng; sửa câu trong 17 §6.6 ("Tổng hợp ngày do Hành trình viết") cho khớp. | K3 |
| Q2 Nguồn `journal.enabled` | Bên nối tín hiệu đọc giá trị hiệu lực từ P-C02 và truyền cùng từng tín hiệu. Bộ ghi không đọc cấu hình. | Mới |
| Q3 Biểu diễn tổng sau gộp | Phân phút nguyên theo phần dư lớn nhất trong ngày, để tổng 24 ô bằng `active_min`. Ngày theo ngày địa phương lúc thao tác. Giữ `rule_version` của hàng. | Mới |
| Q4 Hạn 3/12 tháng | Giữ cách của PR (đầu ngày địa phương, lùi về cuối tháng). Thêm ca đúng mốc và ca cuối tháng. | Mới, theo PR |
| Q5 Mốc 4 giờ | "Sau 4 giờ" (17 §6.6) nên dùng `>`. Cặp gõ qua biên được tính trọn vào phiên cũ; thao tác gây tách mở phiên mới. | Tài liệu, Mới |
| Q6 Ngày của số từ | Ngày địa phương lúc thao tác, như PR. Ghi quy ước vào 17 §6.6 ("quy ước đã công bố cho chỉ số đó"). | Mới, theo PR |
| Q7 Mã nguồn, vùng, lý do chốt | Khai ở `danh_muc_ma.toml` mục N6 bằng PR TL. | K8 |
| Q8 Cặp viết tích cực | Gõ và xóa cho quy tắc bản 1; thêm loại khác bằng `rule_version` mới. | Mới, theo PR |

### P-A02 (PR #24)

| Câu | Đề xuất trả lời | Nguồn |
|---|---|---|
| Q1 Nhánh, Chương đã lưu trữ riêng | N2 quyết định danh sách mục (chủ của cấu trúc). N1 bỏ qua mục đã lưu trữ riêng thay vì từ chối cả lượt; khôi phục chỉ trả các mục lưu trữ trong cùng lượt. | Mới |
| Q2 Nội dung sự kiện | Giữ một sự kiện mỗi lượt với `op_id` và danh sách UUID. Thêm trường khi có bên nhận cần. | Mới |
| Q3 XN-04 | Mục 5, N3. | Mới |
| Q4 Quyển rỗng "xóa hẳn" | DDL cấm xóa dòng `objects`: Quyển rỗng đi thẳng đường xóa vĩnh viễn (`purged_stub`), không qua Lưu trữ. Sửa câu nghiệm thu của P-A03. | K3 |
| Q5 Tệp chế độ khác bị chuyển sang WAL | Đã chốt MHT-02: trả `io.unreadable`, không ghi. Lỗ hổng cài đặt từ P-A01 (đã ghi Nên sửa) vào phiếu dọn dẹp làn A, làm trước P-A09. | K1 |

### P-A07 (PR #25)

| Câu | Đề xuất trả lời | Nguồn |
|---|---|---|
| Q1 Luồng ghi | Cấp lượt tuần tự, giao dịch chạy trên luồng gọi là đủ (17 §5.2 chỉ đòi hàng ghi tuần tự). Sửa câu trong phiếu. | Tài liệu |
| Q2 Ảnh chụp của lượt đọc | `Vault::read` mở giao dịch đọc cho cả closure, để mọi câu SQL thấy cùng một mốc. | Mới |
| Q3 Khóa khi mở lại | Giữ `BEGIN IMMEDIATE` như PR; mở kho hiếm và ngắn. | Mới, theo PR |
| Q4 Hai lỗi cùng có trong sổ | `internal.bug` (migration đã có bị sửa) trước `vault.format_newer`: migration không bao giờ được sửa, nên sai checksum là hỏng. | Mới |
| Q5 Mô tả lỗi migration lạ | Sửa `mo_ta` của `vault.format_newer` trong `loi.toml` bằng PR TL ngay. | K8 |
| Q6 Tệp chế độ `DELETE` | Như A02-Q5. | K1 |
| Q7 Bản SQLite nhúng | Phiếu làn C nâng `rusqlite` lên bản đóng gói SQLite đã sửa lỗi WAL-reset (17 §5.2), làm trước P-B05. | Tài liệu, K5 |

### P-B02 (PR #26)

| Câu | Đề xuất trả lời | Nguồn |
|---|---|---|
| Q1 Bộ chủ đề | Danh mục `ui.theme` có `sys`, `nga`, `dong_co`, `giay_am`, `dark`, không có Sáng. Giữ bộ hẹp `sys`, `giay_am`, `dark` cho P-B02. Thêm mã Sáng bằng PR TL nếu cần; các chủ đề còn lại theo L3 ở phiếu sau. | K8 |
| Q2 Ngưỡng L3 | Catalog cho xem thử mọi kiểu. Quy tắc tự chuyển (tương phản cao, dưới 1.024 px) thuộc phiếu vỏ, không thuộc catalog. | Mới |
| Q3 Đóng gói phông | Tiêu chí của phiếu đóng gói Windows. | K5 |
| Q4 Thang khoảng cách, chiều rộng | Ghi vào Hệ thiết kế bằng PR TL **trước khi** P-B06, P-B07 chuyển `san_sang`. | Mới |
| Q5 Route catalog | Giữ `/#/catalog` chỉ ở dev, như PR. | Mới, theo PR |
| Q6 Tham số thiếu | Giữ `{name}` và thêm cảnh báo ở dev. | Mới |
| Q7 `shell-text.ts` | Nhận việc chuyển trong PR này: 6 ca vỏ đã đạt. | Mới, theo PR |
| Q8 `vi.json` song song | Mục 5, N11. | Mới |
| Q9 Playwright vào CI | Có. Phiếu làn C, gồm cả bộ thử Node của `gen_ts`. | K5 |

## 5. Vấn đề mới và đề xuất

| Mã | Vấn đề | Đề xuất | Phương án khác |
|---|---|---|---|
| **N1** | Vị trí tệp: A01 mở cả năm tệp trong thư mục kho, 17 §6.4 đặt chẩn đoán và thống kê theo máy | Phiếu làn A "Tách kho theo máy khỏi đường mở kho" (C05-1, C05-Q1) | Giữ năm tệp trong kho, cho tệp chẩn đoán mở kiểu tùy chọn: ít việc hơn nhưng trái 17 §6.4 và mang dữ liệu máy theo kho |
| **N2** | Thời gian: đổi đồng hồ, múi giờ, biên ngày, biên ngưỡng xuất hiện ở C03 và C05 | **MHT-04 (đề xuất):** thời lượng đo bằng đồng hồ đơn điệu trong tiến trình; mốc lịch là UTC mili giây kèm độ lệch lúc ghi; đồng hồ đổi thì tách khoảng; ngày là ngày địa phương lúc thao tác; ngưỡng "sau N" dùng `>`. Ngoài miền: thời lượng qua nhiều tiến trình chỉ là ước lượng, có đánh dấu | Để từng phiếu tự chốt: rẻ trước mắt, nhưng mỗi phiếu thời gian sau lại có cùng câu hỏi |
| **N3** | XN-04: cách đưa bên nhận từ `rebuild_needed` về chạy | N1 thêm API hoàn tất đối chiếu: đọc `seq` lớn nhất trong cùng giao dịch đọc dùng để quét, đặt `last_seq` bằng giá trị đó và chuyển về `running`. Sự kiện phát sinh trong lúc quét được đọc lại; bên nhận xử lý lặp được. Bên nhận mới bắt đầu từ `seq` hiện tại sau lần dựng đầu, không phát lại từ 0 | Phát lại từ 0 khi còn đủ lịch sử: đơn giản nhưng chậm dần theo tuổi kho |
| **N4** | Hai đối tượng kho trong một tiến trình (A07-1) | **MHT-05 (đề xuất):** một tiến trình giữ một đối tượng kho cho mỗi đường dẫn; mở lần hai trả lại đối tượng đó. Tiến trình thứ hai: `vault.locked` (đã có mã) | Trả `vault.locked` cả trong cùng tiến trình: đơn giản hơn nhưng adapter phải tự giữ đối tượng |
| **N5** | Phiếu mỏng hơn đặc tả: P-C03, P-C05 dẫn 17 §6.4–6.6 nhưng không nêu biên thời gian, sở hữu tổng, nguồn cấu hình | Trước `san_sang`, người viết phiếu đọc mục đặc tả phiếu dẫn tới và ghi các ranh giới vào mục Miền hỗ trợ (sửa `phieu-viec.md` trong PR này) | — |
| **N6** | Lỗi Chặn và Câu hỏi về cùng một việc | Thêm câu vào §7 (PR này) | — |
| **N7** | Lỗi nằm ở mã của phiếu đã gộp (C05-1 thuộc N1 của P-A01) | Thêm câu vào §7: đề xuất phiếu mới, không chặn PR đang duyệt (PR này) | — |
| **N8** | 35 câu hỏi một vòng dồn về chủ dự án | Người duyệt đã kèm đề xuất cho phần lớn câu. Chủ dự án trả lời theo lô bằng một PR TL mỗi đợt, dựa trên bảng như mục 4; câu nào để "theo PR" thì không cần ghi riêng | Đặt giới hạn số câu mỗi lượt duyệt: dễ làm mất câu thật |
| **N9** | Tên kiểu Req/Res lệch tên chuẩn chỉ lộ khi người duyệt viết mã gọi thử | `check_generated_ts.py` báo lỗi khi `app/src/lib/types/gen/` có kiểu tên `*Req`/`*Res` không khớp lệnh nào trong `lenh_nen_v0.toml` (phiếu làn C) | Để người duyệt kiểm bằng tay |
| **N10** | Bộ thử có thể xóa tệp không do nó tạo (B02-1) | Thêm vào `quy-uoc-ma.md` mục bộ thử: bộ thử chỉ xóa thư mục tạm do chính nó tạo (PR TL riêng) | — |
| **N11** | Nhiều phiếu cùng thêm khóa vào `vi.json` (B06, B07 song song) | Giữ một tệp; mỗi phiếu thêm khóa trong khối tiền tố của mình (`ui.basic.*`, `ui.overlay.*`), xếp theo thứ tự chữ. Xung đột khi gộp chỉ là hai khối khác nhau | Tách tệp theo vùng: hết xung đột nhưng phải đổi quy ước §5 và bộ nạp `t()` |
| **N12** | Bộ đọc TOML viết tay phụ thuộc thứ tự khóa (C05, A02 Nên sửa) | Dùng crate `toml` đã có trong workspace (P-D02 thêm, feature `parse`, `serde`), không thêm phụ thuộc mới | Sinh hằng Rust từ TOML lúc build |

## 6. Đã áp dụng trong PR này

1. **`duyet-pr.md` §7** thêm hai câu: lỗi mà cách sửa còn phụ thuộc một câu hỏi chưa trả lời thì ghi ở Câu hỏi (kèm hướng sửa dự kiến), còn lỗi có hướng sửa do đặc tả quyết định thì vẫn là Chặn; lỗi nằm ở mã của phiếu đã gộp thì đề xuất phiếu mới, không chặn PR đang duyệt.
2. **`phieu-viec.md`** mục Miền hỗ trợ: chỉ ghi mặc định sau khi đã đọc các mục đặc tả phiếu dẫn tới; phiếu chạm thời gian, tệp, đồng thời hay phạm vi thì ghi ranh giới; điều chưa chốt ghi dòng **Cần chốt trước `san_sang`**.
3. **Mục Miền hỗ trợ của sáu phiếu đợt kế** (P-A03, P-A04, P-A06, P-C02, P-B06, P-B07), viết theo mục 2 ở trên. Mỗi phiếu có danh sách điều cần chốt trước khi chuyển `san_sang`.
4. Bình luận phân mức lại trên PR #22, #23, #24.

## 7. Việc chủ dự án cần quyết

1. Đồng ý hoặc sửa các dòng **Mới** ở mục 4 (19 dòng, trong đó 6 dòng chỉ xác nhận cách PR đã chọn), rồi ghi vào tài liệu sở hữu bằng một PR TL.
2. Chốt MHT-04 (thời gian) và MHT-05 (một đối tượng kho mỗi tiến trình).
3. Mở bốn phiếu: tách kho theo máy (làn A), dọn dẹp làn A (MHT-02 khi mở tệp, đọc TOML), nâng SQLite và đưa Playwright, bộ thử Node vào CI (làn C), quy ước bộ thử xóa tệp (TL).
