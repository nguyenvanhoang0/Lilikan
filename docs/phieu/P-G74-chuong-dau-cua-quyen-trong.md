# P-G74 · Viết Quyển 2 trước rồi mới viết Quyển 1: Chương của Quyển 1 vẫn kể trước (lõi)

- **Tạo lúc** 2026-12-31 22:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, số Chương, xuất bản thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2212-cau-truc.md), MD-301 (mức đỏ). TL đã đối chiếu `create_new_chapter`. Sửa ca 3 của [P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md), vốn giữ như cũ khi Quyển còn trống. TL sửa 31/12 theo mô phỏng [#1707](https://github.com/nguyenvanhoang0/Lilikan/pull/1707). TL sửa 1/1 theo mô phỏng [#1707](https://github.com/nguyenvanhoang0/Lilikan/pull/1707). TL sửa 1/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/2330.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 3:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0313-timeline.md).

- **Làn** D · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng, UI/UX · **Mô phỏng** #1707 đã duyệt 1/1 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) đã gộp #1296) ([P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) đã gộp #1285); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**7 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G74`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 150–250 | 150–250 | 361 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 290–324 | 290–324 | 125 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 534–627 | 534–627 | 315 |
| 4 | `app/src/lib/features/structure/MoveDialog.svelte` | dòng 78–126 | 78–126 | 184 |
| 5 | `app/src/lib/features/structure/renumber.ts` | dòng 70–90 | 70–90 | 106 |
| 6 | `app/src/lib/features/library/draft-moves.ts` | dòng 85–113 | 85–113 | 154 |
| 7 | `docs/phieu/P-A96-chuong-moi-dung-cuoi-quyen.md` | dòng 26–60 | 26–60 | 430 |

## Mục tiêu

Lập ba Quyển trống, viết mười Chương cao trào ở Quyển 3 trước, rồi bấm «+ Chương cuối Quyển 1». Chương đó là Chương 1, mười Chương kia thành 2 đến 11, thông báo ghi «Đã tạo Chương 1. 10 chương sau đổi số». Nay nó thành Chương 11, tệp xuất cũng xếp nó sau cùng, và không lệnh nào ở trang Quyển sửa thẳng được.

## Bất biến

1. Chương đầu tiên của một Quyển trống đứng đúng theo thứ tự Quyển trong danh sách.
2. Không Chương nào đang có đổi thứ tự so với nhau.
3. Lượt nào đã có Hoàn tác (dời Chương, ca 7) thì Hoàn tác trả đúng số cũ. Tạo Chương chưa có lệnh hoàn tác: không thêm ở đây.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | Chương 1; mười Chương kia thành 2 đến 11 |
| 2 | Quyển 1 có ba Chương, Quyển 2 trống, Quyển 3 có hai; tạo ở Quyển 2 | — | đứng ngay sau Chương cuối của Quyển gần nhất phía trước đã có Chương: Chương 4 |
| 3 | Không Quyển nào phía trước có Chương | — | ngay trước Chương đầu của Quyển gần nhất phía sau |
| 4 | Mọi Quyển đều trống; có Chương ngoài Quyển | — | như nay, ở cuối Truyện |
| 5 | Quyển kề đang có Chương nằm rải, thứ tự kể đã lệch với danh sách Quyển | — | theo Chương cuối (hay đầu) **theo thứ tự kể** của Quyển đó; không tự sắp lại Truyện |
| 5b | Quyển 1, 2, 3 đều có cảnh dự kiến, chỉ Quyển 3 có Chương; mở Timeline (MD-323) | — | xếp 1, 2, 3. Quyển chưa có Chương đứng ngay trước Quyển kế tiếp đã có Chương, không có thì ở cuối; Arc trong cột cùng luật. Nay Quyển 3 lên đầu |
| 6 | «Tạo Chương từ bản thảo…» vào Quyển trống | — | cùng luật |
| 7 | Dời một Chương vào Quyển trống, để lựa chọn sẵn | — | cùng luật |
| 7b | Dời ba Chương không liền nhau vào Quyển trống | — | đứng liền nhau, giữ thứ tự giữa chúng |
| 8 | Quyển chỉ có Chương ở Lưu trữ | — | coi là trống |
| 9 | Nhập bản thảo vào Quyển trống ([P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md)) | — | cùng luật; phiếu kia chưa gộp thì bên gộp sau nối |
| 10 | Gửi lại cùng `op_id`; hai lượt tạo liền | giữa lượt ghi | một Chương; Chương thứ hai đứng sau Chương thứ nhất |
| 11 | Mệnh đề, Timeline, mốc theo Chương sau khi đổi số | — | như lượt chèn Chương vào giữa hiện nay: gắn theo ID, chỉ số hiện đổi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (`chapter.rs`, `drafts.rs`, chỗ tính nơi đứng khi dời) và bộ thử; mô tả `lib_chapter_create`, `lib_draft_to_chapter` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); một câu về Quyển trống ở đặc tả lưu trữ §6.10; `app/src/lib/bridge/` (bộ lệnh mẫu), `app/src/lib/features/structure/` (hộp Dời, ca 7), `app/src/lib/features/timeline/` (`boardGroups`, ca 5b; thay câu «các Chương rồi mới tới Quyển chưa có Chương» của P-B70), `app/src/lib/features/library/` (số xem trước và thông báo ở ca 6), `src-tauri/src/tests/` (ca 1), một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Luật có ở **hai nơi, cùng đọc một bảng ca mẫu** (JSON): một hàm ở `chapter.rs` cho tạo Chương và tạo từ bản thảo; một hàm ở giao diện (`renumber.ts`) cho hộp Dời và số xem trước ở hộp tạo từ bản thảo, vì lệnh dời nhận `before_chapter_id` do màn tính.
- Hộp Dời, Quyển nhận còn trống: thêm «Theo thứ tự Quyển», đứng đầu và **chọn sẵn**; «Giữ chỗ kể, chỉ đổi Quyển» còn là lựa chọn. Hộp Gom giữ như nay.
- Quyển kề có Chương ở Lưu trữ thì không đổi khóa của Chương đó.
- P-G62 (#1649) sửa cùng `chapter.rs`, `chapter_moves.rs`, đang vào `main` ở #1680: bắt đầu sau đó.
- Đổi kỳ vọng ca «empty volume» ở `tests/chapter_place.rs`, kể ở Bàn giao; ca khác giữ nguyên.
- Truyện đã lệch từ trước: không sửa ở đây.
- [P-F13](P-F13-ngoai-truyen-so-rieng.md), [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) cùng sửa chỗ tạo hay dời Chương: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Truyện 1.000 Chương, 10 Quyển.
- **Ngoài miền:** đổi chỗ Quyển kéo theo Chương.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 6 đỏ trước khi sửa; ca 1 qua IPC thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đánh số Quyển.

## Bàn giao

Điền trước khi mở PR.
