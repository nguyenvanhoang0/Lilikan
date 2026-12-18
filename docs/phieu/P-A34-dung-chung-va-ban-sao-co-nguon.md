# P-A34 · Thư viện: tham chiếu Dùng chung và ghi dấu nguồn khi sao chép

- **Tạo lúc** 2026-12-17 20:20 (UTC+07:00)
- **Ảnh hưởng đến** [P-M17](P-M17-y-tuong-pham-vi-dich-dung-vong-doi.md) (ý tưởng Dùng chung và bản sao), phiếu Wiki theo phạm vi (P-M27, dự kiến), bộ danh sách mặc định Chép hoặc Tham chiếu ([P-T12](P-T12-thiet-ke-cai-dat-con-lai.md) mục 3).
- **Bản sửa của** Không có. Tách 17/12: `scope_shared_refs` (N2) và `provenance` (N1) chưa có ca dùng ghi.

- **Làn** A · **Bước** Đợt 3 (7A, 7B) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** không; **Mở khóa** P-M17, P-M27 (dự kiến)

## Mục lục đọc

**4 mục · khoảng 800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A34`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 2.2. Định danh, phạm vi và dữ liệu Dùng chung | 39–51 | 462 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 76–82 | 76–82 | 259 |
| 3 | `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql` | dòng 83–90 | 83–90 | 37 |
| 4 | `docs/phat-trien/sqlite/workspace/nen/0001_n1_kho.sql` | dòng 110–125 | 110–125 | 82 |

## Mục tiêu

Mô-đun dùng một bản gốc ở Thư viện trong một Truyện mà không chép (tham chiếu), hoặc chép thành bản độc lập có ghi nguồn. Kiểm bằng: ý tưởng X ở Thư viện được Truyện A và B tham chiếu; danh sách «nơi đang dùng X» ra A, B; bản sao của X trong Truyện C có ID mới và dấu nguồn `copy` trỏ X.

## Phạm vi sửa

`foundation/n2_library/` (tệp mới cho tham chiếu Dùng chung) và `foundation/n1_vault/` (tệp mới ghi dấu nguồn). Hai phần là ngoại lệ có chủ đích: ghi lý do trong PR. Không đổi DDL, lệnh Tauri.

## Hợp đồng

- **Tham chiếu (N2)** nhận `&Transaction`: thêm `(using_scope_id, object_id, object_kind)`; gỡ; liệt kê theo phạm vi dùng; liệt kê phạm vi đang dùng một đối tượng. Bản gốc phải thuộc phạm vi Thư viện, phạm vi dùng là Truyện; khác thì `input.invalid`. Thêm lần hai cùng cặp: không lỗi, không thêm hàng. Bản gốc Lưu trữ: vẫn liệt kê kèm tình trạng, không thêm mới (`conflict.state`).
- **Dấu nguồn (N1)** nhận `&Transaction`: ghi một hàng `provenance` cho `copy`, `move`, `import`, `branch`, `merge` với đích, nguồn (đối tượng, loại, revision nếu có), `operation_id`; đọc nguồn của một đích. Cùng `operation_id` và đích gửi lại: không thêm hàng.
- Không phát sự kiện mới.

## Miền hỗ trợ

Chỉ các mã MHT. **Ngoài miền:** tham chiếu giữa hai Truyện (không qua Thư viện), quyền theo Quyển, nhánh phụ.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Tham chiếu Dùng chung
- [x] Dấu nguồn
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] X ở Thư viện, tham chiếu từ A và B: nơi dùng X ra A, B; danh sách của A có X.
- [x] Tham chiếu X từ A lần hai: một hàng.
- [x] Tham chiếu một đối tượng thuộc Truyện B từ A: `input.invalid`.
- [x] X Lưu trữ: tham chiếu cũ còn liệt kê kèm tình trạng; tham chiếu mới bị từ chối.
- [x] Ghi dấu nguồn `copy` X → Y; gửi lại cùng `operation_id`: một hàng; đọc nguồn của Y ra X.
- [x] Bên gọi hủy giao dịch: không còn hàng nào.
- B1 (MHT-02/05) chuyển sang [P-M32](P-M32-codec-y-tuong-trong-goi.md) (quyết định TL 18/12). Ca sao lưu và phục hồi Truyện B phải giữ tham chiếu và đủ dữ liệu của Ý tưởng X ở Thư viện. Ca đỏ chờ P-M32.
- B2 (MHT-02/05) chuyển sang [P-A37](P-A37-dau-nguon-va-tham-chieu-dung-chung-qua-goi.md) (quyết định TL 18/12). Ca phục hồi gói Truyện chứa bản sao Y phải giữ dấu `copy`, ID và loại của nguồn X, kể cả khi X nằm ngoài gói. Ca đỏ chờ P-A37.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (B3).
  - Lần kiểm trước, job Lõi Rust Windows hết giờ ở `b33_native_close_latency`. Kết quả của đầu nhánh xem trong Checks của PR #354. Lỗi nhóm Tauri áp dụng quy tắc tạm 18/12 tại [duyet-pr.md §1](../quy-trinh/duyet-pr.md#1-máy-kiểm).

Luồng tham chiếu Ý tưởng Dùng chung của P-M17 chỉ bật cho tác giả sau khi cả P-M32 và P-A37 đã gộp.

## Không làm

Sao chép nội dung (mỗi mô-đun tự chép bảng của mình); giao diện; lệnh Tauri.

## Bàn giao

- **Đã đọc** 6/6 mục bước + 4/4 mục phiếu. Đọc thêm phạm vi và Nghiệm thu của P-A34, đoạn phụ thuộc và nghiệm thu trong P-M32/P-A37, và `duyet-pr.md` §1 để đối chiếu việc chuyển ca, cổng P-M17 và quy tắc CI Windows của quyết định TL 18/12.
- **Đã xong** Rebase lên `4f2a94a`. Chuyển B1 sang P-M32, B2 sang P-A37 theo #375. Hai hồi quy tại `f654c2b` bảo toàn việc đọc dấu nguồn cũ và mở lại Truyện chỉ có tham chiếu Dùng chung. Hàm tạo lỗi dùng chung theo #324.
- **Kiểm** Tám ca `a34_` đạt. Fmt, clippy, cargo test (1.037 đạt, 3 bỏ qua theo bộ thử), các bộ kiểm Python và pnpm check/lint/format đều đạt cục bộ. Kết quả CI của đầu nhánh xem ở Checks trên PR #354.
- **Tự kiểm §4** Đã đọc các quyết định TL. Giữ bằng chứng từ `cargo test -p lilikan-core a34_review_open_`: B1 đỏ khi kiểm gói trước công bố sau khi thêm tham chiếu vì thiếu bản ghi trao đổi, B2 phục hồi được Y rồi đọc 0 dấu nguồn. Hai ca chờ phiếu nhận việc để kiểm trọn bất biến về phụ thuộc của gói và dấu nguồn với X ngoài gói. Đối chiếu nơi gọi cho thấy P-A34 hiện chỉ cung cấp hàm lõi.
- **Còn mở** P-M17 chỉ bật luồng tham chiếu Ý tưởng Dùng chung sau khi cả P-M32 và P-A37 gộp. Điểm đọc `&Connection` thuộc lượt tích hợp luồng chỉ đọc của P-M17. B3 theo quy tắc tạm CI Windows tới khi P-B52 gộp.
- **Tiêu hao** 3 phiên có sửa phiếu. Chưa có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
