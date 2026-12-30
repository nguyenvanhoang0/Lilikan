# P-K02 · Dữ kiện gắn với đoạn văn: bắt đầu ở giữa Chương, và nhớ được lấy từ đoạn nào (lõi)

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** M7, `timeline.v1`, `moc.v1`.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0130.md), mục 8. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 5, 6 (TL 29/12). TL sửa 30/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1530.md).

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N10), Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G36](P-G36-canh-giu-cho-theo-hai-dau.md), [P-M85](P-M85-codec-goi-du-kien-theo-moc.md), [P-K20](P-K20-nguon-cua-ho-so.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 3.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K02`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 1–110 | 1–110 | 709 |
| 2 | `crates/lilikan-core/src/contracts/timeline.rs` | dòng 1–174 | 1–174 | 817 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 20–239 | 20–239 | 673 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 80–130 | 80–130 | 169 |
| 5 | `docs/phat-trien/sqlite/workspace/m07_moc/0002_bo_sung_bien_va_dong.sql` | dòng 10–60 | 10–60 | 318 |
| 6 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 88–128 | 88–128 | 203 |
| 7 | `docs/phieu/P-K20-nguon-cua-ho-so.md` | dòng 26–75 | 26–75 | 892 |

## Mục tiêu

Ở đoạn 7 của Chương 12, Ông Sáu mất hai ngón tay. Tra tại cảnh nằm ở đoạn 1–5 ra «đủ ngón»; tại cảnh từ đoạn 8 ra «cụt hai ngón». Chèn ba đoạn phía trên: kết quả không đổi.

## Bất biến

1. So hai chỗ trong cùng Chương bằng vị trí trong bản văn hiện hành, không bằng lúc ghi.
2. Neo của dữ kiện là **vùng hai đầu** như cảnh ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md)): sửa chữ trong đoạn không làm mất. Neo mất: dữ kiện vào Cần gắn lại (loại việc `moc_unresolved`); trong lúc chờ coi như bắt đầu ở đầu Chương và ghi «không chắc».
3. **Một chỗ, một neo:** ghi dữ kiện mới từ giữa Chương cũng đóng dữ kiện trước ở đúng chỗ đó. Biên cuối của dữ kiện trước và biên đầu của dữ kiện sau dùng **chung một neo**; gắn lại một lần thì cả hai theo. Biên cuối mất chỗ cũng coi là đầu Chương, «không chắc». Đọc bằng lần gắn hiện hành, không bằng `binding_no` lúc ghi.
4. Tra ở mức Chương là tra lúc **bắt đầu** Chương, như [P-M47](P-M47-trang-thai-theo-moc.md): dữ kiện bắt đầu giữa Chương 12 chưa có hiệu lực ở Chương 12, có hiệu lực từ Chương 13.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, lưu qua đường thật của N3 | như Mục tiêu |
| 1b | Sửa một chữ trong đoạn 7 | vẫn chắc, không việc nào |
| 2 | Xóa đoạn 7 | Cần gắn lại; không chắc |
| 3 | Dời đoạn 7 lên đầu Chương | cả hai cảnh ra «cụt hai ngón» |
| 4 | Tra tại Chương 12, không nêu cảnh; tra tại Chương 13 | «đủ ngón»; «cụt hai ngón» |
| 5 | Đặt phiên bản khác làm bản chính | neo tìm lại theo N3; mất thì như ca 2 |
| 6 | Dời Chương 12 ra sau Chương 14 | theo thứ tự kể mới |
| 7 | Timeline tắt, lưu Chương, rồi bật lại | tra trả `module.off`, `tl.lin`, như Bất biến 11 của P-M47; neo vẫn đi theo chữ khi lưu; bật lại tra ra như cũ |
| 8 | Xóa đoạn 7, gắn lại vào đoạn 9, tra cảnh trước và sau đoạn 9 | «đủ ngón» rồi «cụt hai ngón», không chồng, không hở |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm codec; `contracts/timeline.rs` và `m04_tl/reader.rs`: thêm chỗ bắt đầu của cảnh trong Chương (phiếu cho phép); bản giả, tệp hợp đồng, bộ thử. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Biên `anchor` là neo của N3, chủ `m07_moc`, trên bản chính của Chương.
- `timeline.v1.narrative_units` trả thêm vị trí bắt đầu của cảnh trong bản văn, trường tùy chọn.
- M7 có điểm nối khi lưu Doc để neo đi theo chữ.
- Codec [P-M85](P-M85-codec-goi-du-kien-theo-moc.md) mang neo; chưa mang được thì từ chối sao lưu, nêu lý do.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-12.
- **Ngoài miền:** lệnh và nút gắn lại cho dữ kiện (phiếu sau; ca 8 thử bằng hàm của lõi); dấu «đổi giữa Chương» ở lưới (phiếu nối màn thêm sau, vì lưới lấy Chương làm cột); neo ở bản dịch hoặc phiên bản không phải bản chính.

## Phần 2 · Dữ kiện theo Chương nhớ được lấy từ đoạn nào (lõi) (từ P-K21 cũ)

### Mục tiêu

Ghi «cụt hai ngón» từ Chương 12 và gắn nguồn là đoạn 8 của Chương đó. Ở lưới Wiki × Timeline hay Lịch sử, bấm «Nguồn» thì mở đúng đoạn. Sửa chữ quanh đó, nguồn vẫn theo.

### Bất biến

1. Nguồn chỉ ghi khi tác giả bấm; gỡ nguồn không đổi dữ kiện.
2. Nguồn đi cùng bản ghi: gỡ bản ghi thì nguồn ẩn, lấy lại bản ghi thì nguồn về.
3. Một cơ chế neo: dùng vai neo, phép thử lại và luật «đoạn này đã đổi» của P-K20, không viết cái thứ hai.

### Bảng ca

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

### Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/` gồm phần gói, và bộ thử; **tối đa một** migration ở `m07_moc/`; `src-tauri/src/facts.rs`; `lenh_nen_v0.toml` (mở rộng lệnh của P-K20 hoặc P-E43, phiếu cho phép); `contracts/`; tệp sinh.

### Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Dùng **bảng riêng của M7** trỏ dữ kiện và neo, nhận nhiều nguồn; `evidence_id` để trống như nay, vì `relation_evidence` thuộc N3 và buộc đích có trong `objects`, mà dữ kiện không đăng ký ở đó. Mô-đun không import nhau: M7 không ghi `wiki_citations`.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** nút trên màn; nguồn của quan hệ.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Phần 2
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đỏ trước khi sửa.
- [ ] Bộ thử neo của N3, M4 đạt.
- [ ] Phần 2: Mọi ca của Bảng ca; ca 1 qua lượt lưu thật.
- [ ] Phần 2: Bộ thử của P-K20, P-M85, P-G14 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh, giao diện.

## Bàn giao

Điền trước khi mở PR.
