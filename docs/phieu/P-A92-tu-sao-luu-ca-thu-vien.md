# P-A92 · Tự sao lưu cả Thư viện, không chỉ từng Truyện

- **Tạo lúc** 2026-12-29 18:22 (UTC+07:00)
- **Ảnh hưởng đến** phục hồi ở máy khác ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md)), dung lượng nơi lưu.
- **Bản sửa của** Không có. TL viết 29/12 khi làm chốt «thư mục kho là nơi sao lưu đầu tiên» (Chủ dự án chốt 29/12 18:17): sao lưu tự động chỉ tạo gói từng Truyện và từng bản thảo độc lập; phục hồi cả Thư viện lại đòi gói Toàn Thư viện, nay chỉ có khi bấm tay.

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-A53](P-A53-tao-bu-sao-luu-khong-sot-khong-trung.md), [P-B61](P-B61-sao-luu-tu-dong-cuoi-phien-va-tao-bu.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**5 mục · khoảng 3.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A92`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/candidates.rs` | dòng 10–61 | 10–61 | 240 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 60–330 | 60–330 | 1.120 |
| 3 | `src-tauri/src/backup/automatic.rs` | dòng 150–362 | 150–362 | 752 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 630–643 | 630–643 | 663 |
| 5 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 26–42 | 26–42 | 532 |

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
| 1 | Ca ở Mục tiêu | phục hồi ở vùng dữ liệu trống ra đủ, kể cả ý tưởng và hồ sơ Dùng chung |
| 2 | Kho mới, chưa có gói Toàn Thư viện, rời trang viết lần đầu | có một gói sau khi gói Truyện xong |
| 3 | Đã có gói cách đây 2 giờ, vừa viết thêm | không tạo gói Toàn Thư viện, gói Truyện vẫn tạo |
| 4 | Gói gần nhất quá nhịp, có thay đổi | tạo ở lượt tạo bù sau khi mở, viết được ngay từ đầu |
| 5 | Quá nhịp nhưng không đổi gì | không tạo |
| 6 | Chỉ đổi ý tưởng, Wiki dùng chung hay cấu hình | tính là có đổi |
| 7 | Đóng cửa sổ giữa lúc tạo | đóng trong hạn hiện có; lần mở sau làm lại |
| 8 | Thiếu chỗ trống cho gói lớn, đủ chỗ cho gói Truyện | gói Truyện vẫn có; báo lỗi riêng cho Toàn Thư viện, không thử lại liên tục trong phiên |
| 9 | Đồng hồ máy lùi rồi tiến | không tạo dồn, không ngừng tạo quá hai nhịp |
| 10 | Bấm «Sao lưu ngay» Toàn Thư viện | tính vào nhịp |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; `src-tauri/src/backup/automatic.rs` và bộ thử; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (hai tham số ở Hợp đồng, phiếu cho phép); 17 §7.3 (câu về lúc tạo gói Toàn Thư viện). Không lệnh mới, không migration.

## Hợp đồng

- Tham số `[goi]`: `nhip_sao_luu_toan_thu_vien = 24` giờ, `the_he_toan_thu_vien = 2` thế hệ tự động, cả hai `thu`, nguồn «TL 29/12, P-A92». Gói tạo tay không bị dọn theo số này.
- Nhịp tính từ giờ công bố của thế hệ Toàn Thư viện gần nhất ở **nơi lưu đang dùng**; đổi nơi lưu thì coi như chưa có.
- Thêm phạm vi `Library` vào cuối danh sách của `automatic_scopes`, không đổi thứ tự các phạm vi khác.
- Lỗi của phạm vi này vào `failures` như phạm vi khác, hiện ở thẻ sao lưu.
- Đo trên kho mẫu của [P-C28](P-C28-bo-do-kho-lon.md) (2 triệu và 20 triệu từ): thời gian, dung lượng, độ trễ lưu khi đang chụp. Độ trễ lưu vượt ngân sách `[luu]` hoặc gói 20 triệu từ quá 10 phút thì dừng, báo TL.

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
- [ ] Hai mươi ca của P-B61 đạt, chỉ sửa ca đếm số thế hệ khi có thêm gói Toàn Thư viện.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; đổi định dạng gói.

## Bàn giao

Điền trước khi mở PR.
