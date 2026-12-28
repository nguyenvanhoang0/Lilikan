# P-K08 · Bài viết của mục Wiki đi qua sao lưu, sao chép, gộp hồ sơ; lệnh cho màn

- **Tạo lúc** 2026-12-29 04:45 (UTC+07:00)
- **Ảnh hưởng đến** sao lưu, nhập gói, gộp hồ sơ, trang soạn hồ sơ.
- **Bản sửa của** Không có. Viết theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 1 (TL 29/12). **Bản đầu**: TL kiểm lại số dòng và tên hàm trước khi chuyển `san_sang`. TL sửa theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0530.md), mục 1, 5.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K07](P-K07-bai-viet-cua-muc-wiki.md), [P-A75](P-A75-id-con-khi-sao-chep-ca-truyen.md); **Mở khóa** [P-E31](P-E31-noi-trang-soan-ho-so.md)

## Mục lục đọc

**2 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K08`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-K07-bai-viet-cua-muc-wiki.md` | dòng 30–77 | 30–77 | 883 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/package.rs` | dòng 15–75 | 15–75 | 234 |

## Mục tiêu

Hồ sơ Ông Sáu có bài ở hai mục. Phục hồi vào kho trống, Sao chép cả Truyện, gộp «Sáu lái đò» vào «Ông Sáu»: không mất một chữ nào. Cửa sổ thật tạo bài cho mục Tiểu sử, gõ, đóng app, mở lại còn đủ.

## Bất biến

1. Phục hồi vào kho trống rồi chụp lại ra gói giống từng byte ở phần hồ sơ và bài.
2. Sao chép cả Truyện: bài của bản sao là Doc mới; sửa bản sao không đổi bản gốc.
3. **Gộp không bỏ chữ.** Mục chỉ có bài ở hồ sơ nguồn: bài chuyển sang hồ sơ đích. Mục chưa có ở hồ sơ đích thì thêm mục trong cùng lượt. Cả hai có bài ở cùng mục: bài nguồn thành một mục nhỏ ngay dưới mục đó, tên «Từ hồ sơ Sáu lái đò» (trùng tên thì thêm số), để tác giả tự chép sang rồi ẩn. Không tự nối hai bài, không cần loại việc mới.
4. Hoàn tác gộp gỡ mục nhỏ đã thêm, trả bài về đúng hồ sơ, đúng mục.
5. Quyết định khi nhập theo hồ sơ: lấy bản gói cho hồ sơ thì lấy cả bài của nó.

6. **Chữ gõ ở hồ sơ không tính vào sản lượng** của Truyện, của Bản thảo độc lập hay Mục tiêu viết: bộ ghi phiên bỏ qua Doc loại `body` của hồ sơ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Gói cũ không có bài của mục | nhập như trước |
| 3 | Giữ bản máy cho hồ sơ; bài trong gói mới hơn | bài ở máy giữ nguyên |
| 4 | Gộp khi mục chỉ có ở nguồn; khi cả hai có bài; rồi hoàn tác | bài chuyển; thêm mục nhỏ mang bài nguồn; hai hồ sơ như cũ |
| 5 | Sửa bài ở hồ sơ đích sau khi gộp rồi hoàn tác | `conflict.state` theo luật gộp sẵn có |
| 6 | Hồ sơ Dùng chung ở gói một Truyện | theo luật hồ sơ Dùng chung sẵn có |
| 7 | Mục đang ẩn có bài | bài vẫn đi theo |
| 8 | Gõ 1.000 tiếng ở hồ sơ của Truyện và ở hồ sơ Dùng chung | sản lượng, phút của Truyện và Bản thảo độc lập không đổi |
| 9 | Sao chép một hồ sơ Dùng chung có bài vào Truyện | bài mới, đủ chữ |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/` gồm codec, gộp, `commands` và bộ thử; `src-tauri/src/wiki.rs`, `main.rs`, `journal.rs` (chỉ Bất biến 6); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng tên ở Hợp đồng, phiếu cho phép), tệp sinh.

## Hợp đồng

- Codec theo khuôn nội dung ý tưởng (`m01_idea/package.rs`: `body_doc_id` là tham chiếu Doc). Bỏ ba chỗ từ chối của P-K07: sao lưu, gộp, sao chép một hồ sơ Dùng chung.
- Lệnh `wiki_section_body_create` (mutation, `op_id`); lệnh đọc hồ sơ sẵn có trả `body_doc_id` từng mục.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 2.000 hồ sơ, 5.000 bài.
- **Ngoài miền:** gói từ bản app mới hơn; trộn hai bài.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [ ] Bộ thử gộp, sao lưu sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
