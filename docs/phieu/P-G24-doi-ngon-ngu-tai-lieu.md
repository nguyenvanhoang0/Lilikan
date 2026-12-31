# P-G24 · Đổi được ngôn ngữ của một tài liệu (lõi và lệnh)

- **Tạo lúc** 2026-12-30 09:37 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, Đối chiếu bản dịch.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 9:14](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0914-ban-dich.md), MD-126 (đỏ). TL đã đọc `source.rs`: hai bên cùng ngôn ngữ thì từ chối, mà không lệnh nào đổi ngôn ngữ của Doc. TL sửa 30/12 theo mô phỏng [#1375](https://github.com/nguyenvanhoang0/Lilikan/pull/1375). Ngôn ngữ mặc định của Truyện tách sang P-C40: chưa lệnh nào ghi được. TL chốt 30/12 theo mô phỏng vòng 2 [#1382](https://github.com/nguyenvanhoang0/Lilikan/pull/1382). TL sửa 30/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md). Không chờ P-B50 nữa. TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Hợp đồng · **Mô phỏng** #1382 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-F58](P-F58-noi-mo-va-tao-ban-dich.md)

## Mục lục đọc

**9 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G24`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 108–135 | 108–135 | 113 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 715–775 | 715–775 | 154 |
| 3 | `crates/lilikan-core/src/modules/m10_tr/source.rs` | dòng 139–171 | 139–171 | 131 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1224–1232 | 1224–1232 | 216 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/progress.rs` | dòng 225–250 | 225–250 | 67 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` | dòng 70–116 | 70–116 | 122 |
| 7 | `crates/lilikan-core/src/modules/m09_pub/snapshot.rs` | dòng 130–200 | 130–200 | 264 |
| 8 | `crates/lilikan-core/src/modules/m09_pub/records.rs` | dòng 268–322 | 268–322 | 210 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/rename.rs` | dòng 20–65 | 20–65 | 158 |

## Mục tiêu

Dán một truyện ngắn tiếng Anh vào Lilikan để dịch sang tiếng Việt: đổi ngôn ngữ của tài liệu thành «Tiếng Anh», rồi tạo được bản dịch tiếng Việt. Nay tài liệu nào cũng là tiếng Việt và không đổi được, nên app báo «Bản dịch phải khác ngôn ngữ với bản gốc».

## Bất biến

1. Đổi ngôn ngữ không đổi chữ, phiên bản, mốc, lịch sử.
2. Hai đầu của một liên kết dịch còn hiệu lực không bao giờ cùng ngôn ngữ.
3. Tiến độ, lần đăng đã ghi giữ ngôn ngữ lúc ghi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | gắn được nguồn sau khi đổi |
| 2 | Đổi làm hai đầu một liên kết dịch trùng ngôn ngữ | không đổi; kết quả trả dạng «bị chặn» kèm danh sách Doc đang vướng, không phải `AppError` |
| 3 | `VI`, `vi`, `vi-VN`; `es-419`; mã sai dạng BCP 47 | ba thẻ đầu là cùng ngôn ngữ; nhận; `input.invalid` |
| 3b | Chương có mốc ở `vi`, đổi sang `vi-VN` | mốc vẫn hiện; nay so đúng chuỗi nên mất |
| 4 | Chương «Đã biên tập» ghi nhầm là `vi`, sửa thành `en`; có hai mốc và một lần đăng | mốc và lần đăng của chính Doc đó **vẫn hiện**, kèm ngôn ngữ lúc ghi ở lượt đọc; trang Tiến độ không coi là chưa có mốc. TL chọn, chủ dự án đổi được |
| 4b | Lần đăng `vi` chưa gắn bản, gắn bản sau khi đổi | gắn được |
| 5 | Doc là bản **gốc**, bản dịch đang ở Lưu trữ, `lang.pair` đang tắt: đổi làm hai đầu trùng | đều từ chối: liên kết vẫn còn hiệu lực trong kho |
| 6 | Doc đang mở ở khung khác; đang có chữ chưa lưu | chữ không mất; lượt lưu sau vẫn chạy |
| 7 | Gửi lại cùng `op_id`; đổi về đúng ngôn ngữ đang có; kho chỉ đọc | một kết quả; không ghi; từ chối |
| 8 | Sao lưu, phục hồi, Sao chép; nhập lại gói cũ sau khi đổi | đi theo; nhập gói cũ thì ngôn ngữ **giữ như máy này**, không khóa mục ([P-G28](P-G28-nhap-goi-nhan-chuong-doi-ten.md) ca 9) |
| 9 | Thân ý tưởng, bài của hồ sơ | `input.invalid`: chỉ Chương và bản thảo đổi được |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (một ca dùng) và bộ thử; `crates/lilikan-core/src/modules/m10_tr/` chỉ phép kiểm hai đầu; `src-tauri/src/editor.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (**một** lệnh `ed_doc_language_set`, phiếu cho phép); tệp sinh. `crates/lilikan-core/src/foundation/n2_library/` (`chapter_stages.rs`, `progress.rs`) và `crates/lilikan-core/src/modules/m09_pub/` (`snapshot.rs`, `records.rs`) (phép so, cách lọc mốc và lần đăng, `language_tag` ở `ProgressRow`, `StoryMark`); `crates/lilikan-core/src/common/` (hàm so ngôn ngữ), `crates/lilikan-core/src/contracts/`, `src-tauri/src/module_hooks.rs`, `state.rs` (điểm nối N3 với M10); **một** loại sự kiện `doc.language_changed` ở `danh_muc_ma.toml` (phiếu cho phép); trường `language_tag` ở `EdDocOpenRes`. Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** liệt kê mọi chỗ đọc `language_tag` của Doc và điều xảy ra khi nó đổi (tiến độ, lần đăng, bộ đếm, tìm kiếm, gói).
- Theo mẫu `n3_editor/rename.rs`: giá trị cũ bằng giá trị mới thì không ghi, không sự kiện; adapter gọi `note_saved`.
- **Một phép «cùng ngôn ngữ» cho mọi nơi:** so phần đầu của thẻ, không phân biệt hoa thường, đặt hàm ở `common/`, vì N2 và M9 không được import M10. #1175 (P-B50) đang có hàm cùng việc ở `m10_tr/source.rs`: bên gộp sau gọi hàm ở `common/`, bỏ bản riêng.
- **Ca 4:** mốc và lần đăng của một Doc lấy theo Doc, không lọc theo ngôn ngữ hiện tại; mỗi dòng trả kèm ngôn ngữ lúc ghi để màn ghi «ghi khi là Tiếng Việt».
- Thẻ chỉ kiểm dạng (phần đầu 2 đến 8 chữ cái, các phần sau 1 đến 8 chữ hoặc số), không thêm thư viện; không áp cho `ed_doc_create`.
- Ngôn ngữ mặc định của Truyện: P-C40.
- Mô-đun M10 kiểm hai đầu liên kết qua điểm nối, N3 không import mô-đun.
- Lối vào ở ⋯ của tài liệu thuộc [P-F05](P-F05-menu-tai-lieu-du-lenh.md); ở hộp bản dịch thuộc P-F58; ở thanh trạng thái theo L3 để sau.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** tự đoán ngôn ngữ từ chữ; nhiều ngôn ngữ trong một tài liệu.

## Tiến độ

- [x] Kế hoạch (không nộp riêng, theo [lam-tu-dong.md](../quy-trinh/lam-tu-dong.md) mục 4; danh sách chỗ đọc ngôn ngữ ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 3b, 4 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1487 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc** 9/9. Đọc thêm: mọi câu truy vấn lọc theo `language_tag` ở N2, N4, M8, M9, M10 (Hợp đồng đòi kê), màn Chương (biết mốc nào gửi không kèm Doc).
- **Đã xong:** lệnh `ed_doc_language_set` trả `saved` hoặc `blocked` kèm Doc vướng; `ed_doc_open` trả `language_tag`. Mốc và lần đăng đi theo Doc, hàng giữ ngôn ngữ lúc ghi và trả kèm ở `ProgressRow`, `StoryMark`, `StoryRecord`. Mọi phép so dùng `common/language.rs`.
- **Mốc Dự kiến, Đang viết** không gắn Doc: còn Doc của Chương mang ngôn ngữ lúc ghi thì thuộc ngôn ngữ đó, không thì theo Doc chính.
- **Lần đăng chưa gắn bản:** không còn Doc nào mang ngôn ngữ lúc ghi thì gắn được bản của Doc chính.
- **Ngoài phạm vi, có lý do:** `n4_versions/session_saves.rs` và `n5_search/target.rs` (một phép so, một trường mới); bản mẫu và bộ thử TS gãy kiểu vì trường mới.
- **Sửa ca cũ:** `keeps_progress_and_publications_separate_by_language` từng coi `VI` khác `vi`, trái ca 3; `returns_only_current_stages_in_the_main_language` nay có bản dịch `en` thật.
- **Còn mở:** nhập gói khóa mục vì khác ngôn ngữ thuộc P-G28 ca 9. `DocPane.svelte` còn dùng ngôn ngữ giao diện cho Doc, nay đọc được `language_tag`. Số dòng mục lục của phiếu khác lệch, TL chạy `--fix`.
- **Kiểm:** đủ bộ ở `AGENTS.md`, số liệu ở thân PR. Trang Tiến độ 3.000 Chương đọc 3,8 giây, bằng `main`; ghi một lượt 1.000 Chương 1,3 giây, trước là 0,6.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL:**

1. Mục tiêu tuần (`m08_journey/goal_progress.rs`) nối các lần xác nhận theo ngôn ngữ lúc ghi. Đổi ngôn ngữ rồi xác nhận lại Xong nháp thì Chương được tính vào tuần xác nhận lại, không ở tuần đầu. Ngoài phạm vi nên chưa sửa. Đề xuất: phiếu nhỏ ở M8, nối theo Doc.
2. Trang Tiến độ gửi ngôn ngữ của Truyện, nên Chương đã đổi sang ngôn ngữ khác hiện đủ mốc nhưng chưa chọn được bản để đăng hay gắn từ trang (lệnh lõi thì được). Đề xuất: `StoryChapter` trả ngôn ngữ của Chương, làm cùng phiếu giao diện.

**Đóng phiếu (TL, 30/12):** PR #1487 đã gộp vào `main` qua PR ghép #1598. Gói có liên kết dịch hai bài cùng ngôn ngữ: chủ dự án chốt 31/12 08:03, làm ở P-G28 ca 10.
