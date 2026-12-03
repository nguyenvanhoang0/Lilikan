# P-C01 · Sinh chữ ký lệnh và hằng mã TypeScript từ các tệp TOML

- **Làn** C · **Bước** 0 · **Cỡ** S · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Script `tools/sinh_ts.py` sinh `app/src/lib/bridge/gen/lenh.ts` (hàm gọi có kiểu cho mỗi lệnh) và `app/src/lib/types/gen/ma.ts` (hằng mã loại, sự kiện, thiết lập, lỗi); bộ kiểm `tools/kiem_sinh_ts.py` báo lỗi khi bản sinh khác bản đã commit (CI tự chạy mọi `tools/kiem_*.py`).

## Đọc

- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §1–4
- `docs/phat-trien/hop-dong/lenh_nen_v0.toml`, `docs/phat-trien/hop-dong/loi.toml`, `docs/phat-trien/sqlite/danh_muc_ma.toml`

## Phạm vi sửa

`tools/`, `app/src/lib/bridge/gen/`, `app/src/lib/types/gen/ma.ts`. Không sửa `.github/` (để P-B01 chạy song song).

## Hợp đồng

Không đổi; chỉ đọc TOML. `lenh.ts` nhập `invoke` từ `@tauri-apps/api/core`; kiểm kiểu TypeScript chạy ở job Giao diện khi P-B01 đã gộp, trước đó chỉ kiểm sinh ổn định.

## Dữ liệu

—

## Tiến độ

- [ ] Sinh `ma.ts` từ các danh mục
- [ ] Sinh `lenh.ts` từ `lenh_nen_v0.toml`
- [ ] `tools/kiem_sinh_ts.py` so bản sinh với bản đã commit

## Nghiệm thu

- [ ] Mỗi lệnh sinh `ten_lenh(req: TenLenhReq): Promise<TenLenhRes>` dùng `invoke`, lỗi ném `AppError`
- [ ] Kiểu chưa có trong gen thì sinh `unknown` kèm chú thích để phiếu sau thay
- [ ] Chạy hai lần không đổi tệp (ổn định)
- [ ] CI đỏ khi TOML đổi mà chưa sinh lại
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không viết logic bridge ngoài phần sinh.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
