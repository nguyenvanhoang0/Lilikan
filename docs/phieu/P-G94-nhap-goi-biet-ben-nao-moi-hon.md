# P-G94 · Nhập gói biết bên nào mới hơn; Chương mới của gói đứng liền nhau, không xen vào Chương mới ở máy này

- **Tạo lúc** 2027-01-01 14:32 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói giữa hai máy.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 14:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1420-nhap-xuat.md), MD-363 (ý 2, 3), MD-364. Chủ dự án chốt 1/1 15:11: câu 58. TL sửa 1/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1430.md). TL sửa 1/1 theo mô phỏng [#1844](https://github.com/nguyenvanhoang0/Lilikan/pull/1844). TL sửa 1/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1530.md). TL sửa 31/12 theo mô phỏng [#1844](https://github.com/nguyenvanhoang0/Lilikan/pull/1844).

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1844 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A86](P-A86-lay-ban-goi-mang-neo-theo.md), [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md), [P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**9 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G94`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 1–120 | 1–120 | 542 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 240–330 | 240–330 | 215 |
| 3 | `docs/phieu/P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md` | dòng 20–60 | 20–60 | 563 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 165–205 | 165–205 | 408 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot/document_records.rs` | dòng 14–103 | 14–103 | 553 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 755–800 | 755–800 | 184 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1342–1376 | 1342–1376 | 105 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 245–310 | 245–310 | 308 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/configuration/local.rs` | dòng 140–200 | 140–200 | 264 |

## Mục tiêu

Ban ngày ở nhà sửa 10 Chương cũ, tối viết nốt Chương 14 trên máy xách tay. Sáng nhập gói: app chỉ hỏi Chương 14, ghi «Gói mới hơn»; 10 Chương kia nằm trong một dòng «10 Chương ở máy này mới hơn, giữ nguyên». Nay cả 11 Chương đứng cạnh nhau như nhau, bấm «Nhận» hết thì 10 Chương vừa sửa về bản cũ.

Ở nhà thêm Chương 3, 4; máy xách tay thêm 3, 4, 5. Nhập xong, ba Chương của gói đứng liền nhau sau Chương 4 của máy. Nay hai nhóm xen kẽ theo mã ngẫu nhiên, không báo.

## Bất biến

1. Không tự chọn thay tác giả khi cả hai máy đều đã sửa.
2. Không chắc bên nào mới hơn thì coi như cả hai đều sửa.
3. Nhập xong không có hai Chương cùng một khóa thứ tự trong một chỗ đứng.
4. Thứ tự tương đối trong từng nhóm, của máy và của gói, không đổi.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu | — | như Mục tiêu |
| 2 | Bản trong gói đã có trong lịch sử ở máy này | — | `local_ahead`: không hỏi, gom một dòng, mở ra xem được tên; vẫn đổi sang «Nhận» được |
| 2b | Ở máy xách tay khôi phục Chương 14 về bản hôm qua; máy này viết tiếp | — | `both`, hỏi: chữ cũ có trong lịch sử ở đây nhưng máy kia **đã** sửa |
| 2c | Ở nhà khôi phục Chương 14 về bản hôm qua; máy xách tay viết tiếp đoạn vừa bỏ | — | `both`, hỏi, chọn sẵn «Giữ» |
| 3 | Bản ở máy này đã có trong lịch sử của gói | — | `incoming_ahead`: hỏi, ghi «Gói mới hơn» |
| 4 | Hai bên cùng sửa; không đủ lịch sử để so (gói cũ, không có mốc chung) | — | `both`: hỏi, «Cả hai máy đều sửa»; `unknown`: hỏi, «Hai bên khác nhau» |
| 3b | Như 3, không đổi gì ở bảng rồi bấm Nhập | giữa lượt ghi | Chương nhận bản trong gói; bản cũ ở máy này vẫn trong lịch sử; tên đã nối, cảnh, ghi chú của Chương trong gói vào theo, đúng chỗ ([P-A86](P-A86-lay-ban-goi-mang-neo-theo.md)); kết quả nêu tên Chương đã nhận |
| 3c | Máy kia chỉ tự lưu khi gõ, không đóng phiên lần nào; viết thêm 2.000 tiếng rồi xuất gói | — | vẫn `incoming_ahead`: gói thường bỏ các mốc tự lưu, nên phải so bằng danh sách mã mốc ở Hợp đồng |
| 5 | Hồ sơ Wiki, ý tưởng | — | luôn `unknown`, «Hai bên khác nhau», vì không có lịch sử |
| 6 | Chữ giống nhau mà tên, nhãn, chỗ đứng khác | — | theo luật của P-G28, không gắn hướng theo chữ |
| 7 | Đã chọn Giữ, hôm sau nhập gói mới của máy kia vẫn mang bản cũ đó | — | không hỏi lại |
| 8 | Ca hai ở Mục tiêu; Quyển; ngoài Quyển | giữa lượt ghi | nhóm của gói đứng liền sau nhóm của máy, cấp khóa mới; xem trước ghi «3 Chương mới trong gói sẽ đứng sau Chương 4» |
| 9 | Chương mới của gói nằm giữa hai Chương đã có ở cả hai máy, máy này không thêm gì ở đó | — | đứng đúng chỗ như ở máy kia |
| 10 | Nhập lại đúng gói; chạy tiếp sau khi ngắt | giữa hai lô | không đổi thứ tự lần hai, không hỏi thêm |
| 11 | Kho đã lỡ có Chương trùng khóa từ lượt nhập trước | — | chèn vào giữa vẫn đúng chỗ tác giả thả; cấp lại khóa của nhóm |
| 12 | 3.000 Chương, lịch sử đầy đủ | — | phép so thêm dưới 1 giây; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `crates/lilikan-core/src/foundation/n2_library/` (cấp lại khóa Chương) và bộ thử; `src-tauri/src/import_export.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của xem trước, phiếu cho phép), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một khóa, phiếu cho phép); `crates/lilikan-core/src/foundation/n1_vault/package/` (trường `lineage`), `n6_framework/configuration/` (đọc, ghi khóa đó); `app/src/lib/features/transfer/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **So theo mốc chung cuối cùng.** Mỗi bên có một danh sách mã mốc theo thứ tự ghi. Mốc chung là mốc cùng mã; mốc loại `import` thì cùng khóa nội dung cũng tính, vì nhận từ gói cấp mã mới. Sau mốc chung cuối cùng, bên nào còn mốc là bên đó đã sửa: chỉ gói có thì `incoming_ahead`, chỉ máy này có thì `local_ahead`, cả hai có thì `both`, không có mốc chung thì `unknown`. Khôi phục bản cũ là một mốc mới, nên tính là đã sửa (ca 2b, 2c). Không so bằng giờ.
- **Gói phải mang đủ danh sách đó:** xuất thường (`HistoryPolicy::Automatic`) bỏ các mốc tự lưu không ai giữ, nên hai máy sẽ hay rơi về `both`. Thêm vào bản ghi đầu Doc một trường `lineage`: tối đa 500 mã mốc gần nhất, không kèm chữ. Gói cũ không có trường này thì so trên các mốc đang có.
- **Trường trả về:** `ImportItem` thêm `direction` (bốn mã trên); `ImportPreview` thêm danh sách nhóm Chương mới, mỗi nhóm gồm số Chương và Chương đứng trước nó (ca 8).
- **Ca 7:** nhớ cặp (mã Chương, khóa nội dung đã từ chối) ở `local_settings`, khóa mới `import.declined` kiểu chữ (JSON, tối đa 500 cặp, bỏ cặp cũ nhất), nên không đi theo sao lưu. Khóa phải khai ở `[setting.local]` của `danh_muc_ma.toml`. Mục đã Giữ nằm trong dòng gom của ca 2, mở ra vẫn đổi sang «Nhận» được.
- **Chọn sẵn (đã chốt 1/1):** Chương, bản thảo «Gói mới hơn» thì chọn sẵn «Nhận từ gói»; mọi mục còn lại, gồm «Cả hai máy đều sửa», hồ sơ Wiki, ý tưởng, chọn sẵn «Giữ trong kho». B4 dòng 201 ghi khác: ghi Chỗ lệch.
- Ca 8, 11: [P-A70](P-A70-khoa-trung-sau-hoan-tac-doi.md) viết luật tránh trùng khóa ngay trong `undo_move_chapters`; tách phần đó thành một hàm của N2 cho lượt nhập gọi trong cùng giao dịch. Nay `import/apply.rs` ghi thẳng `chapter_placement`.
- Bảng mục trùng: bản sao thiết kế chưa vẽ nhãn hướng, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** trộn hai bản của cùng một Chương; đồng bộ qua mạng; nhận thứ tự của Chương đã có ở cả hai máy.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đúng các chỗ ngắt; ca 2, 7, 8, 11 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Xuất đủ mọi mốc tự lưu kèm chữ.

## Bàn giao

Điền trước khi mở PR.
