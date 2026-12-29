# P-A90 · Xuất một Truyện thành một tệp gói .zip

- **Tạo lúc** 2026-12-29 16:10 (UTC+07:00)
- **Ảnh hưởng đến** chuyển Truyện sang máy khác, [P-E28](P-E28-noi-man-nhap-goi.md).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 16:04: có trước bản beta. Mô phỏng [#1164](https://github.com/nguyenvanhoang0/Lilikan/pull/1164), câu 7: app chỉ tạo được gói dạng thư mục, chưa phiếu nào tạo `.zip`. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 9 (TL 29/12).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N10) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A87](P-A87-goi-co-y-tuong-gan-vao-canh.md) (gói có ý gắn vào cảnh phải nhập được); **Mở khóa** [P-E69](P-E69-nut-xuat-goi-mot-truyen.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A90`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/archive.rs` | dòng 1–120 | 1–120 | 454 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 95–225 | 95–225 | 607 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/package/manifest.rs` | dòng 1–80 | 1–80 | 287 |
| 4 | `src-tauri/src/vault/package_scope.rs` | dòng 1–35 | 1–35 | 110 |
| 5 | `src-tauri/src/import_export.rs` | dòng 112–155 | 112–155 | 106 |
| 6 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 35–43 | 35–43 | 507 |

## Mục tiêu

Tác giả xuất «Mùa gió chướng» thành `Mua-gio-chuong.zip`, chép sang máy khác, nhập vào: đủ Chương, bản thảo, phiên bản, ý tưởng, hồ sơ Wiki, Timeline.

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

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/export/`, `n1_vault/package/` (đường chụp dùng lại) và bộ thử; `src-tauri/src/import_export.rs`, `main.rs`, hộp chọn nơi lưu tệp, bộ thử adapter; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test`. Không migration, không đổi định dạng gói.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch:** đường chụp một Truyện ra thư mục tạm rồi nén, hay ghi thẳng vào tệp nén; chỗ tạm cần bao nhiêu.
- Lệnh `vault_package_export` (mutation, việc nền): `Req { op_id, story_id, path?, replace_existing }`; `path` trống thì mở hộp lưu tệp của Windows; hộp đó đã hỏi thay tệp trùng tên thì coi là đồng ý thay, không hỏi lần hai. Trả `job_id`; biên nhận có tên tệp và cỡ. Theo dõi, hủy bằng `vault_job_status`, `vault_job_cancel`.
- Tệp nén mang đúng dạng mà `import/archive.rs` đang nhận, kể cả giới hạn an toàn của nó: gói lớn hơn mức nhận được thì từ chối lúc xuất, không để tới lúc nhập mới biết.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Windows; một Truyện.
- **Ngoài miền:** xuất Quyển, cả Thư viện; phục hồi từ `.zip`; đặt mật khẩu.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt.
- [ ] Bộ thử sao lưu, nhập gói sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xuất ở một máy Windows, nhập ở máy khác.

## Không làm

Giao diện (P-E69).

## Bàn giao

Điền trước khi mở PR.
