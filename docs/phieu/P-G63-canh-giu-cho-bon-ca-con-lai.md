# P-G63 · Cảnh giữ chỗ: bốn ca còn lại sau P-G36, không ca nào im lặng để cảnh sai chỗ

- **Tạo lúc** 2026-12-31 10:00 (UTC+07:00)
- **Ảnh hưởng đến** Timeline, Soạn thảo.
- **Bản sửa của** Không có. Câu 6 của người làm và ba mục Nên sửa ở các lượt duyệt vòng 3, 4 của [#1462](https://github.com/nguyenvanhoang0/Lilikan/pull/1462) (P-G36). TL sửa 31/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1030.md).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-G36](P-G36-canh-giu-cho-theo-hai-dau.md) đã gộp #1462); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 3.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G63`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-G36-canh-giu-cho-theo-hai-dau.md` | dòng 24–80 | 24–80 | 1.062 |
| 2 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 1–202 | 1–202 | 636 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan.rs` | dòng 1–200 | 1–200 | 817 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/anchor/scan/edit.rs` | dòng 1–200 | 1–200 | 915 |

## Mục tiêu

Sửa «nắng» thành «mưa» rồi xóa luôn từ cuối cảnh 1 sang đầu cảnh 2, app lưu một lượt; bấm Ctrl+Z một lần để lấy lại phần vừa xóa. Hai cảnh về đúng chữ của mình. Nay 36 trên 80 lượt thử, cảnh 2 nằm đè lên chữ của cảnh 1 mà không có việc nào báo.

## Bất biến

1. **Không im lặng:** cảnh không chắc chỗ thì «Cần gắn lại»; không bao giờ nhận chữ của cảnh khác mà không báo.
2. Mọi ca đang đúng của P-G36 giữ nguyên kết quả. Ca 1b là ngoại lệ duy nhất của Bất biến 3 ở phiếu đó.
3. Lượt lưu Chương có 500 cảnh không chậm hơn P-G36.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; sửa một từ ở cảnh trước thay vì cảnh sau | đoạn trở lại cùng ID và còn ít nhất nửa số chữ của lần gắn trước thì cảnh theo về đoạn đó |
| 1b | Như ca 1 mà đoạn trở lại chỉ còn dưới nửa số chữ cũ | «Cần gắn lại», nêu Chương và chữ cũ |
| 1c | Chương có hai đoạn giống hệt nhau, một đoạn bị xóa qua ranh giới rồi hoàn tác | về đúng đoạn theo ID; không chắc thì «Cần gắn lại» |
| 2 | Cảnh hết bằng dấu cách; Enter ngay trước dấu cách đó rồi viết câu mới | cảnh dừng ở chỗ xuống đoạn, câu mới không thuộc cảnh; cả khi câu mới mở đầu bằng «— » |
| 3 | Chia đoạn có ranh giới, nối đoạn đầu của cảnh sau vào nửa dưới, hoàn tác hết trong một lượt lưu | đầu cảnh sau ở đầu đoạn của nó, không ở cuối đoạn trên |
| 4 | Xóa qua ranh giới mà hai từ có chung chữ cái đầu («đêm», «đến») | ranh giới không cắt giữa một từ |
| 5 | 500 chuỗi ngẫu nhiên sửa, xóa, nối, chia, hoàn tác từng bước, gộp 1 đến 3 thao tác mỗi lượt lưu; chữ của mỗi cảnh mang một dấu riêng | sau mỗi lượt lưu, cảnh không chứa chữ mang dấu của cảnh khác, hoặc có việc «Cần gắn lại»; hoàn tác hết thì mọi cảnh về đúng vùng đầu |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/anchor.rs`, `crates/lilikan-core/src/foundation/n3_editor/anchor/` và bộ thử; `crates/lilikan-core/src/modules/m04_tl/parts/` chỉ khi ca 1b cần mở việc. Không lệnh, không migration, không giao diện.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Ca 1 thử ngưỡng `keeps_half` sẵn có trước; không đạt ca 5 thì chọn «Cần gắn lại», không thêm luật đoán.
- Ca 2 do TL chọn: chỗ xuống đoạn là chỗ hết cảnh.
- Ca 5 dùng hạt giống cố định, in hạt giống khi đỏ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** cắt dán giữa hai Chương.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 3, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-G36 đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Sửa hộp Gắn lại.

## Bàn giao

Điền trước khi mở PR.
