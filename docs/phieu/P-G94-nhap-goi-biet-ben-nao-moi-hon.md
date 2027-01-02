# P-G94 · Nhập gói biết bên nào mới hơn; Chương mới của gói đứng liền nhau, không xen vào Chương mới ở máy này

- **Tạo lúc** 2027-01-01 14:32 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói giữa hai máy.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 14:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/1420-nhap-xuat.md), MD-363 (ý 2, 3), MD-364. Chủ dự án chốt 1/1 15:11: câu 58. TL sửa 1/1 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1430.md). TL sửa 1/1 theo mô phỏng [#1844](https://github.com/nguyenvanhoang0/Lilikan/pull/1844). TL sửa 1/1 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1530.md). TL sửa 1/1 theo mô phỏng [#1851](https://github.com/nguyenvanhoang0/Lilikan/pull/1851). TL sửa 1/1 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1630.md). TL sửa 1/1 theo câu hỏi ở [#1836](https://github.com/nguyenvanhoang0/Lilikan/pull/1836) (P-F98). Chủ dự án chốt 1/1 20:08, câu 59 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 1/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2030.md).

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Hợp đồng, UI/UX · **Mô phỏng** #1851 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md) đã gộp #1836) ([P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) đã gộp #1903) ([P-A86](P-A86-lay-ban-goi-mang-neo-theo.md) đã gộp #1914); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**11 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G94`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 1–120 | 1–120 | 591 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 240–330 | 240–330 | 208 |
| 3 | `docs/phieu/P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md` | dòng 20–60 | 20–60 | 560 |
| 4 | `docs/thiet-ke/van-ban/B4-Cai-dat.md` | dòng 165–205 | 165–205 | 408 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot/document_records.rs` | dòng 14–103 | 14–103 | 553 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 755–800 | 755–800 | 133 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1342–1376 | 1342–1376 | 122 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 245–310 | 245–310 | 253 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/configuration/local.rs` | dòng 140–200 | 140–200 | 252 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/import/records.rs` | dòng 205–262 | 205–262 | 198 |
| 11 | `crates/lilikan-core/src/foundation/n4_versions/rebuild_rows.rs` | dòng 44–67 | 44–67 | 92 |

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
| 2d | Ở nhà sửa Chương 12 (b). Máy xách tay sửa (x) rồi dịch; nhập gói, Giữ bản Việt, Nhận bản Anh. Hôm sau máy xách tay viết tiếp (y), nhập gói mới | — | `both`, chọn sẵn «Giữ»: mốc x chỉ vào kho để làm nguồn của bản dịch, không tính là ở nhà đã theo kịp |
| 3 | Bản ở máy này đã có trong lịch sử của gói | — | `incoming_ahead`: hỏi, ghi «Gói mới hơn» |
| 4 | Hai bên cùng sửa; không đủ lịch sử để so (gói cũ, không có mốc chung) | — | `both`: hỏi, «Cả hai máy đều sửa»; `unknown`: hỏi, «Hai bên khác nhau» |
| 3b | Như 3, không đổi gì ở bảng rồi bấm Nhập | giữa lượt ghi | Chương nhận bản trong gói; bản cũ ở máy này vẫn trong lịch sử; tên đã nối, cảnh, ghi chú của Chương trong gói vào theo, đúng chỗ ([P-A86](P-A86-lay-ban-goi-mang-neo-theo.md)); kết quả nêu tên Chương đã nhận |
| 3c | Máy kia chỉ tự lưu khi gõ, không đóng phiên lần nào; viết thêm 2.000 tiếng rồi xuất gói | — | vẫn `incoming_ahead`: gói thường bỏ các mốc tự lưu, nên phải so bằng danh sách mã mốc ở Hợp đồng |
| 3f | Bản dịch tiếng Anh của Chương 12 chỉ sửa ở máy kia; cả hai máy cùng sửa | — | như Chương: `incoming_ahead`, chọn sẵn «Nhận từ gói»; `both`, chọn sẵn «Giữ» |
| 3g | Xuất gói lúc 21:00, viết tiếp tới 22:00; nhà nhận gói 21:00; quá một ngày, lịch sử ở máy xách tay đã dọn; xuất lại, nhà không sửa gì | — | vẫn `incoming_ahead` |
| 3d | Tối thứ hai viết Chương 14 ở máy xách tay, sáng nhập, «Nhận»; tối thứ ba viết tiếp ở máy xách tay, xuất gói thường; sáng thứ tư nhập lại, máy nhà không sửa gì | — | `incoming_ahead`, chọn sẵn «Nhận»: mốc đã nhận hôm trước nhận ra nhau qua khóa nội dung trong `lineage` |
| 3e | Như 3d nhưng nhà viết tiếp sau khi Nhận, rồi nhập gói của nhà sang máy xách tay (không sửa gì) | — | ở máy xách tay: `incoming_ahead` |
| 5 | Hồ sơ Wiki, ý tưởng | — | luôn `unknown`, «Hai bên khác nhau», vì không có lịch sử |
| 6 | Chữ giống nhau mà tên, nhãn, chỗ đứng khác | — | theo luật của P-G28, không gắn hướng theo chữ |
| 7 | Đã chọn Giữ, hôm sau nhập gói mới của máy kia vẫn mang bản cũ đó | — | không hỏi lại |
| 8 | Ca hai ở Mục tiêu; Quyển; ngoài Quyển | giữa lượt ghi | nhóm của gói đứng liền sau nhóm của máy, cấp khóa mới; xem trước ghi «3 Chương mới trong gói sẽ đứng sau Chương 4» |
| 9 | Chương mới của gói nằm giữa hai Chương đã có ở cả hai máy, máy này không thêm gì ở đó | — | đứng đúng chỗ như ở máy kia |
| 10 | Nhập lại đúng gói; chạy tiếp sau khi ngắt | giữa hai lô | không đổi thứ tự lần hai, không hỏi thêm |
| 11 | Kho đã lỡ có Chương trùng khóa từ lượt nhập trước | — | chèn vào giữa vẫn đúng chỗ tác giả thả; cấp lại khóa của nhóm |
| 12 | 3.000 Chương, lịch sử đầy đủ | — | phép so thêm dưới 1 giây; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `crates/lilikan-core/src/foundation/n2_library/` (cấp lại khóa Chương) và bộ thử; `src-tauri/src/import_export.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của xem trước, phiếu cho phép), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một khóa, phiếu cho phép); `crates/lilikan-core/src/foundation/n1_vault/package/` (trường `lineage`), `n4_versions/rebuild_rows.rs` (nhận trường đó), `n6_framework/configuration/` (đọc, ghi khóa đó); `app/src/lib/features/transfer/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **So theo mốc chung cuối cùng.** Mỗi bên có một dãy mốc của bản chính, theo thứ tự ghi. Hai mốc là một khi cùng mã, hoặc khi ít nhất một bên là loại `import` và cùng khóa nội dung (nhận từ gói cấp mã mới). Ghép hai dãy theo **dãy con chung dài nhất, giữ thứ tự**; còn nhiều cách dài bằng nhau thì lấy cặp đứng sớm nhất. Mốc chung cuối cùng là cặp cuối của cách ghép đó. Sau nó, chỉ gói còn mốc thì `incoming_ahead`, chỉ máy này còn mốc thì `local_ahead`, cả hai còn thì `both`, không có cặp nào thì `unknown`. Không được lấy thẳng «cặp giống nhau muộn nhất»: nhà khôi phục về bản cũ thì mốc khôi phục sẽ khớp ngược vào mốc `import` đầu dãy của máy kia, `both` hóa thành `incoming_ahead` và chữ vừa khôi phục bị đè (ca 2b, 2c). Không so bằng giờ.
- **Gói phải mang đủ dãy đó:** xuất thường (`HistoryPolicy::Automatic`) bỏ các mốc tự lưu không ai giữ. Thêm vào bản ghi đầu Doc (`doc_head`) một trường `lineage`: tối đa 500 mốc gần nhất của bản chính, mỗi mốc gồm mã, khóa nội dung, loại; không kèm chữ. Gói cũ không có trường này thì so trên các mốc đang có; mốc chung nằm ngoài 500 thì `unknown`.
- **Trường lạ bị từ chối:** hai bộ đọc trả `io.unreadable` với cột không có trong bảng. Khai `lineage` là phần kèm của `doc_head` ở cả hai chỗ: `restore_record` (`n4_versions/rebuild_rows.rs`, tham số cuối của `rows.apply`) và lượt so ở `import/records.rs`. Có ca phục hồi kho từ gói mang `lineage`. Bản app trước phiếu này không đọc được gói mới: chấp nhận vì chưa phát hành, ghi ở Bàn giao.
- **Mốc chỉ nạp để tham chiếu** (nguồn bản dịch ở [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md), bản đã gửi ở [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md)) không vào dãy so, không vào `lineage`: nhận ra qua dấu do hàm chung của P-G90 ghi.
- **Ca 3g:** xuất gói bằng tay thì ghim mốc đang xuất của mỗi bài bằng mã `export` có sẵn ở `doc_pins`, chỉ giữ dấu của lần xuất gần nhất; kho chỉ đọc thì bỏ qua. Sao lưu tự động không ghim.
- Ca 3f: P-G90 chưa gộp thì bên gộp sau nối.
- **Chi phí (ca 12):** chỉ ghép dãy của Chương khác chữ, bỏ đoạn đầu trùng nhau trước.
- **Trường trả về:** `ImportItem` thêm `direction` (bốn mã trên) và `local_title` (tên đang ở máy này; màn nối luôn câu «Tên: … → …» của [P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md) ca 1b); `ImportPreview` thêm `new_chapter_groups`, mỗi nhóm gồm `count` và `after_title` (trống là đứng đầu) cho ca 8.
- **Ca 7:** nhớ cặp (mã Chương, khóa nội dung đã từ chối) ở `local_settings`, khóa mới `import.declined` kiểu chữ (JSON, tối đa 500 cặp, bỏ cặp cũ nhất), nên không đi theo sao lưu. Ghi trong **cùng giao dịch** nhập bằng một hàm nội bộ của N6 nhận giao dịch (lệnh `cfg_local_set` tự mở giao dịch riêng nên không dùng được); hàm đó lo bỏ trùng và cắt còn 500. Khóa phải khai ở `[setting.local]` của `danh_muc_ma.toml`. Mục đã Giữ nằm trong dòng gom của ca 2, mở ra vẫn đổi sang «Nhận» được.
- **Chọn sẵn (đã chốt 1/1):** Chương, bản thảo, bản dịch «Gói mới hơn» thì chọn sẵn «Nhận từ gói»; mọi mục còn lại, gồm «Cả hai máy đều sửa», hồ sơ Wiki, ý tưởng, chọn sẵn «Giữ trong kho». B4 dòng 201 ghi khác: ghi Chỗ lệch.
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
