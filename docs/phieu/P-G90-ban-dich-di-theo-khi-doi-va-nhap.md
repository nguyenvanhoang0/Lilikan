# P-G90 · Bản dịch đi theo khi đưa nháp vào Truyện, và là một mục riêng khi nhập gói (lõi)

- **Tạo lúc** 2027-01-01 11:35 (UTC+07:00)
- **Ảnh hưởng đến** bản dịch, dời bản thảo, nhập gói.
- **Bản sửa của** Không có. [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md), mục 1, 2. Ca 12, 13 từ [kiểm định mã nguồn 1/1 11:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/1148.md). TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N7) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G25](P-G25-ban-dich-thuoc-chuong.md) ([P-G75](P-G75-nhap-co-y-tuong-vao-truyen-duoc.md) đã gộp #1752) ([P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md) đã gộp #1652); **Mở khóa** [P-F58](P-F58-noi-mo-va-tao-ban-dich.md)

## Mục lục đọc

**7 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G90`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 1–140 | 1–140 | 462 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/draft_moves.rs` | dòng 90–140 | 90–140 | 248 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/draft_moves.rs` | dòng 1–120 | 1–120 | 445 |
| 4 | `crates/lilikan-core/src/contracts/doc_references.rs` | dòng 1–80 | 1–80 | 325 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1000–1040 | 1000–1040 | 113 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 1225–1290 | 1225–1290 | 194 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/metadata.rs` | dòng 1–120 | 1–120 | 538 |

## Mục tiêu

Nháp «Cầu Bến Gió» còn ở Thư viện đã có bản tiếng Anh. Đưa nháp vào Truyện: bản tiếng Anh đi cùng, một Hoàn tác đưa cả hai về. Nay app từ chối vì «còn dữ liệu» của phần Dịch, kể cả khi đã bỏ đánh dấu.

Sửa bản tiếng Việt ở máy nhà, dịch tiếng Anh ở máy xách tay, rồi nhập gói: giữ bản Việt ở nhà và nhận bản Anh trong gói. Nay cả Chương là một mục, chọn bên nào cũng mất một phần.

## Bất biến

1. Bản dịch luôn ở cùng nơi với bản gốc của nó; không có lúc nào hai bản ở hai nơi.
2. Dời là một giao dịch, một Hoàn tác, gồm cả bản gốc lẫn mọi bản dịch, kèm nguồn và dấu đã rà.
3. Nhận hay giữ một bản dịch không đổi chữ của bản gốc, và ngược lại.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca đầu ở Mục tiêu; Hoàn tác | giữa lượt ghi | như Mục tiêu; hoặc không có gì |
| 2 | Dời riêng bản dịch | — | từ chối với lý do riêng, để màn nói «Dời bản gốc thì bản dịch đi theo» |
| 1b | Chọn cả bản gốc lẫn bản dịch của nó trong một lượt | — | bản dịch coi như đi cùng; không từ chối |
| 1c | Bản dịch đang mở để viết ở khung bên cạnh, hoặc còn bản cứu | — | từ chối cả lượt với lý do của chính bản dịch, như bản gốc |
| 1d | Ý tưởng đang gắn vào bản dịch | — | đi theo, như ý gắn vào bản gốc; Hoàn tác đưa về đủ |
| 3 | Bản gốc có hai bản dịch, một bản đang ở Lưu trữ | — | đi cả hai; bản ở Lưu trữ vẫn ở Lưu trữ |
| 4 | Liên kết đã bỏ đánh dấu, hoặc nguồn là tệp ngoài | — | không chặn |
| 5 | Dời nhiều nháp một lượt, có nháp kèm bản dịch | — | trần số nháp tính theo bản gốc; kết quả nêu số bản dịch đi cùng |
| 5b | Nháp đã ở Truyện: dời từ Quyển 1 sang Quyển 2, ra ngoài Quyển; Hoàn tác | — | bản dịch đi cùng |
| 5c | Lưu trữ nháp gốc rồi lấy lại | — | bản dịch đi cùng, như P-G25 chốt cho Chương |
| 6 | Bản dịch lưu trữ khi bản gốc còn là nháp; bản gốc thành Chương; lấy bản dịch lại | — | theo vào Chương, như bản đang dùng (việc P-G25 để lại) |
| 7 | Nhập gói, ca thứ hai ở Mục tiêu | — | hai mục «Chương 12», «Chương 12 · Tiếng Anh», mỗi mục một lựa chọn |
| 7b | Ở máy xách tay sửa một câu tiếng Việt **rồi** mới dịch; ở nhà Giữ bản Việt, Nhận bản Anh | giữa lượt ghi | bản Anh vào kho, trỏ đúng mốc nó dịch từ đó; bản Việt đang viết không đổi; «Xem chỗ đã đổi» của [P-F59](P-F59-noi-ra-ban-dich.md) so được |
| 7c | Như 7b mà Nhận cả hai | — | như trên; không lỗi, không hai mốc trùng nội dung |
| 8 | Gói đánh dấu «Windmill Bridge» là bản dịch của Chương 12, ở nhà vẫn là bản thảo | — | Chương 12 không bị khóa; mục «Windmill Bridge» nhận được cả vai lẫn chỗ, hoặc giữ là bản thảo |
| 9 | Ngược lại: ở nhà là bản dịch, gói là bản thảo | — | giữ vai ở kho, chữ vẫn nhận được |
| 10 | Bản dịch trong gói trỏ bản gốc mà kho không có, hay tác giả bỏ qua | — | vào thành bản thảo chưa có nguồn, nêu ở kết quả; không lỗi cả lượt |
| 11 | Gói cũ; gửi lại cùng `op_id`; Sao chép Truyện | — | như nay; một kết quả; đủ vai và liên kết |
| 12 | Xuất gói, đưa nháp có mười ý vào Truyện, nhập lại gói cũ; chiều ngược lại | — | ý không bị báo khác nội dung; chọn «Nhận» thì nơi dùng vẫn ở Truyện. Nay `m01_idea/package/` ghi đè ngữ cảnh về Thư viện, nơi dùng mất lối mở bài |
| 13 | Chương chỉ bị dời chỗ, có bản dịch y hệt ở hai bên | — | xem trước và lượt ghi cho **cùng** kết luận, đọc chung một kết quả ở `ItemMetadata`; nay hai nơi tự tính |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`, `crates/lilikan-core/src/foundation/n1_vault/import/`, `crates/lilikan-core/src/modules/m10_tr/`, `crates/lilikan-core/src/modules/m01_idea/` (phần gói, ca 12), `contracts/doc_references.rs` và bộ thử; `src-tauri/src/` (chỗ truyền điểm nối); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, trường mới của kết quả), phiếu cho phép; `app/src/lib/bridge/` (cầu mẫu); tệp sinh. Không migration, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Ca 1 đến 5: điểm nối `DraftMoveHook` của P-G75 chỉ chuyển dữ liệu của **một** bài mà N2 đã dời, không thêm được bài khác vào lượt. Thêm ở điểm nối một hàm **chỉ đọc** trả «các bài phải đi cùng»; N2 mở rộng danh sách **trước** khi kiểm quyền sửa, bản cứu và ghi lịch sử. M10 đăng ký hàm đó. Liên kết đã gỡ không tính là dữ liệu đang dùng.
- **Mốc nguồn (ca 7b, 7c):** bản dịch nhớ nó dịch từ mốc nào của bản gốc. Nhận bản dịch thì nạp kèm đúng mốc đó vào **lịch sử** của bản gốc, không đổi bản đang viết; viết thành hàm chung để [P-F48](P-F48-ghi-da-gui-ban-nao-cho-ai.md) ca 7b dùng lại. Nay lượt nhập không đưa mốc này vào kho nên `verify_references` của M10 trả `io.unreadable` khi chữ đã vào.
- **Với [P-G76](P-G76-kiem-cheo-luc-nhap-cho-menh-de-va-ban-dich.md):** nhận bản dịch khi bản gốc đang Giữ là hợp lệ.
- Ca 7 đến 10: bài có vai `translation` là một mục riêng ở bước so; khóa của nó không lan sang Chương, và ngược lại. Lý do khóa dùng mã sẵn có.
- Phần màn: câu ở ca 2 thuộc [P-F58](P-F58-noi-mo-va-tao-ban-dich.md); bảng mục trùng nay đã vẽ theo danh sách mục của lõi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 3.000 Chương, 5 ngôn ngữ.
- **Ngoài miền:** nhập tệp dịch có sẵn vào Chương (câu 56 ở Kế hoạch đợt 5 và 6); trộn hai bản của cùng một tài liệu.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 1b, 4, 5b, 7, 7b, 7c, 8, 12 đỏ trước khi sửa.
- [ ] Bộ thử của P-G75, P-G28, P-G25 đạt; đổi kỳ vọng chỉ ở ca coi bản dịch và Chương là một mục, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bất kỳ màn nào.

## Bàn giao

Điền trước khi mở PR.
