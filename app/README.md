# app · Giao diện Svelte 5 + TypeScript (làn B)

Từ thư mục `app/`, chạy `pnpm install --frozen-lockfile`, rồi `pnpm tauri dev` để mở cửa sổ.
Dùng `pnpm run check`, `pnpm run lint`, `pnpm run format:check` để kiểm mã và
`pnpm run build` để tạo bản tĩnh trong `dist/`.
Riêng `src/lib/types/gen/` đã có: kiểu sinh bởi ts-rs từ `crates/lilikan-core` (`cargo test`), không sửa tay.

Bố cục đã chốt (15 §2):

| Thư mục | Trách nhiệm |
|---|---|
| `src/app/` | Khởi chạy, route, navbar, vùng đặt màn hình, đăng ký mô-đun |
| `src/lib/ui/` | Token thiết kế, nút, trường, dialog, menu, danh sách, tab, trạng thái rỗng/lỗi/đang tải |
| `src/lib/editor/` | Tiptap 3, extension, IME, undo/redo trên một Doc |
| `src/lib/workspace/` | Khung, tab, quyền sửa, điểm Viết tiếp, lịch sử đọc |
| `src/lib/bridge/` | Lời gọi Tauri có kiểu (sinh từ `docs/phat-trien/hop-dong/lenh_nen_v0.toml`), đổi lỗi thành `AppError` |
| `src/lib/features/<mô-đun>/` | Màn hình và trạng thái riêng của từng phần; không import features khác (RG-06) |
| `src/lib/types/gen/` | Kiểu sinh tự động từ Rust |
| `src/lib/samples/` | Bộ dữ liệu mẫu và adapter mẫu cho gallery (15 §5), cùng kiểu với adapter thật |

Thiết kế tham chiếu: `docs/thiet-ke/` (HTML gốc từng bảng canvas và mục lục).
