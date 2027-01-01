# P-K32 · Đã bỏ qua một mâu thuẫn thì mâu thuẫn khác của cùng dữ kiện vẫn được báo

- **Tạo lúc** 2027-01-01 22:55 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý: dữ kiện, quan hệ, bậc, kỹ năng.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 21:31](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/2131-can-xu-ly.md), MD-383; tách từ [P-G77](P-G77-cat-chuong-giu-moc-bac-ky-nang-quan-he.md) ca 9d theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md), mục 1.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N1) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F77](P-F77-don-sau-dot-1500.md), [P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md); **Mở khóa** —

## Mục lục đọc

**1 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K32`; không mở cả tệp. Đọc đủ 1/1 mục trước khi sửa, ghi "Đã đọc 1/1" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 280–420 | 280–420 | 568 |

## Mục tiêu

Cố ý để Hạnh vừa chèo đò vừa buôn ghe ở Chương 2 nên bỏ qua. Tháng sau dời Chương 7, hai việc khác lại chồng nhau ở Chương 9, 10: Cần xử lý báo lại. Nay việc vẫn nằm ở «Đã bỏ qua».

## Bất biến

1. Không có gì mới so với lúc bỏ qua thì không bao giờ mở lại.
2. Bật, tắt công cụ không tự mở lại việc nào.
3. Ghi cùng giao dịch với lượt gây ra nó.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | mở lại |
| 2 | Bỏ qua, rồi dời thêm một chỗ mà vẫn đúng những bản ghi đó chồng nhau, khác số Chương | — | im |
| 3 | Mất Chương mở đầu, bỏ qua; cất thêm Chương kết thúc | — | mở lại |
| 4 | Lấy lại Chương mở đầu, Chương kết thúc còn cất | — | mở lại: mốc mất nay là mốc khác |
| 5 | Bớt một bản ghi trong nhóm mâu thuẫn | — | im |
| 6 | Timeline tắt rồi bật lại, có mốc là cảnh | — | tắt thì chỉ so phần Chương; lần bật lại đầu tiên ghi thêm cảnh vào căn cứ mà không mở lại |
| 7 | Việc bỏ qua từ trước phiếu này | — | coi căn cứ hôm nay là lúc bỏ qua |
| 8 | Quan hệ «đang giữ», bậc, kỹ năng | — | cùng luật |
| 9 | Nhập gói, phục hồi, nhập lại | giữa lượt ghi | giữ đúng trạng thái; phép so phần kèm của [P-G37](P-G37-can-xu-ly-khong-mo-lai-viec-da-xong.md) không báo khác chỉ vì gói cũ thiếu căn cứ |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/review.rs`, `crates/lilikan-core/src/modules/m07_facts/`, `m03_rel/` (chỗ mở việc), `n1_vault/import/` (ca 9) và bộ thử. Không migration, không lệnh, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Căn cứ nằm trong `payload`: mã các bản ghi đang mâu thuẫn cùng, và danh sách mốc đang mất mà P-F77 đã ghi. Lúc tác giả bỏ qua hay đánh dấu xong thì chép căn cứ hiện tại. So theo tập: có phần tử mới thì mở lại.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** việc của mệnh đề ([P-E51](P-E51-nen-tren-man-menh-de.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 đỏ trước khi sửa.
- [ ] Bộ thử của P-M69, P-M70, P-G13 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách gom việc.

## Bàn giao

Điền trước khi mở PR.
