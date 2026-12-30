# P-G40 · Một mốc cũ của một Chương bị hỏng vẫn mở được app để viết

- **Tạo lúc** 2026-12-30 18:50 (UTC+07:00)
- **Ảnh hưởng đến** Khởi động, Viết tiếp.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 18:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1813-bat-dau-viet.md), MD-185 (mức đỏ).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**4 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G40`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 250–460 | 250–460 | 703 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/tests/continue_writing.rs` | dòng 490–540 | 490–540 | 139 |
| 3 | `app/src/app/App.svelte` | dòng 1040–1080 | 1040–1080 | 206 |
| 4 | `app/src/app/App.svelte` | dòng 1650–1672 | 1650–1672 | 70 |

## Mục tiêu

Ổ đĩa có một chỗ hỏng, trúng một mốc cũ của Chương 12. Tối mở app: vào thẳng Chương 12 bản mới nhất, con trỏ ở đầu bài, viết tiếp được. Nay cả app chỉ còn một câu lỗi và nút «Đọc lại», bấm mãi vẫn vậy; hai mươi Truyện khác cũng không vào được.

## Bất biến

1. Mốc cũ chỉ để **dò chỗ con trỏ**: đọc không được thì coi như không tìm ra đoạn, không làm hỏng lượt mở.
2. Bản đang viết hỏng thì vẫn báo lỗi, không mở một bản khác thay mà không nói.
3. Điểm Viết tiếp không bị xóa vì một lượt đọc lỗi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đoạn chứa con trỏ đã xóa, mốc cũ dùng để dò bị hỏng | mở đúng Chương, bản mới nhất, ở đầu bài (`DocumentStart`) |
| 2 | Như ca 1 nhưng mốc nằm ở đường kế thừa của nhánh | như ca 1 |
| 3 | Bản đang viết của Chương 12 hỏng | màn lỗi có «Đọc lại» (chính) và «Mở Thư viện»; câu nêu tên Chương khi biết |
| 4 | Bấm «Mở Thư viện» ở ca 3 | vào Thư viện như khi chưa có điểm viết tiếp; Truyện khác, Cài đặt, sao lưu dùng được; thẻ Viết tiếp báo lỗi như nay |
| 5 | Lỗi tạm thời (`db.busy`) | như nay: «Đọc lại» là đủ |
| 6 | Mở lại app sau ca 4 | điểm cũ còn, lại vào ca 3 nếu chưa viết ở đâu khác |
| 7 | Kho chỉ đọc | như ca 1, ca 4 |
| 8 | Mốc cũ hỏng được phát hiện ở ca 1 | để lại một dòng chẩn đoán: mã lỗi, không tên, không chữ |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/resume.rs`, bộ thử ở `n3_editor/`, `n4_versions/tests/continue_writing.rs`; `src-tauri/src/editor.rs` và chỗ ghi chẩn đoán (ca 8, mã trong `danh_muc_ma.toml`, phiếu cho phép); `app/src/app/App.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Chỉ nuốt lỗi đọc nội dung của **mốc cũ** trong hàm dò hàng xóm (`db.integrity`, `io.unreadable`); lỗi bận, lỗi mã khác vẫn trả lên.
- Ca `damaged_history_is_not_purged` đổi kỳ vọng: nay trả bài ở đầu, và mốc hỏng **vẫn còn** trong kho.
- «Mở Thư viện» đi đúng đường `point = null` đang có, không viết đường thứ hai.
- [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md) sửa cùng `App.svelte`, màn kho hỏng: bên gộp sau lấy `main`. Phục hồi khi cả kho hỏng là [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** vá mốc hỏng; dọn mốc hỏng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-A61, P-E26 đạt; ngoài ca nêu trên không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Phục hồi từ bản sao lưu.

## Bàn giao

Điền trước khi mở PR.
