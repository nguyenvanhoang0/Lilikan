# P-G45 · Chuyển đoạn đã chọn sang Chương khác, cảnh và liên kết đi theo

- **Tạo lúc** 2026-12-30 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Timeline, Wiki, Ý tưởng, ghi chú.
- **Bản sửa của** Không có. Chủ dự án chốt 30/12 22:42: có, làm sau bản beta và trước bản bán đầu. [Đối chiếu mục đích 30/12 21:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2121-cau-truc.md), MD-194. Đặc tả: hồ sơ sáng tác dòng 142, 164. TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL sửa 31/12 theo [đối chiếu mục đích 4:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0413-menh-de.md). TL sửa 31/12 theo [đối chiếu mục đích 7:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0712-phien-ban.md). TL sửa 31/12 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2030.md). TL sửa 1/1 theo mô phỏng [#1870](https://github.com/nguyenvanhoang0/Lilikan/pull/1870). TL sửa 1/1 theo mô phỏng [#1880](https://github.com/nguyenvanhoang0/Lilikan/pull/1880).

- **Làn** A · **Bước** Đợt 6 (sau beta) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N3, N10), Hợp đồng, UI/UX · **Mô phỏng** #1880 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md) ([P-A99](P-A99-chia-chuong-loi.md) đã gộp #1823); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G45`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 1–121 | 1–121 | 405 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/relocation.rs` | dòng 1–86 | 1–86 | 482 |
| 3 | `docs/phieu/P-A99-chia-chuong-loi.md` | dòng 32–95 | 32–95 | 1.660 |
| 4 | `app/src/lib/editor/SelectionLayer.svelte` | dòng 1–120 | 1–120 | 509 |

Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. TL kiểm lại mục lục đọc khi P-A99 gộp.

## Mục tiêu

Sửa nhịp Quyển 2: cảnh ở bến của Chương 12 phải về cuối Chương 9. Bôi bốn đoạn của cảnh, bấm «Chuyển sang Chương…», chọn Chương 9, «Cuối Chương», xem trước rồi bấm «Chuyển». Chữ sang Chương 9, cảnh trong Timeline, tên đã liên kết Wiki, ý và ghi chú đi theo. Nay cắt rồi dán thì cảnh thành «Cần gắn lại», các tên mất liên kết.

## Bất biến

1. **Không mất chữ, không nhân đôi:** chữ của hai Chương sau khi chuyển cộng lại đúng bằng trước khi chuyển; mốc trước khi chuyển của **cả hai** Chương luôn mở lại được.
2. Không neo nào thành «mất chỗ» vì lượt chuyển.
3. Hai bản văn, neo và phần của mọi mô-đun nằm trong **một** giao dịch; một chỗ lỗi thì quay lui hết.
4. Hoàn tác chỉ khi cả hai Chương chưa bị sửa, dời hay gắn thêm gì từ lúc chuyển (đúng điều kiện của [P-A99](P-A99-chia-chuong-loi.md)); khác đi thì `conflict.state`, không ghi.
5. Không tính là chữ gõ, không đổi Sản lượng hay mục tiêu viết.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, trong đoạn có một cảnh, hai tên, một ý, một ghi chú | như Mục tiêu |
| 2 | Vùng chọn từ giữa đoạn này tới giữa đoạn kia | phần chọn tách thành đoạn mới ở nơi nhận; hai mẩu còn lại nối thành một đoạn; đoạn trọn vẹn giữ ID |
| 3 | Cảnh chỉ nằm một phần trong vùng chọn | cảnh có hai phần ở hai Chương, giữ ID, như ca 4 của P-A99 |
| 4 | Liên kết tên, trích đoạn, ghi chú vắt qua **một** mép vùng chọn | ở bên chứa **đầu** của nó; xem trước nêu số lượng |
| 4b | Mục ôm trọn vùng chọn: bắt đầu trước, kết thúc sau | ở lại Chương nguồn, ôm phần chữ còn lại đã nối |
| 4c | Mục gắn cả Chương: Arc, góc nhìn, có mặt, quan hệ kết thúc ở Chương, điều bỏ qua «Cả Chương» | ở lại Chương nguồn, **không** chép sang: Chương nhận đã có của riêng nó |
| 5 | Nơi nhận: đầu Chương, cuối Chương, sau một đoạn cụ thể | đúng chỗ |
| 6 | Dữ kiện theo mốc bắt đầu ở cảnh, đoạn được chuyển | đi theo; thứ tự kể đổi thì các mục cần rà vào Cần xử lý như khi dời Chương |
| 6b | Việc của mệnh đề | gắn cảnh được chuyển thì đi theo; gắn cả Chương thì ở lại, câu nhắc như ca 6b của [P-A99](P-A99-chia-chuong-loi.md) |
| 7 | Chọn hết chữ của Chương | được, Chương nguồn còn lại một đoạn trống; hộp nhắc có thể dời cả Chương |
| 8 | Chương nguồn hay Chương nhận đang mở ở khung khác, còn chữ chưa lưu | lưu xong mới chuyển; khung kia đọc lại, giữ chỗ cuộn |
| 9 | Bản văn một bên đã đổi từ lúc xem trước | `conflict.stale`, tính lại xem trước, không ghi |
| 10 | Một trong hai Chương có bản dịch, đã đăng, có bản v2 | chuyển ở bản đang viết của mỗi Chương; bản dịch vào Cần rà; hộp nêu «Chương 9 đã đăng» |
| 11 | Ngắt sau khi ghi bản văn thứ nhất; sau khi chuyển neo | như chưa chuyển |
| 12 | Gửi lại cùng `op_id`; cùng `op_id` khác nơi nhận | một lượt; `conflict.state` |
| 13 | Hoàn tác ngay; sau khi gõ thêm ở một bên | hai Chương, neo, cảnh như cũ; từ chối, nêu Chương nào đã sửa tiếp |
| 14 | Mô-đun đang tắt; cảnh ở Lưu trữ; mục đã «Cần gắn lại» từ trước | dữ liệu vẫn được chuyển; đi theo; ở lại Chương nguồn |
| 15 | Bản thảo rời; Chương nhận ở Truyện khác, ở Lưu trữ; kho chỉ đọc; đang so sánh phiên bản | không có lệnh; không chọn được; mờ kèm lý do |
| 16 | 500 neo, Chương 50.000 tiếng | dưới 1 giây trên máy đo |
| 17 | Khôi phục mốc trước lúc chuyển, ở Chương nguồn | như ca 17 của [P-A99](P-A99-chia-chuong-loi.md): mốc mang nhãn «Trước khi chuyển», hộp Khôi phục nói trước đoạn đó nay cũng ở Chương 9 |

## Phạm vi sửa

- **Phần 1, lõi và lệnh:** `crates/lilikan-core/src/foundation/n2_library/`, `n3_editor/`, `n4_versions/` (tạo mốc, đọc nhãn mốc), `n1_vault/` (ghi chú Chương), điểm nối ở `contracts/` do P-A99 mở và phần nhận của từng mô-đun; `docs/phat-trien/sqlite/danh_muc_ma.toml` (khai đủ tập `doc_pins.reason_code` đang có, thêm `before_move`; phiếu cho phép); `src-tauri/src/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ba lệnh, và `ver_list` nếu đổi kiểu trả; phiếu cho phép); tệp sinh.
- **Phần 2, màn:** `app/src/lib/editor/` (một nút ở thanh nổi, chỉ khi đủ chỗ, và một mục ở menu), `app/src/lib/features/structure/` (hộp chọn Chương và xem trước), `app/src/lib/features/command-palette/` (một lệnh), `app/src/lib/workspace/` (đọc lại hai bên), `app/src/lib/features/versions/` (nhãn của ca 17), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4), kèm bảng từng bảng giữ neo và ai chuyển.
- Ba lệnh như P-A99: xem trước (chỉ đọc: số tiếng, số mục đi theo, mục vắt qua mép, Chương đã đăng hay có bản dịch), chuyển, hoàn tác. Tên nêu ở kế hoạch.
- Dùng lại phần chuyển neo sang Doc khác của [P-A99](P-A99-chia-chuong-loi.md), không viết đường thứ hai; nhưng phải **mở rộng** nó: P-A99 chỉ có một điểm cắt và một cách chia. Thêm chế độ chuyển đoạn: hai mép cắt, dời chỗ của neo trong phần đuôi vừa nối vào đoạn đầu, và bỏ các bước chép mục cả Chương (ca 4c). Khác P-A99 ở chỗ nơi nhận đã có chữ, có neo và có `expected_rev` riêng: lệnh nhận cả hai.
- **Ca 4b:** đầu neo giữ chỗ ở phần đầu, cuối neo dời vào đoạn đã nối: độ dài phần đầu cộng quãng từ mép cắt sau tới cuối neo cũ.
- Đoạn trọn vẹn giữ ID; ID đoạn đã có ở nơi nhận (từng chép qua lại) thì nhận ID mới, neo trỏ theo ID mới.
- Bản thiết kế chưa vẽ hộp này: dựng theo khuôn hộp Dời Chương, ghi Chỗ lệch.
- Ctrl+Z trong vùng viết ngay sau khi chuyển **không** kéo chữ về (chữ đã ở Chương khác): Hoàn tác ở thông báo, và ở Ctrl+Z ngoài vùng gõ của [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md).
- Chỗ đã bỏ qua ở cột Kiểm tra («Chỗ này») đi theo đoạn, và nhãn của mốc theo cùng cách với ca 6f, 17b của [P-A99](P-A99-chia-chuong-loi.md).
- **Ca 17:** ghim cả hai Chương bằng mã riêng `before_move`, mã tham chiếu là Chương bên kia; không dùng chung `before_split`.
- P-F74 chưa gộp thì Hoàn tác chỉ ở thông báo, bên gộp sau nối. TL xem lại tên hàm và số dòng sau khi P-A99 gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** chuyển sang Truyện khác; chuyển nhiều vùng một lượt; **sao chép** giữ liên kết; kéo thả giữa hai khung; gộp hai Chương.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần 1: lõi và lệnh
- [ ] Phần 2: màn
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 13 đọc lại từng bảng, không chỉ đọc màn; ca 1 qua IPC thật.
- [ ] Bộ thử của P-A99, neo, gói đạt, không đổi kỳ vọng.
- [ ] **Người kiểm:** trên Windows, chuyển một cảnh thật giữa hai Chương rồi hoàn tác.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách cắt, dán thường: cảnh cắt dán tay vẫn vào Cần xử lý để gắn lại ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

Điền trước khi mở PR.
