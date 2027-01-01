# P-K23 · Dữ kiện theo Chương nhớ được lấy từ đoạn nào (lõi và lệnh)

- **Tạo lúc** 2026-12-30 18:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki × Timeline, Lịch sử hồ sơ.
- **Bản sửa của** Không có. Tách lại từ P-K02 (P-K21 cũ, viết 29/12) theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1730.md) mục 10, 11: vai neo khác, lệnh khác, và thuộc đợt 5. TL sửa 31/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0730.md). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md), [P-K02](P-K02-du-kien-theo-doan-van.md), [P-A99](P-A99-chia-chuong-loi.md) ([P-M85](P-M85-codec-goi-du-kien-theo-moc.md) đã gộp #1536) ([P-K20](P-K20-nguon-cua-ho-so.md) đã gộp #1584); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K23`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 1–80 | 1–80 | 264 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/change.rs` | dòng 1–80 | 1–80 | 342 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/text_links.rs` | dòng 1–120 | 1–120 | 508 |
| 4 | `docs/phieu/P-K20-nguon-cua-ho-so.md` | dòng 26–75 | 26–75 | 905 |

## Mục tiêu

Ghi «cụt hai ngón» từ Chương 12 và gắn nguồn là đoạn 8 của Chương đó. Ở lưới Wiki × Timeline hay Lịch sử, bấm «Nguồn» thì mở đúng đoạn. Sửa chữ quanh đó, nguồn vẫn theo; sửa chính đoạn đó thì nói «đoạn này đã đổi».

## Bất biến

1. Nguồn chỉ ghi khi tác giả bấm; gỡ nguồn không đổi dữ kiện.
2. Nguồn đi cùng bản ghi: gỡ bản ghi thì nguồn ẩn, lấy lại bản ghi thì nguồn về.
3. **Hai vai neo riêng của M7.** Chỗ bắt đầu (P-K02) theo hai đầu, sửa chữ vẫn chắc; nguồn giữ nguyên văn lúc gắn, sửa chữ thì báo đã đổi. Chỉ dùng chung phép dò lại của N3, không dùng vai neo của Wiki.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Gỡ bản ghi, lấy lại, hoàn tác lượt ghi | theo Bất biến 2 |
| 3 | Sửa biên của bản ghi | nguồn còn |
| 4 | Sửa giá trị («cụt hai ngón» thành «cụt ba ngón») | nguồn còn, lượt đọc trả kèm dấu «giá trị đã đổi sau khi gắn nguồn»; tác giả giữ hoặc gỡ |
| 5 | Hai nguồn cho một dữ kiện | giữ cả hai |
| 6 | Một đoạn vừa là chỗ bắt đầu vừa là nguồn, sửa một chữ | chỗ bắt đầu vẫn chắc; nguồn báo «đoạn này đã đổi» |
| 7 | Gộp hồ sơ, hoàn tác gộp | nguồn theo bản ghi, về đúng chỗ |
| 8 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ | đủ, neo khớp; gói cũ đọc như không có nguồn |
| 9 | Gửi lại cùng `op_id`; ngắt giữa lúc ghi | một nguồn, hoặc không có gì |
| 10 | Nguồn ở đoạn 8; chia Chương giữa đoạn 7 và 8; Hoàn tác | nguồn sang Chương mới, đúng đoạn; về chỗ cũ |
| 11 | Sửa bài rồi lưu bằng lệnh thật của app | nguồn đi theo đoạn |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm phần gói, và bộ thử; **tối đa một** migration ở `m07_moc/`; `src-tauri/src/facts.rs`, `state.rs`, `module_hooks.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mở rộng lệnh của P-E43, phiếu cho phép; lệnh nguồn của P-K20 thuộc Wiki, không dùng chung); `crates/lilikan-core/src/contracts/`; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Bảng riêng của M7 trỏ dữ kiện và neo, nhận nhiều nguồn; `evidence_id` để trống như nay, vì `relation_evidence` thuộc N3 và buộc đích có trong `objects`. M7 không ghi `wiki_citations`.
- Nối vai neo mới vào hai chỗ [P-K02](P-K02-du-kien-theo-doan-van.md) đã nối cho M7: `anchor_hooks` ở `src-tauri/src/state.rs` (đi theo chữ khi lưu), và điểm nối chia Chương của [P-A99](P-A99-chia-chuong-loi.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** nút trên màn ([P-F53](P-F53-gan-nguon-cho-ho-so.md) Phần 2); nguồn của quan hệ.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 qua lượt lưu thật.
- [ ] Bộ thử của P-K20, P-M85, P-G14 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện.

## Bàn giao

Điền trước khi mở PR.
