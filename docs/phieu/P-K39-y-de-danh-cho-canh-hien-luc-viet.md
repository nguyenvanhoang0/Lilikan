# P-K39 · Ý để dành cho một cảnh chưa viết hiện ngay ở cột Timeline lúc viết tới đó

- **Tạo lúc** 2027-01-02 01:41 (UTC+07:00)
- **Ảnh hưởng đến** Người lập dàn ý cảnh rồi mới viết.
- **Bản sửa của** Không có. [đối chiếu mục đích 2/1 1:20](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-02/0120-y-tuong.md), MD-388. 09 dòng 582, 677. [P-G75](P-G75-nhap-co-y-tuong-vao-truyen-duoc.md) để lại phần này. TL sửa 2/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0230.md).

- **Làn** D · **Bước** Đợt 4 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K39`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m04_tl/reader.rs` | dòng 30–110 | 30–110 | 259 |
| 2 | `docs/phieu/P-G75-nhap-co-y-tuong-vao-truyen-duoc.md` | dòng 28–75 | 28–75 | 1.105 |
| 3 | `app/src/lib/features/scene-forms/ScenePanel.svelte` | dòng 1–120 | 1–120 | 577 |

## Mục tiêu

Lập 30 cảnh, rải 20 ý vào đó. Hai tháng sau viết tới «Lời hẹn ở bến»: cột Timeline cạnh bài có cảnh đó, dưới tóm tắt có dòng «2 ý để dành». Bấm vào, cột Ý tưởng mở đúng hai ý ấy. Nay ý chỉ hiện sau khi đã viết xong và gắn đoạn văn vào cảnh.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và bàn phím | như Mục tiêu |
| 2 | Cảnh đã có bản văn | cũng có dòng đó; cột Ý tưởng như nay |
| 2b | Một trong hai ý đã đánh dấu «Đã dùng»; cả hai | «1 ý để dành»; không có dòng. «Tham khảo» và «Dự định dùng» đều tính |
| 3 | Cảnh không có ý | không có dòng nào |
| 4 | Ý ở Lưu trữ; nơi dùng đã gỡ; ý của Truyện khác | không tính |
| 5 | Màn Timeline của Truyện | cùng dòng ở cảnh; bấm thì mở trang Ý tưởng lọc theo cảnh đó, Lùi thì về đúng cảnh |
| 6 | Gắn, gỡ ý ở nơi khác khi cột đang mở | số đổi theo |
| 7 | Ý tưởng đang tắt | không có dòng, không lỗi |
| 8 | Truyện 3.000 cảnh | một câu hỏi cho cả trang cảnh, không hỏi từng cảnh |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (một hàm đếm theo nhiều cảnh) và bộ thử; `src-tauri/src/idea.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh đọc, phiếu cho phép), ca quét `story_archive/queries.rs`; `app/src/lib/features/` (`scene-forms/`, `timeline/`, `idea-capture/`, `ideas/`), `app/src/app/StudioPage.svelte`, `App.svelte`, `app/src/lib/workspace/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- Lệnh đọc `idea_scene_counts` { `context_id`, `scene_ids` không bắt buộc } trả số ý chưa «Đã dùng» của từng cảnh; bỏ trống thì trả mọi cảnh của Truyện đang có ý; cảnh không có ý thì vắng mặt.
- Timeline không import Ý tưởng: dòng này do chỗ nối ở `app/` đưa vào, như các thẻ khác. A25, A26 chưa vẽ: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** tự gợi ý ý nào hợp cảnh nào.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 qua lệnh thật.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách gắn ý vào cảnh.

## Bàn giao

- **Đã đọc:** 3/3. Thêm `m01_idea/ideas.rs`, `link_target.rs`, `uses.rs` (điều kiện lọc của `idea_list`, để số khớp danh sách), cột và trang Ý tưởng, cột và màn Timeline.
- **Đã xong:** cảnh ở cột và màn Timeline có dòng «2 ý để dành». Ở cột, bấm thì cột Ý tưởng mở đúng hai ý ấy, có bộ lọc «Để dành cho cảnh «…»»; khung sang Doc khác thì bộ lọc mất. Ở màn Timeline, bấm thì tới trang Ý tưởng lọc theo cảnh, Lùi về đúng dòng. Tác giả đã ẩn cột Ý tưởng khỏi ray thì bấm ở cột cũng tới trang Ý tưởng.
- **Số khớp danh sách:** `idea_scene_counts` dùng cùng điều kiện với `idea_list` lọc Truyện, cảnh và `unused`. Ý đã «Thôi dùng trong Truyện» thì không đếm, dù nơi dùng còn ghi. Truyện ở Lưu trữ trả `notfound.archived` như các lệnh Timeline.
- **Chỗ nối:** `app/src/lib/workspace/scene-ideas.svelte.ts`; `App.svelte` đặt số đếm, `StudioPage.svelte` đổi lối mở. Đọc lại sau mỗi lượt ghi của màn đăng ký, mỗi ngữ cảnh một câu hỏi. Đọc lỗi thì giữ số cũ, không báo.
- **Kiểm:** 4 ca lõi; một chuỗi lệnh ở `app/tests/fixtures/p-k39/` chạy cả qua IPC thật lẫn cầu mẫu; 14 ca `scene-ideas.spec.js` đỏ trên `main` cũ, lặp 10/10 (140 đạt). Ca 8: lõi đếm câu SQL với 3.000 cảnh, màn đếm lệnh với 300 cảnh.
- **Chỗ lệch bản sao:** A25, A26 (`1798614438-7b78`) chưa vẽ dòng này và hai bộ lọc theo cảnh. Dòng đứng cuối thẻ, dưới tóm tắt hoặc «Đoạn n», chữ nhỏ màu nhấn. Trang Ý tưởng có một dòng dưới hàng bộ lọc kèm «Bỏ lọc theo cảnh». Nợ hình: `no-hinh/P-K39.md`.
- **Ngoài Phạm vi sửa:** `tools/ci_scope.sh` một dòng cho tệp mẫu (phien-code.md §3 cho phép).
- **Còn mở:** không.
- **Tiêu hao:** 1 phiên.

**Câu hỏi cho TL:** ở cột hẹp, nhãn bộ lọc bị cắt thành «Để dành cho cảnh «Lời…»; có rút còn «Cảnh «…»» không? Nay giữ câu đủ nghĩa.
