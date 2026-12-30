# P-F45 · Trang Ý tưởng: lỗi báo ngay tại chỗ, đổi vòng đời lỗi thì trả lại giá trị cũ, thẻ và cột gọn

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** trang Ý tưởng.
- **Bản sửa của** Không có. [Đối chiếu giao diện 30/12 6:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0610-y-tuong.md), HD-130 (đỏ) đến HD-138. HD-139: ba lệnh mức Nâng cao để sau bản đầu. Hàng 10 đến 13 thêm 30/12 theo [đối chiếu 7:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/0710-ghi-duyet-y.md). TL sửa 30/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0730.md), mục 12.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B46](P-B46-noi-trang-y-tuong.md), [P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp) ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) đã gộp #1313); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F45`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 70–90 | 70–90 | 89 |
| 2 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 259–279 | 259–279 | 62 |
| 3 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 463–593 | 463–593 | 255 |
| 4 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 658–763 | 658–763 | 266 |
| 5 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 918–958 | 918–958 | 93 |
| 6 | `app/src/lib/features/ideas/IdeaDetail.svelte` | dòng 195–220 | 195–220 | 47 |
| 7 | `app/src/lib/features/ideas/VaultUses.svelte` | dòng 1–110 | 1–110 | 475 |
| 8 | `app/src/lib/ui/overlay/Dropdown.svelte` | dòng 75–100 | 75–100 | 66 |
| 9 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 76–100 | 76–100 | 432 |

## Mục tiêu

Ý đang «Giữ», chọn «Để sau» đúng lúc kho bận: ô trở lại «Giữ», ngay dưới ô có «Chưa đổi được vòng đời» và «Thử lại», mọi nút khác vẫn bấm được. Nay ô hiện «Để sau» dù chưa lưu, cả cột khóa, còn câu báo nằm trên đầu danh sách, ngoài khung nhìn.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Đổi vòng đời lỗi: ô giữ giá trị chưa lưu, cả cột khóa | như Mục tiêu; mở ý khác rồi quay lại vẫn đúng; Thử lại dùng cùng `op_id`. Lượt đổi sau, hay Lưu trữ, thành công thì bỏ câu lỗi và «Thử lại» cũ, để không ghi đè lựa chọn mới |
| 2 | Lỗi mở ý, lưu trữ, thẻ, vòng đời đều báo ở đầu danh sách, cách khung nhìn tới 1.819 px | lỗi của ý đang mở báo trong cột; lỗi mở một ý báo ở cột, kèm tên ý và Thử lại; đầu danh sách chỉ còn lỗi đọc danh sách |
| 3 | Đổi bộ lọc, gõ tìm: chèn dòng «Đang đọc ý tưởng…», danh sách nhảy 66 px, hàng cũ vẫn bấm được | giữ hàng cũ, mờ và không bấm được, `aria-busy`, không chèn dòng; lần đầu thì vẽ hàng chờ |
| 4 | Mỗi thẻ một dòng 44 px «Bỏ tag Nhân vật khỏi ý» | thẻ bo tròn 24 px nằm ngang hàng, chữ «×», nhãn đầy đủ ở `aria-label`; dùng lại khối ở `IdeaDetail.svelte` |
| 5 | Ý không có tên: cùng một câu in hai lần | dòng nhỏ in phần sau dòng đầu; hết chữ thì bỏ dòng nhỏ. Bảng Ý tưởng cạnh bản văn của P-E29 cũng vậy |
| 6 | Lưu trữ, Hoàn tác, đóng chi tiết của ý đã ra khỏi bộ lọc, Thử lại đọc danh sách: focus về `body` | Lưu trữ xong về hàng kế; hàng không còn thì về ô tìm; bỏ thẻ về tiêu đề «Tag»; đổi vòng đời ở lại ô |
| 7 | Trống lần đầu còn bộ lọc và hai nút «Ghi ý»; lỗi đọc là chữ trần; tắt thì không nói bật ở đâu | theo Tình huống chung của A1.1: một nút, không bộ lọc; dải `ViewStateNotice` kèm «chưa có gì bị đổi»; «Bật lại ở Bộ công cụ» |
| 8 | Hai `textarea` có viền 1,28 đến 1,61 : 1; trong hộp «Ghi ý» trông như ô khóa; «Nơi chứa» dính sát | `--color-paper`, `--color-control-line`, cách `--space-3` |
| 10 | Ô ghi ý ở con trỏ: bấm Tab thì focus về `body`, ô kẹt trên bài, Esc không đóng (HD-140) | Tab đóng ô, giữ chữ, con trỏ về bài, như Shift+Tab |
| 11 | Bảng Ý tưởng cạnh bản văn: «Gắn vào Chương…» của ý đã gắn mở ra hộp có nút mờ (HD-142) | gọi «Gắn nơi dùng…», không chọn sẵn đích đã gắn |
| 12 | Ghi ý ở con trỏ xong chỉ thấy ô biến mất, giống lúc bấm Esc (HD-146) | thông báo «Đã ghi ý vào Mùa gió chướng.» kèm «Xem ý vừa ghi», không lấy focus khỏi bài |
| 13 | Bấm «Thử lại» ở bảng: focus về `body`; khung «Chưa có ý» viền nhạt (HD-143, 144) | về ô ghi ý; `--color-control-line` |
| 14 | Gắn lỗi ở Chương 1, mở Chương 2, bấm Thử lại: thông báo ghi «Đã gắn vào Chương 2» | tên đúng Chương vừa gắn (`onlinked` nhận nhãn giữ ở `unlinked`) |
| 15 | Gắn nhiều ý, một lượt bị từ chối hẳn thì các ý sau cũng không gắn; Esc ở ô trống của cột không bỏ được lượt đang chờ | thử hết, báo phần còn lại; Esc bỏ được ở cả cột |
| 16 | Khóa `idea_capture.live.no_place` thừa; ca «commits a syllable being composed…» vẫn xanh khi tắt nhánh `composing` | bỏ khóa hoặc dùng; ca bắt được lỗi |
| 9 | Số đo cột chi tiết (HD-138) | nút «×» 32 px, dòng dưới tên có vòng đời, tiêu đề «Tag» và «Nơi dùng» cùng 13 px, ô Vòng đời rộng theo chữ, «Lưu trữ» vào ⋯ của cột |

## Phạm vi sửa

`app/src/lib/features/ideas/`, `app/src/lib/features/idea-capture/` (ô ghi ý và bảng cạnh bản văn, hàng 10 đến 13), `app/src/lib/ui/overlay/Dropdown.svelte` (chỉ khi cần một prop để nơi gọi giữ giá trị), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Hàng 10 đến 13: P-E29 (#1313) đã sửa điểm nào thì bỏ qua điểm đó, kể ở PR.
- `VaultUses.svelte` đã trả giá trị cũ và báo tại chỗ đúng cách: dùng lại.
- Hình của **hàng trong danh sách** chờ P-T25: không đổi ở đây.
- [P-F11](P-F11-ghi-y-khong-mat-chu.md) sửa hộp «Ghi ý» và vòng đời bật sẵn; [P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md) thêm lệnh ở ⋯; Phần 2 của [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md) giữ dữ liệu giữa các lần mở: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** «Lưu bộ lọc này…», «Chọn nhiều ý…», Ưu tiên (IDEA-09, Nâng cao); gợi ý tên trong ý.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng đạt; hàng 1 đến 6 đỏ trước khi sửa, hàng 1, 2 với lỗi `db.busy` giả ở cầu mẫu.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tìm ý.

## Bàn giao

Điền trước khi mở PR.
