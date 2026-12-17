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
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sao chép nội dung (mỗi mô-đun tự chép bảng của mình); giao diện; lệnh Tauri.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 4/4 mục phiếu + 1/1 mục Rust. Đọc thêm phạm vi và nghiệm thu của P-A34, `SO_HUU.toml`, sổ chủ bảng, DDL `objects`/`scopes`, các đoạn danh mục liên quan, khung Bàn giao, danh sách tự duyệt L2 và mẫu PR để đối chiếu chủ ghi, mã, kiểm và bàn giao. Đối chiếu chữ ký và đoạn liên quan của sổ đối tượng, giao dịch kho, vòng đời Lưu trữ và codec gói để dùng lại đúng điểm nối. Đọc bù đầu dòng MHT-01 sau commit nhận phiếu do đầu ra bị cắt, trước mã triển khai. Xem quyết định mở phiếu trên PR #337 và Điểm nối của P-M17.
- **Đã xong** N2 thêm, gỡ và liệt kê quan hệ theo hai chiều với tình trạng hiện tại của bản gốc. N1 ghi năm loại dấu nguồn, chống trùng theo đích và `operation_id`, đọc toàn bộ dấu của đích. Mã tại `c85542b`.
- **Kiểm** Sáu ca `a34_` đỏ với chữ ký tạm trên mã cũ, xanh khi có ca dùng. `quick_check.py`, fmt, clippy, cargo test, các bộ kiểm Python và pnpm check/lint/format đều đạt. Kết quả CI trên PR #354.
- **Tự kiểm §4** Đã đọc quyết định trên phiếu và PR. Ca Lưu trữ chạy thao tác thật trước lượt thêm mới. Ca hủy thấy cả hai hàng trong giao dịch trước khi trả lỗi rồi đọc được 0 hàng sau hủy. Bất biến nằm ở kiểm phạm vi và câu SQL chống trùng. Sáu hành vi nghiệm thu của phiếu đã có mã và bộ thử.
- **Còn mở** P-M17 và P-M27 (dự kiến) nối ca dùng vào mô-đun sở hữu.
- **Tiêu hao** 1 phiên. Phiên này không có số đo tỷ lệ hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

- Sổ chủ bảng đánh dấu `provenance` đóng gói theo phạm vi. Codec gói hiện bỏ qua bảng này. Có giao phiếu kiểm bảo toàn dấu nguồn qua sao lưu và phục hồi trước khi nối P-M17?
- Hàm liệt kê giữ `&Transaction` theo phiếu. Khi nối P-M17 vào luồng chỉ đọc, có cần mở điểm nối giao dịch đọc cho mô-đun? `Vault::read` hiện trao `&Connection`.
