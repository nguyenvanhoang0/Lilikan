# P-G74 · Viết Quyển 2 trước rồi mới viết Quyển 1: Chương của Quyển 1 vẫn kể trước (lõi)

- **Tạo lúc** 2026-12-31 22:50 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, trang Quyển, số Chương, xuất bản thảo.
- **Bản sửa của** Không có. [đối chiếu mục đích 31/12 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/2212-cau-truc.md), MD-301 (mức đỏ). TL đã đối chiếu `create_new_chapter`. Sửa ca 3 của [P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md), vốn giữ như cũ khi Quyển còn trống.

- **Làn** D · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md) đã gộp #1296) ([P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) đã gộp #1285); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**4 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G74`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 150–250 | 150–250 | 361 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 290–324 | 290–324 | 125 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter_moves.rs` | dòng 1–120 | 1–120 | 463 |
| 4 | `docs/phieu/P-A96-chuong-moi-dung-cuoi-quyen.md` | dòng 35–90 | 35–90 | 705 |

## Mục tiêu

Lập ba Quyển trống, viết mười Chương cao trào ở Quyển 3 trước, rồi bấm «+ Chương cuối Quyển 1». Chương đó là Chương 1, mười Chương kia thành 2 đến 11, thông báo ghi «Đã tạo Chương 1. 10 chương sau đổi số». Nay nó thành Chương 11, tệp xuất cũng xếp nó sau cùng, và không lệnh nào ở trang Quyển sửa thẳng được.

## Bất biến

1. Chương đầu tiên của một Quyển trống đứng đúng theo thứ tự Quyển trong danh sách.
2. Không Chương nào đang có đổi thứ tự so với nhau.
3. Hoàn tác trả đúng số cũ.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | Chương 1; mười Chương kia thành 2 đến 11 |
| 2 | Quyển 1 có ba Chương, Quyển 2 trống, Quyển 3 có hai; tạo ở Quyển 2 | — | đứng ngay sau Chương cuối của Quyển gần nhất phía trước đã có Chương: Chương 4 |
| 3 | Không Quyển nào phía trước có Chương | — | ngay trước Chương đầu của Quyển gần nhất phía sau |
| 4 | Mọi Quyển đều trống; có Chương ngoài Quyển | — | như nay, ở cuối Truyện |
| 5 | Quyển kề đang có Chương nằm rải, thứ tự kể đã lệch với danh sách Quyển | — | theo Chương cuối (hay đầu) **theo thứ tự kể** của Quyển đó; không tự sắp lại Truyện |
| 6 | «Tạo Chương từ bản thảo…» vào Quyển trống | — | cùng luật |
| 7 | Dời một Chương vào Quyển trống, chọn «cuối Quyển» | — | cùng luật; «Giữ chỗ kể, chỉ đổi Quyển» còn nguyên là lựa chọn |
| 8 | Quyển chỉ có Chương ở Lưu trữ | — | coi là trống |
| 9 | Nhập bản thảo vào Quyển trống ([P-G35](P-G35-ghi-ban-thao-nhap-vao-truyen.md)) | — | cùng luật; phiếu kia chưa gộp thì bên gộp sau nối |
| 10 | Gửi lại cùng `op_id`; hai lượt tạo liền | giữa lượt ghi | một Chương; Chương thứ hai đứng sau Chương thứ nhất |
| 11 | Mệnh đề, Timeline, mốc theo Chương sau khi đổi số | — | như lượt chèn Chương vào giữa hiện nay: gắn theo ID, chỉ số hiện đổi |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` (`chapter.rs`, `drafts.rs`, chỗ tính nơi đứng khi dời) và bộ thử; mô tả `lib_chapter_create`, `lib_draft_to_chapter` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); một câu về Quyển trống ở đặc tả lưu trữ §6.10; `app/src/lib/bridge/` (bộ lệnh mẫu), `app/src/lib/features/structure/` (hộp Dời, ca 7), `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Một hàm** tính nơi đứng cho Quyển trống, ba lối dùng chung.
- Đổi kỳ vọng ca «empty volume» ở `tests/chapter_place.rs`, kể ở Bàn giao; ca khác giữ nguyên.
- Truyện đã lệch từ trước: không sửa ở đây.
- [P-F13](P-F13-ngoai-truyen-so-rieng.md), [P-F74](P-F74-ctrl-z-hoan-tac-luot-cau-truc.md) cùng sửa chỗ tạo Chương: bên gộp sau lấy `main`.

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
