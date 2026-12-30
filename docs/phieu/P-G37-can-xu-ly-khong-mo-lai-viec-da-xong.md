# P-G37 · Cần xử lý: việc đã xong không tự mở lại, biết việc thuộc Chương nào và vì sao (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:55 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý, Timeline, Dữ kiện, Lịch.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 14:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1416-can-xu-ly.md), MD-158 (phần lệnh), MD-159, MD-161, MD-162 (phần lõi). TL sửa 30/12 theo mô phỏng [#1432](https://github.com/nguyenvanhoang0/Lilikan/pull/1432). TL chốt 30/12 theo mô phỏng vòng 2 [#1440](https://github.com/nguyenvanhoang0/Lilikan/pull/1440). TL sửa 30/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1530.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Mô phỏng** #1440 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md), [P-M69](P-M69-doi-moc-anh-huong-du-kien.md), [P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp); **Mở khóa** [P-F67](P-F67-can-xu-ly-mo-dung-cho.md)

## Mục lục đọc

**10 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G37`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 355–544 | 355–544 | 727 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 1–348 | 1–348 | 1.247 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/parts/issues.rs` | dòng 55–113 | 55–113 | 176 |
| 4 | `docs/phieu/P-M69-doi-moc-anh-huong-du-kien.md` | dòng 30–55 | 30–55 | 548 |
| 5 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 12–37 | 12–37 | 70 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 262–328 | 262–328 | 268 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 362–393 | 362–393 | 100 |
| 8 | `src-tauri/src/library.rs` | dòng 265–290 | 265–290 | 57 |
| 9 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 110–135 | 110–135 | 70 |
| 10 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 300–375 | 300–375 | 147 |

## Mục tiêu

Đánh dấu xong 29 cảnh không cần giờ, hôm sau đổi chỗ hai Chương: không việc nào trong số đó hiện lại. Dọn việc của Quyển 2 thì lọc được đúng Quyển 2, và mỗi dòng nói rõ là chuyện gì ở Chương nào.

## Bất biến

1. Tác giả đã «Đánh dấu xong» mà **lý do như cũ** thì không mở lại, giống «Bỏ qua». Lý do đổi thì mở lại, ngày là ngày mở lại.
2. Việc do **app tự đóng** vì hết nguyên nhân thì vẫn mở lại khi nguyên nhân trở lại, như nay. Nguyên nhân hết thì dấu «tác giả đóng» và «Bỏ qua» cũng hết: lần sau là việc mới, như ca 16 của [P-M69](P-M69-doi-moc-anh-huong-du-kien.md).
3. Đóng việc không sửa dữ liệu; sửa dữ liệu xong thì việc tự đóng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: giờ của cảnh, mệnh đề, dữ kiện | theo Bất biến 1 ở cả ba |
| 2 | Dữ kiện đã đánh dấu xong vì «mất Chương», nay thành «khoảng trống» | mở lại, lý do mới, lên đầu danh sách: **bốn** chỗ mở lại ở `review.rs` nay đều quên cập nhật `created_utc_ms` |
| 3 | App tự đóng rồi nguyên nhân trở lại | mở lại |
| 3b | «Đánh dấu xong», nguyên nhân hết (dời Chương về chỗ cũ), rồi trở lại; ở cả giờ, mệnh đề, dữ kiện | mở lại, ngày mới |
| 3c | Tác giả bấm «Mở lại», hoặc Hoàn tác lượt đánh dấu | bỏ dấu ai đóng, giữ ngày cũ |
| 4 | Việc đóng trước phiếu này, không biết ai đóng | coi như tác giả đóng |
| 5 | Danh sách | mỗi hàng có Chương (số, tên) và Quyển của đích khi có; bản ghi nào (tên thuộc tính, tên cảnh) và mã lý do |
| 6 | Lọc theo một Quyển; «ngoài Quyển» | đúng, số đếm theo loại cũng theo bộ lọc |
| 7 | Việc của dữ kiện | Chương của **biên gây ra việc**; cả hai biên thì lấy biên đầu; biên trỏ cảnh thì lấy Chương của cảnh |
| 7b | Việc gắn lại của cảnh nằm ở hai Chương | Chương chứa chỗ gắn bị mất |
| 7c | Cảnh dự kiến, hồ sơ, ý chưa thuộc Chương nào | không có Chương; thuộc Quyển nếu đặt ở Quyển; không tính được thì «ngoài Quyển» |
| 8 | (chuyển sang [P-F67](P-F67-can-xu-ly-mo-dung-cho.md)) | — |
| 9 | 2.000 việc | số câu SQL không theo số việc |
| 10 | Gửi lại `op_id`; kho chỉ đọc; Timeline tắt | theo luật sẵn có |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/review.rs`, `review_commands.rs`; chỗ mở, đóng việc và đọc chỗ của đích ở `m01_idea/`, `m02_wiki/`, `m04_tl/`, `m05_cal/`, `m06_prop/`, `m07_facts/`; một migration nền ở `docs/phat-trien/sqlite/workspace/nen/` (số kế tiếp, phiếu cho phép); `n1_vault/` nếu phép đối chiếu khi dựng lại kho đòi cột mới; bộ thử; `src-tauri/src/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `lib_review_list`, phiếu cho phép); tệp sinh.

## Hợp đồng

- Trường mới là không bắt buộc ở kiểu sinh. Lõi trả mã lý do và tên bản ghi, câu chữ do màn ghép.
- Mô-đun đưa tên bản ghi qua trait đọc tên sẵn có (`ReviewTargetNames`); N2 không đọc bảng của mô-đun.
- **Ai đóng:** cột mới `closed_by` ở `review_queue`, `author` khi qua `lib_review_resolve`, `app` khi app tự đóng; trống khi việc đang mở. Không ghi vào `payload`: phần kèm của cảnh là một mảng, còn dữ kiện và lượt xét sau khi nhập gói so nguyên `payload` để biết lý do đổi. Hàng cũ đã đóng để trống, đọc như tác giả đóng (ca 4). `close_anchor_relink` thôi xóa trắng `payload`.
- Không mở lại khi `closed_by` khác `app` và lý do như cũ. Khi app thấy nguyên nhân đã hết thì đặt `app` cho **cả** hàng đã đóng, đã bỏ qua của khóa đó (ca 3b).
- **Bộ lọc:** `LibReviewListReq.volume?` là một kiểu liệt kê: `{ kind: "volume", volume_id }` hoặc `{ kind: "outside" }`; bỏ trống là tất cả.
- **Trường mới của mỗi hàng,** đều không bắt buộc: `chapter_id`, `chapter_number`, `chapter_title`, `volume_id`, `volume_title`, `record_label`, `reason_code`.
- **Lấy chỗ của đích:** thêm một trait đọc theo lô cạnh `ReviewTargetNames`: nhận cho mỗi việc (`item_id`, `scope_id`, `context_id`, `item_kind`, `target_id`, `payload`), trả Chương, Quyển, tên bản ghi. Chỉ `target_id` là không đủ: đích của M6 là mệnh đề còn lượt nằm trong `payload`, đích của M7 là hồ sơ còn dữ kiện và thuộc tính nằm trong `payload`. Khi lọc theo Quyển, mỗi mô-đun trả một lượt tập đích thuộc Quyển rồi N2 đưa vào `WHERE` **trước** khi đếm và cắt trang. Không chép Chương, Quyển vào `payload`, vì Chương dời là sai.
- M6 thêm `ReviewTargetNames` cho mệnh đề, đăng ký ở `REVIEW_NAMES`. Tên trường tự đặt của M7 đọc qua hợp đồng Wiki ở `contracts/`; trường có sẵn thì trả mã, màn ghép chữ. Đọc theo lô tối đa 200 mã; Wiki tắt (`contract.provider_off`) thì trả mã.
- Tên trống thì để trống, không thay bằng tên Truyện. Dòng đầu của cảnh, ý lấy bằng phương thức [P-G30](P-G30-luu-tru-doc-duoc-va-du-loai.md) thêm vào `ReviewTargetNames`; P-G30 chưa gộp thì bỏ trường này, ghi ở Bàn giao.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** xử lý nhiều việc một lượt; ghi lý do khi bỏ qua.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 đỏ ở cả ba mô-đun trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1476 đã duyệt Đạt.

## Không làm

Giao diện ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

- **Đã đọc** 10/10. Đọc thêm: `anchor_save.rs`, `exchange/verify.rs`, `package/load.rs` của M2 (khi nào việc được mở lại); `chapter.rs` (số chương); hợp đồng Timeline, Wiki.
- **Luật đóng, mở:** `review.rs`, cột `closed_by` (`0020_n2_ai_dong_viec.sql`, khoảng của N2). `keep_settled_reviews` bỏ: luật mới giữ việc của tác giả ở mọi lượt, và việc app tự đóng nay mở lại được cả ở lượt xét lại.
- **Chỗ của việc:** tệp mới `review_places.rs` ở N2 (ngoài hai tệp phiếu nêu, để `review_commands.rs` không quá dài). Trait `ReviewItemPlaces` nhận thông tin hàng, thêm `dedupe_key` vì ID neo chỉ có ở đó. M6, M7 hỏi chỗ của cảnh qua `ReviewScenePlaces` do M4 cài, không đọc bảng của M4. M5 không cần mã: đích của việc thiếu giờ là cảnh.
- **Lưu trữ:** `vault_archive_list` cũng dùng `REVIEW_NAMES` để biết loại nào hiện, nên giữ danh sách riêng `ARCHIVE_NAMES`; mệnh đề không tự hiện thêm ở Lưu trữ.
- **Trường có sẵn hay tự đặt** phân biệt bằng tiền tố `u_` của mã, vì hợp đồng Wiki chưa có cờ.
- **Chưa làm:** dòng đầu của cảnh, ý (P-G30 chưa gộp). Adapter mẫu `sample-review.ts` chưa lọc theo Quyển: của P-F67.
- **Số câu SQL** không theo số việc; thêm một câu đọc số chương cho mỗi Truyện có mặt ở trang.
- **Môi trường:** ba ca `rebuild_faults` (tệp chỉ đọc) đỏ khi chạy bằng root, đạt 8/8 khi chạy bằng người dùng thường.
- **Tiêu hao:** một phiên, một lượt; % hạn mức không đo được.

**Câu hỏi cho TL**

1. Việc gắn lại của cảnh luôn mở lại, kể cả tác giả đã đánh dấu xong: M4 chỉ báo khi một lần gắn đang lành vừa mất, và hậu kiểm nhập gói đòi việc của lần mất mới phải đang mở. Giữ vậy?
2. «Dùng chung thiếu đích»: nhập lại gói báo đích đã dọn thì vẫn mở lại việc tác giả đã đóng, như nay (có ca của P-A37 giữ). Có cần ghi riêng lý do «đã dọn» để lần nhập sau không nhắc lại?

**Đóng phiếu (TL, 30/12):** PR #1476 đã gộp vào `main` qua PR ghép #1500. Việc «Cần gắn lại» luôn mở lại: giữ, vì mỗi lần mất là một nguyên nhân mới. Dùng chung thiếu đích: áp Bất biến 1, ghi lý do; làm ở P-F77.
