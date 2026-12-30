# Lilikan · Trang web giới thiệu và tải app

- **Tạo lúc** 2026-12-28 22:55 (UTC+07:00)
- **Ảnh hưởng đến** [14 §6](../hien-hanh/Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md) (WEB-01, WEB-02 chia thành phiếu); [docs/phieu](../phieu/README.md) (dãy P-W).
- **Bản sửa của** Không có. Lệnh chủ dự án 28/12 22:39: viết phiếu cho web, mở đợt 1 web.

## 1. Đợt 1 làm gì

Một trang web tĩnh, tiếng Việt, để người viết truyện hiểu Lilikan trong một phút, xem được app thật trông thế nào, và biết cách tải khi có bộ cài. Gồm WEB-01 (giới thiệu) và WEB-02 (tải thử, hướng dẫn). Chưa làm WEB-03 (bán), chưa có biểu mẫu, tài khoản hay thu thập dữ liệu.

Câu giới thiệu đã chốt (chủ dự án 30/12): **Một không gian sáng tác biết ghi nhớ.** Các phiếu gọi câu này là «lời hứa». Người đọc chính là tác giả viết truyện dài, nhiều người không rành kỹ thuật.

## 2. Công nghệ

| Phần | Dùng |
|---|---|
| Khung | Astro 7, xuất trang tĩnh, pnpm |
| Tương tác | Svelte 5 + TypeScript, chỉ ở chỗ cần |
| Kiểu dáng | CSS thường, biến màu lấy từ `app/src/lib/ui/token/tokens.css` của app |
| Nội dung | Markdown trong kho web |
| Ngôn ngữ | Tiếng Việt ở `/`; chừa đường `/en/`, chưa dịch |
| Kiểm thử | Playwright |
| Nơi đặt | Cloudflare Workers (tệp tĩnh); bộ cài ở GitHub Releases |

Không thêm thư viện hoạt họa, thư viện CSS, phông hay mã từ máy chủ bên thứ ba. Cần thêm thì ghi Câu hỏi cho TL.

## 3. Hai kho

- **Mã web** ở kho riêng [`nguyenvanhoang0/lilikan-`](https://github.com/nguyenvanhoang0/lilikan-) (chủ dự án tạo 29/12; đổi tên kho thì địa chỉ cũ vẫn tự chuyển). PR của phiếu viết mã mở ở đó.
- **Phiếu, bản mẫu, nội dung nháp** ở kho `nguyenvanhoang0/Lilikan`, thư mục `docs/phieu/` và `docs/web/`. PR của phiếu mẫu, nội dung, ảnh mở ở đây và chỉ chạm `docs/web/`.
- Tiêu đề PR ở cả hai kho bắt đầu bằng mã phiếu, ví dụ `P-W01 · Khung web`. Nhận phiếu bằng PR nháp ngay từ đầu. Kiểm chưa ai nhận ở **cả hai** kho.
- Cách nhận phiếu và prompt: [nhan-phieu.md](nhan-phieu.md). Màu, phông, truyện mẫu, điều được nói về app: [tai-nguyen](tai-nguyen/README.md).
- Người làm không sửa tệp phiếu; Bàn giao ghi ở thân PR. TL chép kết quả và đổi trạng thái phiếu.

## 4. Quy tắc nội dung

1. Chỉ nói điều app làm được trên kho thật. Phần đang làm ghi rõ «Đang làm». Không hứa ngày.
2. Không số liệu, lời khen, giải thưởng, logo khách hàng hay nhận xét người dùng khi chưa có thật. Không so sánh hơn kém với sản phẩm khác.
3. Viết có cảm xúc: kể từ một khoảnh khắc của người viết rồi mới tới app làm gì, không liệt kê tính năng; xem [giọng kể](https://github.com/nguyenvanhoang0/lilikan-/blob/main/thiet-ke/giong-ke.md) (chủ dự án 30/12). Từ thường dùng; nút, nhãn, hướng dẫn vẫn ngắn và rõ. Không dùng từ kỹ thuật (SQLite, Tauri) ở trang chính; để ở Hỏi đáp nếu cần.
4. Truyện mẫu là «Mùa gió chướng» của dự án. Không trích tác phẩm của người khác.
5. Bản quyền: ảnh, biểu tượng, phông phải do dự án làm hoặc có giấy phép ghi kèm. Hình sơ đồ của app (quan hệ, gia phả, Timeline, lịch) để làm hình minh họa: [36 ảnh](https://github.com/nguyenvanhoang0/lilikan-/tree/main/thiet-ke/tai-nguyen/anh/giao-dien). Phần nào app chưa làm xong thì ghi «Đang làm» cạnh hình.

## 5. Nhận diện

- Dấu «Lili gáy sách»: trên web dùng `docs/web/logo-sang.svg`, `docs/web/logo-toi.svg` từ trên 24 px, và `logo-sang-nho.svg`, `logo-toi-nho.svg` ở đúng 16 px (không có ô nền; tệp ở `src-tauri/icons/` có ô nền xanh, chỉ cho biểu tượng app), quy tắc ở [A29](../thiet-ke/van-ban/A29-Logo-Lilikan.md) mục 1.
- Trên web dùng dấu trên **nền kem**, gáy `#233D32`, hai chấm `#A4572F`, kèm chữ «Lilikan». Ô nền xanh chỉ dành cho biểu tượng app. Không dùng bản một màu, không dùng nền xanh chuyển màu.
- Trên chủ đề Tối: gáy `#F3EFE3`, chấm `#E0AE8A`. Không đặt chữ màu ấm (`--color-warm`) trên nền đang chọn (`--color-selected`): chỉ được khoảng 4:1.
- Phông: Source Serif 4 cho tiêu đề và đoạn truyện, Be Vietnam Pro cho phần còn lại; tệp phông đặt trong kho web, chỉ lấy bộ chữ cần.
- Tên và logo: chủ dự án đã tra ngày 28/12, không thấy trùng; dấu gần nhất khác ngành. Tra chính thức theo nhóm phần mềm khi đăng ký nhãn hiệu.

## 6. Chủ đề và hiệu ứng

- Năm chủ đề của app: Sáng, Giấy ấm, Ngà, Đồng cỏ, Tối. Mặc định theo máy khách (Sáng hoặc Tối); đổi được, nhớ trên máy khách.
- Không khí như mở một cuốn sách: chậm, êm, ít. Mỗi màn hình nhiều nhất một chuyển động.
- Khách bật giảm chuyển động thì tắt hết, nội dung hiện ngay. Tắt JavaScript vẫn đọc và tải được.
- Không cuộn cưỡng ép, nền hạt bay, video tự phát, vật thể 3D, con trỏ tùy biến.

## 7. Mức phải đạt

| Mức | Trang chủ | Trang khác |
|---|---|---|
| JavaScript tải về, đã nén | ≤ 50 KB | ≤ 15 KB |
| Tổng tải khi chưa cuộn, đã nén | ≤ 600 KB | ≤ 300 KB |
| Bề rộng dùng tốt | 360 tới 1.920 px | như nhau |
| Tương phản chữ | 4,5:1 ở cả năm chủ đề | như nhau |
| Lighthouse (di động) | ≥ 95 cả bốn mục | ≥ 95 cả bốn mục |

Mọi chức năng dùng được bằng bàn phím; đích bấm ít nhất 44 px trên điện thoại.

## 8. Các phiếu

| Chặng | Phiếu | Kết quả |
|---|---|---|
| Web 1a · nhận song song | P-W01 | Khung web chạy được, có bộ kiểm |
| | P-W02, P-W03, P-W04 | Ba mẫu trang chủ theo ba ý khác nhau |
| | P-W05 | Nội dung tiếng Việt |
| | P-W06 | Ảnh màn hình thật của app ở năm chủ đề |
| Web 1b · sau khi chọn mẫu | P-W07 | Trang chủ |
| | P-W08 | Đổi chủ đề và ô gõ thử |
| | P-W09 | Trang Tính năng, Hỏi đáp |
| | P-W10 | Trang Tải và hướng dẫn |
| | P-W11 | Trang Dữ liệu của bạn, Liên hệ, Giấy phép |
| Web 1c · hoàn thiện | P-W12 | Rà điện thoại, trợ năng, tốc độ, chia sẻ |
| | P-W13 | Đưa lên mạng |

**Đợt 2** (chủ dự án 29/12 10:13): tám mẫu trang chủ theo thể loại truyện, P-W14 đến P-W21. Phiếu, tài nguyên, quy tắc và nơi nộp đều ở kho [`lilikan-`, thư mục `thiet-ke/`](https://github.com/nguyenvanhoang0/lilikan-/tree/main/thiet-ke), không ở kho này.

**Phiếu ý tưởng** (chủ dự án 29/12 22:55): P-W22 đến P-W27, người làm đọc tài liệu của Lilikan rồi tự chọn ý. Cũng ở kho đó: [`thiet-ke/y-tuong.md`](https://github.com/nguyenvanhoang0/lilikan-/blob/main/thiet-ke/y-tuong.md), tài liệu chép sẵn ở `thiet-ke/tai-lieu/`. Tài liệu 01, 06, 07, 08, 00 và Hồ sơ sáng tác đổi nhiều thì TL chép lại.

**Đợt 3** (chủ dự án 30/12 08:23): P-W28 đến P-W36, mỗi nhu cầu tìm kiếm một trang, thêm một mẫu trang chủ và bộ sơ đồ vẽ lại: [`thiet-ke/trang-nhu-cau.md`](https://github.com/nguyenvanhoang0/lilikan-/blob/main/thiet-ke/trang-nhu-cau.md).

**Chủ dự án làm:** cho tài khoản làm web quyền ghi ở kho `lilikan-` (trước P-W01); chọn một mẫu trang chủ ở đợt 1 hoặc đợt 2 (trước P-W07); cho địa chỉ liên hệ (trước P-W11); tài khoản Cloudflare và tên miền (trước P-W13).
