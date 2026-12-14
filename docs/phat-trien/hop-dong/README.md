# Lilikan · Hợp đồng giao tiếp và bộ mẫu

- **Tạo lúc** 2026-12-14 09:41 (UTC+07:00)
- **Ảnh hưởng đến** [P-C12](../../phieu/P-C12-tim-co-dau-khong-dau-dung-unicode.md#bảng-ca) và [P-C15](../../phieu/P-C15-mo-dung-ban-va-doan-tu-ket-qua-tim.md) dùng chung bộ truy vấn tìm mẫu thay cho đáp án tự đặt; [CI](../../../.github/workflows/kiem.yml) chạy thêm `kiem_tim_mau.py`.
- **Bản sửa của** Không có.

Thư mục này giữ hợp đồng giao tiếp v0 (`lenh_nen_v0.toml`, `loi.toml`, kiểm bằng `kiem_hop_dong.py`), hợp đồng đọc (`doc/`, `json/`, `gia/`) và các bộ mẫu dùng chung (`mau-bo-tep/` với `kiem_bo_tep.py`, `mau-tim/` với `kiem_tim_mau.py`).

## Bộ truy vấn tìm mẫu (P-D04)

`mau-tim/kho_mau.json` là kho giả 3 Truyện, 12 Doc: chữ NFC, NFD, không dấu, dấu chồng, emoji ZWJ, ký tự ngoài BMP, khoảng trắng không ngắt, cụm vắt hai đoạn, một Doc dời đã lập lại chỉ mục và một Doc dời chưa bắt kịp, Doc hai nhánh, chữ đang soạn IME, revision chờ lập chỉ mục. Mỗi `doan` là tip bản chính đã lập chỉ mục. `mau-tim/truy_van_mau.json` có 42 truy vấn `TM-01`…`TM-42`, mỗi truy vấn ghi `ca_c12` (nhóm ca P-C12), `pham_vi` (`kho`, `truyen` hoặc `doc`, `trang_thai` mặc định `hien_hanh`, `truoc_doi` đặt Doc đã dời về Truyện cũ) và `ket_qua_mong_doi` là danh sách `{doc_id, doan, offset_utf16}`. `kiem_tim_mau.py` tính lại mọi đáp án chỉ bằng thư viện chuẩn và [bo_dau.py](../sqlite/bo_dau.py) phiên bản 1, trên bản truy vấn đã bỏ đáp án, rồi mới so. Quy tắc khớp theo 17 §6.8 và `search_query`: truy vấn có dấu so khóa NFC gập hoa thường, không dấu so khóa `bo_dau`; tách từ như `unicode61`; cụm nằm trong một đoạn; mỗi đoạn một kết quả, offset UTF-16 của lượt khớp đầu trên đoạn gốc. Thứ tự: khi tìm không dấu, đoạn khớp cả khóa có dấu đứng trước, rồi theo vị trí trong kho. Tiêu đề không trúng truy vấn nào (bộ kiểm chặn), nên bộ thử nạp cả tiêu đề vẫn dùng được đáp án. Thêm truy vấn: ghi đáp án tính tay rồi chạy `python3 kiem_tim_mau.py`; lệch thì đếm lại, không chép đầu ra của bộ kiểm.
