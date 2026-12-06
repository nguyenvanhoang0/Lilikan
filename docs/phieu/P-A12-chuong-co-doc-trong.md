# P-A12 · Chương mới có Doc trống trong cùng giao dịch

- **Làn** A · **Bước** S2 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-A03](P-A03-cau-truc-thu-vien.md), [P-A04](P-A04-vong-ghi-ban-van.md), [P-C02](P-C02-cau-hinh-theo-pham-vi.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

`lib_chapter_create` tạo Chương và Doc trống của Chương trong **một** giao dịch: hoặc có cả hai, hoặc không có gì. P-A03 làm cấu trúc mà không có Doc; P-A04 làm Doc mà không chạm N2 (câu hỏi A04-Q4 ở [Xử lý duyệt đợt 3](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md)). Phiếu này nối hai phần, trước P-B05.

Thêm 06/12 (câu hỏi duyệt vòng 3 P-C02): `lib_story_create` gọi ca dùng nhận bộ mặc định của N6 (`receive_story_defaults`, P-C02) trong cùng giao dịch tạo Truyện, để Truyện mới chụp mặc định Thư viện và `cfg.defaults_version` hiện tại.

## Đọc

- [Xử lý duyệt đợt 3](../phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-3-2026-12-06.md) mục A04-Q4
- [Hợp đồng giao tiếp v0](../phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2 dòng Chủ sở hữu và đoạn Gửi lại cùng `op_id`
- Ca dùng tạo Doc nhận giao dịch của bên gọi do P-A04 cung cấp (`n3_editor`)
- `docs/phat-trien/sqlite/workspace/nen/0002_n2_cau_truc.sql`, `0003_n3_soan_thao.sql`

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`

## Hợp đồng

`LibChapterCreateRes` thêm ID Doc của Chương. Không đổi tên lệnh.

## Dữ liệu

Tạo Truyện: một giao dịch ghi Truyện, sự kiện `structure.created` và bản chụp `story_received_defaults` qua ca dùng của N6. Tạo Chương: một giao dịch ghi dòng Chương, vị trí, Doc, revision trắng và hai sự kiện `structure.created`, `doc.created`. N2 gọi ca dùng của N3, không ghi bảng N3 trực tiếp.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; ngắt trước commit.
- Ngoài miền: như P-A03 và P-A04.

## Tiến độ

- [x] Gọi ca dùng tạo Doc của N3 trong giao dịch của `lib_chapter_create`
- [x] Trả ID Doc trong `LibChapterCreateRes`, sinh lại kiểu TS
- [x] Bộ thử ngắt và gửi lại
- [x] `lib_story_create` gọi `receive_story_defaults` trong cùng giao dịch

## Nghiệm thu

- [x] Tạo Chương rồi `ed_doc_open` Doc trả về: mở được revision trắng
- [x] Lỗi khi tạo Doc (giả lập) thì không có dòng Chương nào
- [x] Gửi lại cùng `op_id` không tạo Chương hay Doc thứ hai
- [x] Truyện mới giữ bộ mặc định đã nhận khi Thư viện đổi mặc định sau đó; gửi lại cùng `op_id` không chụp lần hai
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không giao diện. Không đổi cách đánh số Chương.

## Bàn giao

- Commit mã, bộ thử và kiểu sinh `5a5b44b`.
- Khi nhận phiếu, P-A03, P-A04 và P-C02 đã gộp dù bảng phiếu còn ghi `cho_duyet`. [PR #49](https://github.com/nguyenvanhoang0/Lilikan/pull/49) · [PR #46](https://github.com/nguyenvanhoang0/Lilikan/pull/46) · [PR #48](https://github.com/nguyenvanhoang0/Lilikan/pull/48)
- Kiểm đạt gồm `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test -q` (239 ca), `python3 docs/phat-trien/sqlite/kiem_tra.py` (1.865 mục), `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` (211 mục) và mọi `tools/check_*.py`. Trong `app/`, `pnpm run check`, `pnpm run lint` và `pnpm run format:check` đều đạt.
- Phiếu kế là [P-B05](P-B05-dau-luong-viet.md) khi đủ phụ thuộc. P-B05 dùng `doc_id` trả về để mở Doc sau khi tạo Chương.
- Hạn mức đã dùng chưa có số liệu.

**Câu hỏi cho chủ dự án**

- Với Chương được tạo từ P-A03 và chưa có liên kết Doc chính, lần gửi lại trả `conflict.state` và giữ nguyên dữ liệu. Có cần một ca dùng riêng để tạo Doc cho các Chương đã tồn tại?
- Với kho vừa dựng chưa có phạm vi Thư viện, N2 khởi tạo phạm vi và ngữ cảnh gốc trong lần tạo Truyện đầu tiên để N6 chụp mặc định. P-B05 có cần điểm khởi tạo sớm hơn cho luồng cấu hình trước khi tạo Truyện?
- **Đã tra** P-A12, P-A03, P-A04, P-C02, Hợp đồng giao tiếp §2, DDL v0 và ca dùng N3/N6.
