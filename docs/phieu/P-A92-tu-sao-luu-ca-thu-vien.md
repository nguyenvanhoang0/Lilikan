# P-A92 · Tự sao lưu cả Thư viện, không chỉ từng Truyện

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** phục hồi ở máy khác ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md)), dung lượng nơi lưu.
- **Bản sửa của** Không có. TL viết 29/12 khi làm chốt «thư mục kho là nơi sao lưu đầu tiên» (Chủ dự án chốt 29/12 18:17): sao lưu tự động chỉ tạo gói từng Truyện và từng bản thảo độc lập; phục hồi cả Thư viện lại đòi gói Toàn Thư viện, nay chỉ có khi bấm tay. TL sửa theo mô phỏng [#1213](https://github.com/nguyenvanhoang0/Lilikan/pull/1213) 29/12.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1213 cần vòng 2 · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A53](P-A53-tao-bu-sao-luu-khong-sot-khong-trung.md), [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**9 mục · khoảng 4.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A92`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/candidates.rs` | dòng 10–61 | 10–61 | 240 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 60–330 | 60–330 | 1.120 |
| 3 | `src-tauri/src/backup/automatic.rs` | dòng 150–362 | 150–362 | 752 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 630–643 | 630–643 | 663 |
| 5 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 26–42 | 26–42 | 532 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/backup/runner.rs` | dòng 92–235 | 92–235 | 392 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 225–265 | 225–265 | 113 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 599–641 | 599–641 | 124 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications/coverage.rs` | dòng 90–113 | 90–113 | 86 |

## Mục tiêu

Tác giả viết một tuần, không bấm sao lưu lần nào. Ổ máy hỏng. Từ nơi lưu, máy mới dựng lại được **cả Thư viện**: mọi Truyện, bản thảo độc lập, Wiki dùng chung, ý tưởng, cấu hình. Nay nơi lưu chỉ có gói rời của từng Truyện, và ý tưởng ở Thư viện không nằm trong gói nào.

## Bất biến

1. **Bất biến của [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) giữ nguyên:** chạy sau khi lưu bền, không giữ cửa sổ, không chặn viết, mỗi kho một lượt tự động một lúc, lượt tay chen được.
2. **Gói từng Truyện đi trước.** Gói Toàn Thư viện chỉ chạy khi hàng tự động đã hết việc.
3. **Không tạo gói thừa.** Độ phủ của gói gần nhất còn đúng với mọi dữ liệu thì không chạy, kể cả khi đã quá nhịp.
4. **Gói dở không thay gói lành.** Bị hủy, hết chỗ, mất ổ: thế hệ cũ còn nguyên.
5. Số thế hệ giữ không làm nơi lưu lớn dần theo số ngày viết.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | `published_library_manifest` thấy gói; phục hồi ở vùng dữ liệu trống ra đủ, kể cả ý tưởng và hồ sơ Dùng chung |
| 2 | Kho mới, chưa có gói Toàn Thư viện, rời trang viết lần đầu | có một gói sau khi gói Truyện xong |
| 3 | Đã có gói cách đây 2 giờ, vừa viết thêm | không tạo gói Toàn Thư viện, gói Truyện vẫn tạo |
| 4 | Gói gần nhất quá nhịp, có thay đổi | tạo ở lượt tạo bù sau khi mở, viết được ngay từ đầu |
| 5 | Quá nhịp nhưng không đổi gì | không tạo |
| 6 | Chỉ đổi ý tưởng, Wiki dùng chung hay cấu hình | tính là có đổi |
| 7 | Đóng cửa sổ giữa lúc tạo | đóng trong hạn hiện có; lần mở sau làm lại |
| 8 | Thiếu chỗ trống cho gói lớn, đủ chỗ cho gói Truyện | gói Truyện vẫn có; báo lỗi riêng cho Toàn Thư viện, không thử lại liên tục trong phiên |
| 9 | Đồng hồ máy lùi rồi tiến | không tạo dồn, không ngừng tạo quá hai nhịp |
| 10 | Bấm «Sao lưu ngay» Toàn Thư viện | tính vào nhịp |
| 11 | Kho trống, mở app | không dòng nhắc, không lượt chụp |
| 12 | Bấm «Sao lưu ngay» một Truyện khi đang tự chụp Toàn Thư viện | lượt tay chạy ngay, lượt tự chụp bị hủy và làm lại sau |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; `src-tauri/src/backup/automatic.rs` và bộ thử; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (hai tham số ở Hợp đồng, phiếu cho phép); 17 §7.3 (câu về lúc tạo gói Toàn Thư viện); tệp sinh `params.ts`; bộ thử ở `src-tauri/src/tests/package_jobs/`; bộ đo `tests/large_vault/` và tệp kết quả đo. Không lệnh mới, không migration.

## Hợp đồng

- Tham số `[goi]`: `nhip_sao_luu_toan_thu_vien = 24` giờ, `the_he_toan_thu_vien = 2` thế hệ tự động, cả hai `thu`, nguồn «TL 29/12, P-A92». Gói tạo tay không bị dọn theo số này.
- Nhịp tính từ giờ công bố của thế hệ Toàn Thư viện gần nhất ở **nơi lưu đang dùng**; đổi nơi lưu thì coi như chưa có.
- **`automatic_scopes` giữ nguyên.** Hàng tự động vừa hết việc thì `next()` hỏi một lần «Toàn Thư viện tới nhịp chưa»; tới thì trả `Library`. Kho trống không bị nhắc «Chưa có bản sao lưu».
- **Chụp ở mức lịch sử `full`:** đường dò gói Toàn Thư viện (`latest_full_library`) chỉ nhận mức này; chụp mức `automatic` thì [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md), [P-E90](P-E90-noi-lai-thu-muc-kho.md) coi như không có gói. Dùng mã `catch_up`, `session_end` sẵn có, không migration.
- **Tới nhịp khi:** chưa có gói ở nơi lưu; giờ công bố lớn hơn giờ hiện tại; hoặc đã qua 24 giờ. Đọc `current.json` và `publication.json`, không kiểm băm lại.
- **Lượt tay hủy lượt tự chụp Thư viện** bằng một cờ hủy riêng cho phạm vi này; lượt tự động làm lại ở lần báo sau. Sao lưu tự động của Truyện vừa viết thì chờ.
- **Sau khi lỗi** thì không tự thử lại Thư viện trong phiên, trừ khi đổi nơi lưu hoặc một lượt tay thành công.
- **Giữ thế hệ:** đếm riêng 2 gói tự động và số gói tay như nay; thế hệ hỏng không đọc được chính sách tính vào phần tự động, không đẩy gói lành ra.
- Lỗi của phạm vi này vào `failures` như phạm vi khác, hiện ở thẻ sao lưu.
- Thời gian đã có ở [số đo P-C28](../phat-trien/Lilikan-Do-kho-lon-2026-12-29.md) (18,6 giây ở 2 triệu từ, 234 giây ở 20 triệu từ). Đo thêm dung lượng và độ trễ lưu khi đang chụp: p95 lưu Chương 1.000 từ quá 100 ms thì dừng, báo TL.
- [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) cũng sửa `automatic.rs`; P-E71, P-E90 cũng sửa `n1_vault/backup/`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-06, MHT-07, MHT-09, MHT-10, MHT-11.
- **Ngoài miền:** gói tăng dần; nén; chọn nhịp ở Cài đặt.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt; ca 1, 2, 6 đỏ trước khi sửa.
- [ ] Bảng đo ở Bàn giao.
- [ ] Hai mươi ca của P-B61 đạt, chỉ sửa ca đọc danh sách thế hệ hay danh sách chính sách của kho khi có thêm gói Toàn Thư viện.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; đổi định dạng gói.

## Bàn giao

Điền trước khi mở PR.
