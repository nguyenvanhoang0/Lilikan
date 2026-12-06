# P-B03 · Navbar, Thư viện, trang Truyện và Quyển trên dữ liệu mẫu

- **Làn** B · **Bước** 2 · **Cỡ** M · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B06](P-B06-thanh-phan-co-ban.md), [P-B07](P-B07-lop-phu-va-bo-chon.md), [P-D01](P-D01-bo-du-lieu-mau-vo.md) · **Mở khóa** [P-B05](P-B05-dau-luong-viet.md)

## Mục tiêu

Vỏ app và màn hình N2 dựng bằng adapter mẫu (cùng kiểu với adapter thật sẽ nối ở P-B05).

## Đọc

- [16 · Thư viện](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md#thu-vien)
- Bảng A0, A1.x, F1, F9 ở `docs/thiet-ke/`

## Phạm vi sửa

`app/src/app/`, `app/src/lib/features/library/`, `app/src/lib/i18n/vi.json` (khối khóa `loi.*`)

## Hợp đồng

Dùng kiểu sinh từ P-A03 nếu đã có, chưa có thì kiểu tạm cùng tên trong `app/src/lib/samples/`.

## Dữ liệu

Bộ mẫu P-D01.

## Tiến độ

- [ ] Vỏ app: navbar, định tuyến
- [ ] Thư viện
- [ ] Trang Truyện
- [ ] Trang Quyển và các trạng thái rỗng, lỗi, cửa sổ hẹp
- [ ] Câu lỗi `loi.<code>` cho đủ 22 mã của `loi.toml` (thêm 06/12, câu hỏi B06-Q9)

## Nghiệm thu

- [ ] Thư viện: danh sách Truyện trên, các mục khác dưới; phân trang chọn cỡ
- [ ] Bấm Truyện mở chi tiết: bìa, tên, thể loại, tổng Chương/chữ, Quyển mở sẵn
- [ ] **Người kiểm:** ảnh chụp trạng thái thường, rỗng, lỗi, cửa sổ hẹp đính vào PR
- [ ] Mỗi mã trong `docs/phat-trien/hop-dong/loi.toml` có khóa `loi.<code>` trong `vi.json`: câu viết cho tác giả, theo nghĩa của `mo_ta` nhưng không lộ chi tiết kỹ thuật (tên bảng, PRAGMA, `application_id`). Một bộ thử đối chiếu danh sách mã sinh (`codes.ts`) với các khóa, để mã mới thiếu câu thì đỏ. Nơi gọi vẫn ghi đè được bằng câu theo ngữ cảnh (Tổng hợp quyết định XII, dòng 06/12)
- [ ] Mọi chữ hiện cho tác giả đi qua `t()` ([quy-uoc-ma.md](../quy-trinh/quy-uoc-ma.md) §5), khóa thêm vào `vi.json`
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không nối lõi thật.

## Bàn giao

- **Người làm** claude (nguyenvanhoang0), nhánh `lam/P-B03-vo-app-thu-vien`.
- **Trạng thái phiên**: **dừng ngay sau khi nhận phiếu**, theo quy tắc phiên "ngữ cảnh gần 150k token thì dừng, đẩy nhánh, mở PR nháp". Phiên này đã làm P-B04, P-B06 và các vòng sửa sau duyệt, nên ngữ cảnh còn lại không đủ cho phiếu cỡ M này. Chưa sửa mã; chưa tick ô nào trong Tiến độ.
- **Đang vướng**: không có lỗi kỹ thuật; chỉ thiếu ngữ cảnh. Phiên mới làm tiếp từ đầu mục Tiến độ (vỏ app: navbar, định tuyến) trên nhánh này.
- **Ghi chú cho phiên kế**
  - Thành phần dùng lại: `app/src/lib/ui/basic/` (P-B06: `Button`, `SelectableList`, `Tabs`, `EmptyState`, `ErrorState`, `LoadingState`), lớp phủ P-B07, dữ liệu mẫu P-D01 trong `app/src/lib/samples/`.
  - `ErrorState` đã tra câu mặc định theo `loi.<code>` và rơi về câu chung khi thiếu khóa; ô Tiến độ cuối (22 câu `loi.*`) trả lời câu hỏi B06-Q9. Ba khóa `loi.*` hiện có viết cho màn hình thử kho (`app/src/app/`), cần viết lại cho tác giả.
  - Bộ thử Playwright ở `app/tests/`; `catalog.spec.js` có một ca chập chờn giao P-B08.
- **Câu hỏi cho chủ dự án**
  1. Phiếu chưa có mục **Miền hỗ trợ**. Đề xuất áp MHT-03 (lỗi ngoài danh mục coi là `internal.bug`) cho trạng thái lỗi và giữ miền của P-B06 (ba chủ đề, bàn phím, cửa sổ thường và hẹp). Xin xác nhận.
- **Kiểm đã chạy**: chưa có thay đổi mã; không chạy lại bộ kiểm.
- **CI**: PR nguyenvanhoang0/Lilikan#58 (nháp), commit `cdd6113`: 5/5 check đạt (chưa có thay đổi mã).
- **Phiếu kế**: P-B03 tiếp tục ở phiên mới; sau đó P-B05.
- **Hạn mức đã dùng**: không đo được trong phiên.
