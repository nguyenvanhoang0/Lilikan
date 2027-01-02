# P-K46 · Chia Chương giữa một cảnh: Chương sau nói cảnh còn tiếp, không báo «Chưa gắn cảnh»

- **Tạo lúc** 2027-01-02 05:39 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, cột Timeline cạnh bài, hộp Chia Chương.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 5:26](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0526-timeline.md), MD-402. TL sửa 2/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0630.md). TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-F84](P-F84-chia-chuong-tai-con-tro.md)

## Mục lục đọc

**4 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K46`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 50–112 | 50–112 | 307 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 239–345 | 239–345 | 346 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 318–380 | 318–380 | 281 |
| 4 | `app/src/lib/features/scene-forms/ScenePanel.svelte` | dòng 1–120 | 1–120 | 577 |

## Mục tiêu

Chương 14 là một cảnh «Bếp» dài 9.000 tiếng. Chia đôi để đăng. Mở Chương 15: cột Timeline ghi «Bếp · tiếp từ Chương 14». Nay ghi «Chưa gắn cảnh» và mời tạo cảnh mới, bấm vào là một cảnh thành hai mục trong dàn ý.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, ở cột cạnh bài và ở màn Timeline | một dòng «Bếp · tiếp từ Chương 14» đứng đầu Chương 15; ở cột cạnh bài, bấm thì tô các đoạn của phần này, chi tiết ở ⋯; ở màn Timeline, bấm thì mở chi tiết; không đánh số mới, không đếm là một cảnh nữa |
| 2 | Nửa sau của «Bếp» rồi tới cảnh «Bến» | dòng «tiếp từ» đứng trước «Bến»; các đoạn của nửa sau không còn là «Chưa gắn cảnh» |
| 3 | Cảnh qua ba Chương | hai Chương sau đều có dòng, đều ghi Chương có phần đầu |
| 4 | Chương có phần đầu ở Lưu trữ, hoặc đã xóa Quyển | dòng vẫn có, ghi «phần đầu ở Lưu trữ» |
| 5 | Chuyển đoạn đầu cảnh sang Chương sau, giữ đoạn cuối (phần đầu đứng **sau** phần cuối; dựng bằng dữ liệu thử, lệnh chuyển đoạn ở đợt 6) | ghi «một phần ở Chương 14», không ghi «tiếp từ» |
| 6 | Hoàn tác lượt chia | dòng mất, cảnh một phần như cũ |
| 7 | Thứ tự kể, số cảnh, «Chương chưa chia cảnh» | thứ tự và số cảnh không đổi; Chương 15 không còn bị tính là chưa chia cảnh |
| 8 | Nửa sau thật ra là cảnh khác: ⋯ của dòng «tiếp từ» › «Tách thành cảnh riêng…» | tạo cảnh mới từ đúng phần đó và gỡ phần đó khỏi «Bếp», một giao dịch, một Hoàn tác; ý, hồ sơ, giờ ở lại «Bếp»; cảnh mới hỏi tên ngay (để trống được), loại và Arc để trống. Chỉ cho phần đã nằm ở Chương sau |
| 8b | Cảnh qua ba Chương 14, 15, 16; tách ở Chương 15 | cảnh mới lấy phần ở Chương 15 **và mọi phần sau nó**: Chương 16 ghi «tiếp từ Chương 15»; Hoàn tác trả đủ |
| 9 | Truyện 3.000 Chương | không thêm câu hỏi theo từng Chương; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m04_tl/` (`reader.rs`, `chapter_scenes.rs`) và bộ thử; `crates/lilikan-core/src/contracts/timeline.rs` nếu `timeline.v1` cần thêm trường; `src-tauri/src/timeline.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `tl_chapter_scenes_get`, `tl_narrative_list`, hai lệnh ở ca 8; phiếu cho phép), `docs/phat-trien/sqlite/danh_muc_ma.toml` (một loại sự kiện nếu cần); `app/src/lib/features/timeline/`, `scene-forms/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- Trường mới là danh sách riêng (cảnh, Chương có phần đầu, các đoạn), **không** trộn vào danh sách cảnh đang có: bên đọc cũ giữ nguyên số cảnh và thứ tự.
- **Chương chỉ có phần tiếp là loại thứ ba**, không phải «chưa chia cảnh»: [P-G39](P-G39-thieu-gio-chi-tinh-tu-luc-bat.md), [P-G53](P-G53-khoang-nhay-thoi-gian.md) bỏ qua Chương đó, không coi là chỗ chặn; [P-F36](P-F36-ho-so-hien-gia-tri-tai-chuong-dang-viet.md) tra theo Chương chứa con trỏ, không theo «Bếp»; [P-K01](P-K01-du-kien-theo-moc-the-gioi.md) lấy giờ của «Bếp»; [P-F80](P-F80-gio-cho-chuong-chua-chia-canh-va-doi-ca-chuoi.md) coi là đã có cảnh. Bên gộp sau nối.
- Lệnh mới ở ca 8: `tl_scene_part_split` { `op_id`, `context_id`, `scene_id`, `chapter_id` } và Hoàn tác của nó; khai ở `lenh_nen_v0.toml`.
- Kiểm mọi bên đọc `timeline.v1` coi «Chương không có cảnh» là một đơn vị kể: kể ở Bàn giao bên nào đổi, bên nào không.
- A25 chưa vẽ dòng này: dựng theo dòng cảnh, chữ nhạt hơn, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** tách một cảnh ngay giữa một Chương; nhiều nhánh truyện.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa, chia bằng `lib_chapter_split` thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hộp Chia Chương (P-F84).

## Bàn giao

Điền trước khi mở PR.
