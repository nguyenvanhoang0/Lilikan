# P-C01 · Sinh chữ ký lệnh và hằng mã TypeScript từ các tệp TOML

- **Làn** C · **Bước** 0 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Script `tools/gen_ts.py` sinh `app/src/lib/bridge/gen/commands.ts` (hàm gọi có kiểu cho mỗi lệnh) và `app/src/lib/types/gen/codes.ts` (hằng mã loại, sự kiện, thiết lập, lỗi); bộ kiểm `tools/check_generated_ts.py` báo lỗi khi bản sinh khác bản đã commit (CI tự chạy mọi `tools/check_*.py`).

## Đọc

- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §1–4
- [Quy ước mã](../quy-trinh/quy-uoc-ma.md) §1, §6
- `docs/phat-trien/hop-dong/lenh_nen_v0.toml`, `docs/phat-trien/hop-dong/loi.toml`, `docs/phat-trien/sqlite/danh_muc_ma.toml`

## Phạm vi sửa

`tools/`, `app/src/lib/bridge/gen/`, `app/src/lib/types/gen/codes.ts`. Không sửa `.github/` (để P-B01 chạy song song).

## Hợp đồng

Không đổi; chỉ đọc TOML. `commands.ts` nhập `invoke` từ `@tauri-apps/api/core`; kiểm kiểu TypeScript chạy ở job Giao diện khi P-B01 đã gộp, trước đó chỉ kiểm sinh ổn định.

## Dữ liệu

—

## Tiến độ

- [x] Sinh `codes.ts` từ các danh mục
- [x] Sinh `commands.ts` từ `lenh_nen_v0.toml`
- [x] `tools/check_generated_ts.py` so bản sinh với bản đã commit

## Nghiệm thu

- [x] Mỗi lệnh sinh hàm camelCase theo tên lệnh, ví dụ `vault_open` → `vaultOpen(req: VaultOpenReq): Promise<VaultOpenRes>`, dùng `invoke`, lỗi ném `AppError`
- [x] Hằng sinh ra đặt tên tiếng Anh (`KIND`, `EVENT_KIND`, `ERROR_CODE`…), giá trị giữ đúng mã danh mục
- [x] Kiểu chưa có trong gen thì sinh `unknown` kèm chú thích để phiếu sau thay
- [x] Chạy hai lần không đổi tệp (ổn định)
- [x] CI đỏ khi TOML đổi mà chưa sinh lại
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không viết logic bridge ngoài phần sinh.

## Bàn giao

- Commit triển khai `c3688a80814d`. Áp lại thay đổi trên `main` sau PR #11, giữ nội dung phiếu mới và dùng tên tệp, hàm, hằng tiếng Anh.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` đạt 13 ca Rust. Ba bộ kiểm Python đạt 1.858 ca SQLite, 200 ca hợp đồng và 92 ca ranh giới.
- `python3 tools/check_generated_ts.py`, TypeScript strict và `node --experimental-vm-modules --test tools/test_generated_commands.mjs` đạt. Đã thử riêng sinh lặp, thay đổi từng TOML và trường hợp ts-rs mới sinh một trong hai kiểu.
- P-C01 · `codes.ts` xuất `KIND` từ `[kind]`, `OPEN_KIND` từ `[ma_mo]` theo nhóm, `EVENT_KIND`, `SETTING_KEY` theo phạm vi và `ERROR_CODE`. Trước khi dùng, phiếu sau cần chốt có mở rộng sang danh mục loại chuyên biệt như `[wiki_type]`, `[tl_scene_type]` và có giữ cách nhóm khóa mở, phạm vi thiết lập hiện tại không.
- P-B05 · Lỗi vận chuyển IPC quy về `internal.bug` hiện có. Khi đấu kho thật có cần đề xuất mã riêng không?
- Phiếu kế [P-B05](P-B05-dau-luong-viet.md).
- Người kiểm:
