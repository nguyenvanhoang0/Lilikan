# P-G70 · Lịch sử tự lưu được dọn thật: kho không phình mãi, không khựng lúc viết

- **Tạo lúc** 2026-12-31 16:50 (UTC+07:00)
- **Ảnh hưởng đến** kho Truyện, cột Phiên bản, chỉ mục.
- **Bản sửa của** Không có. [kiểm định mã nguồn 31/12 15:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1548.md), mục 2. Hai hàm dọn đã viết ở [P-A08](P-A08-don-lich-su-va-so-sanh.md) nhưng app chưa gọi ở đâu. TL sửa 31/12 theo [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1630.md).

- **Làn** A · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N4, N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E95](P-E95-lay-lai-doan-vua-xoa-trong-ngay.md) đã gộp #1636); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G70`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/retention.rs` | dòng 1–200 | 1–200 | 692 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 235–325 | 235–325 | 270 |

## Mục tiêu

Viết ba tháng, mỗi Chương lưu 300 lần: kho giữ đủ phiên bản, mốc cuối phiên, các mốc trong ngày, và không to thêm vì hàng trăm bản tự lưu cũ. Nay không bản nào từng bị dọn: Truyện 1.000 Chương ước khoảng 5 GB, và các giới hạn ở `tham_so_mac_dinh.toml` chưa có tác dụng.

## Bất biến

1. Chỉ bỏ thứ luật giữ của P-E95 cho bỏ. Phiên bản, mốc có tham chiếu, bản đang viết, bản chưa sao lưu xong không bao giờ bị bỏ.
2. Dọn không làm lượt lưu chữ nào chậm hay lỗi: đang gõ, đang lưu, đang sao lưu, xuất, nhập, phục hồi thì nhường.
3. Ngắt lúc nào (tắt app, mất điện) thì kho vẫn đúng; lần sau dọn tiếp.
4. Không chắc luật áp đúng (đồng hồ lùi, tham số lạ) thì không dọn.

## Bảng ca

| # | Tình huống | Ngắt ở đâu | Được |
|---|---|---|---|
| 1 | Kho có 300 bản tự lưu một Chương, app rảnh hai phút | — | lượt dọn chạy ở nền, giữ đúng tập của luật |
| 2 | Kho đã phình: 300.000 mốc, lần dọn đầu | — | chia lượt ngắn, mỗi lượt giữ hàng ghi dưới 50 ms ở bản phát hành; nghỉ giữa các lượt; vài buổi mới xong cũng được |
| 3 | Đang dọn thì tác giả gõ | — | dừng sau lượt đang chạy; lượt lưu không chờ quá 50 ms |
| 4 | Tắt app, giết tiến trình giữa hai lượt và giữa một lượt | trước và sau khi ghi | không mất mốc nào ngoài tập được bỏ; lần sau dọn tiếp |
| 5 | Đang sao lưu, xuất, nhập, phục hồi, dựng lại chỉ mục | — | không dọn |
| 6 | Mở một mốc cũ ở khung xem, lượt dọn bỏ đúng mốc đó | — | khung giữ nội dung đang hiện; mở lại thì `notfound.object` và đọc lại danh sách |
| 7 | Sự kiện nền quá 90 ngày; một nơi nhận chưa đọc kịp | — | bỏ theo luật đã chốt (`giu_su_kien_nen`); nơi nhận đó được đánh dấu để đối chiếu lại từ đầu, như hàm nay đã làm |
| 8 | Kho chỉ đọc; kho bản cũ mở lần đầu | — | không dọn; dọn sau khi migration xong |
| 9 | Chỗ trống sau khi dọn | — | dùng lại cho lượt ghi sau; **không** `VACUUM` cả kho. Ghi số đo cỡ tệp trước và sau |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/`, `crates/lilikan-core/src/foundation/n1_vault/` (`core_events.rs`, lịch việc nền) và bộ thử; `src-tauri/src/` (nơi chạy việc nền); `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (thời gian rảnh, cỡ một lượt; phiếu cho phép). Không migration, không lệnh mới, không giao diện.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `prune_history` nay đọc **mọi** mốc của Thư viện, tính ngân sách rồi xóa, tất cả trong giao dịch ghi: giới hạn số mốc bị xóa không bớt phần đọc. Tách hai chặng: đọc và chọn mốc ở giao dịch **đọc**; giao dịch ghi chỉ kiểm lại từng mốc của lô nhỏ (chưa có tham chiếu mới, không phải bản đang viết) rồi xóa. Kho đổi nhiều thì chọn lại. Nhả ghim và dọn phần chữ không còn ai dùng cũng chia lô. Giữ nguyên luật chọn của P-E95; một ca so tập còn lại của cách chia lượt với cách chạy một lần.
- Chạy sau việc nhẹ hơn trong cùng nhịp nền của app; không mở luồng riêng khi đã có nơi chạy.
- Mỗi lượt có bỏ gì thì ghi một dòng ở chẩn đoán: số mốc, số byte, thời gian; không ghi tên hay chữ.
- Ghi số đo thật cho Chương 3.000 tiếng lưu 300 lần: cỡ kho trước, sau.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** thu nhỏ tệp kho; cho tác giả đặt luật giữ; dọn gói sao lưu (đã có).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 4 ngắt thật ở tiến trình con.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nút dọn tay ở Cài đặt.

## Bàn giao

Điền trước khi mở PR.
