# P-C26 · Màn đọc được tính năng đang bật, kho chỉ đọc và mã Thư viện

- **Tạo lúc** 2026-12-25 21:27 (UTC+07:00)
- **Ảnh hưởng đến** `cfg_scope_get`, `lib_shelf_list`, `appCommands()`; các màn nối [P-B46](P-B46-noi-trang-y-tuong.md), [P-B49](P-B49-noi-hanh-trinh-viet.md), [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md), [P-E06](P-E06-noi-dung-va-the-y-tuong.md), [P-E07](P-E07-noi-muc-tieu-viet.md), [P-E04](P-E04-noi-bo-cong-cu.md).
- **Bản sửa của** Không có. Bốn mô phỏng #885, #886, #890, #893 cùng gặp: màn phải làm mờ nút khi tính năng tắt hay kho chỉ đọc, và phải tạo mục ở Dùng chung, nhưng chưa có đường nào đọc các giá trị này; chủ dự án đồng ý 25/12 21:22.

- **Làn** C · **Bước** Đợt 3 (bước 4) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-C02](P-C02-cau-hinh-theo-pham-vi.md), [P-B97](P-B97-xuat-markdown-that.md) đã gộp); **Mở khóa** [P-B46](P-B46-noi-trang-y-tuong.md), [P-B49](P-B49-noi-hanh-trinh-viet.md), [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md), [P-E04](P-E04-noi-bo-cong-cu.md)

## Mục lục đọc

**8 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C26`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 26–69 | 26–69 | 266 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 225–234 | 225–234 | 46 |
| 3 | `src-tauri/src/configuration.rs` | dòng 1–109 | 1–109 | 267 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 98–107 | 98–107 | 28 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 254–300 | 254–300 | 150 |
| 6 | `app/src/lib/bridge/app-commands.ts` | dòng 1–32 | 1–32 | 189 |
| 7 | `app/src/app/App.svelte` | dòng 212–232 | 212–232 | 118 |
| 8 | `docs/phieu/P-B97-xuat-markdown-that.md` | dòng 30–50 | 30–50 | 542 |


## Mục tiêu

Truyện «Mùa gió chướng» đang tắt Ý tưởng. Một màn hỏi tính năng `idea.quick` của Truyện đó thì biết là tắt, trước khi tác giả bấm nút nào; hỏi ở Truyện khác thì biết là bật. Kho mở chỉ đọc thì màn biết để làm mờ mọi nút ghi. Muốn tạo hồ sơ Dùng chung thì có ID của Thư viện để gửi.

## Phạm vi sửa

`src-tauri/src/configuration.rs`, `main.rs` và bộ thử adapter; `crates/lilikan-core/src/foundation/n6_framework/configuration/`: chỉ gắn `TS` cho kiểu của `cfg_scope_get`; `crates/lilikan-core/src/foundation/n2_library/story.rs`: một trường ở Hợp đồng và bộ thử (ngoài làn C, phiếu cho phép); `app/src/lib/bridge/`, `app/src/app/App.svelte` (chỉ chỗ `provideCommands`), cầu mẫu, bộ thử Node; kiểu TS sinh lại. Không migration, không thêm tên lệnh, không sửa màn nào.

[P-E02](P-E02-tao-quyen-va-doi-chuong-that.md) (#870) cũng sửa `App.svelte`; bên gộp sau lấy `main`.

## Hợp đồng

- **`cfg_scope_get`** (đã có trong danh mục) gọi thẳng ca dùng của lõi. Đích là Thư viện, Truyện hay Quyển, dùng lại kiểu đích của `cfg_local_*`. Lỗi đi nguyên mã. Trả đủ như lõi, vì [P-E04](P-E04-noi-bo-cong-cu.md) cần cả mức và nguồn.
- **`LibShelfListRes` thêm `library_id`** (trống khi kho chưa có phạm vi Thư viện, cùng điều kiện với `library_context_id`). Đọc trong cùng lượt; thứ tự và phân trang của Kệ không đổi.
- **`AppCommands` thêm `readOnly: () => boolean`**, lấy từ `vaultReadOnly` của `App.svelte`. Chỗ khai `vaultReadOnly` phải đứng trước `provideCommands`. Giá trị đổi theo kho đang mở.
- **Hàm dùng chung** ở `app/src/lib/bridge/` (người làm đặt tên): hỏi một hay nhiều mã tính năng ở một phạm vi, trả bật hay tắt. Nhớ kết quả theo phạm vi; bỏ khi đổi kho, và khi bên gọi báo vừa gặp `module.off`. Hai màn hỏi cùng lúc thì gọi lệnh một lần. Đọc lỗi thì trả lỗi, **không** đoán là bật hay tắt.
- Không hỏi sẵn cho mọi Truyện: chỉ phạm vi mà màn đang cần.

## Miền hỗ trợ

- Trong miền: 500 Truyện; kho chỉ đọc; MHT-05.
- Ngoài miền: đẩy thay đổi cấu hình tới màn đang mở (màn đọc lại khi được mở); cửa sổ thứ hai.

## Tiến độ

- [ ] Lệnh, trường mới và bộ thử
- [ ] `readOnly`, hàm dùng chung và bộ thử Node
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] `cfg_scope_get` qua IPC ở Thư viện, Truyện, Quyển; ca lỗi `notfound.*` đi nguyên mã; kho chỉ đọc vẫn đọc được.
- [ ] Tắt Ý tưởng ở một Truyện: hỏi Truyện đó ra tắt, Truyện khác ra bật.
- [ ] `library_id` đúng với phạm vi Thư viện; kho trống thì trống; `library_context_id` không đổi.
- [ ] Đổi từ kho ghi được sang kho chỉ đọc: `readOnly()` đổi theo, giá trị tính năng đã nhớ bị bỏ.
- [ ] Hai lượt hỏi cùng lúc chỉ gọi lệnh một lần; lượt đọc lỗi không được nhớ.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.

## Không làm

Sửa màn nào để dùng các giá trị này; ghi cấu hình ([P-C25](P-C25-doi-cong-cu-xem-truoc-hoan-tac.md)).

## Bàn giao
