# P-D01 · Bộ dữ liệu mẫu cho vỏ và gallery

- **Làn** D · **Bước** 2 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-B01](P-B01-dung-vo-tauri-svelte.md) (cần `tsconfig`, `svelte-check` để kiểm kiểu adapter mẫu) · **Mở khóa** [P-B03](P-B03-vo-app-thu-vien.md)

## Mục tiêu

`app/src/lib/samples/`: dữ liệu mẫu JSON theo kiểu thật và adapter mẫu cho Thư viện, Studio.

## Đọc

- [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md) §5 Bộ dữ liệu mẫu
- `docs/phat-trien/sqlite/du_lieu_mau/workspace.sql` (cùng tên, cùng ID khi có thể)

## Phạm vi sửa

`app/src/lib/samples/`

## Hợp đồng

Không đổi.

## Dữ liệu

Đủ: bản thảo độc lập, Chương ngoài và trong Quyển, tên dài, Việt–Anh, Unicode tổ hợp, ảnh, mục Dùng chung, thiếu dữ liệu.

## Miền hỗ trợ
Chỉ các mã MHT ([mien-ho-tro.md](../quy-trinh/mien-ho-tro.md)).

## Tiến độ

- [x] Dữ liệu mẫu JSON theo kiểu thật
- [x] Adapter mẫu cho Thư viện và Studio
- [x] Đối chiếu ID với `du_lieu_mau/workspace.sql`

## Nghiệm thu

- [x] Mỗi trường hợp trong 15 §5 có ít nhất một mục
- [x] ID dạng UUID, trùng với dữ liệu mẫu SQLite khi cùng đối tượng
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không viết màn hình.

## Bàn giao

- Commit mã `ac7faa9`.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (47 ca).
- Đạt `python3 docs/phat-trien/sqlite/kiem_tra.py` (1858 mục), `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 mục), `python3 tools/check_boundaries.py` (97 mục) và `python3 tools/check_generated_ts.py`.
- Đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check` và `node --test src/lib/samples/workspace.test.js` (3 ca) trong `app/`.
- Phiếu kế [P-B03](P-B03-vo-app-thu-vien.md), khi đủ P-B06 và P-B07.
- Hạn mức đã dùng chưa có số đo.

### Câu hỏi cho chủ dự án

- **15 §5 · Kiểu adapter:** Wrapper của `lib_shelf_list`, `lib_story_get`, `lib_chapter_list` và `ed_doc_open` đang chờ ts-rs sinh kiểu yêu cầu và kết quả. P-D01 dùng kiểu ID và lỗi đã sinh, cùng kiểu đọc cục bộ trong `samples/`. Khi có kiểu thật, P-B03 nên ánh xạ sang kiểu đọc của vỏ hay để vỏ dùng trực tiếp kiểu sinh?
