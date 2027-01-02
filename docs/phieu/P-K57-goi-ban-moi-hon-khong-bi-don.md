# P-K57 · Sao lưu: gói do bản Lilikan mới hơn tạo không bị gọi là hỏng và không bị dọn; một tệp phụ hỏng không chặn sao lưu

- **Tạo lúc** 2027-01-02 19:34 (UTC+07:00)
- **Ảnh hưởng đến** Sao lưu.
- **Bản sửa của** Không có. Câu hỏi 4 của người làm và Nên sửa 1, 3 ở báo cáo duyệt [#1982](https://github.com/nguyenvanhoang0/Lilikan/pull/1982) (P-G59).

- **Làn** A · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G59](P-G59-sao-luu-khi-ban-cu-khong-doc-duoc.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K57`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-G59-sao-luu-khi-ban-cu-khong-doc-duoc.md` | dòng 20–60 | 20–60 | 843 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 1–120 | 1–120 | 439 |

## Mục tiêu

Tác giả cài lùi về bản Lilikan cũ hơn, viết tiếp một tuần. Các gói sao lưu do bản mới tạo còn tốt: Cài đặt ghi «1 bản do Lilikan mới hơn tạo», không ghi «bị hỏng», và lượt sao lưu không dọn chúng. Nay chúng bị xếp là sai nội dung rồi bị xóa theo lượt dọn.

## Bất biến

1. Gói đọc được kê khai mà định dạng mới hơn bản app này thì **không bao giờ** bị dọn hay ghi đè, và không được chọn để phục hồi.
2. Gói đó không tính vào số thế hệ phải giữ: các gói bản này đọc được vẫn đủ số như nay.
3. Không lượt sao lưu nào dừng chỉ vì một tệp phụ có thể dựng lại.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: nơi lưu có ba gói mới hơn, chạy mười lượt | — | ba gói còn nguyên từng byte; các gói bản này tạo giữ đúng số lượng |
| 2 | Cài đặt, biên nhận, màn phục hồi | — | «do Lilikan mới hơn tạo», có ngày; không «bị hỏng»; chọn phục hồi thì câu nói cần cập nhật app |
| 3 | Gói vừa mới hơn vừa thiếu tệp | — | vẫn là «mới hơn», không dọn |
| 4 | Gói sai nội dung thật, cùng định dạng | — | như P-G59 |
| 5 | `coverage.json` không đọc được, thư mục vẫn liệt kê được | — | coi như chưa có dấu, dựng lại, lượt sao lưu chạy |
| 6 | `current.json` không đọc được | giữa lúc dựng lại | chọn lại từ các thế hệ đọc được, lượt chạy; thư mục không liệt kê được thì dừng như nay |
| 7 | Lượt bị ngắt ngay sau khi đổi tên thư mục, chạy lại cùng `job_id` lúc gói của chính nó không đọc được | sau khi đổi tên | trả lỗi đọc, **không** công bố thư mục thứ hai cùng mã; lượt sau chạy bình thường |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; `src-tauri/src/backup/` và bộ thử; `docs/phat-trien/hop-dong/` (một lý do mới, phiếu cho phép); `app/src/lib/features/settings/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/` (chỉ câu chữ ở ca 2); tệp sinh. Không migration.

## Hợp đồng

- Nhận ra «mới hơn» bằng phiên bản định dạng ở kê khai, **trước** khi kiểm nội dung; không suy từ lỗi đọc.
- Ca 7: `rejected` đang giữ đúng `job_id` với lý do không đọc được thì trả lỗi đó ở `publish`.
- Kiểm thêm ca 6 của P-G59 (`still_listed`) có bộ thử đỏ khi hàm luôn trả tốt.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** mở kho của bản mới hơn ([P-K36](P-K36-thuoc-tinh-la-thi-chi-doc.md) và luật sẵn có).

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
