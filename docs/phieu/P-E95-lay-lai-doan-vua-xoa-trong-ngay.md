# P-E95 · Lấy lại đoạn lỡ xóa trong hôm nay: các mốc mỗi 10 phút

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** cột Phiên bản, dọn lịch sử.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md), MD-13. Luật giữ phải đổi **trước** khi có phiếu nối `prune_history`. TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N4), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E25](P-E25-noi-cot-phien-ban.md) đã gộp #1262); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E95`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/retention.rs` | dòng 20–344 | 20–344 | 971 |
| 2 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 16–27 | 16–27 | 215 |
| 3 | `docs/phieu/P-E25-noi-cot-phien-ban.md` | dòng 75–95 | 75–95 | 468 |

## Mục tiêu

20:00 viết xong cảnh chia tay, 20:30 bôi nhầm cả cảnh rồi xóa, tới 21:00 mới thấy thiếu. Mở cột Phiên bản › «Các mốc» › «24 giờ qua»: có mốc 20:20, mở ra còn đủ cảnh, chép lại hoặc khôi phục. Nay hoàn tác chỉ tới khoảng 100 nhịp gõ, và khi dọn lịch sử thì chỉ giữ 12 lần tự lưu sau cùng, tức khoảng hai phút.

## Bất biến

1. Trong 24 giờ gần nhất, mỗi 10 phút có viết thì giữ **bản sau cùng** của 10 phút đó; cộng 12 lần tự lưu mới nhất như nay.
2. Mốc cuối phiên, mốc có tham chiếu nghiệp vụ, phiên bản: luật giữ không đổi.
3. Ngân sách dung lượng vẫn là trần; vượt trần thì bỏ mốc 10 phút cũ nhất trước mốc phiên.
4. Khôi phục từ mốc trong ngày đi đúng đường khôi phục của [P-E25](P-E25-noi-cot-phien-ban.md): bản ngay trước lúc khôi phục còn nguyên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | có mốc trước lúc xóa |
| 2 | 60 lần tự lưu có cảnh, 30 lần sau khi xóa, rồi dọn | còn ít nhất một bản có cảnh |
| 3 | Viết liên tục 8 giờ | tối đa 6 mốc mỗi giờ, cộng 12 bản mới nhất |
| 4 | Mốc quá 24 giờ | dọn theo luật ngày, tuần như nay |
| 5 | Đồng hồ máy lùi | không mất bản mới nhất, không giữ dồn |
| 6 | Hai phiên bản của một Doc cùng viết trong ngày | mỗi phiên bản tính riêng |
| 7 | Mở mốc vừa bị dọn | `notfound.object`, đọc lại danh sách |
| 8 | Xóa nhầm lúc 23:50, mở lúc 0:20 | mốc 23:40 còn trong «24 giờ qua», ghi «hôm qua» |
| 9 | Viết 8 giờ, chưa dọn lần nào | tối đa 48 dòng, không phải hàng trăm |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/retention.rs` và phần đọc mốc của `ver_list`, bộ thử; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép); 17 §5.3; `app/src/lib/features/versions/`, `app/src/lib/bridge/`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- Tham số `[lich_su] moc_trong_ngay_moi = 10` phút, `thu`, nguồn «TL 29/12, P-E95».
- **«24 giờ qua»** là một nhóm đóng sẵn trong «Các mốc», tách khỏi mốc cuối phiên, ghi giờ và số tiếng chênh với bản đang viết; mốc của hôm trước ghi thêm «hôm qua».
- **Danh sách tự gom:** app chưa chạy lượt dọn nào nên kho còn mọi lần tự lưu. Lượt đọc gom mỗi 10 phút một mốc bằng đúng luật của lượt dọn; 12 lần tự lưu cuối được giữ nhưng không kê ra.
- Phiếu này **không** nối lượt dọn vào app; ai nối sau thì theo luật mới.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Doc 20.000 tiếng; 200 mốc.
- **Ngoài miền:** hoàn tác qua lần mở app; chép riêng một đoạn sang bản đang viết bằng một nút.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Bộ thử dọn lịch sử sẵn có đạt; ca đếm đúng 12 bản đổi theo Bất biến 1, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi số bước hoàn tác của trình soạn.

## Bàn giao

Điền trước khi mở PR.
