# P-U06 · Chữ do lõi và vỏ Windows sinh ra: mẫu quan hệ, trường hồ sơ, tên tệp, màn lỗi, bộ cài có bản Anh

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Wiki, Lịch, xuất tệp, màn lỗi, bộ cài.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07: giao diện tiếng Anh có trước beta. TL sửa 2/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1030.md).

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-U15](P-U15-lich-tieng-anh.md), [P-U10](P-U10-soat-giao-dien-tieng-anh.md)

## Mục lục đọc

**5 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U06`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m03_rel/catalog.rs` | dòng 20–110 | 20–110 | 379 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 30–60 | 30–60 | 96 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 255–275 | 255–275 | 90 |
| 4 | `src-tauri/tauri.conf.json` | dòng 14–32 | 14–32 | 44 |
| 5 | `docs/quy-trinh/thuat-ngu-tieng-anh.md` | dòng 1–83 | 1–83 | 1.010 |

## Mục tiêu

Chọn English, tạo Truyện tiếng Anh: loại quan hệ sẵn có là «parent of», «master of»; trường «Gender» có «Male», «Female», «Other»; hộp mở tệp ghi «Lilikan package». Nay tất cả là tiếng Việt, và mẫu quan hệ nằm luôn trong dữ liệu của Truyện.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Loại quan hệ, trường hồ sơ, loại hồ sơ, lựa chọn có sẵn ở Truyện mới | theo **ngôn ngữ của Truyện**: tiếng Việt thì bản Việt, tiếng khác thì bản Anh |
| 1b | Kho mới tạo; chọn English ở màn đầu khi kho chưa có chữ nào | ngôn ngữ của **Thư viện** theo giao diện lúc đó; nháp rời và hồ sơ Dùng chung theo nó. Nay Thư viện luôn là tiếng Việt, chưa lệnh nào đổi được |
| 1c | Kho đã có từ trước | Thư viện giữ tiếng Việt |
| 2 | Truyện đã có từ trước; mẫu tác giả đã đổi tên | giữ nguyên chữ |
| 3 | Đổi ngôn ngữ giao diện sau khi tạo Truyện | mẫu trong Truyện không đổi; màn vẫn đúng |
| 4 | Truyện mới khi giao diện là tiếng Anh | không thêm hộp nào: Truyện nhận ngôn ngữ giao diện **ngay trong lượt tạo, trước khi ghi mẫu**. «Cài đặt của Truyện…» có ô ngôn ngữ |
| 4b | Đổi ngôn ngữ của Truyện | chưa có hồ sơ, quan hệ nào: mẫu chưa ai sửa đổi theo; đã có thì giữ nguyên chữ, không để lẫn hai thứ tiếng trong mẫu |
| 5 | Hộp mở, lưu tệp của Windows; màn lỗi và cửa sổ báo app không phản hồi, kể cả khi giao diện chưa lên | theo ngôn ngữ giao diện; chưa đọc được thiết lập thì theo Windows. Cửa sổ báo app không phản hồi là trang riêng: gửi mã ngôn ngữ qua địa chỉ, cạnh `theme` |
| 6 | Tên tệp, thư mục, đầu mục ở lượt xuất Markdown và gói («Chương 12», «Chưa có tên đích») | theo ngôn ngữ của bài được xuất |
| 7 | Nhãn lịch («trước mốc», «nhuận») | theo ngôn ngữ giao diện; lõi trả phần số và mã, màn ghép chữ, hoặc nhận ngôn ngữ ở lệnh đọc |
| 8 | Gói, sao lưu từ máy tiếng Việt mở ở máy tiếng Anh | như nhau; mẫu nhận ra theo **mã**, không theo chữ |
| 9 | Bộ cài | chọn được tiếng Việt hoặc tiếng Anh, chọn sẵn theo Windows |

## Phạm vi sửa

`crates/lilikan-core/src/modules/` (`m03_rel/catalog.rs`, `m02_wiki/`, `m05_cal/label.rs`, `m10_tr/context.rs`), `crates/lilikan-core/src/foundation/n1_vault/export/`, `foundation/n2_library/`, `foundation/n6_framework/configuration/` (ngôn ngữ của Thư viện) và bộ thử; `src-tauri/src/` (`main.rs`, `window_recovery/`), `src-tauri/tauri.conf.json`, `src-tauri/windows/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (ca 7, phiếu cho phép), `app/src/lib/features/calendar/`, `world-time/` (ghép nhãn), `app/src/lib/features/library/` (ca 4), `app/src/app/main.ts` (ca 5); tệp sinh. Không migration.

## Hợp đồng

- Chữ của lõi để ở **một** tệp dữ liệu hai cột Việt, Anh, nhúng lúc dựng; không rải chuỗi trong mã. Mã của mẫu (`parent`, `hold`…) giữ nguyên.
- Liệt kê ở Bàn giao mọi chuỗi tiếng Việt còn lại trong mã Rust ngoài bộ thử, kèm lý do để lại.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06; Windows tiếng Việt và tiếng Anh.
- **Ngoài miền:** dịch dữ liệu tác giả đã có; mẫu riêng cho ngôn ngữ thứ ba.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 9 còn phần Người kiểm.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** chạy bộ cài trên Windows tiếng Anh.

## Không làm

Dịch `vi.json`.

## Bàn giao

- **Đã đọc:** 5/5, thêm 17 §6.10 (tạo Truyện), P-U05.
- **Đã xong:** chữ ở một bảng `common/core_text.toml`, bộ thử giữ cột Việt khớp `danh_muc_ma.toml`, `vi.json`. Truyện nhận ngôn ngữ giao diện trong lượt tạo rồi mới gieo mẫu. Xuất Markdown theo ngôn ngữ từng Chương, tên gói theo Truyện, gói ngữ cảnh theo bài nguồn. `cal_convert` nhận `language_tag`. Bộ cài chọn được Việt, Anh.
- **Sửa theo Quyết định TL 2/1:**
  - 1b, 1c: đổi `ui.lang` khi kho chưa có chữ nào thì `lang.default` của Thư viện đổi theo; đã có tên Truyện, chữ trong bài, hồ sơ thì giữ.
  - 4: ô «Ngôn ngữ của Truyện» ở «Cài đặt của Truyện…».
  - 4b: Wiki, Quan hệ, Timeline đổi chữ mẫu cùng giao dịch qua `contracts/templates.rs`. Đã có hồ sơ (kể cả Lưu trữ) thì mẫu gieo sau vẫn theo chữ cũ, không lẫn.
  - 5: trang Sự cố đọc `&lang=` và hiện tiếng Anh.
- **CI đỏ ở `bo-cai.yml`:** lỗi thật của PR này. Gỡ bằng `/P` sau khi cài im lặng thì bộ gỡ mở hộp hỏi ngôn ngữ và treo. Đã sửa `un.onInit`, có ca giữ.
- **Lấy `main` 2/1 (có nhập tệp P-G35):** bản xuất tiếng Anh ghi dấu `SS-`, `UN-`, `AR-` mà lượt nhập chỉ đọc `NT-`, `KS-`, `LT-`; nay đọc cả hai. Tên loại «Không số», tên mốc «Nhập từ …» và hộp chọn bản thảo chuyển vào bảng chữ, loại Chương đổi theo ở ca 4b.
- **Sửa theo báo cáo duyệt vòng 1:** `en.json` khai trong `tools/ci_scope.sh` (`test_ci_scope.py` đỏ trước, xanh sau); «Tình trạng» là «State» theo bảng từ.
- **Kiểm:** xem thân PR.
- **Ngoài Phạm vi sửa:** `common/`, `contracts/` (`rel.rs`, `templates.rs`), `m04_tl/timeline.rs`; `src-tauri` `library.rs`, `configuration.rs`, `module_hooks.rs`, `state.rs`, `webview2/`; `app` `i18n/translate.ts`, `en.json` (13 câu của trang Sự cố và nút Đóng), `bridge/` (thiết lập Truyện); một dòng ở `tools/ci_scope.sh` (phien-code.md §3, TL yêu cầu).
- **Chữ Việt còn trong mã Rust:** luật nhận đầu đề, số đếm khi nhập Word, chữ thường (`manuscript/`); bảng xếp chữ cái (`story.rs`); lý do của lint, chú thích SQL, tệp sinh. Không câu nào hiện cho tác giả. Dữ liệu: bốn mẫu lịch (`templates.json`), làm ở P-U15.
- **Cho P-U05:** «sys» nay là tiếng Việt, sửa ở `configuration/language.rs`; `startInLocale` ở `translate.ts` thay bằng trạng thái đổi được.

**Câu hỏi cho TL:** không còn. Nháp trống mở trước khi chọn English giữ thẻ tiếng Việt ở PR này; đổi theo là việc của P-U05 ca 13 (TL 2/1).
