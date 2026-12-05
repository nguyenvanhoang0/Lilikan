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

- Commit triển khai `4bdd5fe` và sửa sau duyệt `ccb1e16350ab`. Đã rebase lên `main` sau PR #16. Theo MHT-03, `isAppError` chỉ chấp nhận mã có trong danh mục, đủ bốn trường đúng kiểu và cờ `retry` khớp mã.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` đạt 13 ca Rust. Ba bộ kiểm Python trong `AGENTS.md` đạt 1.858 ca SQLite, 206 ca hợp đồng và 92 ca ranh giới. `python3 tools/check_generated_ts.py` và TypeScript strict với khai báo `invoke` mô phỏng đều đạt.
- P-C01 · `codes.ts` xuất `KIND` từ `[kind]`, `OPEN_KIND` từ `[ma_mo]` theo nhóm, `EVENT_KIND`, `SETTING_KEY` theo phạm vi, `ERROR_CODE` và `ERROR_RETRY` từ `[ma]` của `loi.toml`. Trước khi dùng, phiếu sau cần chốt có mở rộng sang danh mục loại chuyên biệt như `[wiki_type]`, `[tl_scene_type]` và có giữ cách nhóm khóa mở, phạm vi thiết lập hiện tại không.
- P-B01 · Khi bật `format:check`, cần chốt bộ sinh xuất đúng định dạng Prettier mặc định hay cấu hình bỏ qua `commands.ts` và `codes.ts` vì đã có `check_generated_ts.py`. Trước khi gộp P-C01, P-B01 rebase và dùng lại `isAppError` sinh trong `commands.ts` thay cho bộ xác thực viết tay ở `app/src/lib/bridge/vault.ts`.
- P-B05 · Lỗi vận chuyển IPC quy về `internal.bug` hiện có. Khi đấu kho thật có cần đề xuất mã riêng không?
- Phiếu kế [P-B05](P-B05-dau-luong-viet.md).
- Người kiểm:

### Tái chạy nghiệm thu vòng 2

Chạy `python3 tools/test_generated_ts.py -v` từ gốc repo bằng Python 3.11 trở lên. Bộ thử dùng bản sao tạm và đạt 5 ca.

| Ca | Đầu vào | Điều kiện đạt |
|---|---|---|
| Chữ ký lệnh | `[lenh]` trong `lenh_nen_v0.toml` | Đủ 40 chữ ký camelCase theo danh mục hiện tại, dùng đúng kiểu `Req`/`Res` và gọi `invoke` với tên IPC snake_case cùng `{ req }`. |
| Giá trị hằng | Các nhóm xuất từ `danh_muc_ma.toml` và `[ma]` của `loi.toml` | Sáu bảng khớp giá trị TOML được đọc trực tiếp trong bộ thử, gồm cả cờ `ERROR_RETRY`. |
| Kiểu thiếu hoặc đã sinh | Bản sao không có kiểu của `vault_open`, sau đó thêm riêng `VaultOpenReq.ts` hoặc `VaultOpenRes.ts` | Mỗi kiểu có tệp được import. Mỗi kiểu thiếu vẫn là `unknown` kèm chú thích. |
| Sinh lặp | Hai lần chạy `tools/gen_ts.py` trên cùng bản sao | Nội dung và thời điểm sửa của cả hai tệp sinh giữ nguyên giữa hai lần. |
| Nguồn đổi | Thêm một dòng chú thích vào từng TOML trên bản sao | `tools/check_generated_ts.py` trả mã 1 và báo tệp sinh lệch. Sinh lại rồi kiểm, mã thoát là 0. |

Chạy `node --experimental-vm-modules --test tools/test_generated_commands.mjs` bằng Node 22.13 trở lên. `invoke` mô phỏng nhận đúng tên lệnh và `{ req }`. Wrapper chuyển nguyên lỗi Rust hợp lệ, kể cả `db.busy` với `retry: true`. Lỗi vận chuyển, payload sai cấu trúc và hai payload đủ trường nhưng sai cờ (`vault.not_found` với `true`, `db.busy` với `false`) đều thành `internal.bug`.

Đã chạy cùng lệnh Node với tệp thử mới và mã sinh ở `5f7569b` trước khi sửa: 3 ca đạt, 2 ca lệch cờ thất bại vì wrapper ném nguyên mã cũ. Chạy lại sau sửa ở `ccb1e16350ab`: 5 ca đạt.
