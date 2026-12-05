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

- Commit triển khai `2430c7f` sau rebase. Sửa D01-1, D01-2, D01-3 ở `c6e8522`.
- Đạt `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (47 ca).
- Đạt `python3 docs/phat-trien/sqlite/kiem_tra.py` (1859 mục), `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 mục), `python3 tools/check_boundaries.py` (97 mục) và `python3 tools/check_generated_ts.py`.
- Đạt `pnpm run check`, `pnpm run lint`, `pnpm run format:check`, `pnpm run build` và `node --test src/lib/samples/workspace.test.js` (6 ca) trong `app/`.
- Phiếu kế [P-B03](P-B03-vo-app-thu-vien.md), khi đủ P-B06 và P-B07.
- Hạn mức đã dùng chưa có số đo.

### Bất biến khi sửa sau duyệt vòng 1

- **D01-1** · Chi tiết Truyện có thể loại, tổng Chương và tổng chữ. Giá trị thiếu khác số 0. Số vị trí và số Chương được giữ theo Truyện khi đọc cả Truyện, riêng Quyển hoặc ngoài Quyển.
- **D01-2** · Kệ có trang kế tiếp ở cỡ mặc định của danh mục. Mỗi nhóm được lọc và sắp xếp trước khi cắt trang, kết quả cho biết tổng số mục sau lọc.
- **D01-3** · Doc đọc qua Studio có revision đang mở và quyền sửa. Điểm Viết tiếp có thể thiếu. Khi có điểm, nó trỏ đúng Doc, nhánh, phiên bản và revision, kèm con trỏ và vị trí cuộn.

### Hồi quy sau duyệt vòng 1

Chạy trong `app/`. Trước sửa, chạy ba ca trên mã `ca9f461` sau rebase.

```sh
node --test --test-name-pattern='returns story metadata|paginates shelf stories|opens the SQLite sample revision' src/lib/samples/workspace.test.js
```

| Mục | Ca thử | Trước sửa | Sau sửa |
|---|---|---|---|
| D01-1 | `returns story metadata and chapter numbers in every scope` | Đỏ. Thể loại là `undefined`. | Xanh. Đủ thể loại, tổng Chương và tổng chữ. Kiểm riêng số 0, thiếu số chữ và số của Chương qua ba phạm vi. |
| D01-2 | `paginates shelf stories at the configured default and a selected size` | Đỏ. Trang đầu trả 2 Truyện thay vì 24. | Xanh. 25 Truyện vượt một trang ở cỡ mặc định 24. Ca thử kiểm cỡ 10, lọc và xếp tên trước khi phân trang. |
| D01-3 | `opens the SQLite sample revision with a resume point` | Đỏ. `rev` là `undefined`. | Xanh. Revision đúng với tuple đầu Doc trong SQLite. Ca thử kiểm điểm Viết tiếp, biến thể chỉ đọc và Doc chưa có điểm. |

### Quyết định của chủ dự án

- **Q1** · Adapter mẫu và thật cùng kiểu kết quả. Phiếu dùng kiểu cục bộ theo tên trường đã có trong hợp đồng và DDL. Khi P-A03 và P-A04 xuất kiểu đầy đủ, dùng kiểu sinh tại điểm lắp ghép.
- **Q2** · `listChapters` nhận phạm vi có tên `story`, `volume` hoặc `outside_volume`. Số vị trí và số Chương vẫn theo Truyện khi lọc theo Quyển. Chương ngoài Quyển trong mẫu là mục có vị trí và để trống số Chương.
- **Q3** · Gallery tự dựng trạng thái tải, rỗng, lỗi lưu và chỉ đọc từ biến thể dữ liệu và giá trị lỗi mẫu. Bố cục và tương tác do phiếu màn hình sở hữu.
- Cách đối chiếu ID và tên theo tuple cùng việc kiểm toàn bộ phân loại và nội dung mẫu với schema thuộc đợt TL dọn dẹp của review vòng 1. Chạy bộ thử Node trong CI thuộc [P-C06](P-C06-sqlite-va-kiem-trong-ci.md).

### Câu hỏi cho chủ dự án

Q1–Q3 đã có quyết định trong PR #27.
