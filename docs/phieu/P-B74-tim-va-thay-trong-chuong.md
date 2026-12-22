# P-B74 · Tìm và thay trong Chương đang viết

- **Tạo lúc** 2026-12-22 16:00 (UTC+07:00)
- **Ảnh hưởng đến** `StudioPage.svelte`, `app/src/lib/editor/`; [P-B75](P-B75-thanh-dinh-dang-va-chen-ky-hieu.md) (cùng đầu trang).
- **Bản sửa của** Không có. Kế hoạch mở phiếu UI 22/12, chủ dự án đồng ý 15:52.

- **Làn** B · **Bước** Đợt 3 (3f) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX, Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — (trình soạn P-B04, P-B25 đã gộp); **Mở khóa** [P-B83](P-B83-bang-lenh-va-mo-nhanh.md) gọi lệnh này sau khi nối

## Mục lục đọc

**7 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B74`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 29–29 | 29–29 | 98 |
| 2 | `docs/hien-hanh/Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md` | dòng 77–77 | 77–77 | 91 |
| 3 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 346–346 | 346–346 | 42 |
| 4 | `docs/thiet-ke/van-ban/A0-Trang-tong.md` | dòng 130–139 | 130–139 | 19 |
| 5 | `app/src/lib/editor/create-editor.ts` | dòng 27–130 | 27–130 | 559 |
| 6 | `app/src/lib/editor/extensions.ts` | dòng 36–70 | 36–70 | 169 |
| 7 | `app/src/app/StudioPage.svelte` | dòng 742–831 | 742–831 | 184 |

**Kế hoạch (phiên đầu chỉ nộp kế hoạch).**

## Mục tiêu

Chương có 3 chỗ «Ông Sáu», 1 chỗ «ông Sáu». Ctrl+H, gõ «ông sáu»: hiện «1 / 4», Enter đi tới chỗ kế. Gõ «ông Bảy» vào ô thay, bấm «Thay tất cả…»: hộp nêu 4 chỗ, 3 chỗ khác hoa thường; đồng ý thì thay cả 4, Ctrl+Z một lần trả lại hết.

## Bất biến

1. **Khoảng khớp** là [đầu, cuối) trong bản văn, hai biên luôn ở ranh giới ký tự người đọc thấy (grapheme). Ví dụ «ế» dạng tổ hợp gồm 3 đơn vị UTF-16: tìm «e» không khớp, tìm «ế» dựng sẵn khớp trọn 3 đơn vị.
2. **So khớp** sau khi đưa cả hai về NFC và chữ thường, trừ khi bật «Phân biệt hoa thường». Khác dấu là khác chữ: «má» không khớp «ma». Tìm không bao giờ sửa bản văn.
3. **Thay** chỉ đổi khoảng khớp; chữ mới giữ đúng chuỗi tác giả gõ và nhận định dạng của ký tự đầu khoảng; ID đoạn không đổi.
4. **Thay tất cả** dùng danh sách khớp chốt lúc đồng ý, là một bước hoàn tác. Thay «a» bằng «aa» ở 3 chỗ: đúng 3 lần thay, không lặp vào chữ vừa thay.
5. Một khớp không vắt qua hai đoạn, dấu phân cảnh hay chỗ xuống dòng trong đoạn; vắt qua chữ đậm và chữ thường thì được.
6. Bộ gõ đang ghép chữ, ở vùng viết hay ở ô tìm, thì chưa tính lại và không thay cho tới khi chốt.
7. Bản văn đổi khi thanh đang mở: danh sách tính lại, chỗ hiện tại bám theo vị trí cũ; chỗ đó mất thì sang chỗ kế.

## Bảng ca

| Ca | Đầu vào | Kết quả |
|---|---|---|
| 1 | Bản văn «tiếng» dạng NFD, tìm «tiếng» NFC | 1 khớp, tô trọn chữ |
| 2 | Bản văn «ế» tổ hợp, tìm «e», rồi «ê» | 0 khớp cả hai lần |
| 3 | Emoji gia đình ghép ZWJ, tìm một emoji thành phần | 0 khớp |
| 4 | «đò» và «do», tìm «do» | Chỉ khớp «do» |
| 5 | «Ông **Sáu**» có chữ đậm giữa chừng, thay bằng «ông Bảy» | 1 khớp; chữ mới theo định dạng của «Ô» |
| 6 | Hai đoạn «…ông» và «Sáu…» liền nhau, tìm «ông Sáu» | 0 khớp |
| 7 | «aaa», thay tất cả «a» bằng «aa» | «aaaaaa»; Ctrl+Z một lần về «aaa» |
| 8 | «aaa», tìm «aa» | 1 khớp, không tính khớp chồng nhau |
| 9 | Telex đang ghép «sau» trong ô tìm, Enter chốt chữ | Không nhảy kết quả; chốt xong mới tìm |
| 10 | Đang ở chỗ 3/4, gõ thêm một đoạn ở đầu Chương | Vẫn ở đúng chỗ đó, vẫn 3/4 |
| 11 | Đang ở chỗ 3/4, xóa chính chỗ đó | «3 / 3», ở chỗ kế |
| 12 | Doc chỉ đọc | Tìm được; ô thay và nút thay không có |
| 13 | Ô thay để trống, Thay | Xóa khoảng khớp; đoạn trống vẫn giữ ID |
| 14 | Hộp «Thay tất cả» đang mở, tự lưu chạy | Không mất hộp; đồng ý vẫn thay đủ rồi lưu lượt mới |

## Phạm vi sửa

`app/src/lib/editor/` (tìm, thay, thanh tìm và bộ thử), `app/src/app/StudioPage.svelte` (gắn thanh, phím), `vi.json` (khối `studio.find.*`), `app/tests/editor.spec.js`, một dòng nợ hình. Chạy thẳng trên Chương thật vì chỉ dùng trình soạn, không cần lệnh lõi (ngoại lệ có tên của quy tắc «phiếu UI/UX chỉ làm phần hình», TL 22/12). Khung tạm: tài khoản nào cũng nhận, dựng từ bản sao thiết kế, phần hình vào nợ hình.

## Hợp đồng

- Hình theo `docs/thiet-ke/bang/A0-Trang-tong.dc.html`, khối «Tìm trong tài liệu»: ô tìm, số thứ tự, ‹ ›, «Thay…» mở hàng thay.
- **Phím:** Ctrl+F mở tìm, Ctrl+H mở kèm hàng thay; Enter và Shift+Enter đi tới, lùi, quay vòng ở hai đầu; Esc đóng và đặt con trỏ ở chỗ khớp đang xem. Có vùng chọn trên một đoạn thì điền sẵn vào ô tìm.
- «Phân biệt hoa thường» là nút «Aa», tắt sẵn. Bản sao chưa có nút này; thêm vì thay tất cả có thể chạm cả chữ hoa đầu câu. Ghi ở «Chỗ lệch bản sao».
- «Thay tất cả…» luôn hỏi: số chỗ và số chỗ khác hoa thường với ô tìm.
- Mỗi lượt thay đi qua đường sửa thường của trình soạn để tự lưu và đếm tiếng nhận đúng. Không thêm thư viện.

## Miền hỗ trợ

- Trong miền: MHT-12 (NFC, NFD, emoji ghép; U+00A0 là ký tự khác khoảng trắng thường); Telex, VNI.
- Ngoài miền: tìm không dấu, tìm gần đúng, biểu thức mẫu; tìm qua nhiều Chương; kết quả vắt qua hai đoạn; ngôn ngữ viết phải sang trái.

## Tiến độ

- [ ] Kế hoạch được xác nhận
- [ ] Ca đỏ theo Bảng ca
- [ ] Tìm, đi tới, tô
- [ ] Thay, thay tất cả, hoàn tác
- [ ] Bộ kiểm đầy đủ, ảnh chụp, nợ hình, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu và 14 ca của Bảng ca, phần so khớp thử bằng Node, phần trình soạn bằng Playwright.
- [ ] Sau thay tất cả và tự lưu, mở lại Chương: đúng chữ, ID các đoạn không đổi.
- [ ] Đóng thanh thì không còn chữ nào bị tô; nội dung lưu không chứa dấu vết tô.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** gõ Telex và VNI trong ô tìm trên Windows, thay một tên trong Chương thật.

## Không làm

Tìm toàn kho; tìm không dấu trong Chương; lịch sử tìm; thanh định dạng ([P-B75](P-B75-thanh-dinh-dang-va-chen-ky-hieu.md)).

## Bàn giao
