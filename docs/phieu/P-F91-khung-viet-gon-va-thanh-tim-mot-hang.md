# P-F91 · Khung viết gọn: nút sao, nút bút, bấm đúp để lên khung Chính, thanh Tìm một hàng

- **Tạo lúc** 2026-12-31 18:15 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 31/12 17:59, kèm ảnh ba khung và thanh Tìm bị xuống hàng; 18:01 thêm việc bỏ viền focus của vùng viết. TL sửa 31/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1830.md).

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F91`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 35–192 | 35–192 | 422 |
| 2 | `app/src/lib/features/studio-tabs/DocFrame.svelte` | dòng 194–378 | 194–378 | 413 |
| 3 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 280–340 | 280–340 | 137 |
| 4 | `app/src/lib/editor/FindBar.svelte` | dòng 36–75 | 36–75 | 104 |
| 5 | `app/src/lib/editor/FindBar.svelte` | dòng 238–335 | 238–335 | 169 |
| 6 | `app/src/lib/editor/FindBar.svelte` | dòng 378–451 | 378–451 | 133 |
| 7 | `app/src/lib/ui/basic/LineGlyph.svelte` | dòng 1–81 | 1–81 | 363 |
| 8 | `app/src/lib/editor/DocEditor.svelte` | dòng 145–175 | 145–175 | 82 |
| 9 | `docs/thiet-ke/van-ban/L3-Quy-tac-bo-cuc.md` | dòng 50–72 | 50–72 | 517 |

## Mục tiêu

Mở ba khung ở cửa sổ 1.440 px: đầu mỗi khung là **một** hàng, có nút hình ngôi sao để đưa vào khung Chính và nút hình bút để nhận quyền sửa. Bấm đúp vào đầu khung Chương 2 thì Chương 2 thành khung Chính. Bấm Ctrl+F: ô tìm, ‹ ›, ⋯, «Thay…», × nằm gọn một hàng. Nay hai nút bằng chữ đẩy đầu khung thành hai hàng, và câu «Nhập chữ cần tìm» đẩy «Thay…» xuống hàng dưới.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | «Đưa vào khung Chính» và «Sửa ở đây» là chữ gạch chân | nút hình ngôi sao rỗng và nút hình bút, cùng cỡ với ⇆ và ×. Tên và phím tắt ở nhãn khi rê chuột, khi nhận focus, và ở `aria-label` («Đưa vào khung Chính», «Sửa ở đây») |
| 1b | Khung Phụ rộng 320 px, tên Chương dài | vẫn một hàng: tên co lại trước, có «…» và chú giải đủ; vẫn thiếu thì «Chỉ đọc» rồi ⇆ nhường chỗ (⇆ còn trong ⋯). Sao, bút, ⋯, × luôn thấy |
| 1d | Khung không có ⋯: khung Chính, khung hồ sơ, khung bản cũ rộng 320 px (còn thêm lệnh khôi phục) | ⇆ và lệnh khôi phục luôn hiện; tên và «Chỉ đọc» co trước |
| 1c | «✎ Đang sửa» dùng ký tự trong chữ | cùng hình bút với nút, vẽ bằng nét |
| 2 | Kho chỉ đọc; khung Tài liệu, khung xem bản cũ | hai nút mờ kèm lý do; không có hai nút, như nay |
| 3 | Không có cách nhanh bằng chuột để đổi khung Chính | bấm đúp vào đầu khung Phụ (tên, nhãn «Phụ», chỗ trống) làm đúng việc của nút sao, kể cả hộp hỏi khi khung Chính đang ở tab khác. Sau đó con trỏ ở bài vừa thành Chính |
| 3b | Bấm đúp vào một nút của đầu khung; vào khung Chính; vào khung Tài liệu hay bản cũ; vào chữ trong bài | không đổi khung; trong bài thì chọn từ như thường |
| 3c | Bấm đúp khi khung Chính còn chữ chưa lưu, hoặc lưu lỗi | lưu xong mới chuyển; lỗi thì giữ nguyên hai khung và báo ở khung cũ, như nút |
| 4 | Thanh Tìm: ô rộng cố định 300 px, cạnh nó có câu «Nhập chữ cần tìm», hay «3 / 12 kết quả trong Chương 1»; thiếu chỗ thì xuống hàng | một hàng: ô tìm co giãn, tối thiểu 120 px; số đếm nằm **trong** ô, sát phải: «3 / 12», «0» khi không có. Chưa gõ thì không ghi gì. Câu đầy đủ vẫn có cho trình đọc màn hình |
| 5 | Bấm «Thay…» | chỉ lúc này có hàng thứ hai: ô «Thay bằng» thẳng dưới ô tìm, rồi «Thay», «Thay tất cả…» |
| 5b | Khung Phụ rộng 320 px đang sửa | vẫn một hàng: «Thay…» dời vào ⋯ |
| 6 | Tìm chỗ khớp nằm sát mép trên | không bị thanh che, cả khi có một hàng và hai hàng |
| 7 | Con trỏ ở vùng viết thì có viền quanh cả bài | bỏ. Ở Soạn thảo do [P-F01](P-F01-bam-giay-trong-la-viet-duoc.md) (#1606) làm; phiếu này làm nốt bài của hồ sơ Wiki và Đối chiếu bản dịch. Tương phản cao và vùng **không** sửa được (không có con trỏ nháy) vẫn giữ viền |
| 7b | Bài của hồ sơ Wiki còn trống, nhận focus | thấy con trỏ nháy và dòng gợi ý |

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `app/src/lib/editor/FindBar.svelte`, `app/src/lib/editor/DocEditor.svelte` (viền focus), `app/src/lib/ui/basic/LineGlyph.svelte` (hai hình mới), `app/src/lib/features/versions/vi.json` (một câu nhắc «Sửa ở đây»), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Đây là đổi cách gọi lệnh, không đổi luật chuyển khung: mọi lối đi qua cùng `onmain`, `onedit` như nay. Ctrl+Shift+M, Ctrl+Shift+E giữ nguyên; ⋯ của khung Phụ giữ «Đưa vào khung Chính», thêm «Sửa ở đây».
- Dấu ★ ở tab chỉ tab đang giữ khung Chính; nút sao ở đầu khung là sao **rỗng**, cùng dáng.
- Tên truy cập của hai nút giữ đúng chữ cũ, nên bộ thử tìm theo tên không phải đổi. Câu ở cột Phiên bản thành «Bấm nút bút (Sửa ở đây) ở khung của bài…».
- Nhãn nổi dùng lại của [P-F22](P-F22-thanh-dieu-huong-ro-dang-o-dau.md); chưa gộp thì dùng `title` như nay, bên gộp sau nối.
- L2, L3, A0 vẽ hai nút bằng chữ và thanh Tìm có câu cạnh ô: ghi Chỗ lệch.
- #1606 (P-F01), #1435 ([P-E87](P-E87-che-do-tap-trung.md)) cũng sửa `DocFrame`, `FindBar`, `DocEditor`; [P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md) thêm lựa chọn vào ⋯ của thanh Tìm: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; hai và ba khung; Có khe, Liền khung.
- **Ngoài miền:** kéo thả để đổi khung; bấm đúp ở hàng tab (đang là đổi tên tab).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1b, 4, 5b đo bằng chiều cao đầu khung và thanh Tìm.
- [ ] Đi hết Mục tiêu chỉ bằng bàn phím, trừ bấm đúp.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi vai trò của các khung; đổi cách tìm.

## Bàn giao

Điền trước khi mở PR.
