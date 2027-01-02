# P-K57 · Sao lưu: gói do bản Lilikan mới hơn tạo không bị gọi là hỏng và không bị dọn; một tệp phụ hỏng không chặn sao lưu

- **Tạo lúc** 2027-01-02 19:34 (UTC+07:00)
- **Ảnh hưởng đến** Sao lưu.
- **Bản sửa của** Không có. Câu hỏi 4 của người làm và Nên sửa 1, 3 ở báo cáo duyệt [#1982](https://github.com/nguyenvanhoang0/Lilikan/pull/1982) (P-G59). TL sửa 2/1 theo mô phỏng [#2034](https://github.com/nguyenvanhoang0/Lilikan/pull/2034).

- **Làn** A · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #2034, cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G59](P-G59-sao-luu-khi-ban-cu-khong-doc-duoc.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K57`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-G59-sao-luu-khi-ban-cu-khong-doc-duoc.md` | dòng 20–60 | 20–60 | 843 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 1–120 | 1–120 | 440 |

## Mục tiêu

Tác giả cài lùi về bản Lilikan cũ hơn, viết tiếp một tuần. Các gói sao lưu do bản mới tạo còn tốt: Cài đặt ghi «Một bản do Lilikan mới hơn tạo: 28/12», không ghi «bị hỏng», và lượt sao lưu không dọn chúng. Nay chúng bị xếp là sai nội dung rồi bị xóa theo lượt dọn.

## Bất biến

1. Gói đọc được kê khai mà định dạng mới hơn bản app này thì **không bao giờ** bị dọn hay ghi đè, và không được chọn để phục hồi.
2. Gói đó không tính vào số thế hệ phải giữ: các gói bản này đọc được vẫn đủ số như nay.
3. Không lượt sao lưu nào dừng chỉ vì một tệp phụ có thể dựng lại.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: nơi lưu có ba gói mới hơn, chạy mười lượt | — | ba gói còn nguyên từng byte; các gói bản này tạo giữ đúng số lượng |
| 2 | Cài đặt, biên nhận, hộp chọn bản để phục hồi (`RestoreDialog`) | «Một bản do Lilikan mới hơn tạo: …», «3 bản do Lilikan mới hơn tạo: …», cùng khuôn câu của P-G59; không «bị hỏng». Ở hộp phục hồi bản đó có trong danh sách kèm ngày, **không chọn được**, lý do hiện sẵn «Cập nhật Lilikan để dùng.». Đóng app mở lại vẫn nói vậy |
| 3 | Gói vừa mới hơn vừa thiếu tệp; `publication.json` đổi dạng nên không đọc theo kiểu cũ | vẫn là «mới hơn», không dọn; không có ngày thì bỏ ngày |
| 4 | Gói sai nội dung thật, cùng định dạng | — | như P-G59 |
| 5 | `coverage.json` không đọc được, thư mục vẫn liệt kê được | — | coi như chưa có dấu, dựng lại, lượt sao lưu chạy |
| 6 | `current.json` không đọc được | giữa lúc dựng lại | chọn lại từ các thế hệ đọc được, lượt chạy; thư mục không liệt kê được thì dừng như nay |
| 6b | Trên Windows tệp phụ bị khóa nên không thay được; lỗi lập trình lúc đọc tệp phụ | trả lỗi nơi lưu như nay; `internal.bug` đi thẳng ra ngoài, không bị nuốt thành «chưa có dấu» |
| 7 | Lượt bị ngắt ngay sau khi đổi tên thư mục, chạy lại cùng `job_id` lúc gói của chính nó không đọc được | sau khi đổi tên | trả lỗi đọc, **không** công bố thư mục thứ hai cùng mã; lượt sau chạy bình thường |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; `src-tauri/src/backup/` và bộ thử; `docs/phat-trien/hop-dong/` (một lý do mới, phiếu cho phép); `app/src/lib/features/settings/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/` (ca 2); tệp sinh. Không migration.

## Hợp đồng

- Nhận ra «mới hơn» bằng `check_reader_version` trên `manifest.json`, **trước** khi so `manifest_hash`, trước `verify_backup_package`, và cả khi `publication.json` không đọc được. Lý do mới `format_newer` có ở cả ba chỗ: lúc liệt kê, kết quả kiểm ở biên nhận, và `unreadable[].reason` của `vault_backup_list`.
- `countable` không đếm gói này; số thế hệ kế tiếp vẫn tính nó để không trùng số.
- Ca 7: `Rejected` giữ thêm lỗi gốc; `rejected` có đúng `job_id`, với bất kỳ lý do nào, thì `publish` trả lỗi đó.
- Ca 5, 6: chỉ bỏ qua tệp phụ khi thư mục vẫn liệt kê được (`still_listed`). `prune` vẫn dừng nếu không xác nhận được `current.json` vừa ghi.
- Kiểm thêm ca 6 của P-G59 (`still_listed`) có bộ thử đỏ khi hàm luôn trả tốt.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** màn hỏi khi chọn một thư mục chưa có trong sổ (`VaultQuestion`) và thanh trạng thái, giữ như nay; kê khai của bản sau này bỏ hẳn `min_reader_format_version`; mở kho của bản mới hơn ([P-K36](P-K36-thuoc-tinh-la-thi-chi-doc.md) và luật sẵn có).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi số thế hệ được giữ.

## Bàn giao

Điền trước khi mở PR.
