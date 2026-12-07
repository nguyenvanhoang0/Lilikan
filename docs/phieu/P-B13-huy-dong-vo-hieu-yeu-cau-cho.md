# P-B13 · Hủy đóng vô hiệu yêu cầu đóng đang chờ

- **Làn** B · **Bước** 4 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục tiêu

Khi tác giả hủy thao tác đóng cửa sổ (chọn Tiếp tục viết, hoặc lưu lỗi), không yêu cầu đóng nào còn đang chờ được phép hủy cửa sổ về sau. Tách từ P-B10 ngày 07/12 sau duyệt vòng 4 PR #81 (lỗi R4-01): bấm đóng lần nữa khi hộp xác nhận đang mở bắt đầu một lượt chờ mẫu SD-02; tác giả chọn Tiếp tục viết, sang Chương B và gõ; mẫu trả về thì lượt chờ cũ vẫn hủy cửa sổ và chữ ở B mất.

## Đọc

- [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §5.2, khối "Bất biến kết phiên" (bất biến 2, 5, 7)
- Duyệt vòng 4 PR #81 (ca R4-01) và bình luận quyết định của chủ dự án trên #81
- Bộ điều phối kết phiên trong `app/src/lib/workspace/writing-session.ts`, `app/src/app/` sau khi P-B10 gộp

## Phạm vi sửa

`app/src/lib/workspace/`, `app/src/app/`, `app/tests/`

## Bất biến (bắt buộc)

1. Mỗi yêu cầu đóng mang một mã thế hệ do bộ điều phối cấp ở cấp cửa sổ.
2. Hủy thao tác đóng (Tiếp tục viết, hoặc lưu lỗi theo bất biến 2) làm mọi yêu cầu đóng đang chờ mất hiệu lực. Ngay trước khi hủy cửa sổ, kiểm lại mã còn hiệu lực; mất hiệu lực thì không hủy.
3. Khi hộp xác nhận đóng đang mở, yêu cầu đóng mới không bắt đầu một lượt chờ mới; nó chỉ đưa focus về hộp xác nhận.

## Miền hỗ trợ

- Trong miền: MHT-01 đến MHT-06; mọi chuỗi đóng, xác nhận, hủy đóng, điều hướng và gõ qua giao diện trong một cửa sổ; IPC chậm nhưng có kết quả.
- Ngoài miền: như P-B10.

## Tiến độ

- [x] Viết ca R4-01 trước, đỏ với mã P-B10
- [x] Cấp và kiểm mã thế hệ cho yêu cầu đóng theo bất biến 1–3

## Nghiệm thu

- [x] Ca R4-01 (đúng chuỗi của lượt duyệt vòng 4 #81): sau Tiếp tục viết, mẫu SD-02 trả về không hủy cửa sổ; chữ ở B được tự lưu theo nhịp
- [x] Ca: yêu cầu đóng khi hộp xác nhận đang mở chỉ đưa focus về hộp, không có lượt chờ mới
- [x] Các ca kết phiên của P-B10 (B10-1 đến B10-10) vẫn đạt
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Không đổi vòng lưu, lệnh, hay bộ ghi chẩn đoán.

## Bàn giao

- **Commit:** `b221133` (bộ thử, đỏ trên mã P-B10), `ace8a88` (bản sửa), commit cuối ghi Bàn giao.
- **Bất biến và chỗ giữ** (`app/src/lib/workspace/writing-session.ts`):
  1. `closeGeneration` là thế hệ yêu cầu đóng ở cấp cửa sổ. Mỗi yêu cầu ghi thế hệ lúc bắt đầu; yêu cầu chồng lên lượt đang chờ dùng chung Promise và thế hệ của lượt đó (R2-03 của #81).
  2. Hủy thao tác đóng (`cancelWindowClose` khi Tiếp tục viết hoặc Esc, và nhánh lưu lỗi trong `closeWindow`) đi qua `cancelClose()`: sang thế hệ mới, bỏ trạng thái hộp hỏi, mở lại điều hướng. Ngay trước khi trả quyền hủy cửa sổ, `closeWindow` và `discardAndClose` (đường bỏ phần chưa lưu, Studio gọi `destroyWindow` khi được `true`) so lại thế hệ.
  3. `discardAskedBy` ghi phiên đang hiện hộp hỏi. Khi hộp đang mở, `requestWindowClose` trả `false` ngay, không chốt, không ghi điểm, không chờ mẫu; nó gọi lại `onCloseBlocked`, và Studio chỉ đưa focus về hộp. Focus đã trong hộp thì giữ nguyên; nếu không, focus về phần tử Tab tới được đầu tiên, như lúc hộp mở.
- **Bộ thử:**
  - Playwright `B13-1`: đúng chuỗi R4-01. Khởi động Viết tiếp vào A, giữ phản hồi SD-02; đóng lần 1 nhận `db.busy`, lần 2 mở hộp; tự lưu gửi lại và hiện Đã lưu; đóng lần 3; Tiếp tục viết; qua Thư viện mở B, gõ; trả phản hồi SD-02. Mong đợi: yêu cầu thứ ba trả `false`, B tự lưu theo nhịp, vùng viết mở.
  - Playwright `B13-2`: đưa focus ra khỏi hộp, yêu cầu đóng. Mong đợi: trả `false`, focus về hộp, không có thêm `ed_doc_save` hay `cfg_diag_mark`, mẫu đang giữ vẫn là mẫu cũ, vùng viết khóa.
  - Ba ca Node trong `writing-session.test.js`:
    - hộp đang mở chỉ gọi lại, không có lượt chờ mới, kể cả khi tự lưu đã thành công trong lúc hộp mở;
    - Tiếp tục viết làm yêu cầu đang chờ SD-02 mất hiệu lực, yêu cầu sau đó đóng bình thường;
    - đường bỏ phần chưa lưu kiểm thế hệ.
- **Đỏ trước khi sửa** (`b221133`: bộ thử mới trên `writing-session.ts`, `StudioPage.svelte` của `main` `8bd1deb`):
  - `node --test --test-timeout=10000 src/lib/workspace/writing-session.test.js`: 3 ca hỏng. Hai ca nhận `true` thay vì `false`; một ca báo `discardAndClose is not a function`.
  - `npx playwright test tests/writing-flow.spec.js -g B13`: hỏng 2/2. B13-1 hỏng ở dòng yêu cầu đóng thứ ba: nhận `true`, tức cửa sổ bị hủy. B13-2 hỏng vì focus không về hộp.
- **Kiểm sau khi sửa** (cục bộ, Linux):
  - Node 40/40; Playwright Chromium 123/123, gồm B10-1 đến B10-10.
  - `pnpm run check`, `lint`, `format:check` đạt.
  - `cargo fmt --check` đạt. Clippy đạt; `cargo test`: lõi 312, adapter 26, danh mục 1 đạt (Clippy cần gói GTK, WebKit như CI cài).
  - Bộ kiểm SQLite 1869/0, hợp đồng 211/0, ranh giới 158/0, `check_generated_ts.py` đạt.
  - Playwright chạy bằng một cấu hình tạm ngoài repo, chỉ trỏ `executablePath` tới Chromium có sẵn trong máy; không sửa `playwright.config.js`.
- **CI:** 5/5 đạt trên Linux và Windows tại `4ffc1cf`: [run 47845868937](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/47845868937). Commit kế chỉ ghi kết quả này.
- **Không có ca Người kiểm.** Đường `onCloseRequested` thật trên Windows chưa chạy tay; ca Node qua bridge mô phỏng của P-B10 vẫn đạt.
- **Hạn mức đã dùng:** không biết.
- **Phiếu kế:** P-B12 (sẵn sàng).

### Câu hỏi cho chủ dự án

- **B13-Q1 · Yêu cầu chồng lên.** Yêu cầu đóng đến khi một lượt đang chờ (hộp chưa mở) nhập vào lượt đó và dùng chung thế hệ, không nhận mã riêng. Hủy làm mọi yêu cầu đang chờ mất hiệu lực, nên kết quả như nhau. Giữ cách này để không đổi R2-03 của #81. Có cần mỗi yêu cầu một mã riêng không?
- **B13-Q2 · Đường bỏ phần chưa lưu.** Sau khi chọn "Đóng và bỏ phần chưa lưu", hộp đã đóng, nên giao diện không còn đường hủy. Kiểm thế hệ ở `discardAndClose` chỉ để bất biến 2 áp đều cho mọi đường hủy cửa sổ, không thêm cơ chế mới. Yêu cầu đóng đến trong lúc đường này chờ mẫu vẫn đóng cửa sổ, như ở P-B10.
- **B13-Q3 · Dòng miền tạm.** `docs/quy-trinh/mien-ho-tro.md` (cập nhật 07/12 tối (3)) và 17 §5.2 bất biến 7 còn ghi "cho tới khi P-B13 gộp, yêu cầu đóng lần nữa trong lúc hộp xác nhận đóng đang mở là ngoài miền". Hai tệp này ngoài phạm vi sửa của phiếu nên chưa gỡ. Đề nghị gỡ ở PR TL sau khi gộp.
- **B13-Q4 · Focus về hộp.** Chỉ đưa focus trong trang về hộp; không gọi API đưa cửa sổ lên trước, vì yêu cầu đóng đến từ chính cửa sổ đang hoạt động. Tôi chưa kiểm được điều này trên Windows.
