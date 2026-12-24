# P-B90 · Chủ đề Sáng là lựa chọn riêng

- **Tạo lúc** 2026-12-23 09:40 (UTC+07:00)
- **Ảnh hưởng đến** `ui.theme` trong `danh_muc_ma.toml`, `tokens.css`, trang danh mục thành phần, màn [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md).
- **Bản sửa của** Không có. L3 §8 có Sáng là một chủ đề riêng, mã chỉ có `sys`. Chủ dự án đồng ý mở phiếu 23/12 09:08. Sửa 23/12 (TL) theo mô phỏng #688, chủ dự án đồng ý 22:07: ca thử chạy khi máy tối, một khóa chữ, tệp sinh, các ca đếm cứng số chủ đề.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #688 đã duyệt 23/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ; **Mở khóa** [P-B77](P-B77-cai-dat-giao-dien-phim-tat-tro-giup.md), [P-B92](P-B92-thay-logo-va-nut-thu-vien.md)

## Mục lục đọc

**10 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B90`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/token/tokens.css` | dòng 79–110 | 79–110 | 131 |
| 2 | `app/src/lib/ui/token/tokens.css` | dòng 225–257 | 225–257 | 115 |
| 3 | `app/src/lib/ui/token/appearance.ts` | dòng 1–24 | 1–24 | 112 |
| 4 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 257–257 | 257–257 | 25 |
| 5 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | 8 · Chủ đề | 95–108 | 232 |
| 6 | `app/tests/rail-theme.spec.js` | dòng 1–75 | 1–75 | 314 |
| 7 | `app/tests/scrollbar.spec.js` | dòng 253–277 | 253–277 | 152 |
| 8 | `app/tests/rename.spec.js` | dòng 618–627 | 618–627 | 53 |
| 9 | `app/tests/catalog.spec.js` | dòng 48–52 | 48–52 | 64 |
| 10 | `app/src/lib/ui/catalog/CatalogPage.svelte` | dòng 18–27 | 18–27 | 41 |

## Mục tiêu

Windows đang ở chế độ Tối. Tác giả chọn chủ đề Sáng: ứng dụng dùng bảng màu sáng và giữ nguyên khi Windows đổi Sáng, Tối. Chọn lại «Theo hệ thống» thì ứng dụng về màu tối theo Windows.

## Phạm vi sửa

`app/src/lib/ui/token/` (`tokens.css`, `appearance.ts`), `app/src/lib/ui/catalog/`, một khóa chữ `ui.theme.sang` ở `app/src/lib/i18n/vi.json`, `app/src/lib/types/gen/codes.ts` sinh lại bằng `tools/gen_ts.py` (đầu tệp ghi SHA-256 của danh mục), bộ thử liên quan trong `app/tests/`; dòng `ui.theme` của `danh_muc_ma.toml` và ca thiết lập ở `n6_framework/configuration/tests.rs` (ngoài làn B, phiếu cho phép, ghi lý do trong PR).

## Hợp đồng

- Mã mới **`sang`**, nhãn «Sáng». Thứ tự ở `ui.theme.chon` và `THEMES`: `sys`, `sang`, `nga`, `dong_co`, `giay_am`, `dark`. Mặc định vẫn `sys`.
- `sang` dùng **đúng bảng màu của `sys` khi Windows sáng**, khai chung một khối CSS, không chép màu lần hai. Khối `prefers-color-scheme: dark` chỉ áp cho `sys`.
- Kho đang lưu `ui.theme = "sys"` không đổi gì. Không migration.
- Ảnh chụp cho các phiếu màn từ nay có thể dùng `sang` thay cho `sys` khi máy sáng.

## Miền hỗ trợ

Windows sáng, tối, đổi khi ứng dụng đang mở; ba kiểu trình bày; chế độ tương phản của Windows giữ như các chủ đề khác. Bản app cũ mở kho đã chọn `sang` là ngoài miền (chưa phát hành).

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Mã, màu, chữ
- [x] Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, giả lập `colorScheme` tối rồi sáng rồi tối khi trang đang mở.
- [x] Mọi biến màu **và `color-scheme`** của `sang` khi máy **tối** bằng của `sys` khi máy sáng. Ở máy sáng `sang` luôn trùng `sys`, nên ca chạy ở máy sáng không bắt được lỗi áp nhầm khối tối.
- [x] Ghi `ui.theme = "sang"` rồi đọc lại được; giá trị lạ vẫn bị từ chối.
- [x] Các ca tương phản chạy thêm `sang` với `colorScheme: "dark"`, gồm cả `catalog.spec.js`, `basic.spec.js` (nay chỉ chạy ba chủ đề). Hai ca đếm cứng số chủ đề ở `scrollbar.spec.js`, `rename.spec.js` sửa theo sáu mục; `sang` và `sys` trùng nền khi máy sáng nên không đòi sáu nền khác nhau.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #736, duyệt vòng 1 Đạt, CI 7/7 xanh, gộp `1179254` 24/12)
- [ ] **Người kiểm:** đổi Sáng, Tối của Windows khi ứng dụng đang mở.

## Không làm

Màn chọn chủ đề (P-B77); đổi màu chủ đề đã có; «Mặt giấy riêng».

## Bàn giao

- **Đã đọc:** 12/12 mục bước, 10/10 mục phiếu, 1/1 mục `ma-ts`. Đọc thêm: báo cáo mô phỏng #688; phần còn lại của `rail-theme.spec.js` và các ca chạy nhiều chủ đề ở `search`, `tool-rail`, `backup-settings`, `picker`, `basic` (phải thêm `sang` vào); `Main.dc.html` dòng 392 (bảng màu Sáng).
- **Đã xong:** Windows tối, chọn «Sáng» ở trang danh mục thành phần thì trang sáng và giữ nguyên khi Windows đổi sáng rồi tối; chọn lại «Theo hệ thống» thì về tối. `sang` dùng chung một khối CSS với `sys`, không chép màu. Ghi `ui.theme = "sang"` đọc lại được, giá trị lạ vẫn bị từ chối. Mặc định vẫn `sys`.
- **Ca đỏ:** trên mã cũ 15 ca Playwright và một ca Rust đỏ. Hồi quy, xanh cả trên mã cũ: `sang` ở `picker.spec.js` và ở Tương phản cao. Áp nhầm khối tối cho `sang` thì 6 ca đỏ, gồm cả ca so mọi biến với `sys`.
- **Kiểm:** Playwright 659 ca, Node 229, ba lệnh `pnpm`, `cargo fmt`, `clippy`, `cargo test`, `kiem_tra.py`, `kiem_hop_dong.py`, `tools/check_*.py`. Ở lượt đủ bộ, ca so biến của phiếu đỏ một lần vì gom cả biến riêng của thành phần; đã sửa, chạy lặp 25/25 xanh. Do máy thử: dùng Chromium cài sẵn thay bản ghim; 3 ca `rebuild_faults` đỏ khi chạy bằng root, xanh 8/8 bằng người dùng thường. CI xem trên PR. Người kiểm còn chờ: đổi Sáng, Tối của Windows khi ứng dụng đang mở.
- **Ngoài làn** (phiếu cho phép): dòng `ui.theme` ở `danh_muc_ma.toml`, ca thiết lập ở `n6_framework/configuration/tests.rs`.
- **Chỗ lệch bản sao** (Main, canvas `1797939879-0320`): nền báo lỗi `#fbe9e3` (bản sao `#FBEAE5`); viền focus dùng màu nhấn (bản sao `#1D5FD0`). Cả hai có sẵn ở `sys`, giữ nguyên vì phiếu đòi `sang` trùng `sys`.
- **Còn mở:** vỏ ứng dụng chưa đọc `ui.theme` đã lưu, nên tác giả chưa chọn được Sáng trong ứng dụng cho tới P-B77. Một dòng ở nợ hình. Phiếu kế: P-B77, P-B92.
- **Tiêu hao:** % hạn mức không đọc được từ phiên; 1 phiên; ngữ cảnh cao nhất chưa đo được.

**Câu hỏi cho TL:** không có.
