# P-C46 · Nhập gói: kho lớn không phải quét cả kho sau mỗi lô; bản thảo đã thành Chương ở máy khác được hỏi ngay (lõi)

- **Tạo lúc** 2026-12-31 22:50 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói, tự lưu trong lúc nhập.
- **Bản sửa của** Không có. [kiểm định mã nguồn 31/12 21:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/2148.md), mục 1. Đổi cách kiểm mà P-A68 chốt, giữ nguyên độ chặt. TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md). TL sửa 31/12 theo mô phỏng [#1719](https://github.com/nguyenvanhoang0/Lilikan/pull/1719). TL sửa 1/1 theo mô phỏng [#1719](https://github.com/nguyenvanhoang0/Lilikan/pull/1719). TL sửa 1/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0130.md).

- **Làn** A · **Bước** Đợt 5 (10-8) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1719 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md) ([P-A68](P-A68-nhap-goi-muc-dang-luu-tru.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C46`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 270–340 | 270–340 | 174 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 895–920 | 895–920 | 87 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/resume.rs` | dòng 165–195 | 165–195 | 80 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/jobs.rs` | dòng 135–195 | 135–195 | 171 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 398–442 | 398–442 | 130 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/resume.rs` | dòng 140–195 | 140–195 | 176 |

## Mục tiêu

Kho 1.000 Chương, 300.000 mốc lưu: nhập một gói ba Chương không tốn thêm chín giây, và chữ đang gõ không phải chờ lượt nhập. Nay sau mỗi lô, tới khoảng 13 lần một lượt nhập, app quét khóa ngoại của cả kho, mỗi lần khoảng 0,7 giây, trong lúc đang giữ quyền ghi.

## Bất biến

1. Không lô nào có tham chiếu treo được ghi, kể cả khi bị ngắt rồi chạy tiếp.
2. Lỗi vẫn là `io.unreadable` kèm tên bảng, như nay.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | thời gian không theo số mốc lưu của kho; ghi số đo trước và sau |
| 2 | Gói có tham chiếu treo ở lô đầu, lô giữa, lô cuối | — | từ chối đúng lô đó, nêu bảng; không dòng nào của lô ở lại |
| 3 | Tham chiếu treo tự hết trong cùng lô (dòng con trước dòng cha) | — | được, như nay |
| 4 | Chạy tiếp lượt nhập dở | giữa hai lô | kiểm như lượt đầu |
| 5 | Kho đã có sẵn một tham chiếu treo ở phần không liên quan tới gói | — | nhập được, kể cả khi chạy tiếp sau khi ngắt; không báo gì, vì muốn biết thì phải quét cả kho. Nay cả lượt bị từ chối |
| 5b | Kho có tham chiếu treo cũ **và** gói cũng treo | — | từ chối, nêu đúng bảng của lô: lấy mọi dòng treo, trừ những dòng vẫn còn sau khi quay lui |
| 6 | Tự lưu trong lúc nhập ở kho lớn | — | không chờ quá thời gian của một lô |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `n1_vault/jobs.rs`, `n1_vault/storage/mod.rs` (một đường chốt giao dịch riêng cho việc nền) và bộ thử. Không migration, không lệnh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Để SQLite tự từ chối lúc chốt lô:** kết nối ghi đã bật khóa ngoại, tham chiếu treo thì `COMMIT` báo lỗi. Chỉ khi bị từ chối mới quét để tìm tên bảng, rồi quay lui và trả `io.unreadable`. Không đọc `SQLITE_DBSTATUS_DEFERRED_FKS`: `rusqlite` 0.39 chưa mở, mà lõi cấm `unsafe`.
- `Transaction::commit` của `rusqlite` tự quay lui khi lỗi nên không quét được nữa: đường chốt riêng gọi `COMMIT` trên kết nối, bị từ chối vì khóa ngoại thì quét lúc giao dịch còn mở, rồi mới quay lui. Vẫn cập nhật mốc ghi và báo cho người theo dõi như `write`.
- Bỏ phép quét ở `resume.rs`; đổi kỳ vọng đúng một ca ở `import/tests/resume.rs`, kể ở Bàn giao.
- [P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md) (#1650), [P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md) (#1652) cùng sửa phần nhập: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** dọn lịch sử tự lưu ([P-G70](P-G70-don-lich-su-chay-that.md)).

## Phần 2 · Bản thảo đã thành Chương ở máy khác: hỏi ngay ở lượt nhập đầu

Từ lượt duyệt [#1652](https://github.com/nguyenvanhoang0/Lilikan/pull/1652) ([P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md)), lỗi có từ trước. Một commit riêng; phạm vi: `n1_vault/import/`, `n2_library/drafts.rs`.

| # | Tình huống | Được |
|---|---|---|
| 1 | Bản thảo có ở cả hai máy; máy xách tay tạo Chương từ nó rồi viết thêm; nhập gói ở nhà lần đầu | xem trước có mục đó để chọn. Nhận thì thành Chương, đủ chữ. Nay Chương vào mà chưa gắn bài, báo mục chưa xử lý, nhập lại cùng gói mới chọn được |
| 2 | Bản thảo ở nhà cũng đã sửa | hai lựa chọn như Chương khác nhau; «Giữ bản máy này» thì vẫn là bản thảo, không có Chương rỗng |
| 3 | Bản thảo ở nhà đang ở Lưu trữ | theo luật Lưu trữ sẵn có, không có Chương rỗng |
| 4 | Ngắt giữa lượt, nhập lại cùng gói | một Chương, không hỏi lại mục đã nhận |

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 có số đo ở kho 300.000 mốc.
- [ ] Bộ thử nhập gói đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cỡ lô.

## Bàn giao

Điền trước khi mở PR.
