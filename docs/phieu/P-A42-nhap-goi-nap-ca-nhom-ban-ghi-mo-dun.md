# P-A42 · Nhập gói nạp cả nhóm bản ghi của một mô-đun

- **Tạo lúc** 2026-12-19 14:10 (UTC+07:00)
- **Ảnh hưởng đến** codec gói mọi mô-đun ([P-M32](P-M32-codec-y-tuong-trong-goi.md), [P-M34](P-M34-codec-goi-wiki.md), [P-M35](P-M35-codec-goi-timeline.md), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md)), lệnh `vault_import` (P-B24).
- **Bản sửa của** [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md). Mô phỏng P-M35 ([#411](https://github.com/nguyenvanhoang0/Lilikan/pull/411)) chỉ ra: đường nhập gọi `codec.load` cho **từng bản ghi một** (`import/apply.rs:444-451`), theo thứ tự chuỗi JSON (`snapshot.rs:205`), trong khi đường dựng lại gọi `load` một lần cho cả nhóm. Codec có bản ghi phụ thuộc nhau (cảnh trỏ Timeline, gộp hồ sơ trỏ hồ sơ) có thể vỡ khóa ngoại khi nhập. Chủ dự án đồng ý 19/12 14:04.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** S · **Hạng** Cơ chế · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** gỡ yêu cầu «bản ghi tự đủ, thứ tự bất kỳ» khỏi P-M34, P-M35

## Mục lục đọc

**3 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A42`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 100–120 | 100–120 | 68 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 380–480 | 380–480 | 308 |
| 3 | `docs/phieu/P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md` | Bất biến | 30–42 | 570 |

## Mục tiêu

Codec giả có hai bản ghi `parent` và `child` (child có khóa ngoại tới parent); chuỗi JSON của `child` đứng trước. Nhập gói vào kho khác: nạp đủ cả hai, không lỗi khóa ngoại. Hiện đường nhập nạp `child` trước và vỡ khóa ngoại.

## Bất biến

1. Với mỗi mô-đun, đường nhập gọi `codec.load` và `codec.verify` **một lần cho cả nhóm** bản ghi được nạp (các mục `take_incoming`, bản sao, mục mới), như đường dựng lại.
2. Quyết định hòa giải từng mục (P-A25: `reuse`, `keep_local`, `take_incoming`, `copy`, chưa chọn) và biên nhận từng mục (`op_item_results`) giữ nguyên: mục bỏ qua không vào nhóm; biên nhận vẫn ghi theo từng mục.
3. Lỗi ở nhóm rollback cả lượt nhập như hiện nay; thử lại cùng `job_id` (P-A26) cho cùng kết quả.

## Bảng ca

| # | Gói | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | nạp đủ, không lỗi khóa ngoại |
| 2 | Như ca 1, `child` chọn `keep_local`, `parent` mới | chỉ `parent` vào nhóm; biên nhận hai mục đúng |
| 3 | Nhóm có một bản ghi `load` lỗi | rollback cả lượt, không biên nhận dở |
| 4 | Thử lại cùng `job_id` sau ngắt | cùng kết quả (hồi quy P-A26) |
| 5 | Codec Wiki giả cũ một bản ghi mỗi hồ sơ | không đổi hành vi (hồi quy P-A25) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/` và bộ thử.

## Hợp đồng

Không đổi trait `RestoreCodec`, lệnh, mã lỗi.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Nạp theo nhóm
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Năm ca của Bảng ca đạt; ca 1 đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi trait codec; codec mô-đun.

## Bàn giao
