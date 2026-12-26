# P-B91 · Mọi Truyện trong app có đủ trường và mục mặc định của Wiki

- **Tạo lúc** 2026-12-23 22:20 (UTC+07:00)
- **Ảnh hưởng đến** [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md) (trường Giới tính), phiếu nối lệnh của màn Wiki (P-B47, dự kiến), [P-B66](P-B66-wiki-tao-va-soan-ho-so.md).
- **Bản sửa của** Không có. Việc còn mở ở Bàn giao của [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md) («Phiếu nối gọi `initialize_scope` khi mở kho và khi tạo Truyện»), câu 1 của mô phỏng P-M60 (#697); chủ dự án đồng ý mở phiếu 23/12 22:07. Sửa 24/12 (TL) theo mô phỏng #706, chủ dự án đồng ý 08:26: định nghĩa «thiếu», bù cả Truyện đang Lưu trữ, bỏ nhật ký chẩn đoán, một giao dịch, ca bắt lượt ghi rỗng.

- **Làn** B · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Thường · **Mô phỏng** #706 đã duyệt 24/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-B42](P-B42-lenh-tauri-wiki.md) đã gộp); **Mở khóa** P-B47 (dự kiến)

## Mục lục đọc

**9 mục · khoảng 900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B91`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 20–111 | 20–111 | 303 |
| 2 | `src-tauri/src/vault.rs` | dòng 233–260 | 233–260 | 135 |
| 3 | `src-tauri/src/library.rs` | dòng 26–34 | 26–34 | 18 |
| 4 | `src-tauri/src/import_export.rs` | dòng 275–327 | 275–327 | 132 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/tests.rs` | dòng 95–125 | 95–125 | 79 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 110–150 | 110–150 | 112 |
| 7 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 16–25 | 16–25 | 71 |
| 8 | `src-tauri/src/jobs.rs` | dòng 180–196 | 180–196 | 44 |
| 9 | `src-tauri/src/tests/wiki.rs` | dòng 13–37 | 13–37 | 55 |

## Mục tiêu

Tác giả tạo Truyện «Mùa gió chướng» trong app: từ điển trường của Truyện có ngay «Vai trong dàn» và đủ các mục mặc định của Wiki. Kho tạo từ bản cũ, đã có ba Truyện thiếu các mục này: mở kho một lần là đủ, tên mục đã sửa và cờ ẩn của trường giữ nguyên.

## Nguyên nhân

`initialize_scope` ở lõi đã có và chạy lại an toàn, nhưng ngoài bộ thử chưa nơi nào gọi. Truyện thật vì vậy không có trường và mục mặc định nào; mọi mặc định thêm sau này (Giới tính ở P-M60) cũng không tới được tác giả.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/catalog.rs` và bộ thử của nó (ngoài làn B, phiếu cho phép, ghi lý do trong PR); `src-tauri/src/vault.rs`, `library.rs`, `import_export.rs`, `src-tauri/src/tests/`. Không migration, không lệnh mới, không đổi kiểu hay mã lỗi, không sửa `n2_library/`.

## Hợp đồng

- **Ca dùng mới ở lõi** `initialize_missing_scopes(vault, now) -> số phạm vi đã bù`: một lượt đọc tìm phạm vi Thư viện và Truyện còn thiếu ít nhất một trường hoặc mục mặc định, rồi chỉ ghi các phạm vi đó. Không thiếu gì thì **không mở lượt ghi**, để mở kho không chậm thêm. Mọi phạm vi thiếu ghi trong **một** giao dịch. Danh sách so lấy từ đúng nguồn mà `initialize_scope` dùng, nên P-M60 thêm trường thì không phải sửa hàm này.
- **«Thiếu» nghĩa là:** không có hàng trường hoặc mục mặc định theo mã; hoặc (khi P-M60 đã gộp) trường mặc định `builtin = 1`, kiểu `option`, thiếu một lựa chọn có `builtin_code`. Trường cùng mã do tác giả tạo, và trường có sẵn đã đổi kiểu, **không** tính là thiếu; tính nhầm thì mỗi lần mở kho đều ghi lại.
- **Bù cả Truyện đang Lưu trữ**, vì khôi phục Truyện không đi qua ba chỗ gọi dưới đây.
- **Gọi `initialize_missing_scopes` ở ba chỗ của adapter:** sau khi mở kho (mọi đường qua `open_entry`), sau `lib_story_create` (bù luôn phạm vi Thư viện nếu thiếu), và khi việc nhập gói xong (Truyện nhập có thể tạo từ bản cũ).
- **Không chặn việc chính.** Bù lỗi thì mở kho, tạo Truyện, nhập gói vẫn trả kết quả như nay; bỏ qua lỗi (app chưa có nhật ký chẩn đoán), lần mở kho sau bù tiếp. Kho chỉ đọc thì trả 0 ngay, trước khi đọc.
- **Không ghi đè:** tên đã sửa, cờ ẩn, kiểu đã đổi và trường tác giả tự tạo trùng mã giữ nguyên, như `initialize_scope`.
- Chạy cả khi Wiki đang tắt ở Truyện: bật Wiki sau đó thì đã có đủ.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Kho tới 200 Truyện. Ngoài miền: phạm vi thiếu do tệp kho hỏng.

## Tiến độ

- [x] Ca đỏ theo Nghiệm thu
- [x] Ca dùng ở lõi, ba chỗ gọi, Bàn giao

## Nghiệm thu

- [x] Ca ở Mục tiêu, đi qua lệnh thật của adapter: tạo Truyện rồi đọc từ điển trường; mở kho có ba Truyện thiếu, một mục đã đổi tên và một **trường** đã ẩn (mục không có cờ ẩn), một Truyện đang Lưu trữ.
- [x] Mở lại kho đã đủ: không có lượt ghi Workspace nào của bước này. Ca phải bắt được cả lượt ghi rỗng: `commit_seq` không tăng ở lượt rỗng, nên cho một luồng khác giữ hàng ghi rồi thấy bước này vẫn xong.
- [x] Khi P-M60 đã gộp: Truyện có trường `gender` tự tạo, và Truyện có trường `gender` mặc định đã đổi sang kiểu chữ; mở kho hai lần, lần nào cũng không có lượt ghi.
  - Đạt 24/12 khi lấy `main` có P-M60: `author_gender_fields_are_not_missing_options`, `missing_gender_options_are_filled_once`.
- [x] Nhập gói có Truyện tạo trước phiếu này: nhập xong thì đủ, không phải mở lại kho.
- [x] Bước bù lỗi giữa chừng (chèn lỗi trong bộ thử): kho vẫn mở, Truyện vẫn tạo; lần mở sau bù đủ.
- [x] Kho chỉ đọc: mở được, không ghi, không lỗi.
- [x] 200 Truyện thiếu: đo thời gian lần mở đầu và lần mở thứ hai, ghi vào Bàn giao.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh. (PR #762, duyệt vòng 1 Đạt trước khi lấy `main` có P-M60; CI xanh ở `60d1d35` sau một lần chạy lại ca `b33`, gộp `071c959` 25/12)

## Không làm

Gieo loại quan hệ mẫu (`seed_types`, M3 tự gieo khi ghi); lệnh đọc, sửa từ điển trường và màn Wiki; thêm trường mới (P-M60).

## Bàn giao

- **Đã đọc:** 9/9. Đọc thêm: `n1_vault/opening.rs` (`vault_open`), vì ca giữ hàng ghi kẹt ở đó; `m02_wiki/package/`, để biết mặc định đã bù có làm lệch gói nhập không; `catalog.rs` của #728.
- **Đã xong:**
  - `initialize_missing_scopes` tìm phạm vi thiếu theo mã bằng một lượt đọc, rồi bù mọi phạm vi trong một giao dịch. Kho đã đủ thì không mở lượt ghi.
  - Mở kho, tạo Truyện và nhập gói đều gọi bước bù sau khi việc chính xong. Bước bù lỗi thì việc chính vẫn trả kết quả như cũ.
  - Truyện đã xóa vĩnh viễn (`purged_stub`) không được bù, vì không khôi phục được. Phiếu không nói tới ca này.
- **Ca đỏ:** 11/13 ca mới đỏ khi chưa có chỗ gọi và lõi chỉ gọi `initialize_scope` cho mọi phạm vi. Hai ca xanh sẵn: kho chỉ đọc ở adapter (hồi quy; ca chỉ đọc ở lõi thì đỏ) và dùng danh mục ngay sau khi bù.
- **Lượt ghi khi mở lại kho:** `vault_open` của lõi vốn đã mở một lượt ghi (`initialize_info`). Vì vậy ca «không có lượt ghi» giữ hàng ghi quanh riêng bước bù, không quanh cả lệnh mở kho.
- **Đo 200 Truyện** (Linux, bản debug, 5 lượt): riêng bước bù mất 31–43 ms khi thiếu cả 201 phạm vi, 8–13 ms khi đã đủ. Cả lệnh mở kho: lần đầu 2,1–2,4 giây, lần hai 1,9–2,2 giây. Chưa đo trên Windows.
- **Kiểm (Linux):** `fmt`, `clippy`, `kiem_tra.py`, `kiem_hop_dong.py`, mọi `tools/check_*.py`, `pnpm run check`, `lint`, `format:check` đạt; kiểu TS không đổi. `cargo test`: adapter 270/270; lõi 1803 đạt, 3 ca `p_c13_round_*` đỏ khi chạy bằng root, nhóm đó đạt 8/8 bằng người dùng thường. Không chạy Playwright vì không sửa `app/`. Còn chờ CI.
- **Lấy `main` có P-M60 (24/12):** phần ghi lựa chọn Giới tính chuyển vào `insert_defaults`; `missing_scopes` thêm điều kiện thiếu lựa chọn (trường `builtin = 1`, kiểu `option`, thiếu một `builtin_code`), đúng như phiếu đã định. Thêm hai ca ở lõi. Bộ thử `m02_wiki` 216/216; bộ thử adapter đạt ở CI; bước dựng kho cũ của nó phải xóa lựa chọn trước khi xóa trường, vì khóa ngoại của P-M60.
- **Còn mở:** không có.
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho chủ dự án:** Không có.
