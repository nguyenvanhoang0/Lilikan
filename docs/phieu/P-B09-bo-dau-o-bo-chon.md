# P-B09 · Ô lọc và nhảy chữ đầu của bộ chọn không phân biệt dấu

- **Làn** B · **Bước** 2 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B07](P-B07-lop-phu-va-bo-chon.md) · **Mở khóa** —

## Mục tiêu

Gõ `chuong` hoặc `d` trong ô lọc và khi nhảy theo chữ đầu của dropdown khớp được `Chương`, `Đoạn`. Quy tắc bỏ dấu đúng `bo_dau.py` phiên bản 1 (AGENTS.md), qua một bản TypeScript kiểm bằng chính `bo_dau_mau.json` (câu hỏi B07-Q1 ở [Xử lý duyệt đợt 3](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md)).

## Đọc

- `docs/phat-trien/sqlite/bo_dau.py`, `bo_dau_mau.json`
- [A11 · Các dạng cửa sổ](../thiet-ke/van-ban/A11-Cac-dang-cua-so.md) phần gõ lọc và nhảy chữ đầu
- Mã `app/src/lib/ui/overlay/` của P-B07

## Phạm vi sửa

`app/src/lib/text/` (mới), `app/src/lib/ui/overlay/`, `app/tests/`

## Hợp đồng

`foldVi(text: string): string` cho kết quả giống `bo_dau.py` v1 trên mọi ca của `bo_dau_mau.json`.

## Dữ liệu

—

## Miền hỗ trợ

- Trong miền: chuỗi NFC và NFD; chữ Việt, chữ Latinh, số.
- Ngoài miền: chữ ngoài các khối mà `bo_dau.py` v1 xử lý giữ nguyên như bản Python.

## Tiến độ

- [x] `foldVi` và bộ thử đọc `bo_dau_mau.json`
- [x] Ô lọc và nhảy chữ đầu của dropdown dùng `foldVi`

## Nghiệm thu

- [x] Mọi ca của `bo_dau_mau.json` đạt
- [x] Gõ `chuong` lọc ra `Chương 12`; nhấn `d` khi dropdown mở nhảy tới mục bắt đầu bằng `Đ` hoặc `D` kế tiếp
- [x] Bộ thử P-B07 vẫn đạt; `pnpm run check`, `lint`, `format:check` đạt

## Không làm

Không đổi `bo_dau.py`. Không dùng cho tìm kiếm toàn kho (P-C04 làm ở lõi).

## Bàn giao

- **Commit:** `6a2eaef` (mã, bộ thử), cùng commit nhận phiếu và commit bàn giao trên nhánh `lam/P-B09-bo-dau-bo-chon`.
- **Đã làm:**
  - `app/src/lib/text/fold-vi.ts`: `foldVi(text)` = NFC(lower(thay đ/Đ(bỏ ký tự Mn(NFD(text))))), đúng các bước của `bo_dau()` v1. `toLowerCase()` là chữ thường theo Unicode, không theo ngôn ngữ, khớp `str.lower` của Python.
  - `Dropdown.svelte`: ô lọc và nhảy chữ đầu so trên chữ đã qua `foldVi`.
  - Catalog Góc nhìn thêm "Đào", "Dũng" để thử phím `d`.
- **Ngoài phạm vi sửa:** `app/src/lib/i18n/vi.json`, thêm hai khóa `ui.overlay.catalog.character.dao`, `…dung` trong khối `ui.overlay.*`. Chữ catalog phải qua `t()`, và catalog chưa có mục nào bắt đầu bằng Đ/D để thử nghiệm thu.
- **Bộ thử** (`app/tests/fold-vi.spec.js`):
  - Mọi ca của `bo_dau_mau.json`, mỗi ca thử ba dạng đầu vào: nguyên bản, NFC, NFD.
  - Gõ `chuong` ra đủ 12 Chương, `chuong 12` ra đúng `Chương 12`; gõ `Chương 1` dạng NFD ra 4 mục.
  - Phím `d` nhảy Người kể → Đào → Dũng → Đào.
  - Hai ca dropdown đỏ khi bỏ thay đổi ở `Dropdown.svelte`, xanh sau khi thêm.
- **Kiểm đã chạy (cục bộ, Linux):**
  - `cargo fmt --check` đạt. `cargo clippy --all-targets` toàn workspace dừng ở `gdk-sys` của `src-tauri` (máy thiếu GTK). Chạy riêng `-p lilikan-core`: clippy đạt, test 230 đạt.
  - `kiem_tra.py` Đạt 1865 · Lỗi 0; `kiem_hop_dong.py` Đạt 211 · Lỗi 0; `check_boundaries.py` Đạt 135 · Lỗi 0; `check_generated_ts.py` khớp; `git diff --check` sạch.
  - `pnpm run check` 0 lỗi 0 cảnh báo; `lint`, `format:check` đạt.
  - Playwright toàn bộ, 2 worker: 84/84 đạt, gồm bộ thử P-B07.
- **CI** ([PR #59](https://github.com/nguyenvanhoang0/Lilikan/pull/59), commit `f4561e5`): 5/5 check đạt: Lõi Rust (ubuntu, windows), Giao diện (ubuntu, windows), Hợp đồng dữ liệu và giao tiếp.
- **Câu hỏi cho chủ dự án:**
  1. Nhảy chữ đầu của **menu** (menu nút, menu ngữ cảnh) vẫn so có dấu. Phiếu và quyết định XII chỉ nói bộ chọn (dropdown), nên tôi chọn cách hẹp nhất: không đổi `keyboard.ts`, `MenuList`. Có áp `foldVi` cho menu không?
  2. Bảng ký tự Unicode (loại Mn, chữ thường) của engine JavaScript (WebView2) và của `unicodedata` trong Python có thể khác phiên bản với ký tự mới. Với miền của phiếu (chữ Việt, Latinh, số) không khác. Ngoài miền tôi không thêm cơ chế.
- **Phiếu kế:** không có phiếu nào chờ P-B09. P-B03 đã sẵn sàng ở làn B.
- **Hạn mức đã dùng:** không đo được trong phiên.
