# Đối chiếu giao diện · Viết tiếp và thanh trạng thái (lượt bốn) · 02/01/2027 21:13 (UTC+07:00)

- **Main** 96a829574595ad382ff93da88d77e89ed067cb80
- **Chuẩn dùng** theo bản sao: A24 mục 5, 6; A0 thanh trạng thái; A1.1 mục 3; A27 mục 5; B1. Canvas gốc không đọc ở phiên chạy tự động này.
- **Vì sao soát lại** từ lượt 01/01 16:11, P-E79 (nhớ dòng Viết tiếp trong phiên), P-F79 (mục độ dài), P-F51 (mục tiêu tuần), P-F46 (bản chính) và lượt sửa chữ bốn màn đã gộp.
- **Đã xem** app chạy thật bằng `pnpm run dev` trên Chromium có sẵn của máy, bộ lệnh mẫu:
  - 1440 × 900 và 1100 × 900, Sáng và Tối; thanh thêm ở 840 px; Tương phản cao giả lập (`forced-colors`) nền sáng và nền tối ở 1440.
  - Đầu Thư viện: có điểm, đang đọc, đọc lỗi, bấm «Viết tiếp» gặp lỗi, điểm vừa đổi, điểm từ khung Chính, tên dài, đã vào Lưu trữ, chưa có điểm, chỉ đọc. Chữ và chỗ đứng ghi theo từng khung hình.
  - Dải báo: năm trong bảy ca (mất đoạn, từ đầu bài, mất bài, bài đã vào Lưu trữ, máy chưa có điểm).
  - Thanh: đã lưu, đang sửa, đang thử lại, lỗi có nguyên nhân, sao lưu tạm dừng, hai khung tên dài, tab trống, v2, bài tiếng Anh, độ dài dự kiến, mục tiêu ngày, tuần, phút, Tập trung, chỉ đọc. Đã mở menu chọn mục, ⋯, hộp «Không thấy thư mục kho».
  - Bàn phím: F6 đủ vòng, Tab, Enter, Esc ở các chỗ trên.
- **Cách dựng tình huống** lỗi, lượt đọc chậm và mục tiêu đặt bằng móc của bộ lệnh mẫu. Không phải lõi thật.
- **Chưa xem** Windows/WebView2 và Tương phản cao thật; Telex, VNI; chủ đề Ngà, Đồng cỏ, Giấy ấm; «Sao lưu lỗi»; Cần xử lý khi có số; «đo một phần»; hai ca mất phiên bản của dải báo; tab Hành trình viết.
- **Tóm tắt** Lệch đáng sửa nhất: viết xong Chương 2 rồi về Thư viện, dòng «Viết tiếp» còn ghi Chương 1; lượt đọc lại lỗi thì ghi sai mãi. 🔴 0 · 🟠 1 · 🟡 2. Một mục cũ đã sửa, một mục sửa một phần.

## Sai lệch

Mục nào cũng thấy ở ít nhất hai lần mở app riêng.

### HD-590 · 🟠 · Về Thư viện, dòng «Viết tiếp» ghi Chương viết lần trước

- **Thiết kế** A24 bản chữ dòng 122, 261: Viết tiếp theo điểm đã lưu của máy này. B1 dòng 6: dòng dưới tiêu đề nêu đúng Chương sẽ mở.
- **App** Viết Chương 1, về Thư viện, mở Chương 2 «Chợ nổi», viết và lưu xong, lại về Thư viện:

  | Lượt đọc điểm | Dòng hiện |
  |---|---|
  | trễ 25 ms | «Chương 1 · Cầu Bến Gió» khoảng 34 ms rồi mới thành «Chương 2 · Chợ nổi» |
  | trễ 700 ms | «Chương 1» suốt 700 ms, không có dấu đang đọc |
  | lỗi `db.busy` | «Chương 1» ở lại cho tới khi đọc lại được |

  - Trong lúc đó bấm «Viết tiếp» thì mở Chương 2, khác tên đang ghi.
  - Cùng nguyên nhân, Kệ bị đẩy: lần đầu có điểm trong phiên thì tiêu đề «Truyện» từ y 168 xuống 190; vừa cất Chương đó vào Lưu trữ thì từ 190 xuống 204.
- **Vì sao** (đọc mã) `app/src/app/LiveResumeCard.svelte:52` nhớ dòng lần trước, chỉ thay khi đọc xong ở `show()` (dòng 149). Lúc lưu bài, điểm đã dời mà chỗ nhớ này không được báo.
- **Cách thấy lại** Làm như trên, đặt lỗi `db.busy` cho lượt `edResumeGet` kế tiếp ngay trước khi bấm «Thư viện».
- **Đề xuất** Giữ cách «hiện ngay bản đã nhớ» của P-E79, nhưng khi điểm Viết tiếp dời sang bài khác, hoặc bài đó vào Lưu trữ, thì bỏ dòng đã nhớ và giữ sẵn chỗ một dòng. Nên vào P-F94, cạnh hàng 6 và 25.
- **Phiếu đã dựng** P-E79 (Phần 2), P-E73.

### HD-591 · 🟡 · Mục tiêu ở thanh trạng thái không bấm được

- **Thiết kế** A27 bản chữ dòng 136: «Thanh trạng thái · Bấm số hôm nay của mục tiêu đã ghim», một thao tác. A26 dòng 386 cũng kể thanh trạng thái là lối vào «Mục tiêu viết».
- **App** «0 / 3.000 tiếng tuần này», «0 / 3.000 tiếng», «0 / 45 phút» đều là chữ thường: bấm không có gì, Tab bỏ qua. Bốn mục khác có chỗ để mở (Số tiếng, Phiên bản, Độ dài dự kiến, Sao lưu gần nhất) đều là nút. Muốn đổi chỉ tiêu phải vào ⋯ của tài liệu. `app/src/app/StudioStatus.svelte:297`: danh sách mục bấm được thiếu `today_goal`.
- **Cách thấy lại** Có một mục tiêu đã ghim, bật «Mục tiêu hôm nay» ở menu trên thanh, bấm vào số.
- **Đề xuất** Bấm thì mở tab Hành trình viết ở chỗ mục tiêu, như dòng «Mục tiêu» của Bảng lệnh ở A27. Nhân đó đổi tên mục thành «Mục tiêu viết» ở menu và ở Cài đặt, vì từ P-F51 mục này hiện cả mục tiêu tuần. Nên vào P-G93.
- **Phiếu đã dựng** P-E26, P-F51. P-E26 dòng 97 ghi để là chữ «vì chưa có nơi mở tới»; nay tab Hành trình viết và hộp «Mục tiêu viết…» đã có, mà chưa phiếu nào nhận nối lại.

### HD-592 · 🟡 · Câu lỗi bảo «Chọn giữ bản nào» mà không có chỗ chọn

- **Thiết kế** `docs/phat-trien/hop-dong/loi.toml:35`: `conflict.stale` hiện bằng hộp để tác giả chọn giữ bản nào. Chưa tìm thấy bảng nào vẽ hộp này cho vùng viết.
- **App** Lưu gặp `conflict.stale`: thanh ghi «Chưa lưu được. Tài liệu đã đổi kể từ lúc bạn mở. Chọn giữ bản nào trước khi lưu tiếp. …»; dải đỏ ở đầu trang giấy lặp lại câu đó. Không có hộp nào; nút duy nhất là «Thử lại». Ở 1100 px câu dài 806 px trên 801 px nên bị cắt «…», mọi mục khác vào ⋯.
- **Mức độ gặp** Ca này dựng bằng móc lỗi; một cửa sổ thì hiếm gặp. Chưa kiểm «Thử lại» trên lõi thật có lưu được không.
- **Cách thấy lại** Đặt lỗi `conflict.stale` cho lượt `edDocSave` kế tiếp rồi gõ.
- **Đề xuất** Ít nhất là đổi câu thành điều tác giả làm được. Làm hộp chọn bản thì cần thiết kế trước. Chưa có phiếu.
- **Phiếu đã dựng** P-E26, P-B10.

## Đã khớp

- **Dải báo:** năm ca đã xem đúng câu mới ở `vi.json`, xuống dòng gọn ở 1100 px; con trỏ ở vùng viết.
- **Đầu Thư viện đọc chậm lần đầu:** «Đang tải…» giữ đúng chỗ một dòng, Kệ đứng yên ở y 190.
- **Thanh:** cao 34 px, sát mép trái, phải và đáy. Thứ tự mục đúng A0. Ba hình dấu đúng ở Sáng và Tối.
- **Độ dài dự kiến:** là nút mở cột Kiểm tra, chú giải «6 / 2.000 tiếng · độ dài Chương dự kiến». Bài tiếng Anh ghi «từ» ở thanh, chú giải và cột.
- **Phiên bản:** tạo v2 thì ghi «v2 · bản chính là v1»; gõ và lưu xong thì «v2 · bản chính».
- **Hẹp dần:** tên dài co trước và có «…»; 840 px còn Quyền sửa, Khung Chính, Số tiếng, Phiên bản; dòng «Đoạn 1 / 1» trong ⋯ mờ; Esc trả focus về ⋯.
- **Tập trung:** thanh chỉ còn số tiếng, trạng thái lưu, «Thoát tập trung · Esc»; Esc thì con trỏ về vùng viết.
- **Bàn phím:** F6 đi cột công cụ, thanh, thanh điều hướng, tab, thanh định dạng, khung, vùng viết.
- **Nợ hình đã xem** (Chromium, chưa thay lượt duyệt trên Windows):
  - P-E79: chỗ giữ của dòng Viết tiếp khi đọc chậm khớp; lỗi đứng dưới dòng đó lệch (HD-570), dòng đã nhớ lệch HD-590.
  - P-F51: mục tiêu tuần ở thanh đúng câu của phiếu; thiếu lối bấm (HD-591).
  - P-F46: nhãn phiên bản ở thanh khớp.

**Không ghi là lệch vì đã chốt:** mục tiêu tuần lên thanh, khác A27 (P-F51 ca 4); «0 % độ dài dự kiến» thay «Độ dài 0 %» của A0 (lượt sửa chữ bốn màn).

## Mục cũ của màn này

- **Đã sửa:** HD-332 (P-F79).
- **Sửa một phần, HD-476:** bấm «Viết tiếp» gặp lỗi thì dòng, nút và focus nay ở lại (P-E79). Còn: «Thử lại» chỉ đọc lại điểm, không mở bài; nút tụt 92 px (HD-570). Đều ở P-F94.
- **Còn, đã có phiếu:** HD-331 (P-F91; xem lại ở tab trống), HD-333 (P-F42), HD-477 (P-F94), HD-478 (P-F97; nay cả dòng cần 1.224 px trên 545 px ở cửa sổ 1100).
- **Còn, chờ chủ dự án:** HD-71, HD-76. Phần còn lại của HD-72 («Đoạn 1 / 1» mở Mục lục) cũng chưa đổi.
