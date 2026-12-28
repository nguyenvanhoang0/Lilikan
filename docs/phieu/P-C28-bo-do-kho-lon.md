# P-C28 · Bộ kho lớn mẫu và bộ đo: tìm kiếm, mở kho, mở Chương trên 20 triệu từ

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** nghiệm thu ứng viên beta ([P-C30](P-C30-nghiem-thu-ung-vien-beta.md)); nhóm ca biên N7; các phiếu tối ưu về sau.
- **Bản sửa của** Không có. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phần hiệu năng của N7, đợt 5 ([Nhóm ca biên](../phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md)). Mục tiêu đã chốt ở 12 §4 và `[hieu_nang]`, nhưng chưa có kho lớn mẫu hay cách đo nào.

- **Làn** C · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C13](P-C13-khoi-phuc-va-dung-lai-chi-muc.md), [P-D04](P-D04-bo-truy-van-tim-mau.md) đã gộp); **Mở khóa** phiếu tối ưu theo số đo (dự kiến)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C28`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md` | dòng 48–62 | 48–62 | 341 |
| 2 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 69–80 | 69–80 | 232 |
| 3 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | dòng 30–55 | 30–55 | 443 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 1–110 | 1–110 | 362 |
| 5 | `crates/lilikan-core/src/foundation/n5_search/mod.rs` | dòng 1–32 | 1–32 | 87 |

## Mục tiêu

Một lệnh dựng được kho giả 20.000 bản văn, khoảng 20 triệu từ tiếng Việt, rồi in bảng: tìm một từ thường, một cụm hiếm, một từ không dấu mất bao nhiêu mili giây ở p50, p95; mở kho và mở Chương gần nhất mất bao lâu. Người khác chạy lại ra kho có cùng nội dung.

## Phạm vi sửa

Tệp mới ở `crates/lilikan-core/src/` chỉ khi `cfg(test)` (kể cả bộ sinh kho), và bộ thử `#[ignore]` của nó; một tệp kết quả đo mới ở `docs/phat-trien/`. Không thêm thư viện, không sửa mã sản phẩm, không thêm bước vào CI. Thấy chỗ chậm thì ghi, **không** sửa trong phiếu này.

## Hợp đồng

- **Bộ sinh kho** nhận hạt giống, số bản văn và số từ; cùng tham số thì cùng nội dung. Ba cỡ: nhỏ (200 bản, để thử bộ đo), vừa (2.000), lớn (20.000 bản, 20 triệu từ).
  - Từ lấy từ một danh sách tiếng Việt viết trong repo, tần suất không đều (ít từ rất hay gặp, nhiều từ hiếm), có dấu chồng, tên riêng, xen tiếng Anh. Không chép văn bản có bản quyền.
  - Có 10 Truyện; một Truyện 3.000 Chương; một Chương 100.000 từ; còn lại quanh 1.000 từ.
  - Ghi theo lô trong ít giao dịch, qua hàm nội bộ của lõi, để dựng cỡ lớn không mất hàng giờ. Chỉ mục dựng bằng đường dựng lại thật của N5.
- **Phép đo**, mỗi phép ghi cỡ kho, số lượt, p50, p95, lớn nhất:

  | Phép | Mục tiêu |
  |---|---|
  | Tìm tới nhóm kết quả đầu: từ thường, cụm hiếm, không dấu, không có kết quả; cả kho và trong một Truyện | p95 ≤ 200 ms (`tim_p95`), 100 lượt mỗi nhóm (`mau_p95`) |
  | Mở kho rồi mở Chương gần nhất, tính ở lõi | ghi số, đối chiếu `mo_nguoi` 2.000 ms; phần WebView không đo ở đây |
  | Danh sách 3.000 Chương; lưu một Chương 1.000 từ và Chương 100.000 từ | ghi số |
  | Dựng lại chỉ mục từ đầu; bắt kịp sau 100 lượt lưu | ghi số |
  | Sao lưu cả Thư viện | ghi số, dung lượng gói |

- Tìm đo hai lần: tiến trình vừa mở và sau 20 lượt làm nóng; ghi riêng, không trộn. Nói rõ bộ đệm tệp của hệ điều hành không được xóa.
- In bảng chữ và một dòng JSON có commit, hệ điều hành, CPU, RAM, loại ổ, chế độ biên dịch. Chạy ở `--release`; chế độ thường thì in cảnh báo.
- Vượt mục tiêu **không** làm ca thử đỏ. Chỉ đỏ khi kết quả tìm sai hoặc kho dựng hỏng.
- Kho dựng trong thư mục tạm, xong thì xóa; thiếu chỗ trống thì báo cần bao nhiêu trước khi dựng.
- **Tệp kết quả** ghi lệnh chạy, số của máy người làm, và chỗ trống cho máy Windows 8 GB.

## Miền hỗ trợ

- Trong miền: MHT-02; Linux và Windows; ổ cục bộ còn đủ chỗ cho kho cỡ lớn (người làm ghi số thật).
- Ngoài miền: đo trong WebView, đo thao tác gõ; kho hơn 20 triệu từ; so giữa các máy khác nhau.

## Tiến độ

- [ ] Bộ sinh kho và ca kiểm tính lặp lại
- [ ] Các phép đo ở cỡ nhỏ
- [ ] Chạy cỡ lớn, viết tệp kết quả
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Cùng hạt giống dựng hai lần: cùng số bản, số từ và cùng tổng kiểm nội dung; khác hạt giống thì khác.
- [ ] Số kết quả của từng truy vấn mẫu khớp số đếm độc lập lúc sinh kho, không lấy từ N5.
- [ ] Chạy đủ bảng phép đo ở cỡ vừa và cỡ lớn; tệp kết quả có số thật, nêu rõ phép nào vượt mục tiêu.
- [ ] Bộ thử thường ngày không chậm thêm quá 5 giây; CI không chạy cỡ vừa và lớn.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** chạy cỡ lớn trên máy Windows 8 GB, gửi dòng JSON để TL ghi vào tệp kết quả.

## Không làm

Tối ưu mã; đổi mục tiêu; đo giao diện; đưa phép đo vào CI.

## Bàn giao

Điền trước khi mở PR.
