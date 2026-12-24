# P-B60 · Đưa bản thảo vào Truyện và Tạo Chương từ bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, trang Truyện, trang Quyển, Studio.
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02, UX-12 của PR #532 (rà soát app 21/12 20:44, #521). Sửa 23/12 (TL) theo mô phỏng #698, chủ dự án đồng ý 22:07: adapter trả quyền sửa trước khi dời, vị trí Chương theo lõi, ca qua lệnh thật. Sửa 24/12 (TL) theo báo cáo định kì, chủ dự án đồng ý 08:26: Chương mới ở Quyển còn trống; dòng của `editor.rs` sau #672.

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Mô phỏng** #698 đã duyệt 23/12 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md) đã gộp 24/12 #672; [P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) đã gộp 23/12 #604); **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B60`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Đưa «Cảnh đoàn tụ (nháp)» vào Truyện | 124–129 | 21 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Tạo Chương từ «Cảnh đoàn tụ (nháp)» | 130–139 | 99 |
| 3 | `docs/thiet-ke/van-ban/Trang-thai.md` | 5 · Đưa bản thảo vào Truyện: Dời, Sao chép hoặc Liên kết trích dẫn | 41–52 | 121 |
| 4 | `app/src/lib/ui/overlay/Picker.svelte` | dòng 1–120 | 1–120 | 357 |
| 5 | `src-tauri/src/editor.rs` | dòng 73–135 | 73–135 | 263 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/draft_move.rs` | dòng 30–82 | 30–82 | 253 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 157–288 | 157–288 | 472 |
| 8 | `app/src/lib/ui/overlay/Dropdown.svelte` | dòng 1–60 | 1–60 | 265 |
| 9 | `app/src/lib/shell/toast.ts` | dòng 1–45 | 1–45 | 240 |
| 10 | `docs/thiet-ke/bang/A21-Cau-truc-Truyen.dc.html` | dòng 560–602 | 560–602 | 838 |

## Mục tiêu

Ở Thư viện, dòng «Cảnh đoàn tụ (nháp)» có nút «Đưa vào Truyện…». Chọn «Mùa gió chướng», Quyển 2, xem trước, bấm «Dời vào Quyển 2»: dòng rời Thư viện và có ở khối Bản thảo của Quyển 2. Ở đó bấm «Tạo Chương từ bản thảo…», xem «Cảnh đoàn tụ → Chương 13», xác nhận: có Chương 13, mở ra đúng bài, đủ lịch sử.

## Phạm vi sửa

`src-tauri/src/library.rs`, `editor.rs` (trả quyền sửa), `main.rs` (đăng ký `lib_draft_move`, `lib_draft_to_chapter`), `src-tauri/src/tests/`, `app/src/lib/features/library/`, `app/src/app/StudioPage.svelte` (hai lệnh trong menu ⋯), `app/src/app/App.svelte` (đường mở lại Doc), `app/src/lib/shell/toast.ts` và `Toast.svelte` (nút «Mở»), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Hộp hai bước** theo A21 §3: bước 1 chọn nơi nhận, bước 2 xem trước; chỉ bước 2 mới ghi. Dựng cùng cấu trúc với `MoveSteps.svelte` của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) nếu phiếu đó đã gộp (không import chéo thư mục, RG-06); chưa gộp thì tự dựng, không chờ. Chọn Truyện bằng `Picker` có ô lọc; Quyển và Vị trí dùng `Dropdown`, vì `Picker` tự xếp theo chữ cái («Chương 10» trước «Chương 2»); nơi nhận gồm «Bản thảo của Truyện» và từng Quyển. Kho chưa có Truyện thì bước 1 có nút «Truyện mới», tạo xong chọn sẵn; Truyện được ghi ngay và còn lại nếu sau đó tác giả Hủy.
- **V0 chỉ có Dời.** Không hiện Sao chép và Liên kết trích dẫn, vì lõi chưa có; không để nút chết. Bước 2 ghi rõ: «Giữ nguyên ID, lịch sử và liên kết. Không còn ở Thư viện. Chưa thành Chương.»
- **Tạo Chương từ bản thảo…** có ở dòng bản thảo của Truyện, Quyển và menu ⋯ của Studio khi tài liệu là bản thảo. Bước 1 chọn Quyển hoặc ngoài Quyển và vị trí: «Cuối …» (mặc định) hoặc «Sau Chương X». Lõi chưa có mốc «trước Chương X», nên không vẽ lựa chọn «Đầu Quyển»; muốn lên đầu thì dời Chương sau đó. «Chương ngoài Quyển» đặt sau Chương ngoài Quyển cuối cùng, đúng như lõi (khác P-B79 đặt cuối Truyện): Truyện có Chương 3 ngoài Quyển rồi Quyển 2 gồm Chương 4–31 thì Chương mới là số 4; xem trước tính đúng số này. **Quyển đích chưa có Chương** thì lõi đặt sau Chương cuối của cả Truyện (`placement_key`, `n2_library/drafts.rs`), kể cả khi Quyển đó đứng giữa Truyện; xem trước nêu đúng số ấy. Bước 2 nêu số Chương mới và số Chương khác đổi số. Từ bản thảo độc lập thì hộp dời vào Truyện trước, xong hỏi tiếp «Tạo Chương luôn», không ghép hai lệnh ngầm.
- **Trả quyền sửa ở adapter:** app chỉ trả quyền của khung chính khi mở Doc khác, nên viết xong, về Thư viện rồi dời ngay sẽ nhận `conflict.edit_rights`. `lib_draft_move` ở adapter tự trả quyền khi khung chính đang giữ **đúng** Doc cần dời, rồi mới gọi lõi; lệnh lỗi thì nhận lại quyền ở đích cũ, như `acquire` trong `editor.rs`. Không thêm tên lệnh, không đổi lõi. Giao diện bảo đảm đã qua cổng kết phiên trước khi gọi.
- **Bản thảo đã thuộc Truyện:** không hiện «Dời vào Truyện…», vì lõi chỉ nhận nguồn ở Thư viện. «Dời sang Quyển khác…» và Hoàn tác của bản sao chưa có lệnh, ghi Chỗ lệch.
- **Đang viết chính bản thảo đó:** đi qua cổng kết phiên, trả quyền sửa, gọi lệnh, rồi mở lại cùng Doc ở ngữ cảnh mới, đúng vị trí con trỏ. Lệnh lỗi thì mở lại ở chỗ cũ, chữ còn đủ.
- **Dữ liệu đổi giữa hai bước** (Quyển vừa bị xóa, bản thảo đã thành Chương): đọc lại đích ngay trước khi ghi, khác lúc xem trước thì hiện dải «Vị trí kể đã đổi» và «Xem trước lại», không ghi dở. Lệnh không nhận mốc kỳ vọng nên lõi không báo giúp. Lỗi có `reason_key = "in_use"` thì đổi mã mô-đun ở `field` thành tên hiển thị, nói bản thảo còn gắn với phần nào.
- Xong thì focus về dòng kề bên, thông báo có nút «Mở» tới nơi mới. Lỗi giữ hộp mở; thử lại gửi cùng `op_id`, đổi lựa chọn thì `op_id` mới. Mọi nơi còn giữ đích cũ ở Thư viện (nút Viết, lịch sử lùi, gợi ý tìm) chuyển sang ngữ cảnh mới của Doc.

## Miền hỗ trợ

MHT-03, MHT-06.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Lệnh ở adapter
- [ ] Hộp hai bước và các lối vào
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu từ Thư viện và từ Studio.
- [ ] **Hai ca Rust qua lệnh thật của adapter** (bộ Playwright chạy trên bản mẫu nên không bắt được): mở bản thảo, lưu, rồi dời ngay thì đạt; đang mở Doc khác thì quyền của Doc đó còn nguyên. Ca đầu đỏ khi chưa có bước trả quyền.
- [ ] Dời xong, bấm nút Viết và lùi lịch sử: vào đúng bài ở ngữ cảnh mới.
- [ ] Hủy ở bước 1, bước 2 khi chưa bấm «Truyện mới»: không lệnh nào được gọi.
- [ ] Dời khi còn chữ chưa lưu: chữ có mặt ở nơi mới; lưu lỗi thì không dời.
- [ ] Quyển đích bị xóa sau bước 1: có «Xem trước lại», không ghi.
- [ ] Chỉ dùng bàn phím đi hết hai luồng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Sao chép, Liên kết trích dẫn, kéo thả, gộp nhiều bản thảo, hoàn tác lượt dời.

## Bàn giao
