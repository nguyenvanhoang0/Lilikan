# P-B01 · Cửa sổ Tauri 2 + Svelte 5 chạy được, gọi một lệnh lõi

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — · **Mở khóa** [P-B02](P-B02-bo-ui-chung.md), [P-B04](P-B04-editor-toi-thieu.md), [P-D01](P-D01-bo-du-lieu-mau-vo.md)

## Mục tiêu

Dựng `src-tauri/` (Tauri 2) và `app/` (Vite, Svelte 5, TypeScript); thêm `src-tauri` vào workspace; một lệnh mẫu `vault_status` trả dữ liệu giả qua bridge. CI đã soạn sẵn job Giao diện và bước cho Tauri trong `kiem.yml`, tự chạy khi các tệp dưới xuất hiện.

## Đọc

- [app/README.md](../../app/README.md), `src-tauri/README.md`
- [Hợp đồng giao tiếp](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2
- [12 · Công nghệ](../hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md)
- [Quy ước mã](../quy-trinh/quy-uoc-ma.md) §2, §5

## Phạm vi sửa

`app/`, `src-tauri/`, `Cargo.toml` gốc (members và phụ thuộc workspace của `src-tauri`), `Cargo.lock` gốc theo Quy ước mã §3 và [duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/12#pullrequestreview-6185165673). Không sửa `.github/` trừ khi CI soạn sẵn không khớp (ghi lý do).

## Hợp đồng

Không đổi. Để khớp CI soạn sẵn: `app/package.json` có trường `packageManager` (pnpm, ghim phiên bản), script `check` (svelte-check), `lint` (ESLint), `format:check` (Prettier) và `build`, lockfile `app/pnpm-lock.yaml`; `tauri.conf.json` đặt `frontendDist` là `../app/dist`. Cần khác thì sửa `kiem.yml` trong cùng PR và ghi lý do.

## Dữ liệu

—

## Tiến độ

- [x] Dựng `src-tauri/`, thêm vào workspace Cargo
- [x] Dựng `app/` (Vite, Svelte 5, TypeScript strict), script `check` và `build`
- [x] Prettier (mặc định + `prettier-plugin-svelte`) và ESLint flat config (`typescript-eslint` type-checked, `eslint-plugin-svelte`), script `lint`, `format:check`; `src-tauri` crate khai `[lints] workspace = true`
- [x] Lệnh mẫu `vault_status` qua bridge, trả `AppError` khi lỗi
- [x] CI job Giao diện và Lõi Rust xanh trên bản sửa vòng 1

## Nghiệm thu

- [ ] **Người kiểm:** `pnpm tauri dev` mở cửa sổ trên Windows
- [x] CI bản sửa vòng 1 xanh cả job Lõi Rust và Giao diện trên Linux, Windows
- [x] Lệnh mẫu trả `AppError` đúng kiểu khi lỗi
- [x] `pnpm run lint` và `pnpm run format:check` đạt trên mã vừa dựng
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không làm giao diện thật.

## Bàn giao

- Commit triển khai ban đầu sau rebase `d39ced0`. Commit sửa góp ý vòng 1 `8534361`.
- Commit sửa góp ý vòng 2 `608f408`. Hộp thoại giữ lượt gọi đến khi xử lý xong sự kiện `close` và trả focus về nút mở. Bản ghi sinh từ `loi.toml` cung cấp cả `retry` và `hien`. Mã có `hien = "dialog"` mở hộp thoại, còn `input.invalid` hiện tại chỗ và giữ focus. [Duyệt vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/12#pullrequestreview-6185477486)
- `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings` và `cargo test --locked` đạt trên Linux, tổng 18 ca đạt. Sinh lại mã TypeScript cho kết quả khớp bản commit.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1.858 ca, `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 200 ca, `python3 tools/check_boundaries.py` đạt 92 ca.
- `pnpm install --frozen-lockfile`, `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `pnpm run build` và `pnpm tauri build --debug --no-bundle` đạt trên Linux. Sáu ca `pnpm test` trên Chromium đều đạt qua ba lượt. Bản build vượt thêm tám chuỗi Escape rồi Enter liên tiếp ở 320 px.
- Ảnh Chromium với IPC mô phỏng gồm [thường](../../app/screenshots/P-B01/normal.png), [rỗng](../../app/screenshots/P-B01/empty.png), [hộp thoại lỗi](../../app/screenshots/P-B01/error.png), [đang gọi](../../app/screenshots/P-B01/pending.png) và [cửa sổ hẹp](../../app/screenshots/P-B01/narrow.png). Ảnh đang gọi được chụp lại với màu nút mặc định.
- CI vòng 1 đạt cả 5 job tại `a426b9e`, gồm Lõi Rust và Giao diện trên Linux và Windows. [CI vòng 1](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47292660744) · [Kiểm tra của bản sửa vòng 2](https://github.com/nguyenvanhoang0/Lilikan/pull/12/checks)
- **P-B01.** Tauri dùng định danh `io.github.nguyenvanhoang0.lilikan` theo tên repo. Bản phát hành sẽ dùng định danh này hay dùng tên đã đăng ký khác?
- **[P-B02](P-B02-bo-ui-chung.md).** Khi có hạ tầng dịch chung, có chuyển màn hình thử sang `t()` dùng chung trong cùng PR không? Điểm chuyển là `shell-text.ts`. Chuyển các khóa đang dùng trong `vi.json`, kể cả `loi.<code>`, sang bộ dịch chung. Vỏ thử báo các lỗi ngoài hộp thoại trong trang. Bộ UI chung tiếp nhận toast, banner và token của nút đang gọi.
- **[P-C01](P-C01-sinh-ts-lenh-va-ma.md).** PR nào gộp sau thì rebase và thay `bridge/vault.ts` bằng wrapper sinh từ hợp đồng ngay trong PR đó. Dùng `VaultStatusReq` và `VaultStatusRes` do ts-rs sinh, đưa `retry` và `hien` từ `loi.toml` vào bộ sinh chung, giữ các ca kiểm payload lệch rồi bỏ bộ sinh bảng riêng của P-B01.
- **[P-C01](P-C01-sinh-ts-lenh-va-ma.md).** ESLint và Prettier loại hai thư mục mã sinh `types/gen/` và `bridge/gen/`. Hiện CI chạy lại `cargo test` và so diff ở `types/gen/`. Khi dùng bộ sinh của P-C01, có tiếp tục so đầu ra với bản commit cho cả hai thư mục hay để bộ sinh xuất theo Prettier rồi đưa mã sinh vào bộ kiểm frontend?
- **[P-B05](P-B05-dau-luong-viet.md).** `path` có thể là `null` và ba trường kết quả hiện phục vụ kho giả. Khi đấu kho thật, có giữ chữ ký này và quy lỗi vận chuyển IPC về `internal.bug` hay chốt kiểu và cách báo lỗi theo luồng mở kho? Hộp thoại P-B01 chỉ báo lỗi mẫu. Luồng sửa kho thuộc phiếu đấu kho thật.
- Phiếu kế [P-B02](P-B02-bo-ui-chung.md), [P-B04](P-B04-editor-toi-thieu.md) và [P-D01](P-D01-bo-du-lieu-mau-vo.md).
- Hạn mức đã dùng chưa có số liệu.
- Người kiểm: chờ người kiểm chạy `pnpm tauri dev` trên Windows.
