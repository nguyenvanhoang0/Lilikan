# P-B60 · Đưa bản thảo vào Truyện và Tạo Chương từ bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, trang Truyện, trang Quyển, Studio.
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02, UX-12 của PR #532 (rà soát app 21/12 20:44, #521).

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B59](P-B59-tao-nhap-va-danh-sach-ban-thao.md) ([P-A52](P-A52-doi-ban-thao-doc-lap-vao-truyen.md) đã gộp 23/12 #604); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B60`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Đưa «Cảnh đoàn tụ (nháp)» vào Truyện | 124–129 | 21 |
| 2 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | Tạo Chương từ «Cảnh đoàn tụ (nháp)» | 130–139 | 99 |
| 3 | `docs/thiet-ke/van-ban/Trang-thai.md` | 5 · Đưa bản thảo vào Truyện: Dời, Sao chép hoặc Liên kết trích dẫn | 41–52 | 121 |
| 4 | `app/src/lib/ui/overlay/Picker.svelte` | dòng 1–120 | 1–120 | 357 |

## Mục tiêu

Ở Thư viện, dòng «Cảnh đoàn tụ (nháp)» có nút «Đưa vào Truyện…». Chọn «Mùa gió chướng», Quyển 2, xem trước, bấm «Dời vào Quyển 2»: dòng rời Thư viện và có ở khối Bản thảo của Quyển 2. Ở đó bấm «Tạo Chương từ bản thảo…», xem «Cảnh đoàn tụ → Chương 13», xác nhận: có Chương 13, mở ra đúng bài, đủ lịch sử.

## Phạm vi sửa

`src-tauri/src/library.rs`, `main.rs` (đăng ký `lib_draft_move`, `lib_draft_to_chapter`), `app/src/lib/features/library/`, `app/src/app/StudioPage.svelte` (hai lệnh trong menu ⋯), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Hộp hai bước** theo A21 §3: bước 1 chọn nơi nhận, bước 2 xem trước; chỉ bước 2 mới ghi. Dựng cùng cấu trúc với `MoveSteps.svelte` của [P-B79](P-B79-doi-gom-chuong-va-thu-tu-ke.md) nếu phiếu đó đã gộp (không import chéo thư mục, RG-06). Chọn Truyện bằng `Picker` có ô lọc; nơi nhận gồm «Bản thảo của Truyện» và từng Quyển. Kho chưa có Truyện thì bước 1 có nút «Truyện mới», tạo xong chọn sẵn.
- **V0 chỉ có Dời.** Không hiện Sao chép và Liên kết trích dẫn, vì lõi chưa có; không để nút chết. Bước 2 ghi rõ: «Giữ nguyên ID, lịch sử và liên kết. Không còn ở Thư viện. Chưa thành Chương.»
- **Tạo Chương từ bản thảo…** có ở dòng bản thảo của Truyện, Quyển và menu ⋯ của Studio khi tài liệu là bản thảo. Bước 1 chọn Quyển hoặc ngoài Quyển và vị trí (mặc định sau Chương cuối); bước 2 nêu số Chương mới và số Chương khác đổi số. Từ bản thảo độc lập thì hộp dời vào Truyện trước, xong hỏi tiếp «Tạo Chương luôn», không ghép hai lệnh ngầm.
- **Đang viết chính bản thảo đó:** đi qua cổng kết phiên, trả quyền sửa, gọi lệnh, rồi mở lại cùng Doc ở ngữ cảnh mới, đúng vị trí con trỏ. Lệnh lỗi thì mở lại ở chỗ cũ, chữ còn đủ.
- **Dữ liệu đổi giữa hai bước** (Quyển vừa bị xóa, bản thảo đã thành Chương): dải «Vị trí kể đã đổi» và «Xem trước lại», không ghi dở.
- Xong thì focus về dòng kề bên, thông báo có nút «Mở» tới nơi mới. Lỗi giữ hộp mở; thử lại gửi cùng `op_id`.

## Miền hỗ trợ

MHT-03, MHT-06.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Lệnh ở adapter
- [ ] Hộp hai bước và các lối vào
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu từ Thư viện và từ Studio.
- [ ] Hủy ở bước 1, bước 2: không lệnh nào được gọi.
- [ ] Dời khi còn chữ chưa lưu: chữ có mặt ở nơi mới; lưu lỗi thì không dời.
- [ ] Quyển đích bị xóa sau bước 1: có «Xem trước lại», không ghi.
- [ ] Chỉ dùng bàn phím đi hết hai luồng.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Sao chép, Liên kết trích dẫn, kéo thả, gộp nhiều bản thảo, hoàn tác lượt dời.

## Bàn giao
