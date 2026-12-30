# P-K21 · Dữ kiện theo Chương nhớ được lấy từ đoạn nào (lõi)

- **Tạo lúc** 2026-12-30 06:45 (UTC+07:00)
- **Ảnh hưởng đến** Dữ kiện theo mốc, Wiki, sao lưu.
- **Bản sửa của** Không có. Tách 30/12 từ ca 2b của [P-K20](P-K20-nguon-cua-ho-so.md) theo mô phỏng [#1340](https://github.com/nguyenvanhoang0/Lilikan/pull/1340); gốc là MD-91. TL sửa 30/12 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0730.md), mục 8, 14.

- **Làn** D · **Bước** Đợt 5 (10) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N10), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-K20](P-K20-nguon-cua-ho-so.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K21`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 10–60 | 10–60 | 318 |
| 2 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 88–128 | 88–128 | 203 |
| 3 | `docs/phieu/P-K20-nguon-cua-ho-so.md` | dòng 26–75 | 26–75 | 892 |

## Mục tiêu

Ghi «cụt hai ngón» từ Chương 12 và gắn nguồn là đoạn 8 của Chương đó. Ở lưới Wiki × Timeline hay Lịch sử, bấm «Nguồn» thì mở đúng đoạn. Sửa chữ quanh đó, nguồn vẫn theo.

## Bất biến

1. Nguồn chỉ ghi khi tác giả bấm; gỡ nguồn không đổi dữ kiện.
2. Nguồn đi cùng bản ghi: gỡ bản ghi thì nguồn ẩn, lấy lại bản ghi thì nguồn về.
3. Một cơ chế neo: dùng vai neo, phép thử lại và luật «đoạn này đã đổi» của P-K20, không viết cái thứ hai.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Gỡ bản ghi, lấy lại, hoàn tác lượt ghi | theo Bất biến 2 |
| 3 | Sửa biên của bản ghi | nguồn còn |
| 3b | Sửa giá trị («cụt hai ngón» thành «cụt ba ngón») | nguồn còn, lượt đọc trả kèm dấu «giá trị đã đổi sau khi gắn nguồn»; tác giả giữ hoặc gỡ |
| 3c | Hai nguồn cho một dữ kiện | giữ cả hai, như ca 8 của P-K20 |
| 4 | Gộp hồ sơ, hoàn tác gộp | nguồn theo bản ghi, về đúng chỗ |
| 5 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện; gói cũ | đủ, neo khớp; gói cũ đọc như không có nguồn |
| 6 | Gửi lại cùng `op_id`; ngắt giữa lúc ghi | một nguồn, hoặc không có gì |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm phần gói, và bộ thử; **tối đa một** migration ở `m07_moc/`; `src-tauri/src/facts.rs`; `lenh_nen_v0.toml` (mở rộng lệnh của P-K20 hoặc P-E43, phiếu cho phép); `contracts/`; tệp sinh.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Dùng **bảng riêng của M7** trỏ dữ kiện và neo, nhận nhiều nguồn; `evidence_id` để trống như nay, vì `relation_evidence` thuộc N3 và buộc đích có trong `objects`, mà dữ kiện không đăng ký ở đó. Mô-đun không import nhau: M7 không ghi `wiki_citations`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** nút trên màn; nguồn của quan hệ.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 qua lượt lưu thật.
- [ ] Bộ thử của P-K20, P-M85, P-G14 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-E44](P-E44-noi-wiki-x-timeline.md) thêm sau).

## Bàn giao

Điền trước khi mở PR.
