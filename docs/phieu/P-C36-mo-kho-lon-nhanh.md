# P-C36 · Mở kho 20 triệu từ không chờ kiểm tệp chỉ mục

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** mở app, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. Từ số đo của [P-C28](P-C28-bo-do-kho-lon.md); [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 5. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 4 (TL 29/12).

- **Làn** C · **Bước** Đợt 5 (10-8, hiệu năng) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N5) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-C28](P-C28-bo-do-kho-lon.md) đã gộp #1051) ([P-B54](P-B54-vong-doi-worker-tim-kiem.md) đã gộp #484); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C36`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` | dòng 9–45 | 9–45 | 954 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 688–751 | 688–751 | 219 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | dòng 225–275 | 225–275 | 138 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 133–162 | 133–162 | 108 |
| 5 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 76–81 | 76–81 | 94 |

## Mục tiêu

Kho 20 triệu từ mở tới Chương gần nhất dưới 2 giây trên máy chuẩn. Hôm nay riêng phần lõi mất khoảng 3,5 giây, có vẻ vì mỗi lần mở đều chạy `PRAGMA quick_check` trên cả tệp chỉ mục.

## Bất biến

1. **Kho và nhật ký vẫn được kiểm đủ như nay lúc mở.** Chỉ phép kiểm tệp **chỉ mục** được dời, vì tệp này dựng lại được từ kho.
2. **Chỉ mục chưa kiểm xong thì không trả kết quả tìm như đã đủ:** báo đang cập nhật theo luật sẵn có.
3. Chỉ mục hỏng: dựng lại ở nền, app vẫn mở, viết và lưu được.
4. Không kiểm và dựng lại cùng lúc hai lượt trên một tệp; đóng kho khi đang kiểm thì dừng gọn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở kho cỡ vừa và cỡ lớn | ghi thời gian trước, sau; cỡ lớn ở lõi dưới 1 giây |
| 2 | Tệp chỉ mục hỏng ở đầu tệp, ở giữa tệp, cắt cụt | app mở, tìm báo đang cập nhật, rồi tìm ra đủ sau khi dựng lại |
| 3 | Lưu Chương trong lúc đang kiểm | lưu được; chỉ mục bắt kịp sau đó |
| 4 | Đóng kho trong lúc đang kiểm; mở lại | không treo, không lỗi |
| 5 | Tệp kho hỏng (hồi quy) | báo như nay, không mở |
| 6 | Kho chỉ đọc; kho thường mở ra không gõ gì | cả hai kiểm xong thì tìm được; kho chỉ đọc mà tệp hỏng thì báo, không dựng lại |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/`, `crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` (thêm số sau khi sửa). Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch**, kèm số đo riêng của phép kiểm tệp chỉ mục. **Không phải nó thì dừng, báo TL:** nguyên nhân hôm nay mới chỉ đọc mã.
- [P-B54](P-B54-vong-doi-worker-tim-kiem.md) đang sửa vòng đời worker chỉ mục: phiếu này chờ phiếu đó và chạy phép kiểm trong worker đó. **Kiểm ngay khi phiên mở xong, không chờ lần ghi đầu:** worker chỉ được đánh thức sau mỗi lần ghi, nên mở app chỉ để tìm thì Tìm kiếm báo «đang cập nhật» mãi.
- Sau `quick_check` ở `writer.rs` lúc dựng xong chỉ mục thì giữ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-08; tới 20 triệu từ.
- **Ngoài miền:** thời gian khởi động cửa sổ và WebView; kiểm tệp kho ở nền.

## Tiến độ

- [ ] Kế hoạch và số đo riêng
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt.
- [ ] Bộ thử mở kho, chỉ mục hỏng sẵn có đạt; chỉ sửa chỗ đang chờ chỉ mục dựng lại **ngay** lúc mở, nêu ở PR.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** đo trên một máy Windows 8 GB.

## Không làm

Đổi luật kiểm tệp kho.

## Bàn giao

Điền trước khi mở PR.
