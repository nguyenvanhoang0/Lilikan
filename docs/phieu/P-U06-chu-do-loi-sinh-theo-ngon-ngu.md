# P-U06 · Chữ do lõi và vỏ Windows sinh ra: mẫu quan hệ, trường hồ sơ, tên tệp, màn lỗi, bộ cài có bản Anh

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Wiki, Lịch, xuất tệp, màn lỗi, bộ cài.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07: giao diện tiếng Anh có trước beta.

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-U10](P-U10-soat-giao-dien-tieng-anh.md)

## Mục lục đọc

**5 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U06`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 20–110 | 20–110 | 332 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 30–60 | 30–60 | 71 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 255–275 | 255–275 | 113 |
| 4 | `src-tauri/tauri.conf.json` | dòng 14–32 | 14–32 | 43 |
| 5 | `docs/quy-trinh/thuat-ngu-tieng-anh.md` | dòng 1–49 | 1–49 | 604 |

## Mục tiêu

Chọn English, tạo Truyện tiếng Anh: loại quan hệ sẵn có là «parent of», «master of»; trường «Gender» có «Male», «Female», «Other»; hộp mở tệp ghi «Lilikan package». Nay tất cả là tiếng Việt, và mẫu quan hệ nằm luôn trong dữ liệu của Truyện.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Loại quan hệ, trường hồ sơ, loại hồ sơ, lựa chọn có sẵn ở Truyện mới | theo **ngôn ngữ của Truyện**: tiếng Việt thì bản Việt, tiếng khác thì bản Anh |
| 2 | Truyện đã có từ trước; mẫu tác giả đã đổi tên | giữ nguyên chữ |
| 3 | Đổi ngôn ngữ giao diện sau khi tạo Truyện | mẫu trong Truyện không đổi; màn vẫn đúng |
| 4 | Truyện mới khi giao diện là tiếng Anh | ngôn ngữ chọn sẵn là tiếng Anh, đổi được ở hộp tạo; giao diện Việt như nay |
| 5 | Hộp mở, lưu tệp của Windows; màn lỗi và cửa sổ báo app không phản hồi, kể cả khi giao diện chưa lên | theo ngôn ngữ giao diện; chưa đọc được thiết lập thì theo Windows |
| 6 | Tên tệp, thư mục, đầu mục ở lượt xuất Markdown và gói («Chương 12», «Chưa có tên đích») | theo ngôn ngữ của bài được xuất |
| 7 | Nhãn lịch («trước mốc», «nhuận») | theo ngôn ngữ giao diện; lõi trả phần số và mã, màn ghép chữ, hoặc nhận ngôn ngữ ở lệnh đọc |
| 8 | Gói, sao lưu từ máy tiếng Việt mở ở máy tiếng Anh | như nhau; mẫu nhận ra theo **mã**, không theo chữ |
| 9 | Bộ cài | chọn được tiếng Việt hoặc tiếng Anh, chọn sẵn theo Windows |

## Phạm vi sửa

`crates/lilikan-core/src/modules/` (`m03_rel/catalog.rs`, `m02_wiki/`, `m05_cal/label.rs`, `m10_tr/context.rs`), `crates/lilikan-core/src/foundation/n1_vault/export/`, `foundation/n2_library/story.rs` và bộ thử; `src-tauri/src/` (`main.rs`, `window_recovery/`), `src-tauri/tauri.conf.json`, `src-tauri/windows/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ca 7, phiếu cho phép), `app/src/lib/features/calendar/`, `world-time/` (ghép nhãn); tệp sinh. Không migration.

## Hợp đồng

- Chữ của lõi để ở **một** tệp dữ liệu hai cột Việt, Anh, nhúng lúc dựng; không rải chuỗi trong mã. Mã của mẫu (`parent`, `hold`…) giữ nguyên.
- Liệt kê ở Bàn giao mọi chuỗi tiếng Việt còn lại trong mã Rust ngoài bộ thử, kèm lý do để lại.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06; Windows tiếng Việt và tiếng Anh.
- **Ngoài miền:** dịch dữ liệu tác giả đã có; mẫu riêng cho ngôn ngữ thứ ba.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** chạy bộ cài trên Windows tiếng Anh.

## Không làm

Dịch `vi.json`.

## Bàn giao

Điền trước khi mở PR.
