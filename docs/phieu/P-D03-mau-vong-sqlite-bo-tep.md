# P-D03 · Mẫu vòng SQLite ↔ bộ tệp

- **Làn** D · **Bước** Đợt 2 (2a) · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** P-T01, P-T02 (đã xong); **Mở khóa** P-A17 (ca đối chiếu vòng), P-A18 (gói mẫu để nhập); cùng chốt ví dụ round-trip với P-A15

## Mục lục đọc

**5 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D03`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.2. Định dạng gói theo lô | 542–587 | 609 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 602–619 | 725 |
| 3 | `docs/phieu/P-D05-bo-chuoi-unicode-mau.md` | Mục tiêu | 20–23 | 65 |
| 4 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 5 | `crates/lilikan-core/src/foundation/n4_versions/content.rs` | toàn tệp | 1–310 | 1.010 |

Ngoài bảng: `docs/phat-trien/sqlite/unicode_mau.json` và `docs/phat-trien/sqlite/kiem_tra.py` (chỉ để theo cùng kiểu: tệp mẫu JSON, đáp án tính độc lập, bộ kiểm Python chạy trong CI); `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` để lấy ID và nội dung có sẵn.

## Mục tiêu

Một **gói mẫu hoàn chỉnh** đúng định dạng phiên bản 2 (17 §7.2) cùng **bộ kiểm độc lập bằng Python** (chỉ thư viện chuẩn), để P-A15, P-A17, P-A18 có đáp án không do chính mã Rust của chúng tạo ra. Kiểm bằng: `python3 docs/phat-trien/hop-dong/kiem_bo_tep.py` đạt trên gói mẫu và báo lỗi đúng tệp trên từng bản gói hỏng cố ý.

## Phạm vi sửa

`docs/phat-trien/hop-dong/mau-bo-tep/` (gói mẫu và gói hỏng cố ý), `docs/phat-trien/hop-dong/kiem_bo_tep.py`; thêm một dòng gọi bộ kiểm này vào `tools/` hoặc CI theo cách `kiem_hop_dong.py` đang chạy (xem `.github/workflows/kiem.yml`, chỉ thêm một bước). Không chạm `crates/`, `src-tauri/`, `app/`, DDL.

## Hợp đồng

Không đổi. Phiếu này **đọc** định dạng ở 17 §7.2 và bốn số `[goi]`; không thêm mã, số, tên.

## Nội dung cần làm

1. **Gói mẫu `mau-bo-tep/goi-truyen/`:** một Truyện 2 Quyển, 3 Chương, 4 revision (có một revision dùng chung blob với revision khác), 3 ảnh (hash thật tính từ byte mẫu nhỏ), một hồ sơ Wiki, một mục Dùng chung. Có `manifest.json`, `records/core`, `records/documents`, `records/modules/wiki`, `records/references`, `records/assets`, `content/`, `assets/<hai ký tự đầu>/<sha256>`, `readable/`. Tên và nội dung có dấu chồng (ấ ầ ắ ằ ế ề ố ồ), NFC và NFD, lấy từ `unicode_mau.json`.
2. **Hai gói phụ:** `goi-hai-lo/` có đủ bản ghi để chia 2 lô (dùng ngưỡng `lo_ban_ghi` làm tham số của bộ kiểm, gói mẫu hạ ngưỡng xuống 4 bản ghi để thành 2 lô; ghi rõ ngưỡng đã hạ) và `goi-codec-la/` có một codec `xyz` lạ.
3. **Gói hỏng cố ý `hong/`**, mỗi thư mục một lỗi, tên thư mục là tên lỗi: `sua-1-byte-lo`, `thieu-1-anh`, `hash-sai-trong-manifest`, `khoa-noi-dung-khong-co-dong`, `dong-noi-dung-thua`, `revision-tro-khoa-la`, `duong-dan-tuyet-doi`, `format-version-3`.
4. **Bộ kiểm `kiem_bo_tep.py`:** đọc manifest, kiểm mọi hash SHA-256 (tính độc lập), `content_key` = `1:` + sha256 của JSON chuẩn tắc (khóa sắp, phân tách `,` và `:`, không `ensure_ascii`), ảnh ở đúng thư mục theo hash, mọi revision trỏ khóa có dòng nội dung, không dòng thừa, đường dẫn tương đối, `format_version` bằng 2, ánh xạ codec → thư mục khớp thư mục thật. In từng lỗi kèm tên tệp; thoát khác 0 khi sai.
5. **Ví dụ round-trip** (ghi ở đầu `kiem_bo_tep.py` hoặc tệp `README.md` trong `mau-bo-tep/`): từ `du_lieu_mau/workspace.sql`, danh sách ID, `content_key`, hash ảnh mà gói mẫu phải chứa; P-A17 dựng SQLite trống từ gói và so các số này.

## Miền hỗ trợ

- Trong miền: định dạng phiên bản 2; chuỗi tiếng Việt NFC và NFD; ảnh nhỏ (vài trăm byte); gói thư mục (chưa ZIP).
- **Ngoài miền:** gói ZIP, ZIP64, giới hạn giải nén (P-A18); gói cũ có một JSON theo mốc; DOCX, PDF, HTML, EPUB.
- Bộ kiểm chỉ chứng minh **định dạng**; không thay bộ thử Rust của A15 và A17.

## Tiến độ

- [x] Gói mẫu `goi-truyen/` và ví dụ round-trip
- [x] `goi-hai-lo/`, `goi-codec-la/`
- [x] Tám gói hỏng cố ý
- [x] `kiem_bo_tep.py` và dòng chạy trong CI
- [x] Ghi Bàn giao (đường dẫn, danh sách ID, hash cho A15, A17, A18)

## Nghiệm thu

- [x] `python3 docs/phat-trien/hop-dong/kiem_bo_tep.py` đạt trên ba gói tốt
- [x] Mỗi gói hỏng làm bộ kiểm thoát khác 0 và nêu đúng tên tệp của lỗi
- [x] Hash trong gói mẫu do `kiem_bo_tep.py` tính lại khớp, không sao chép từ mã Rust
- [x] Mọi `tools/check_*.py`, `kiem_tra.py`, `kiem_hop_dong.py` vẫn đạt; CI chạy bộ kiểm mới

## Không làm

Viết mã Rust đọc hoặc ghi gói (P-A15, P-A17); nhập và xem trước (P-A18); ZIP; sửa 17 §7.2 (mâu thuẫn giữa mẫu và đặc tả thì ghi vào Câu hỏi cho chủ dự án, không tự đổi).

## Bàn giao

- Đã đọc 6/6 mục bước + 5/5 mục phiếu. Đọc thêm 17 §5.3, §7.1, đặc tả 02/12 §11, DDL và SQL mẫu để đối chiếu dữ liệu; đọc N3 lưu và N4 khôi phục để đối chiếu revision; tra `Cargo.lock` để kiểm cách mã hóa số.
- Đã xong gói Truyện có hai loại Chương, phần đã biết của gói codec lạ nạp được vào SQLite và lượt khôi phục cùng phiên bản giữ blob, tip, đầu và giờ ghi nội dung. Bộ kiểm dùng quy tắc số của `serde_json` và kiểm yêu cầu bộ đọc đã kê khai. Commit sửa `c062730`. [Bảng ID, khóa và hash](../phat-trien/hop-dong/mau-bo-tep/README.md) cho A15, A17, A18.
- Kiểm `python3 docs/phat-trien/hop-dong/kiem_bo_tep.py` trên bản trước sửa với các ca mới trả 1, gồm A–D và phiên bản bộ đọc. Sau sửa trả 0. Tám gói hỏng chạy riêng vẫn trả 1 đúng tệp. Mọi bộ kiểm Python theo AGENTS.md và `cargo fmt --check` đạt cục bộ. Clippy, Cargo test và pnpm xem trên CI. So byte số với `serde_json` được 203.700 giá trị hữu hạn khớp.
- Còn mở P-A15, P-A17, P-A18. Phần nạp SQLite trong bộ thử chỉ đối chiếu dữ liệu cấu trúc của hai gói mẫu.
- Tiêu hao 2 phiên cho phiếu. Codex không có số đo % hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án** Chọn `module_codecs` và `files[].codec` như mẫu hiện tại, hay chỉ ghi bảng ánh xạ rồi suy codec theo thư mục? Bản sửa giữ hai trường của mẫu trong khi chờ chốt tên chung cho A15, A17 và A18.
