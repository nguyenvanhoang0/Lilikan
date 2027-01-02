# P-F48 · Ghi được đã gửi bản nào của Chương cho ai, mở lại đúng bản đó

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** Phiên bản, Chương.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 6:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0615-phien-ban.md), MD-101; chủ dự án chốt 02/12 (XN-02): ghi chú tại Chương do tác giả tự thêm. Bảng `chapter_notes` có sẵn loại `beta_read`, `feedback`, chưa lệnh nào ghi. TL sửa 30/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0730.md), mục 7, 13. TL sửa 31/12 theo [đối chiếu mục đích 7:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0712-phien-ban.md). TL sửa 31/12 theo mô phỏng [#1768](https://github.com/nguyenvanhoang0/Lilikan/pull/1768). TL sửa 31/12 theo mô phỏng [#1773](https://github.com/nguyenvanhoang0/Lilikan/pull/1773). TL sửa 1/1 theo [đối chiếu mục đích 1/1 8:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0817-phien-ban.md). TL sửa 1/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1330.md). TL sửa 1/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2030.md). [đối chiếu mục đích 2/1 10:21](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/1021-phien-ban.md), MD-422.

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX, Hợp đồng · **Mô phỏng** #1773 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G52](P-G52-xuat-dung-ban-dang-hien.md) ([P-F46](P-F46-cot-phien-ban-luot-hai.md) đã gộp #1678); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 6.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F48`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/nen/0006_n1_ghi_chu_chuong.sql` | dòng 1–32 | 1–32 | 275 |
| 2 | `docs/hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md` | dòng 85–126 | 85–126 | 4.276 |
| 3 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | dòng 108–140 | 108–140 | 385 |
| 4 | `docs/phieu/P-G01-ghi-chu-gan-doan.md` | dòng 30–98 | 30–98 | 1.246 |

## Mục tiêu

Gửi Chương 12 cho chị Lam hôm 18/11, cho anh Tú hôm 25/11 sau khi đã sửa. Tháng sau chị Lam góp ý «đoạn thứ ba thừa». Cột Phiên bản có «Đã gửi chị Lam 18/11»: bấm thì mở chỉ đọc đúng bản chị đã đọc.

## Bất biến

1. Bản đã ghi là đã gửi được **ghim**: dọn lịch sử, sửa chữ, đổi bản chính không làm mất hay đổi nó.
2. App chỉ ghi điều tác giả nói; không gửi gì ra ngoài.
3. Ghi, sửa, xóa ghi nhận không đổi chữ, mốc, bản chính.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | «Ghi là đã gửi…» ở phiên bản, ở một mốc, ở bản đang viết còn chữ chưa lưu | lưu xong mới ghim; tên người, ngày mặc định hôm nay, sửa được; tên đã dùng gợi ý lại |
| 3 | Gửi cùng bản cho ba người; gửi ba bản cho một người | mỗi lần một dòng; xếp theo ngày |
| 4 | Thêm một dòng góp ý cho lần gửi | giữ cùng dòng đó; đánh dấu đã xem, không sửa |
| 5 | Xóa ghi nhận | có Hoàn tác; bỏ ghim nếu không gì khác giữ |
| 6 | Chương dời, Lưu trữ, khôi phục, xóa vĩnh viễn | đi theo Chương; xóa thì xem trước đếm đủ như nay |
| 7 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đủ; codec N1 đã mang bảng này, có ca chứng minh cả ghim |
| 8 | Gửi lại cùng `op_id`; kho chỉ đọc | một dòng; mờ kèm lý do |
| 7b | Ở máy xách tay ghi «Đã gửi chị Lam 18/11» rồi sửa tiếp Chương 12; nhập gói ở nhà, **Giữ** bản ở nhà | dòng đó có ở nhà, mở ra đúng bản đã gửi; bản đang viết không đổi |
| 7c | Như 7b mà **Nhận** bản trong gói | như trên |
| 9 | Xuất ở màn đang viết v2 rồi ghi «Đã gửi» | bản được ghim đúng là bản nằm trong tệp vừa xuất |
| 8b | Gửi lại lượt ghi 30 Chương của ca 10 | vẫn 30 dòng |
| 8c | Bản thảo chưa thành Chương; bản dịch của Chương | nút mờ, chú giải «Tạo Chương trước thì mới ghi được đã gửi cho ai»; cột chỉ hiện dòng của đúng bài đang mở |
| 10 | Xuất Quyển 1, 30 Chương, rồi «Ghi là đã gửi…» ở thẻ báo xong (MD-345); xuất cả Truyện | một hộp, một tên, một ngày; ghi một dòng cho **mỗi** Chương, ghim đúng bản nằm trong tệp; một Hoàn tác cho cả lượt |
| 11 | Đang viết v3, chị Lam hỏi «em đã sửa gì theo góp ý?»: cần so v1 với v2, nay một bên luôn là bản đang viết (MD-422) | đầu khung So sánh, tên mỗi bên là danh sách thả xuống các phiên bản; đổi thì so lại, chỗ đang viết không dời. Mặc định như nay. Lõi `ver_compare` đã nhận hai mốc bất kỳ. Chưa có trong A24: ghi Chỗ lệch |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/` (ca dùng ghi, sửa, xóa, đọc `chapter_notes`), `crates/lilikan-core/src/foundation/n4_versions/` (đúng hai hàm ghim và bỏ ghim, gọi trong giao dịch của N1) và bộ thử; `src-tauri/src/` (adapter, `main.rs`); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (năm lệnh: đọc, thêm, sửa, xóa, **lấy lại**; tên theo tiền tố `vault_chapter_note_`, vì bảng thuộc N1, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/versions/`, `app/src/lib/features/versions/vi.json`, `app/src/app/StudioPage.svelte` (ca 9: nhận `revision_id` từ biên nhận xuất), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 5: xóa là xóa hẳn, không migration; Hoàn tác gọi lệnh lấy lại với cả dòng cũ, giữ nguyên ID. Bản đã bị dọn mất trong lúc đó thì trả `notfound.object`, màn nói rõ.
- Ca 10: lệnh thêm nhận **danh sách** Chương kèm bản (một Chương là danh sách một phần tử), một giao dịch, trả các ID để Hoàn tác. Biên nhận xuất của [P-G52](P-G52-xuat-dung-ban-dang-hien.md) trả bản đã dùng cho từng Chương; `app/src/lib/features/transfer/` thêm vào Phạm vi cho đúng nút này.
- Hai hàm ghim, bỏ ghim: [P-G86](P-G86-giu-moc-truoc-khi-khoi-phuc.md) đã gộp thì dùng lại.
- Ca 4: góp ý lần hai xuống dòng trong cùng ô, không sửa dòng cũ; ngày của dòng vẫn là ngày gửi. Ca 2: gợi ý tên đã dùng ở mọi Chương của Truyện này.
- **Ca 7b, 7c:** lượt nhập nạp kèm đúng mốc đã gửi vào lịch sử, cùng ghi nhận và ghim. [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md) ca 7b viết hàm này cho mốc nguồn của bản dịch: dùng chung, kể cả dấu «chỉ để tham chiếu»; phiếu này làm trước thì viết để dùng lại được.
- **Ca 8, 8b:** mã mỗi dòng suy từ `op_id` và mã Chương, không cấp ngẫu nhiên.
- Ca 7: lượt nhập và Sao chép Truyện phải đổi mã ghi chú mà ghim `sent` đang trỏ (`reconcile.rs`, `story_copy.rs`).
- Ghim bằng mã có sẵn `sent` của `doc_pins`, `reason_ref` là ID ghi chú.
- Loại `beta_read` dùng `noted_day` làm ngày **gửi**. Chưa có góp ý thì `body` rỗng; có chữ mà `open` là chưa xem, `done` là đã xem; thêm góp ý mới thì về `open`.
- Câu «Mốc đã gửi và chỗ gắn cũ mở ở đúng phiên bản đã gắn» ở hộp Đặt làm bản chính: phiếu này làm cho đúng; phiếu chưa gộp thì P-F46 bỏ vế «Mốc đã gửi».
- Ghi chú gắn đoạn là việc của [P-G01](P-G01-ghi-chu-gan-doan.md), không gộp hai loại.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** ghi đã gửi cho bản thảo chưa thành Chương; góp ý theo từng đoạn; gói gửi biên tập; nhắc hạn.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 7 qua lệnh thật, có một lượt dọn lịch sử ở giữa.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gửi thư, xuất tệp.

## Bàn giao

Điền trước khi mở PR.
