# P-B59 · Tạo nháp và danh sách bản thảo

- **Tạo lúc** 2026-12-22 09:31 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện, trang Truyện, trang Quyển, Studio; [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md).
- **Bản sửa của** Không có. Chủ dự án chốt 22/12 09:25 theo mục 🔴 BS-02, UX-12 của PR #532 (rà soát app 21/12 20:44, #521).

- **Làn** B · **Bước** Đợt 3 (3e) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A51](P-A51-danh-sach-ban-thao-va-tao-chuong.md), [P-B57](P-B57-doi-ten-tai-cho.md) (tên trên đầu Studio); **Mở khóa** [P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)

## Mục lục đọc

**5 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B59`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 1–225 | 1–225 | 794 |
| 2 | `docs/thiet-ke/van-ban/B1-Thu-vien.md` | toàn tệp | 1–25 | 121 |
| 3 | `docs/thiet-ke/van-ban/Trang-thai.md` | 1 · Kho trống (Thư viện) | 7–13 | 57 |
| 4 | `src-tauri/src/editor.rs` | toàn tệp | 1–178 | 633 |
| 5 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 207–218 | 207–218 | 81 |

## Mục tiêu

Kho mới, chưa có Truyện: tác giả bấm «Tạo nháp» hoặc Ctrl+N là vào ngay vùng viết, gõ được luôn, không qua biểu mẫu. Viết «Chiều nay nước lên…», về Thư viện: mục «Bản thảo · 1» có dòng mang chữ đầu của bài, bấm vào mở lại đúng chỗ đang viết.

## Phạm vi sửa

`src-tauri/src/editor.rs`, `library.rs`, `main.rs` (đăng ký `ed_doc_create`, `lib_draft_list`), `app/src/lib/features/library/`, `app/src/app/` (phím Ctrl+N, Studio), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, kiểu sinh lại, `app/tests/`. Phiếu làm cả màn lẫn nối lệnh vì chỉ thêm vào màn đã chạy lệnh thật (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- **Nút «+ Tạo nháp»** ở Thư viện, cả khi kho trống; đứng trước «Truyện mới». Ở trang Truyện và trang Quyển là «+ Bản thảo», tạo ngay trong Truyện hoặc Quyển đó. Ctrl+N ở mọi màn tạo bản thảo độc lập; đang ở Studio thì đi qua cổng kết phiên (17 §5.2) trước.
- **Lệnh:** `ed_doc_create` với `doc_kind: "prose"`, `title` trống, `volume_id` khi ở trang Quyển; ngữ cảnh Thư viện lấy từ `library_context_id` của `lib_shelf_list`. Trống (kho chỉ đọc chưa có phạm vi) thì khóa nút kèm lý do. Đã có bản thảo trống thì lõi mở lại bản đó (`reused`), giao diện mở thẳng, không báo lỗi.
- **Danh sách bản thảo:** ở Thư viện là nhóm «Bản thảo» dưới nhóm Truyện; ở trang Truyện, trang Quyển là khối «Bản thảo». Mỗi dòng: tên, trống thì chữ đầu của bài in mờ, trống nốt thì «Bản thảo chưa đặt tên»; kèm lần sửa cuối. Nhiều hơn 10 dòng thì có «Hiện thêm».
- **Kho trống:** dòng đầu «Viết câu đầu tiên đi.» với nút «Tạo nháp» là nút chính. Có bản thảo mà chưa có Truyện thì không còn hiện màn «Chưa có gì trong Thư viện».
- **Đầu Studio** với bản thảo chưa đặt tên: hiện mờ chữ sẽ dùng làm tên; đổi tên theo P-B57. Đường quay lại về đúng nơi mở: Thư viện, Truyện hoặc Quyển.
- Viết tiếp lúc khởi động mở lại được bản thảo độc lập như mở Chương.

## Miền hỗ trợ

MHT-03, MHT-05, MHT-06, MHT-12.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Lệnh ở adapter
- [ ] Nút, phím và ba danh sách
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu trên kho mới; đếm thao tác từ lúc mở app tới chữ đầu tiên: một lần bấm.
- [ ] Bấm Tạo nháp hai lần khi bản đầu còn trống: mở lại cùng Doc, danh sách có một mục.
- [ ] Bản thảo tạo ở Quyển 2 chỉ có ở khối Bản thảo của Quyển 2.
- [ ] Ctrl+N khi đang viết và còn chữ chưa lưu: lưu xong mới chuyển; lưu lỗi thì ở lại, giữ chữ.
- [ ] Đóng app khi đang viết bản thảo độc lập, mở lại: vào đúng bản thảo, đúng đoạn.
- [ ] Bộ ghi phiên nhận phiên viết trên bản thảo độc lập mà không lỗi.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem trên Windows.

## Không làm

Đưa vào Truyện và Tạo Chương ([P-B60](P-B60-dua-ban-thao-vao-truyen-va-tao-chuong.md)); lọc và sắp xếp bản thảo; Lưu trữ, xóa bản thảo; dàn ý, tư liệu.

## Bàn giao
