# P-G23 · Mất điện xong mở lại, Tìm kiếm vẫn thấy đủ chữ đã lưu (lõi)

- **Tạo lúc** 2026-12-30 08:55 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. Tách 30/12 từ mô phỏng [#1361](https://github.com/nguyenvanhoang0/Lilikan/pull/1361) của [P-C38](P-C38-dong-app-dung-luc-ghi-chi-muc.md). TL đã đọc mã: `workspace` ghi bền (`synchronous = FULL`), tệp chỉ mục thì không (`NORMAL`), mà con trỏ «đã lập chỉ mục tới đâu» nằm ở `workspace`. TL sửa 30/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0930.md).

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G23`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 1–60 | 1–60 | 216 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 151–223 | 151–223 | 242 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 802–817 | 802–817 | 72 |
| 4 | `docs/phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md` | dòng 52–62 | 52–62 | 115 |
| 5 | `docs/phieu/P-C36-mo-kho-lon-nhanh.md` | dòng 24–70 | 24–70 | 807 |

## Mục tiêu

Viết xong Chương 12, lưu, rồi mất điện. Mở lại: chữ còn đủ, và tìm «đèn dầu» ra đúng đoạn vừa viết. Nay chữ còn, nhưng lô chỉ mục cuối có thể mất trong khi con trỏ đã tiến: Tìm kiếm không thấy đoạn đó, vẫn báo đã đủ, và không tự sửa cho tới khi Chương được sửa lại.

## Bất biến

1. Chỉ mục có đủ mọi sự kiện mà con trỏ nói là đã xong; không đủ thì app **biết** và làm lại phần thiếu, không báo đã đủ.
2. Chữ trong `workspace` không bao giờ phụ thuộc chỉ mục.
3. Lượt lưu Chương không chậm hơn nay.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Tệp chỉ mục lùi về trước lô cuối, `workspace` giữ nguyên | mở lại: bắt kịp đúng phần thiếu, tìm ra; không dựng lại từ đầu |
| 2 | Tệp chỉ mục lùi về trước nhiều lô | như ca 1 |
| 3 | Tiến trình bị dừng sau commit chỉ mục, trước khi con trỏ tiến | chỉ mục đi trước con trỏ **đúng lô đang dở**: làm lại lô đó, không trùng hàng, không dựng lại từ đầu |
| 4 | Chỉ mục khớp con trỏ | mở như nay, không làm lại gì |
| 5 | Mốc của chỉ mục vượt sự kiện **cuối cùng của kho**; thiếu tệp; tệp hỏng | theo luật dựng lại sẵn có |
| 5b | Chỉ mục cũ chưa có mốc (bản trước phiếu này) | mở được ngay, dựng lại ở nền một lần |
| 5c | Phần thiếu dài hơn hạn giữ sự kiện (90 ngày) | dựng lại từ đầu, không báo đã đủ |
| 5d | Kho chỉ đọc mà chỉ mục lùi | không ghi gì; trạng thái nói chưa đủ, không báo đã cập nhật |
| 6 | Phục hồi, nhập gói, đổi kho | không lấy mốc của kho cũ |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` (một hàm lùi con trỏ của bên nhận, chỉ N5 gọi; phiếu cho phép); `docs/phat-trien/sqlite/` phần chỉ mục nếu cần một cột ở `search_meta` (tệp dựng lại được). Không đổi độ bền của `workspace`, không lệnh mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** chọn một: (a) `search_meta` giữ số sự kiện cuối, ghi **cùng giao dịch** với lô, lúc mở so với con trỏ, lệch thì làm lại từ mốc của chỉ mục; (b) commit chỉ mục ghi bền trước khi con trỏ tiến. TL nghiêng về (a): thử được bằng cách trả tệp cũ về, và không làm chậm commit.
- Câu ở `docs/phat-trien/sqlite/` còn nói con trỏ là nguồn duy nhất của «đã lập chỉ mục tới đâu»: sửa theo cách đã chọn.
- Mất điện thật không dựng được ở bộ thử: ca 1, 2 chép tệp chỉ mục trước lô rồi trả lại.
- [P-C36](P-C36-mo-kho-lon-nhanh.md) sửa lúc mở chỉ mục, [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) thêm nguồn: bên gộp sau lấy `main`.
- Kho chỉ đọc mà chỉ mục chưa đủ: trạng thái theo ca 10 của [P-G26](P-G26-chi-muc-loi-de-lai-dau.md) (`stalled` đúng), màn không ghi «Đang cập nhật» mãi.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06; mất điện ở máy có ổ đĩa tuân lệnh ghi bền.
- **Ngoài miền:** ổ đĩa nói dối về ghi bền; sửa tệp bằng công cụ khác.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Số đo mở kho và lập chỉ mục 200 Chương trước và sau.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Tăng tốc đóng kho.

## Bàn giao

Điền trước khi mở PR.
