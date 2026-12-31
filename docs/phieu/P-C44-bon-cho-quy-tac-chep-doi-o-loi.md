# P-C44 · Lõi: mốc tiến độ của mục tiêu theo đúng tài liệu; ba cảnh cuối không tải cả Truyện; một hàm đếm tiếng, một danh sách cột

- **Tạo lúc** 2026-12-31 11:15 (UTC+07:00)
- **Ảnh hưởng đến** Hành trình viết, danh sách Timeline.
- **Bản sửa của** Không có. [kiểm định mã nguồn 31/12 9:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0948.md), mục 1 đến 4. TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo [kiểm định mã nguồn 17:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1748.md). TL sửa 31/12 theo mô phỏng [#1665](https://github.com/nguyenvanhoang0/Lilikan/pull/1665).

- **Làn** C · **Bước** Đợt 3 (dọn mã) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, M8), Hợp đồng · **Mô phỏng** #1665 đã duyệt 31/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F05](P-F05-menu-tai-lieu-du-lenh.md)

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C44`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m08_journey/goal_progress.rs` | dòng 250–310 | 250–310 | 285 |
| 2 | `crates/lilikan-core/src/common/language.rs` | dòng 1–60 | 1–60 | 299 |
| 3 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 20–60 | 20–60 | 149 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 40–75 | 40–75 | 243 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/word_count.rs` | dòng 1–85 | 1–85 | 380 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/manuscript/words.rs` | dòng 1–80 | 1–80 | 305 |
| 7 | `app/src/lib/features/scene-forms/last-scenes.ts` | dòng 1–39 | 1–39 | 193 |
| 8 | `crates/lilikan-core/src/modules/m10_tr/terms.rs` | dòng 235–245 | 235–245 | 43 |

## Mục tiêu

Chương xong nháp ở tuần 1. Tuần 2 đổi ngôn ngữ Chương sang tiếng Anh rồi xác nhận lại: tuần 1 vẫn được tính, tuần 2 không được cộng nhầm. Đi ↑ ↓ qua danh sách Timeline của Truyện 3.000 Chương: cửa sổ không khựng.

## Bất biến

1. Đổi ngôn ngữ của tài liệu không tạo lượt xong nháp mới. Rút lại thật, và bản dịch, vẫn tính theo [P-M50](P-M50-ky-xong-nhap-theo-lan-dau.md).
2. Số tiếng ở Soạn thảo, ở lượt nhập tệp và ở Lưu trữ ra từ cùng một hàm.
3. Đổi cách đọc, không đổi kết quả ở các trường hợp khác.

## Bảng ca

| # | Phần | Tình huống | Được |
|---|---|---|---|
| 1 | Mục tiêu | Ca ở Mục tiêu; đổi «vi» sang «vi-VN» rồi xác nhận lại | tuần 1 còn 1, tuần 2 là 0 |
| 2 | Mục tiêu | Bản gốc xong nháp tuần 1, bản dịch xong nháp tuần 2 | mỗi tuần 1, như ca 5 của P-M50; ca thử `m50_languages_can_count_in_separate_weeks` giữ nguyên |
| 3 | Mục tiêu | Rút lại rồi xác nhận lại, không đổi ngôn ngữ | như nay |
| 4 | Timeline | Chọn lần lượt 20 Timeline của Truyện 3.000 Chương, 10.000 cảnh | mỗi lượt dưới 50 ms ở lõi; không tải danh sách mọi cảnh |
| 5 | Timeline | Ba cảnh cuối khi có cảnh Lưu trữ, cảnh chưa gắn; Truyện chưa viết cảnh nào | đúng như trang đọc nay hiện; lấy ba cảnh dự kiến cuối |
| 6 | Đếm tiếng | Mọi ca mẫu chạy trên hai hàm cũ và hàm mới | bằng nhau; chỉ còn một hàm ở `common/`, một tệp ca mẫu |
| 7 | Quan hệ | Bảy câu SQL gọi `read_span` | dùng chung một hằng danh sách cột đặt cạnh `read_span`; câu `SELECT s.*` ở `merge/survey.rs` giữ nguyên; bộ thử Quan hệ như cũ |
| 8 | Chữ của đoạn | Đọc chữ một đoạn: `paragraph_text` (`n3_editor/anchor.rs`), `relocate_caret` (`resume.rs`), `collect_paragraphs` (`m02_wiki/candidates.rs`) | N3 mở một hàm đọc các đoạn kèm chữ, ba nơi gọi hàm đó; vị trí ký tự như cũ |
| 9 | Ngôn ngữ | `terms.rs` tự cắt mã ngôn ngữ bằng `base_language` | dùng hàm chung ở `common/language.rs`; «vi-VN», « vi » cho cùng kết quả như nay |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m08_journey/`, `crates/lilikan-core/src/common/`, `crates/lilikan-core/src/foundation/n3_editor/` (`word_count.rs`, `anchor.rs`, `resume.rs`, `mod.rs`), `crates/lilikan-core/src/modules/m02_wiki/candidates.rs`, `crates/lilikan-core/src/foundation/n1_vault/manuscript/` (`words.rs`, nơi gọi ở `split.rs`), `crates/lilikan-core/src/modules/m03_rel/direct/`, `crates/lilikan-core/src/modules/m04_tl/`, `crates/lilikan-core/src/modules/m10_tr/terms.rs` (bỏ `base_language`) và bộ thử; `src-tauri/src/timeline.rs`, `main.rs`; `tools/ci_scope.sh` (một dòng nếu Rust đọc tệp ca mẫu ở `app/`); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh đọc, phiếu cho phép); `app/src/lib/features/scene-forms/Timelines.svelte`, `app/src/lib/bridge/`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Mỗi phần một commit.
- Phần 1: nối theo `(context_id, chapter_id, doc_id)` của mốc; không viết phép so ngôn ngữ thứ ba.
- Phần 2: lệnh mới `tl_last_scenes` { `context_id`, `story_id`, `limit` } trả { `scenes`: [{ `scene_id`, `title`, `number` }] }; `limit` từ 1 đến 20, ngoài khoảng thì `input.invalid`; ngữ cảnh không thuộc Truyện thì `notfound.object`; chạy ngoài luồng cửa sổ như [P-G49](P-G49-lenh-cham-kho-khong-dung-luong-cua-so.md).
- Phần 3: hàng 8p của [P-F77](P-F77-don-sau-dot-1500.md) và ca mẫu của [P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md) chạm cùng tệp ca mẫu: bên gộp sau lấy `main`.
- Timeline độc lập ngoài miền của phần 2: vẫn đọc như nay.
- Hàm đếm chung luôn chuẩn hóa NFC trước, như bản của N3. `paragraph_text` ở `m01_idea/ideas.rs` để nguyên.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-06.
- **Ngoài miền:** đổi quy tắc đếm tiếng; đổi cách tính kỳ của mục tiêu.

## Tiến độ

- [ ] Ca đỏ của phần 1, số đo của phần 2
- [ ] Sáu phần
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ghi số đo trước và sau của ca 4.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi quy tắc đếm tiếng.

## Bàn giao

Điền trước khi mở PR.
