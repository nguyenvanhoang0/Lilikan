# P-G40 · Một mốc cũ của một Chương bị hỏng vẫn mở được app để viết

- **Tạo lúc** 2026-12-30 18:50 (UTC+07:00)
- **Ảnh hưởng đến** Khởi động, Viết tiếp.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 18:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1813-bat-dau-viet.md), MD-185 (mức đỏ). TL sửa 30/12 theo mô phỏng [#1484](https://github.com/nguyenvanhoang0/Lilikan/pull/1484). TL chốt 30/12 theo mô phỏng vòng 2 [#1493](https://github.com/nguyenvanhoang0/Lilikan/pull/1493). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Mô phỏng** #1493 đã duyệt 30/12 · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**8 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G40`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/resume.rs` | dòng 250–460 | 250–460 | 703 |
| 2 | `crates/lilikan-core/src/foundation/n4_versions/tests/continue_writing.rs` | dòng 490–540 | 490–540 | 139 |
| 3 | `app/src/app/App.svelte` | dòng 1233–1274 | 1233–1274 | 210 |
| 4 | `app/src/app/App.svelte` | dòng 1844–1869 | 1844–1869 | 74 |
| 5 | `src-tauri/src/editor.rs` | dòng 261–296 | 261–296 | 114 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 320–420 | 320–420 | 295 |
| 7 | `app/src/app/LiveResumeCard.svelte` | dòng 50–147 | 50–147 | 294 |
| 8 | `crates/lilikan-core/src/foundation/n6_framework/diagnostics/mod.rs` | dòng 205–237 | 205–237 | 122 |

## Mục tiêu

Ổ đĩa có một chỗ hỏng, trúng một mốc cũ của Chương 12. Tối mở app: vào thẳng Chương 12 bản mới nhất, con trỏ ở đầu bài, viết tiếp được. Nay cả app chỉ còn một câu lỗi và nút «Đọc lại», bấm mãi vẫn vậy; hai mươi Truyện khác cũng không vào được.

## Bất biến

1. Mốc cũ chỉ để **dò chỗ con trỏ**: đọc không được thì coi như không tìm ra đoạn, không làm hỏng lượt mở.
2. Bản đang viết hỏng thì vẫn báo lỗi, không mở một bản khác thay mà không nói.
3. Điểm Viết tiếp không bị xóa vì một lượt đọc lỗi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đoạn chứa con trỏ đã xóa, mốc cũ dùng để dò bị hỏng | mở đúng Chương, bản mới nhất, ở đầu bài (`DocumentStart`) |
| 1b | Như ca 1 nhưng mở Chương 12 từ trang Truyện (`ed_doc_open`) | như ca 1 nếu đường mở này dùng cùng phép dò; không dùng thì ghi ở Bàn giao |
| 2 | Như ca 1 nhưng mốc nằm ở đường kế thừa của nhánh | như ca 1 |
| 3 | Bản đang viết của Chương 12 hỏng | màn lỗi có «Đọc lại» (chính) và «Mở Thư viện»; câu lỗi như `loi.toml`, không nêu tên Chương, vì lệnh trả lỗi không mang tên |
| 4 | Bấm «Mở Thư viện» ở ca 3 | vào Thư viện như khi chưa có điểm viết tiếp; Truyện khác, Cài đặt, sao lưu dùng được; thẻ Viết tiếp báo lỗi như nay |
| 5 | Lỗi tạm thời (`db.busy`) | như nay: «Đọc lại» là đủ |
| 6 | Mở lại app sau ca 4 | điểm cũ còn, lại vào ca 3 nếu chưa viết ở đâu khác |
| 7 | Kho chỉ đọc | như ca 1, ca 4 |
| 8 | Mốc cũ hỏng được phát hiện ở ca 1 | để lại một dòng chẩn đoán: mã lỗi, không tên, không chữ. **Mỗi mốc một dòng trong một lần mở kho**, dù thẻ Viết tiếp, Bảng lệnh hay Soạn thảo cùng gọi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/resume.rs`, bộ thử ở `n3_editor/`, `n4_versions/tests/continue_writing.rs`; `src-tauri/src/editor.rs`, `crates/lilikan-core/src/foundation/n6_framework/diagnostics/`, `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại mẫu mới cho ca 8, phiếu cho phép); `app/src/app/App.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Chỉ nuốt lỗi đọc nội dung của **mốc cũ** trong hàm dò hàng xóm (`db.integrity`, `io.unreadable`); lỗi bận, lỗi mã khác vẫn trả lên.
- Ca `damaged_history_is_not_purged` đổi kỳ vọng: nay trả bài ở đầu, và mốc hỏng **vẫn còn** trong kho.
- Chỉ bọc lượt **đọc nội dung** của mốc cũ; hai lượt tra bảng trước nó mà lỗi thì vẫn trả lên.
- Ca 8 theo khuôn mẫu `search_index` của P-G26 vừa gộp. Lõi báo mã lỗi cho adapter qua một hàm nội bộ, **không** đổi kiểu trả của `ed_resume_get`.
- «Mở Thư viện» đi đúng đường `point = null` đang có, không viết đường thứ hai.
- [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md) sửa cùng `App.svelte`, màn kho hỏng: bên gộp sau lấy `main`. Phục hồi khi cả kho hỏng là [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md).
- [P-G41](P-G41-luu-loi-de-lai-dau.md), [P-G42](P-G42-giao-dien-khong-dung-duoc-tu-mo-lai.md) cũng thêm loại mẫu ở `n6_framework/diagnostics/`: phiếu này chỉ thêm loại của mình; bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** vá mốc hỏng; dọn mốc hỏng.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [x] Bộ thử của P-A61, P-E26 đạt; ngoài ca nêu trên không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Phục hồi từ bản sao lưu.

## Bàn giao

- **Đã đọc** 8/8, mô phỏng #1484, #1493. Đọc thêm: `n3_editor/mod.rs` (`ed_doc_open` dùng chung phép dò), `n1_vault/storage/mod.rs` (mã lỗi SQLite, vòng giao dịch).
- **Đã xong** Mốc cũ hỏng thì Viết tiếp mở bản mới nhất ở đầu bài, và để lại một dòng `damaged_revision` cho mỗi mốc trong một lần mở kho. Màn đọc điểm lỗi có thêm «Mở Thư viện».
- **Ổ có chỗ hỏng thật** SQLite tự lùi giao dịch khi lỗi đọc đĩa, còn khi trang hỏng cấu trúc (`io.unreadable`, gặp ở Chương dài) thì giữ giao dịch nhưng từ chối commit. Vì vậy `n3_editor/history.rs` gặp mốc hỏng kiểu nào cũng bỏ giao dịch, chạy lại lượt mở một lần và bỏ qua mốc đó.
- **Vòng 1** Người duyệt nêu 1 Chặn (`io.unreadable` vẫn chặn mở app), 1 Nên sửa (ca 7 thiếu ca 4 ở kho chỉ đọc); đã sửa cả hai. Bất biến: mốc cũ hỏng kiểu nào cũng mở được; lượt bị bỏ không để lại dấu; bản đang viết hỏng vẫn báo lỗi. Ca mới `a_malformed_page_in_history_still_opens`; ca 1b, 2, 3, 7 nay chạy cả hai kiểu hỏng. Trên mã trước khi sửa, `cargo test -p lilikan-core --lib continue_writing` đỏ bốn ca (ca mới, 1b, 2, 7) vì «database disk image is malformed»; sau khi sửa xanh. Kịch bản của người duyệt chạy lại đạt ở 3.000 đến 10.000 chữ.
- **Ca 1b** `ed_doc_open` từ trang Truyện dùng cùng phép dò, nên cũng được sửa.
- **Điểm nối** `Editor::take_damaged_history()` trả mã chưa báo; adapter gọi sau `ed_resume_get`, `ed_doc_open`. `Recorder::damaged_revision(code)`. Kiểu trả của lệnh không đổi.
- **Danh mục** khóa mới `[diagnostics] damaged_revision_kind`.
- **Ca đỏ** ca 1, 2, 7 và lỗi đĩa đỏ ở lõi trên mã cũ; ca 3, 4, 6 đỏ ở Playwright vì thiếu nút. Ca 1b, 8 đỏ khi tắt phép nhận mốc hỏng; ca lỗi đĩa đỏ lại khi bỏ lượt chạy lại. Hồi quy, xanh trên mã cũ: ca 3 ở lõi, ca 5.
- **Ngoài Phạm vi sửa** `src-tauri/src/tests/damaged_history.rs` và một dòng `mod` ở `tests.rs`: ca 8 chỉ kiểm được qua lệnh thật.
- **Chỗ lệch bản sao** không có bảng cho màn này; hàng nút theo màn «Chưa mở kho». Ghi ở [nợ hình](../phat-trien/no-hinh/P-G40.md).
- **Kiểm** (Linux, vòng 1) fmt, Clippy, SQLite, hợp đồng, mọi `tools/check_*.py` đạt; Tauri 612 ca đạt; lõi đạt 3.984 ca, trừ ba ca `p_c13_…` tệp chỉ đọc, đỏ vì máy chạy bằng root, đạt bằng người dùng thường. App: check, lint, format:check, build, `node --test` đạt; Playwright 213 ca của năm tệp chạm khởi động, Viết tiếp đạt (Chromium 1243 có sẵn, không phải bản ghim), cả bộ chờ CI.
- **Còn mở** CI ở commit cuối. #1546 đổi `Event::SearchIndex` thành mẫu chung có `SampleKind`: bên gộp sau đưa `damaged_revision` vào bảng đó. Chạm thêm #1535, #1556, #1578 (`diagnostics/`), #1487 (`editor.rs`, danh mục), #1565 (danh mục), #1435, #1521, #1522, #1545, #1570 (`App.svelte`, `vi.json`).
- **Tiêu hao** 2 phiên; không có số đo hạn mức.
- **Câu hỏi cho TL** (1) Tên `damaged_revision` do người làm đặt vì phiếu cho thêm loại mà chưa cho tên; giữ không? (2) Trang tải lại khi đang ở Cài đặt mà đọc điểm lỗi: «Mở Thư viện» đưa về Thư viện đúng chữ trên nút, không ở lại Cài đặt; đúng ý không?
