# P-D05 · Bộ chuỗi Unicode mẫu dùng chung cho bộ thử

- **Làn** D · **Bước** Đợt 2 · **Cỡ** S · **Hạng** Thường · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** P-T03 (hàng dấu chồng và bảng ca N3 cho biết nhóm chuỗi cần có); **Mở khóa** P-C12, P-D04, và các phiếu N3, N9 về sau

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-D05`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/bo_dau_mau.json` | toàn tệp | 1–108 | 257 |
| 2 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | Việc làm trước cho mỗi nhóm | 39–55 | 232 |
| 3 | `docs/phieu/P-B31-phong-chu-viet-dau-chong.md` | Mục tiêu | 18–23 | 169 |
| 4 | `docs/phieu/P-A04-vong-ghi-ban-van.md` | Miền hỗ trợ | 29–33 | 103 |
| 5 | `docs/phat-trien/sqlite/README.md` | toàn tệp | 1–48 | 758 |

Ngoài bảng: sau khi P-T03 gộp, đọc mục 6.8 của đặc tả 17 (bất biến và bảng ca N3); đọc đầu `docs/phat-trien/sqlite/kiem_tra.py` để biết cách `kiem_bo_dau` nạp tệp mẫu.

## Mục tiêu

Một tệp chuỗi mẫu duy nhất, ghi sẵn đáp án, để bộ thử Rust, giao diện và bộ kiểm cùng dùng, thay cho việc mỗi phiếu tự gõ chuỗi Unicode riêng. Kiểm bằng cách: `kiem_tra.py` đối chiếu từng đáp án ghi sẵn với kết quả tính độc lập bằng thư viện chuẩn của Python (`unicodedata`, mã hóa UTF-16 và UTF-8) và đạt.

## Nội dung

Tệp `docs/phat-trien/sqlite/unicode_mau.json`, đặt cạnh `bo_dau_mau.json`, cùng dạng: `phien_ban`, `mo_ta`, `ca[]`. Mỗi ca có:

- `ma` ổn định (ví dụ `chong_nfc_ez`), `nhom`, `mo_ta`;
- `vao`: chuỗi, ghi bằng chuỗi thoát `\uXXXX` ở chỗ dạng NFC và NFD khác nhau để trình soạn thảo không âm thầm đổi dạng;
- đáp án ghi sẵn: `utf8_byte`, `utf16_don_vi`, `cum_ky_tu` (UAX #29), `nfc`, `nfd`; với chuỗi tiếng Việt thêm `bo_dau` và `giu_dau` khớp `bo_dau.py` phiên bản 1.

**Nhóm bắt buộc:**
1. **Dấu chồng:** ấ ầ ắ ằ ế ề ố ồ, hoa và thường, mỗi chữ hai ca (NFC và NFD). Ví dụ `ếX`: NFC 4 byte UTF-8, 2 đơn vị UTF-16, 2 cụm; NFD (`e` + U+0302 + U+0301 + `X`) 6 byte, 4 đơn vị UTF-16, 2 cụm.
2. **Chữ Việt thường dùng**, lấy lại các ca của `bo_dau_mau.json` ở dạng NFD.
3. **Emoji ghép ZWJ:** một gia đình ba người (3 emoji nối bằng 2 ZWJ): 8 đơn vị UTF-16, 1 cụm; một cờ (hai ký tự chỉ vùng): 4 đơn vị UTF-16, 1 cụm.
4. **Ký tự ngoài mặt phẳng cơ bản** (cặp thay thế UTF-16): một ký tự toán học 𝒜: 2 đơn vị UTF-16, 4 byte, 1 cụm.
5. **Khoảng trắng không ngắt:** U+00A0, U+202F, U+2007, ở giữa hai tiếng Việt.
6. **Chuỗi biên:** rỗng, một dấu tổ hợp đứng một mình (U+0301), tiếng Việt dán với chữ không phải Latin.

Đáp án các nhóm trên người làm **tính bằng chương trình rồi so với ví dụ ở đây**; ví dụ nào lệch thì sửa ví dụ trong phiếu và ghi vào Bàn giao.

## Phạm vi sửa

`docs/phat-trien/sqlite/unicode_mau.json` (mới) và phần kiểm của `docs/phat-trien/sqlite/kiem_tra.py` (thêm một hàm kiểm tệp mẫu). Chạm `docs/` là ngoại lệ có lý do: tệp mẫu đặt cạnh `bo_dau_mau.json` theo kế hoạch đợt 2. Không chạm mã Rust, `app/`; bộ nạp tệp cho Rust và giao diện do phiếu dùng đầu tiên (C12) thêm.

## Hợp đồng

Không đổi.

## Dữ liệu

Không migration. Tệp mẫu là dữ liệu kiểm, không vào kho tác giả.

## Miền hỗ trợ

- Trong miền: chuỗi hợp lệ UTF-8 (và UTF-16 không có đơn vị lẻ), theo các nhóm 1–6.
- Ngoài miền: nhập có chuỗi UTF-8 không hợp lệ ở mức byte (ngoài đặc tả N3). Surrogate lẻ **trong miền** như đầu vào bị từ chối, ghi bằng `vao_utf16` (dòng dưới).
- **Đã chốt 11/12 (TL, chủ dự án đồng ý):** P-T03 đã đưa surrogate lẻ vào bảng ca N3 (17 §6.8, cột Surrogate lẻ: từ chối cả lượt nhập). Tệp mẫu ghi ca này bằng mảng số đơn vị mã `vao_utf16` (ví dụ `Y\uD800` → `[89, 55296]`), tách khỏi trường `vao` (chuỗi UTF-8 hợp lệ). Hàm kiểm trong `kiem_tra.py` đọc `vao_utf16` riêng và không ghép thành chuỗi.

## Tiến độ

- [x] Khung tệp và sáu nhóm
- [x] Đáp án tính bằng chương trình
- [x] Hàm kiểm trong `kiem_tra.py`
- [x] Ghi Bàn giao

## Nghiệm thu

- [x] Đủ sáu nhóm; nhóm 1 có đủ 32 ca (8 chữ × hoa thường × NFC NFD)
- [x] Ca surrogate lẻ ghi bằng `vao_utf16`; hàm kiểm không ghép thành chuỗi
- [x] `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt, kiểm cả đáp án `nfc`, `nfd`, `utf16_don_vi`, `utf8_byte`, `cum_ky_tu`
- [x] Ca tiếng Việt khớp `bo_dau.py` phiên bản 1
- [x] Tệp không đổi dạng NFC/NFD khi mở và lưu bằng trình soạn thảo (chuỗi dùng `\uXXXX` ở chỗ phân biệt)
- [x] Mọi `tools/check_*.py` đạt

## Không làm

Không viết bộ nạp Rust hay TypeScript; không đổi `bo_dau.py` hay `bo_dau_mau.json`; không thêm ca của tệp ngoài (TCVN3, VNI-Windows, UTF-16 BOM thuộc bộ tệp ngoài mẫu của N9).

## Bàn giao

- **Đã đọc 12/12 mục bước + 5/5 mục phiếu.** Đọc thêm các mục thực hiện và nghiệm thu của P-D05, đặc tả 17 §6.8 và các quyết định ở #148, #150, #153 để đối chiếu MHT-12. Đọc khung Bàn giao, mục tự duyệt L2, quy tắc tài liệu, sổ chủ sở hữu và mẫu PR để bàn giao.
- **Đã xong.** Commit `709e9b7` thêm 59 ca trong sáu nhóm, gồm 32 ca dấu chồng, 17 ca từ bộ bỏ dấu v1 và một ca surrogate lẻ `[89, 55296]`. Đáp án tính bằng Python và `Intl.Segmenter`. Bộ kiểm Python đối chiếu độc lập các cụm theo các quy tắc UAX #29 cần cho tập mẫu. Các ví dụ số khớp. Chuẩn hóa NFC hoặc NFD toàn tệp cho kết quả giống từng byte.
- **Kiểm.** `quick_check.py` 7/7. SQLite 2279/0, hợp đồng 221/0, mọi `tools/check_*.py` đạt. Cargo fmt, clippy, test và pnpm check, lint, format:check đều đạt.
- **Tự kiểm §4.** Đã đọc các quyết định trên phiếu và PR liên quan. Mười lỗi cố ý sửa trên bản sao đi qua lệnh kiểm cũ mà bị bộ thử phát hiện thiếu chẩn đoán, rồi được lệnh kiểm mới báo đúng ca và trường. Chốt kiểm tại điểm đọc tệp mẫu, dùng chung phép tính theo trường. Đã đối chiếu đủ hành vi trong phạm vi P-D05.
- **Còn mở.** P-C12 thêm bộ nạp cho Rust và TypeScript. P-D04 dùng bộ mẫu khi tới lượt.
- **Tiêu hao.** Một phiên. Môi trường không cung cấp % hạn mức 5 giờ trước → sau và mức ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án.** Phiếu dùng `tu_choi: true` làm đáp án cho ca `vao_utf16`. Các bộ mẫu đầu vào lỗi về sau có cần dùng tên trường chung khác không?
