# P-M64 · Lọc mệnh đề theo Chương đang chứa cảnh bắt đầu

- **Tạo lúc** 2026-12-24 21:05 (UTC+07:00)
- **Ảnh hưởng đến** `list_propositions`, `get_proposition` của `m06_prop` ([P-M40](P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md), [P-M41](P-M41-menh-de-luot.md)); lệnh Tauri Mệnh đề (8C-7).
- **Bản sửa của** Không có. Tách từ câu hỏi của người duyệt ở PR #605 vòng 3; chủ dự án đồng ý 24/12 20:45: P-M41 giữ cách lọc theo Chương đã lưu, phần này làm riêng. Sửa 24/12 (TL) theo mô phỏng #787, chủ dự án đồng ý 24/12 22:13: đường ghi giữ Chương đã lưu, chỉ gọi cổng Timeline khi có cảnh, ca 11 và 12.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Mô phỏng** #787 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** [P-M41](P-M41-menh-de-luot.md) (thứ tự kể dùng chung và `start_of`; đã gộp 24/12 #605); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M64`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 1–107 | 1–107 | 324 |
| 2 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 14–72 | 14–72 | 282 |
| 3 | `docs/phieu/P-M40-menh-de-tao-dap-an-nguoi-tham-gia.md` | dòng 28–35 | 28–35 | 574 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 5–62 | 5–62 | 201 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 171–228 | 171–228 | 213 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 44–64 | 44–64 | 89 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 140–185 | 140–185 | 179 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/tests.rs` | dòng 88–115 | 88–115 | 61 |

P-M41 đã gộp 24/12 (#605); hàng 4, 5 là thứ tự kể và `start_of` của phiếu đó.

## Mục tiêu

Mệnh đề «Ai làm vỡ chậu cây?» bắt đầu ở cảnh 3.2, lúc tạo cảnh nằm ở Chương 3. Sau đó tác giả dời cảnh sang Chương 5. Lọc danh sách theo Chương 5 phải ra mệnh đề này, lọc theo Chương 3 thì không. Hiện nay ngược lại, vì phép lọc chỉ so Chương đã lưu lúc tạo.

Mệnh đề chỉ lưu cảnh, không lưu Chương (như mệnh đề 2A của dữ liệu mẫu) hiện không ra ở bộ lọc Chương nào. Theo phiếu này, nó ra ở Chương đang chứa cảnh.

## Bất biến

1. **Chương hiện hành của điểm bắt đầu.** Có cảnh bắt đầu, và cảnh có vị trí trong một Chương theo `timeline.v1.narrative_units`, thì là Chương đó. Mọi trường hợp khác là Chương đã lưu, có thể trống.
2. **Lọc và hiện nói như nhau.** `Proposition.chapter` trả về và phép lọc cùng dùng Chương hiện hành, tính ở **một** hàm. Đọc một mệnh đề và đọc danh sách cho cùng giá trị.
3. **Chỉ đọc.** Không ghi lại `start_chapter_id`; tắt Timeline thì hiện lại Chương đã lưu, bật lại thì theo cảnh.
4. **Một ảnh chụp.** Thứ tự kể và mệnh đề đọc trong cùng giao dịch; mỗi lần đọc danh sách gọi `narrative_units` **nhiều nhất một** lần, không gọi theo từng mệnh đề. Không mệnh đề nào trong kết quả có cảnh bắt đầu thì không gọi: Truyện chỉ dùng Chương không phải chịu lỗi đọc Doc của Timeline.
5. **Lỗi thật không bị giấu.** Chỉ `contract.provider_off` được coi là Timeline tắt; lỗi khác trả nguyên cho bên gọi.
6. **Đường ghi dùng Chương đã lưu.** Gửi lại `create_proposition` so với `start_chapter_id` trong hàng, không so với Chương hiện hành, nên cảnh đã dời vẫn gửi lại được.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bắt đầu ở cảnh 3.2, Chương 3 đã lưu, cảnh chưa dời | lọc Chương 3 ra; `chapter` là Chương 3 |
| 2 | Như ca 1, dời cảnh sang Chương 5 | lọc Chương 5 ra, lọc Chương 3 không ra; `chapter` là Chương 5 |
| 3 | Hàng chỉ có cảnh (dữ liệu mẫu 2A) | lọc Chương đang chứa cảnh ra; `chapter` có giá trị |
| 4 | Ca 2 rồi tắt Timeline, bật lại | khi tắt ra ở Chương 3, bật lại ra ở Chương 5; không hàng nào bị ghi |
| 5 | Ca 3 khi Timeline tắt | `chapter` trống, không ra ở bộ lọc Chương nào, vẫn ra khi không lọc |
| 6 | Cảnh chưa có vị trí; cảnh `cut` hoặc ở Lưu trữ; cảnh nằm trong Chương đã Lưu trữ (đều không có trong thứ tự kể) | theo Chương đã lưu; hàng không có Chương lưu thì `chapter` trống |
| 7 | Mệnh đề bắt đầu ở Chương, không có cảnh | như trước |
| 8 | Lọc Chương 5 kèm đang mở và người tham gia | đúng tập giao; vẫn xếp theo thời điểm tạo rồi ID |
| 9 | Có mệnh đề mang cảnh, cổng Timeline trả lỗi khác `contract.provider_off` | trả đúng lỗi đó, không trả danh sách thiếu |
| 10 | Ba mươi mệnh đề có cảnh, đếm số lần bản giả nhận `narrative_units` | 1 |
| 11 | Tạo mệnh đề, dời cảnh sang Chương 5, gửi lại đúng lượt tạo (cùng `op_id`, cùng nội dung) | trả ID cũ, không ghi |
| 12 | Mọi mệnh đề đều bắt đầu ở Chương, cổng Timeline đang lỗi | danh sách đủ, 0 lần gọi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` và bộ thử của nó. Không migration, không lệnh Tauri, không đổi hợp đồng đọc.

## Hợp đồng

- `list_propositions`, `get_proposition` nhận thêm cổng `TimelineProvider` và `&Transaction`, theo đúng khuôn `list_turns` của P-M41. Hai hàm chưa có bên gọi ngoài mô-đun, nên không giữ bản cũ.
- Dùng lại thứ tự kể của P-M41, không viết câu đọc cảnh mới và không import M4.
- Lọc theo Chương sau khi có Chương hiện hành; các điều kiện khác giữ ở SQL.
- `read_one` và mọi đường ghi giữ Chương đã lưu; chỉ hai hàm đọc công khai áp Chương hiện hành lên kết quả. Sửa chú thích của `Proposition.chapter` theo nghĩa mới.
- `get_proposition` đọc mệnh đề trước, thiếu thì vẫn `notfound.object`. `list_propositions` với ngữ cảnh không có trả danh sách rỗng như nay khi không phải gọi cổng.
- Đường đọc có giao dịch từ ngoài N1 thuộc phiếu lệnh Tauri (8C-7).
- `start_of` vẫn trả hai cột đã lưu cho phép kiểm điểm bắt đầu của lượt; quy tắc của lượt không đổi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05.
- **Ngoài miền:** tự sửa Chương đã lưu khi cảnh dời, lượt mất cảnh (8C-4); lọc lượt theo Chương.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Hàm Chương hiện hành, hai hàm đọc
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười hai ca của Bảng ca đạt. Ca 2, 3, 4, 9, 10 đỏ trước khi sửa (ca 9, 10 đỏ vì hàm chưa nhận cổng); các ca còn lại là hồi quy.
- [x] Các ca của P-M40, P-M41 vẫn đạt; chỉ đổi cách gọi hai hàm, không đổi kỳ vọng trừ ca đọc hàng chỉ có cảnh. Được sửa bản giả ở `m06_prop/tests.rs` để `narrative_units` trả `contract.provider_off` khi Timeline tắt.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #817, duyệt vòng 1 Đạt, CI xanh ở `bec6e6a`, gộp `204c877` 25/12)

## Không làm

Giao diện danh sách mệnh đề (8C-8); lệnh Tauri (8C-7); luật và điểm kết thúc (8C-3).

## Bàn giao

- **Đã đọc** 8/8 mục phiếu, 12/12 mục bước đầu, 1/1 Rust, thân PR và bình luận TL của mô phỏng #787. Đọc thêm `m06_prop/mod.rs` phần `create_proposition` (đường gửi lại, Bất biến 6) và hai tệp bộ thử của mô-đun (phiếu sửa bản giả).
- **Đã xong** `get_proposition`, `list_propositions` nhận `&Transaction` và cổng Timeline, trả và lọc theo Chương hiện hành. Quy tắc nằm ở một hàm, `NarrativeOrder::current_chapter`, dùng chung phép tra vị trí cảnh với thứ tự lượt. Cổng chỉ được gọi khi kết quả SQL có mệnh đề mang cảnh, nhiều nhất một lần. `read_one` và đường ghi vẫn dùng Chương đã lưu.
- **Bộ thử** `m06_prop/tests/turns/start_chapter.rs`, đủ 12 ca. Bảng ca và kết quả đỏ, hồi quy ở thân PR.
- **Đổi ở ca cũ** Bản giả P-M40 trả `contract.provider_off` ở `narrative_units` khi Timeline tắt. `proposition_without_a_start_chapter_reads` (P-M41) nay mong Chương đang chứa cảnh.
- **Kiểm** Bộ kiểm đầy đủ ở thân PR.
- **Còn mở** Chưa thử chung với cổng Timeline thật, vì mô-đun không import nhau; ca 6 dựa vào bản giả bỏ cảnh khỏi thứ tự kể. Đường đọc có giao dịch từ ngoài N1 chờ phiếu 8C-7.
- **Tiêu hao** 1 phiên; không có số đo hạn mức.

**Câu hỏi cho chủ dự án:** Không có.
