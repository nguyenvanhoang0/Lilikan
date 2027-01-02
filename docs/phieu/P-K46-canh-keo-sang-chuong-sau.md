# P-K46 · Chia Chương giữa một cảnh: Chương sau nói cảnh còn tiếp, không báo «Chưa gắn cảnh»

- **Tạo lúc** 2027-01-02 05:39 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, cột Timeline cạnh bài, hộp Chia Chương.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 5:26](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0526-timeline.md), MD-402. TL sửa 2/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0630.md). TL sửa 2/1 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0730.md).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-F84](P-F84-chia-chuong-tai-con-tro.md)

## Mục lục đọc

**4 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K46`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 50–112 | 50–112 | 296 |
| 2 | `crates/lilikan-core/src/modules/m04_tl/chapter_scenes.rs` | dòng 239–345 | 239–345 | 374 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 318–380 | 318–380 | 285 |
| 4 | `app/src/lib/features/scene-forms/ScenePanel.svelte` | dòng 1–120 | 1–120 | 571 |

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

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa, chia bằng `lib_chapter_split` thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Hộp Chia Chương (P-F84).

## Bàn giao

- **Đã đọc** 4/4. Đọc thêm: `parts.rs`, `parts/text_move.rs`, `scene.rs`, `chapter_split/stamp.rs` (luật phần cảnh và dấu của lượt chia), `direct/transfer.rs` (khuôn hoàn tác), các màn `scene-forms/`, `timeline/` và cầu mẫu, vì mục lục không nêu chỗ ghi.
- **Đã xong** mọi ca của Bảng ca. Chương sau ghi «Bếp · tiếp từ Chương 14» ở cột và trang Timeline; tách được phần đó ra, một Hoàn tác. Ảnh: `app/screenshots/P-K46/`.
- **Kiểm** ca đỏ: bỏ phần đọc cảnh còn tiếp thì 10/13 ca lõi đỏ; ba ca còn lại là hồi quy hoặc lượt bị từ chối. Chuỗi lệnh `p-k46/part-steps.json` chạy như nhau ở cầu mẫu và lõi thật. Ca giao diện mới 10/10. Bộ đầy đủ xanh, trừ ba ca `rebuild_faults::p_c13_*` đỏ vì phiên chạy quyền root; chạy bằng người dùng thường thì xanh.
- **Ca 9** bản phát hành, 3.000 Chương, 2.999 cảnh còn tiếp: `tl_narrative_list` 94 ms. Thêm một câu hỏi cho cả Truyện; chỉ Chương có từ hai cảnh còn tiếp mới đọc thêm bài.
- **Bên đọc `timeline.v1`** thêm `continued_scene_id`, chỉ có ở Chương không có cảnh nào bắt đầu mà còn phần tiếp. Không bên nào phải đổi: Lịch và Ý tưởng chỉ lấy cảnh; Quan hệ, Mệnh đề, Dữ kiện dùng Chương làm vị trí, chỉ số không đổi. P-G39, P-G53, P-F36, P-K01, P-F80 đọc trường này.
- **Ngoài Phạm vi sửa** `text/scene-label.ts` (nhãn dùng chung hai màn, RG-06), `tl.scene_part_split` ở danh mục (phiếu cho phép), hợp đồng `timeline.v1`, một dòng ở bộ thử của M3, M5, M6, M7, hai bộ thử của bước P-G75.
- **Chỗ lệch bản sao** A25 không vẽ dòng này: dựng theo dòng cảnh, chữ nhạt hơn, không đậm. Phần hình ở `no-hinh/P-K46.md`.
- **Lấy `main`** sau đợt #1974: sinh lại ba tệp xung đột bằng `gen_ts.py`; thêm `hide_turns: None` ở một ca của `continued.rs`. Không đổi hành vi.
- **Còn mở** ô Người kiểm; P-F84 nối hộp Chia Chương.
- **Tiêu hao** một phiên; không đọc được % hạn mức.

**Câu hỏi cho TL** (TL trả lời 2/1 14:36: cả ba giữ như đã làm)

1. Ca 5: dòng nêu Chương đang có phần đầu. Phần đầu sang Chương 15 thì dòng ở Chương 14 ghi «một phần ở Chương 15». Đúng ý phiếu không?
2. Hoàn tác lượt tách đưa cảnh mới (không còn phần nào) vào Lưu trữ, như Hoàn tác tạo cảnh. Có cần xóa hẳn không?
3. Dòng «tiếp từ» không có «Xóa cảnh…», vì lệnh đó xóa cả cảnh ở Chương trước. Giữ vậy không?
