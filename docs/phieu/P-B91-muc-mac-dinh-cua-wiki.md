# P-B91 · Mọi Truyện trong app có đủ trường và mục mặc định của Wiki

- **Tạo lúc** 2026-12-23 22:20 (UTC+07:00)
- **Ảnh hưởng đến** [P-M60](P-M60-gioi-tinh-cua-nhan-vat.md) (trường Giới tính), phiếu nối lệnh của màn Wiki (P-B47, dự kiến), [P-B66](P-B66-wiki-tao-va-soan-ho-so.md).
- **Bản sửa của** Không có. Việc còn mở ở Bàn giao của [P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md) («Phiếu nối gọi `initialize_scope` khi mở kho và khi tạo Truyện»), câu 1 của mô phỏng P-M60 (#697); chủ dự án đồng ý mở phiếu 23/12 22:07.

- **Làn** B · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M02](P-M02-tu-dien-truong-va-muc-con-wiki.md), [P-B42](P-B42-lenh-tauri-wiki.md) đã gộp); **Mở khóa** P-B47 (dự kiến)

## Mục lục đọc

**5 mục · khoảng 700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B91`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/catalog.rs` | dòng 20–111 | 20–111 | 303 |
| 2 | `src-tauri/src/vault.rs` | dòng 233–260 | 233–260 | 135 |
| 3 | `src-tauri/src/library.rs` | dòng 26–34 | 26–34 | 18 |
| 4 | `src-tauri/src/import_export.rs` | dòng 275–327 | 275–327 | 132 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/tests.rs` | dòng 95–125 | 95–125 | 79 |

## Mục tiêu

Tác giả tạo Truyện «Mùa gió chướng» trong app: từ điển trường của Truyện có ngay «Vai trong dàn» và đủ các mục mặc định của Wiki. Kho tạo từ bản cũ, đã có ba Truyện thiếu các mục này: mở kho một lần là đủ, tên mục đã sửa và cờ ẩn giữ nguyên.

## Nguyên nhân

`initialize_scope` ở lõi đã có và chạy lại an toàn, nhưng ngoài bộ thử chưa nơi nào gọi. Truyện thật vì vậy không có trường và mục mặc định nào; mọi mặc định thêm sau này (Giới tính ở P-M60) cũng không tới được tác giả.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/catalog.rs` và bộ thử của nó (ngoài làn B, phiếu cho phép, ghi lý do trong PR); `src-tauri/src/vault.rs`, `library.rs`, `import_export.rs`, `src-tauri/src/tests/`. Không migration, không lệnh mới, không đổi kiểu hay mã lỗi, không sửa `n2_library/`.

## Hợp đồng

- **Ca dùng mới ở lõi** `initialize_missing_scopes(vault, now) -> số phạm vi đã bù`: một lượt đọc tìm phạm vi Thư viện và Truyện còn thiếu ít nhất một trường hoặc mục mặc định, rồi chỉ ghi các phạm vi đó. Không thiếu gì thì **không mở lượt ghi**, để mở kho không chậm thêm. Danh sách so lấy từ đúng nguồn mà `initialize_scope` dùng, nên P-M60 thêm trường thì không phải sửa hàm này. P-M60 gộp trước thì một trường thiếu lựa chọn mặc định cũng tính là thiếu.
- **Gọi ở ba chỗ của adapter:** sau khi mở kho (mọi đường qua `open_entry`), sau `lib_story_create` cho đúng Truyện vừa tạo, và khi việc nhập gói xong (Truyện nhập có thể tạo từ bản cũ).
- **Không chặn việc chính.** Bù lỗi thì mở kho, tạo Truyện, nhập gói vẫn trả kết quả như nay; ghi vào nhật ký chẩn đoán, lần mở kho sau bù tiếp. Kho chỉ đọc thì bỏ qua, không lỗi.
- **Không ghi đè:** tên đã sửa, cờ ẩn, kiểu đã đổi và trường tác giả tự tạo trùng mã giữ nguyên, như `initialize_scope`.
- Chạy cả khi Wiki đang tắt ở Truyện: bật Wiki sau đó thì đã có đủ.

## Miền hỗ trợ

MHT-02, MHT-05, MHT-06. Kho tới 200 Truyện. Ngoài miền: Truyện đang Lưu trữ được bù ở lần mở kho sau khi khôi phục.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Ca dùng ở lõi, ba chỗ gọi, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, đi qua lệnh thật của adapter: tạo Truyện rồi đọc từ điển trường; mở kho có ba Truyện thiếu, một mục đã đổi tên và một mục đã ẩn.
- [ ] Mở lại kho đã đủ: không có lượt ghi Workspace nào của bước này.
- [ ] Nhập gói có Truyện tạo trước phiếu này: nhập xong thì đủ, không phải mở lại kho.
- [ ] Bước bù lỗi giữa chừng (chèn lỗi trong bộ thử): kho vẫn mở, Truyện vẫn tạo; lần mở sau bù đủ.
- [ ] Kho chỉ đọc: mở được, không ghi, không lỗi.
- [ ] 200 Truyện thiếu: đo thời gian lần mở đầu và lần mở thứ hai, ghi vào Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Gieo loại quan hệ mẫu (`seed_types`, M3 tự gieo khi ghi); lệnh đọc, sửa từ điển trường và màn Wiki; thêm trường mới (P-M60).

## Bàn giao
