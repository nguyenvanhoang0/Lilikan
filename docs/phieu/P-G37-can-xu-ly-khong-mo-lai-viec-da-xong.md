# P-G37 · Cần xử lý: việc đã xong không tự mở lại, biết việc thuộc Chương nào và vì sao (lõi và lệnh)

- **Tạo lúc** 2026-12-30 14:55 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý, Timeline, Dữ kiện, Lịch.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 14:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1416-can-xu-ly.md), MD-158 (phần lệnh), MD-159, MD-161, MD-162 (phần lõi). TL sửa 30/12 theo mô phỏng [#1432](https://github.com/nguyenvanhoang0/Lilikan/pull/1432).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), Hợp đồng · **Mô phỏng** #1432 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A72](P-A72-can-xu-ly-doc-va-danh-dau.md), [P-M69](P-M69-doi-moc-anh-huong-du-kien.md), [P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp); **Mở khóa** [P-F67](P-F67-can-xu-ly-mo-dung-cho.md)

## Mục lục đọc

**10 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G37`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 395–544 | 395–544 | 589 |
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
2. Việc do **app tự đóng** vì hết nguyên nhân thì vẫn mở lại khi nguyên nhân trở lại, như nay.
3. Đóng việc không sửa dữ liệu; sửa dữ liệu xong thì việc tự đóng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: giờ của cảnh, mệnh đề, dữ kiện | theo Bất biến 1 ở cả ba |
| 2 | Dữ kiện đã đánh dấu xong vì «mất Chương», nay thành «khoảng trống» | mở lại, lý do mới, lên đầu danh sách: **bốn** chỗ mở lại ở `review.rs` nay đều quên cập nhật `created_utc_ms` |
| 3 | App tự đóng rồi nguyên nhân trở lại | mở lại |
| 4 | Việc đóng trước phiếu này, không biết ai đóng | coi như tác giả đóng |
| 5 | Danh sách | mỗi hàng có Chương (số, tên) và Quyển của đích khi có; bản ghi nào (tên thuộc tính, tên cảnh) và mã lý do |
| 6 | Lọc theo một Quyển; «ngoài Quyển» | đúng, số đếm theo loại cũng theo bộ lọc |
| 7 | Cảnh dự kiến, hồ sơ của cả Truyện | không có Chương; thuộc Quyển nếu đặt ở Quyển |
| 8 | (chuyển sang [P-G38](P-G38-gan-lai-va-bo-gan-canh.md)) | — |
| 9 | 2.000 việc | số câu SQL không theo số việc |
| 10 | Gửi lại `op_id`; kho chỉ đọc; Timeline tắt | theo luật sẵn có |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/review.rs`, `review_commands.rs`; chỗ mở, đóng việc ở `m04_tl/`, `m05_cal/`, `m06_prop/`, `m07_facts/` (chỉ phần kèm và cờ ai đóng); bộ thử; `src-tauri/src/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (trường mới của `lib_review_list`, phiếu cho phép); tệp sinh. Không migration: ai đóng ghi trong phần kèm.

## Hợp đồng

- Trường mới là không bắt buộc ở kiểu sinh. Lõi trả mã lý do và tên bản ghi, câu chữ do màn ghép.
- Mô-đun đưa tên bản ghi qua trait đọc tên sẵn có (`ReviewTargetNames`); N2 không đọc bảng của mô-đun.
- **Ai đóng:** `closed_by` trong `payload`, `author` khi qua `lib_review_resolve`, `app` khi app tự đóng. Không mở lại khi `closed_by` khác `app` và lý do như cũ, nên hàng cũ thiếu khóa tính là tác giả đóng (ca 4). `close_anchor_relink` thôi xóa trắng `payload`; `keep_settled_reviews` so `payload` sau khi bỏ khóa này.
- **Bộ lọc:** `LibReviewListReq.volume?` là một kiểu liệt kê: `{ kind: "volume", volume_id }` hoặc `{ kind: "outside" }`; bỏ trống là tất cả.
- **Trường mới của mỗi hàng,** đều không bắt buộc: `chapter_id`, `chapter_number`, `chapter_title`, `volume_id`, `volume_title`, `record_label`, `reason_code`.
- **Lấy chỗ của đích:** thêm một trait đọc theo lô cạnh `ReviewTargetNames`: nhận tập đích, trả Chương, Quyển, tên bản ghi. Khi lọc theo Quyển, mỗi mô-đun trả một lượt tập đích thuộc Quyển rồi N2 đưa vào `WHERE` **trước** khi đếm và cắt trang. Không chép Chương, Quyển vào `payload`, vì Chương dời là sai.
- M6 thêm `ReviewTargetNames` cho mệnh đề, đăng ký ở `REVIEW_NAMES`. Tên trường tự đặt của M7 đọc qua hợp đồng Wiki ở `contracts/`; trường có sẵn thì trả mã, màn ghép chữ.
- `rebuild/payload.rs` dòng 405 chỉ tìm việc theo `dedupe_key`, không so `payload`: thêm khóa được.
- #1415 sửa `m06_prop/`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** xử lý nhiều việc một lượt; ghi lý do khi bỏ qua.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ ở cả ba mô-đun trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện ([P-F67](P-F67-can-xu-ly-mo-dung-cho.md)).

## Bàn giao

Điền trước khi mở PR.
