# P-A90 · Xuất một Truyện thành một tệp gói .zip, có nút ở Cài đặt

- **Tạo lúc** 2026-12-29 16:10 (UTC+07:00)
- **Ảnh hưởng đến** chuyển Truyện sang máy khác, [P-E28](P-E28-noi-man-nhap-goi.md).
- **Bản sửa của** Không có. Gộp P-E69 vào phiếu này 29/12 21:30 để làm trong một PR (chủ dự án: giảm số lượt CI). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Chủ dự án chốt 29/12 16:04: có trước bản beta. Mô phỏng [#1164](https://github.com/nguyenvanhoang0/Lilikan/pull/1164), câu 7: app chỉ tạo được gói dạng thư mục, chưa phiếu nào tạo `.zip`. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 9 (TL 29/12). TL sửa 30/12 theo [đối chiếu mục đích 12:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1215-nhap-xuat.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A87](P-A87-goi-co-y-tuong-gan-vao-canh.md) đã gộp #1276); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**9 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A90`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/archive.rs` | dòng 1–120 | 1–120 | 454 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 101–231 | 101–231 | 621 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/manifest.rs` | dòng 1–80 | 1–80 | 287 |
| 4 | `src-tauri/src/vault/package_scope.rs` | dòng 1–35 | 1–35 | 110 |
| 5 | `src-tauri/src/import_export.rs` | dòng 116–159 | 116–159 | 106 |
| 6 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 35–43 | 35–43 | 570 |
| 7 | `app/src/lib/features/transfer/ExportMarkdownView.svelte` | dòng 1–141 | 1–141 | 531 |
| 8 | `app/src/lib/features/transfer/export-session.ts` | dòng 1–133 | 1–133 | 565 |
| 9 | `docs/phieu/P-B97-xuat-markdown-that.md` | dòng 28–70 | 28–70 | 726 |

## Mục tiêu

Tác giả xuất «Mùa gió chướng» thành `Mùa gió chướng · 2026-12-30.lilikan`, chép sang máy khác, nhập vào: đủ Chương, bản thảo, phiên bản, ý tưởng, hồ sơ Wiki, Timeline.

## Bất biến

1. **Gói xuất ra là gói nhập được:** nội dung giống từng byte với gói thư mục cùng phạm vi, cùng mốc; chỉ khác cách đóng.
2. **Không để lại tệp dở.** Ghi vào tệp tạm cạnh đích, kiểm đọc lại được rồi mới đổi tên; lỗi, hủy, hết chỗ thì đích cũ còn nguyên.
3. **Một mốc kho:** gõ tiếp trong lúc xuất không trộn hai trạng thái.
4. Không đụng tới các thế hệ sao lưu, không đổi trạng thái sao lưu.
5. **Kho chỉ đọc vẫn xuất được:** đó là lúc tác giả cần mang truyện đi nhất. Việc nền thường ghi một hàng vào kho trước khi chạy; lượt này giữ tiến độ trong bộ nhớ, không ghi vào kho.
6. Tệp trùng tên: không ghi đè nếu tác giả chưa đồng ý, theo khuôn `replace_existing` của `vault_export`.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu qua lệnh nhập thật | nhập đủ; nhập lần hai báo không có gì mới |
| 2 | Giải nén tệp, so với gói thư mục cùng mốc | giống từng byte |
| 3 | Truyện dùng hồ sơ Dùng chung, ảnh bìa; ý gắn vào cảnh; mục ở Lưu trữ | đi đủ theo luật gói một Truyện sẵn có |
| 4 | Hủy giữa chừng; ổ đầy; đích mất quyền ghi | báo đúng mã, không còn tệp tạm, tệp cũ nguyên |
| 5 | Tệp trùng tên, chưa cho thay; rồi cho thay | `conflict.state`, `exists`; thay xong |
| 6 | Gõ ở Chương 12 trong lúc xuất | gói theo mốc lúc bấm |
| 7 | Truyện có dữ liệu của mô-đun chưa có codec | từ chối rõ như sao lưu, nêu mô-đun |
| 8 | Tên Truyện có ký tự Windows cấm, dài 200 ký tự, trùng tên thiết bị (`CON`) | tên tệp hợp lệ, cùng luật làm sạch với xuất Markdown |
| 9 | 20 triệu từ | không giữ cả gói trong bộ nhớ; ghi thời gian, cỡ |
| 10 | Kho chỉ đọc | xuất được, kho không đổi một byte |
| 11 | Tệp trùng tên xuất hiện **sau** khi đã chọn nơi lưu | `conflict.state`, `exists` |
| 12 | Tên tệp gợi ý; xuất hai lần trong một ngày | «Tên Truyện · ngày.lilikan» (A1.2 #102), ruột là ZIP; trùng tên thì theo ca 5 |
| 13 | Xuất **Markdown** từ kho chỉ đọc | xuất được, dùng chung cách giữ tiến độ trong bộ nhớ của Bất biến 5; nay báo «chưa sửa được» dù tác giả không sửa gì (MD-149) |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/`, `n1_vault/package/` (đường chụp dùng lại) và bộ thử; `src-tauri/src/import_export.rs`, `main.rs`, hộp chọn nơi lưu tệp, bộ thử adapter; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`. Không migration, không đổi định dạng gói. Cộng Phạm vi sửa của các phần sau. Thêm phần ghi việc nền của `n1_vault/export/` (ca 13).

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** đường chụp một Truyện ra thư mục tạm rồi nén, hay ghi thẳng vào tệp nén; chỗ tạm cần bao nhiêu.
- Lệnh `vault_package_export` (mutation, việc nền): `Req { op_id, story_id, path?, replace_existing }`; `path` trống thì mở hộp lưu tệp của Windows; hộp đó đã hỏi thay tệp trùng tên thì coi là đồng ý thay, không hỏi lần hai. Trả `job_id`; biên nhận có tên tệp và cỡ. Theo dõi, hủy bằng `vault_job_status`, `vault_job_cancel`.
- Tệp nén mang đúng dạng mà `import/archive.rs` đang nhận, kể cả giới hạn an toàn của nó: gói lớn hơn mức nhận được thì từ chối lúc xuất, không để tới lúc nhập mới biết.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Windows; một Truyện.
- **Ngoài miền:** xuất Quyển, cả Thư viện; phục hồi từ `.zip`; đặt mật khẩu.

## Phần 2 · Nút xuất một Truyện thành tệp gói (từ P-E69 cũ)

### Mục tiêu

Ở khối Nhập và xuất trong Cài đặt, tác giả chọn «Mùa gió chướng», bấm «Xuất gói Truyện…», chọn nơi lưu; thẻ việc chạy rồi báo «Đã xuất Mùa gió chướng · 2026-12-30.lilikan, 4,2 MB».

### Phạm vi sửa

`app/src/lib/features/transfer/`, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`. Không sửa lõi.

### Hợp đồng

- Nút nằm cạnh Xuất Markdown, dùng lại phiên việc của `export-session.ts` (đổi kho thì bỏ, chưa có trả lời thì gửi lại cùng `op_id`), không viết phiên thứ hai.
- Một câu phân biệt hai lối: Markdown để đọc ở nơi khác; gói để mở lại bằng Lilikan ở máy khác.
- Tệp trùng tên: hộp lưu tệp của Windows đã hỏi; app chỉ hỏi khi lệnh trả `exists` (tệp xuất hiện sau đó). Lỗi theo câu của `loi.toml`.
- Bản thiết kế B4 chưa vẽ nút này: ghi Chỗ lệch.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** xuất nhiều Truyện một lượt.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt.
- [ ] Bộ thử sao lưu, nhập gói sẵn có đạt, không sửa kỳ vọng.
- [ ] Phần 2: Đi hết Mục tiêu, hủy giữa chừng, tệp trùng tên, đổi kho khi đang chạy.
- [ ] Phần 2: Kho chỉ đọc vẫn xuất được.
- [ ] Phần 2: **Người kiểm:** thử trên Windows với kho thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xuất ở một máy Windows, nhập ở máy khác.

## Không làm

Phục hồi thẳng từ `.zip`.

## Bàn giao

Điền trước khi mở PR.
