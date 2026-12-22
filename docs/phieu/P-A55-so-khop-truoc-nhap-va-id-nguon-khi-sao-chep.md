# P-A55 · Nhập gói: so khớp trước khi ghi và ID gốc khi Sao chép

- **Tạo lúc** 2026-12-22 10:29 (UTC+07:00)
- **Ảnh hưởng đến** [P-M35](P-M35-codec-goi-timeline.md) (#528, điểm A và B), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md) (#546, điểm 2), mọi codec nạp gói.
- **Bản sửa của** Không có. Chủ dự án chốt tách 21/12 19:29 trên #528; #546 dùng chung điểm nối này (22/12 09:18). Cho viết phiếu 22/12 10:28.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-A46](P-A46-ban-ghi-con-khac-va-tham-chieu-long.md), [P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md) đã gộp); **Mở khóa** [P-A56](P-A56-kiem-neo-nguon-va-giu-ban-kho-cho-codec.md), [P-M35](P-M35-codec-goi-timeline.md), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md)

## Mục lục đọc

**6 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A55`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 90–192 | 90–192 | 552 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/parents.rs` | dòng 76–88 | 76–88 | 44 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 60–129 | 60–129 | 199 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/modules.rs` | dòng 45–289 | 45–289 | 707 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/children.rs` | toàn tệp | 1–169 | 545 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 77–126 | 77–126 | 213 |

## Mục tiêu

Kho có cảnh «Bến Gió» đã đổi tên thành «Bến Gió đêm», gói mang tên cũ. Xem trước nêu xung đột ở đúng cảnh đó; nhập mà chưa chọn thì dừng bằng `conflict.state`, không ghi gì. Chọn Sao chép: codec biết cảnh mới được chép từ cảnh nào nên cấp ID con ổn định, chạy lại cùng việc ra cùng ID.

## Nguyên nhân

`module_matches` gọi `codec.verify` để biết bản ghi có giống không. `verify` cũng là bước kiểm sau nạp, và ở M4, M9 bước này cố ý chỉ kiểm dấu vết bắt buộc vì dữ liệu đã được hòa giải. Một hàm giữ hai nghĩa nên khác biệt thật bị coi là giống.

## Bất biến

1. **Tách hai câu hỏi.** `RestoreCodec` có thêm phép «bản ghi này có giống bản ở kho không», mặc định gọi `verify` rồi đổi `io.unreadable` thành «khác» như `module_matches` hiện nay. `verify` chỉ còn nghĩa kiểm sau nạp.
2. **Một phép cho cả hai đường.** Xem trước và nhập dùng cùng phép này, cho cả bản ghi độc lập (cảnh) lẫn nhóm con theo cha (Arc). Hai đường không được kết luận khác nhau trên cùng kho và gói.
3. **Xem trước báo bản ghi độc lập.** Bản ghi mô-đun có dòng `objects` riêng mà khác gói thì mục tương ứng ở `matches` có `can_reuse = false` và `conflict.state`, như nhóm con hiện nay.
4. **Dừng trước khi ghi.** Khác mà chưa có quyết định: nhập trả `conflict.state`, không dòng nghiệp vụ nào được ghi (khi `allow_partial = false`).
5. **ID gốc chỉ có khi Sao chép.** `ImportLoadContext` cho tra ID nguồn theo ID đích, chỉ với bản ghi tác giả chọn Sao chép. Phục hồi, nhập lần đầu và nhập giữ ID trả «không có».
6. **Ổn định khi chạy lại.** Cùng `job_id` sau khi ngắt cho cùng cặp nguồn, đích.
7. **Codec cũ không đổi.** Không đổi chữ ký phương thức đang có. Codec M1, M2, M10 không ghi đè thì kết quả giữ nguyên.

## Bảng ca

Codec giả có một loại bản ghi độc lập và một loại con; `verify` của nó chỉ kiểm dấu vết, phép so khớp kiểm đủ trường.

| # | Tình huống | Được |
|---|---|---|
| 1 | Bản ghi độc lập khác tên, chưa chọn | xem trước có `conflict.state` ở đúng ID; nhập `conflict.state`; đếm hàng không đổi |
| 2 | Con khác tên, chưa chọn | xung đột ở cha, `child_records`; không ghi |
| 3 | Giống hệt, nhập hai lần | `reuse`, không ghi thêm |
| 4 | Như ca 1, Giữ bản kho; Lấy bản gói | giữ tên ở kho; theo tên gói |
| 5 | Chỉ khác một cờ, bản ghi không có con | vẫn báo khác |
| 6 | Codec không ghi đè phép so khớp | kết quả như trước phiếu |
| 7 | Phép so khớp trả lỗi đọc kho | lỗi truyền nguyên, không coi là khác |
| 8 | Sao chép một bản ghi | codec tra được ID gốc; bản gốc ở kho giữ nguyên |
| 9 | Như ca 8, ngắt sau lô nạp rồi chạy lại cùng `job_id` | cùng ID đích, cùng ID con, một bản chép |
| 10 | Phục hồi; nhập lần đầu; nhập giữ ID | không có ID gốc |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs`, bộ thử của hai thư mục. Không sửa mô-đun nào.

## Hợp đồng

- Tên phương thức do người làm đề xuất ở kế hoạch. Không lệnh, không mã lỗi mới, không đổi hình dạng `ImportPreview`.
- Bốn ca đỏ ở `m04_tl/tests/exchange/round_one.rs` của #528 (`arc_title`, `scene_title`, `copy_children`, `forged_binding`) không chép sang đây; P-M35 chạy lại chúng sau khi phiếu này và [P-A56](P-A56-kiem-neo-nguon-va-giu-ban-kho-cho-codec.md) gộp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- Ngoài miền: kho bị tiến trình khác sửa giữa xem trước và nhập (đã chặn bằng khóa kho).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Phép so khớp ở xem trước và nhập
- [x] ID gốc khi Sao chép
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ca của Bảng ca đạt; ca 1, 2, 5, 8, 9 đỏ trước khi sửa.
- [x] Bộ thử P-A45, P-A46, P-A48 và codec M2, M10 đạt, không sửa kỳ vọng.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Kiểm neo và kết quả Giữ bản kho của Doc ([P-A56](P-A56-kiem-neo-nguon-va-giu-ban-kho-cho-codec.md)); cách M4 cấp ID con, cách M9 chọn đích mặc định (thuộc #528, #546).

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 tiếp tục, 6/6 mục phiếu, 1/1 Rust. Ngoài mục lục đã đọc mẫu PR, SO_HUU, mã lỗi, quyết định #559 và phần liên quan trong import/{apply,reconcile,parents,preview,records}, package/{objects,reader/identity}, các thử nghiệm outside_package, resume, parent_children, same_parent và M2 package_tests để xác định biên ghi, khóa, điểm ngắt và kỳ vọng cũ.
- **Đã xong** Đáp ứng cả hai điều kiện [duyệt kế hoạch](https://github.com/nguyenvanhoang0/Lilikan/pull/559#issuecomment-7941862413).
  1. Ca 1, 2, 5, 7 đối chiếu đầu vào đã ánh xạ, ID, lỗi và kho trước/sau, kể cả chương mới trước lô mô-đun. Ca 5 không có nhóm con. Ca 4 dùng hai kho và thay tại chỗ theo P-A48. Hậu kiểm chạy riêng. Dùng `ImportComparison` thay cho bool trong đề xuất để phân biệt `Different` (chặn trước ghi) với `LegacyDifference` (codec mặc định giữ biên nhận P-A48, M2).
  2. Ca 8–10 quan sát `copy_source_id` khi nạp, ngắt sau lô lõi và sau lô codec, mở lại và tiếp tục cùng việc, đối chiếu biên nhận, ID cha/con và số hàng. Chỉ bản được chọn trực tiếp có nguồn. Con đi theo cha, nhập lần đầu và thay cùng ID không có nguồn. Phục hồi dùng `load` không có ngữ cảnh nhập.
- **Kiểm** Ở 00f12132, 8 thử nghiệm đỏ (ca 1, 2, 4, 5, 7, 8 và hai điểm ngắt ca 9). Hồi quy xanh cho nhập trùng, mặc định và phục hồi. Sau sửa 10/10 đạt, kiểm nhanh 6/6. Bộ đầy đủ đạt, gồm P-A45/46/48, M2 và M10. Dùng bộ công cụ sẵn trong workspace vì setup thiếu sudo.
- **Còn mở** Không còn (PR #559, Hà Đạt vòng 1, CI 5/5 sau một lần chạy lại Windows, gộp `78f6b24` 22/12). Nên sửa của vòng 1 (ca 7: cha khớp, con lỗi `db.busy`) để lượt bổ sung bộ thử. Neo nguồn và Giữ bản kho của Doc thuộc P-A56.
- **Tiêu hao** 2 phiên. Hệ thống không hiện % hạn mức 5 giờ trước/sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn.
