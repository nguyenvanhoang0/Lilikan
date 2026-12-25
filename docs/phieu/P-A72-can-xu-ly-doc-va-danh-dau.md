# P-A72 · Cần xử lý: đọc danh sách và đánh dấu xong, bỏ qua, mở lại

- **Tạo lúc** 2026-12-25 15:50 (UTC+07:00)
- **Ảnh hưởng đến** `n2_library`; màn Cần xử lý của [P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md) khi nối (dự kiến).
- **Bản sửa của** Không có. Hai lệnh `lib_review_list`, `lib_review_resolve` có trong danh mục từ đầu mà lõi chưa có ca dùng nào: các mô-đun đã ghi việc vào `review_queue` nhưng không ai đọc được. Thấy khi rà phiếu nối đợt 3; chủ dự án đồng ý 25/12 15:37.

- **Làn** A · **Bước** Đợt 3 (3g) · **Cỡ** M · **Hạng** Thường · **Dấu** — · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B81](P-B81-can-xu-ly-va-gan-lai-neo.md) đã gộp #679); **Mở khóa** phiếu nối màn Cần xử lý (dự kiến)

## Mục lục đọc

**7 mục · khoảng 3.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A72`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–228 | 1–228 | 832 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 112–134 | 112–134 | 126 |
| 3 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 176–200 | 176–200 | 423 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 1–60 | 1–60 | 263 |
| 5 | `src-tauri/src/library.rs` | dòng 1–80 | 1–80 | 198 |
| 6 | `app/src/lib/features/review-queue/queue.ts` | dòng 1–109 | 1–109 | 397 |
| 7 | `docs/phieu/P-B81-can-xu-ly-va-gan-lai-neo.md` | dòng 30–60 | 30–60 | 863 |


## Mục tiêu

Tác giả xóa một đoạn có neo cảnh và xóa vĩnh viễn một hồ sơ đang được nhắc tới. Mở Cần xử lý: hai việc đang mở, mỗi việc có tên Truyện, loại việc, tên của thứ bị ảnh hưởng, lúc phát sinh. Lọc theo «Cần gắn lại neo cảnh» còn một. Bấm Bỏ qua thì việc rời danh sách đang mở; xem nhóm Đã bỏ qua thì thấy, bấm Mở lại thì về.

## Bất biến

1. **N2 là nơi duy nhất đọc và đổi trạng thái theo lệnh.** Phiếu không đổi cách các mô-đun mở, đóng việc.
2. **Đánh dấu không sửa dữ liệu gốc.** Bỏ qua hay đánh dấu xong không đụng cảnh, hồ sơ.
3. **Không ghi trên trạng thái đã cũ.** Bên gọi gửi trạng thái đang thấy; khác hiện trạng thì `conflict.stale`. Đích đã đúng trạng thái muốn đặt thì thành công, không ghi (gửi lại an toàn).
4. **Chuyển hợp lệ:** `open` → `done`, `dismissed`; `done`, `dismissed` → `open`; `stale` → `done`. Khác đi thì `input.invalid`. `resolved_utc_ms` có giờ khi rời `open`, trống khi mở lại.
5. **Việc không bị giấu.** Loại việc app chưa biết, đích đã xóa vĩnh viễn, tên không đọc được: vẫn có dòng, tên trống.
6. **N2 không đọc bảng của mô-đun.** Tên hồ sơ, cảnh, ý tưởng lấy qua điểm nối; một điểm nối lỗi thì chỉ các tên đó trống.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Lọc theo loại việc, theo Truyện, theo trạng thái, kết hợp | đúng tập; `counts` theo loại không đổi khi lọc loại |
| 3 | 60 việc, cỡ trang 24, có việc cùng mili-giây | ba trang, không trùng, không sót |
| 4 | Bỏ qua việc vừa được mô-đun đóng | `conflict.stale` |
| 5 | Gửi lại Bỏ qua sau khi mất kết quả | thành công, `resolved_utc_ms` không đổi |
| 6 | Mở lại việc đã xong; đánh dấu `stale` thành bỏ qua | `open`, giờ trống; `input.invalid` |
| 7 | Việc của Truyện ở Lưu trữ | không có trong danh sách; khôi phục Truyện thì có lại |
| 8 | Việc của Thư viện (hồ sơ Dùng chung) | có, tên Truyện trống |
| 9 | Đích ở Lưu trữ; đã xóa vĩnh viễn; mã loại lạ | dòng vẫn có, `target_presence` đúng |
| 10 | Tắt Wiki, Timeline | việc cũ vẫn đọc và đánh dấu được |
| 11 | Mô-đun mở lại việc tác giả đã đánh dấu xong | theo cách mô-đun đó đang làm (hồi quy) |
| 12 | Kho chỉ đọc | đọc được; đánh dấu trả lỗi chỉ đọc sẵn có |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (tách `review.rs` khi cần) và bộ thử; `m01_idea/`, `m02_wiki/`, `m04_tl/`: **chỉ** hiện thực điểm nối tên (ngoài làn A, phiếu cho phép); `src-tauri/src/library.rs`, `main.rs` và bộ thử adapter; kiểu TS sinh lại. Không migration, không thêm tên lệnh.

## Hợp đồng

- `lib_review_list`: `Req { scope_id?, item_kinds?, state, after?, limit }`, `Res { items, next, counts }`. `state` là một giá trị; `counts: [{ item_kind, count }]` đếm theo `scope_id`, `state`, chỉ ở trang đầu. Việc mới nhất trước, rồi theo ID. `limit` 1–200.
- `items: [{ item_id, item_kind, source_part, state, scope_id, story_title, context_id, target_id, target_kind, target_title, target_presence, payload, created_utc_ms, resolved_utc_ms }]`. `target_presence`: `active`, `archived`, `missing`. `payload` trả nguyên JSON.
- `lib_review_resolve`: `Req { op_id, item_id, expected_state, state }`, `Res { item }`.
- **Điểm nối tên:** một trait ở N2, ví dụ `ReviewTargetNames { fn kind(&self) -> &str; fn titles(&self, conn, ids) -> Result<Map<Uuid, String>, AppError> }`, adapter truyền danh sách. Truyện, Quyển, Chương, Doc do N2 tự đọc. Tên cảnh lấy tiêu đề, trống thì trống.
- Một lượt đọc dùng một ảnh chụp; số câu SQL không tăng theo số việc.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 5.000 việc.
- Ngoài miền: gắn lại neo từ màn này; tự đóng việc theo lịch; gộp nhiều việc cùng đích.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Đọc, đánh dấu, điểm nối tên
- [ ] Hai lệnh ở adapter, bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt.
- [ ] Mỗi lệnh có ca thành công và ca lỗi đi nguyên mã lõi ở bộ thử adapter.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn thật (phiếu nối sau); loại việc mới; đổi cách mở, đóng việc của mô-đun.

## Bàn giao
