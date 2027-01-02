# P-K40 · Lỡ sửa đè một ý: có «Bản trước…» để lấy lại

- **Tạo lúc** 2027-01-02 01:41 (UTC+07:00)
- **Ảnh hưởng đến** Trang Ý tưởng; bài viết ở hồ sơ Wiki.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 1:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0120-y-tuong.md), MD-389. TL sửa 2/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0230.md). TL sửa 2/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0330.md). TL sửa 2/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/2030.md), mục 5.

- **Làn** D · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E53](P-E53-viet-bai-o-muc-ho-so.md) ([P-F38](P-F38-viet-tu-y-nay.md) đã gộp #1895); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K40`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n3_editor/body.rs` | dòng 30–72 | 30–72 | 182 |
| 2 | `app/src/lib/features/ideas/idea-editor.svelte.ts` | dòng 50–110 | 50–110 | 311 |

## Mục tiêu

Mở một ý ba dòng ghi từ năm ngoái, tưởng đang ở ô tìm nên Ctrl+A rồi gõ. Tháng sau mở lại chỉ còn một chữ. Ở ⋯ của ý chọn «Bản trước…»: danh sách theo ngày giờ, xem chữ, «Lấy lại bản này». Nay kho vẫn giữ bản cũ mà app không có lối nào đọc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | chữ cũ trở lại, ghi thành một lần sửa mới; có Hoàn tác |
| 2 | Một lần ngồi sửa sinh 200 mốc | gom theo lần sửa: cách nhau dưới 10 phút là một dòng, lấy mốc cuối |
| 2b | Viết năm phút rồi lỡ Ctrl+A gõ đè ngay sau đó | mốc ngay trước lần đè có dòng riêng: lần lưu kế bỏ hơn nửa số chữ thì mốc trước nó luôn được kê |
| 2c | Vừa viết xong thì «Lấy lại bản này» | bản ngay trước mỗi lượt Lấy lại luôn có dòng riêng, dù cùng cụm mười phút |
| 3 | Bài viết ở hồ sơ Wiki, ở từng mục | cùng hộp; lấy lại bằng `ver_restore` để bản bị thay được ghim như [P-G86](P-G86-giu-moc-truoc-khi-khoi-phuc.md) |
| 4 | Ý chưa từng sửa | «Ý này chưa có bản nào trước đó.» |
| 5 | Đang gõ dở rồi mở «Bản trước…» | lưu xong mới mở; lưu lỗi thì nói, không mất chữ đang gõ |
| 6 | Bản cũ viết bằng bản app mới hơn | xem được chữ, không lấy lại, nói lý do |
| 7 | Kho chỉ đọc; ý ở Lưu trữ | xem được, nút lấy lại mờ kèm lý do |
| 8 | Lượt dọn lịch sử | theo [P-G70](P-G70-don-lich-su-chay-that.md): quá 30 ngày thì giữ đúng các mốc mà danh sách này kê |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (`body.rs`), `n4_versions/` (một hàm đọc mốc của bài không phải Chương), `crates/lilikan-core/src/modules/m01_idea/` và bộ thử; `src-tauri/src/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả hai lệnh đọc, phiếu cho phép), ca quét `story_archive/queries.rs`; `app/src/lib/features/ideas/`, `wiki-edit/`, một hộp chung ở `app/src/lib/ui/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Luật gom là một hàm ở `n4_versions/`**: `ver_list` trả sẵn danh sách đã gom cho loại bài này, [P-G70](P-G70-don-lich-su-chay-that.md) ca 8d gọi cùng hàm để biết mốc nào phải giữ. Viết ở màn thì có hai bản luật, và màn không có số chữ của từng mốc.
- Dùng lại `ver_list`, `ver_revision_get`: hai lệnh không chặn loại bài này, chỉ từ chối bài ở Lưu trữ. Thêm lối đọc cho ý ở Lưu trữ (ca 7). Lấy lại một ý thì qua lệnh lưu của ý, thêm một trường «lấy lại từ mốc nào»: lượt đó ghi `save_kind` là `restore` (mã đã có), `body::save` nhận loại lưu từ bên gọi. Hàm gom luôn kê mốc cha của mọi mốc `restore` (ca 2c); [P-G70](P-G70-don-lich-su-chay-that.md) dùng cùng hàm nên lượt dọn cũng không xóa mốc đó.
- A26 chưa vẽ: dựng theo cột Phiên bản, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** so sánh hai bản; phiên bản đặt tên cho ý.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi nhịp tự lưu của ý.

## Bàn giao

Điền trước khi mở PR.
