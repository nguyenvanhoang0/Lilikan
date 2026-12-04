# P-C01 · Sinh chữ ký lệnh và hằng mã TypeScript từ các tệp TOML

- **Làn** C · **Bước** 0 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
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

- [ ] Sinh `codes.ts` từ các danh mục
- [ ] Sinh `commands.ts` từ `lenh_nen_v0.toml`
- [ ] `tools/check_generated_ts.py` so bản sinh với bản đã commit

## Nghiệm thu

- [ ] Mỗi lệnh sinh hàm camelCase theo tên lệnh, ví dụ `vault_open` → `vaultOpen(req: VaultOpenReq): Promise<VaultOpenRes>`, dùng `invoke`, lỗi ném `AppError`
- [ ] Hằng sinh ra đặt tên tiếng Anh (`KIND`, `EVENT_KIND`, `ERROR_CODE`…), giá trị giữ đúng mã danh mục
- [ ] Kiểu chưa có trong gen thì sinh `unknown` kèm chú thích để phiếu sau thay
- [ ] Chạy hai lần không đổi tệp (ổn định)
- [ ] CI đỏ khi TOML đổi mà chưa sinh lại
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không viết logic bridge ngoài phần sinh.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
