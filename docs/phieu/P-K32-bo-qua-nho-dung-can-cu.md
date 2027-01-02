# P-K32 · Đã bỏ qua một mâu thuẫn thì mâu thuẫn khác của cùng dữ kiện vẫn được báo

- **Tạo lúc** 2027-01-01 22:55 (UTC+07:00)
- **Ảnh hưởng đến** Cần xử lý: dữ kiện, quan hệ.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 21:31](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/2131-can-xu-ly.md), MD-383; tách từ [P-G77](P-G77-cat-chuong-giu-moc-bac-ky-nang-quan-he.md) ca 9d theo [báo cáo định kỳ 22:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2230.md), mục 1. TL sửa 1/1 theo mô phỏng [#1910](https://github.com/nguyenvanhoang0/Lilikan/pull/1910). TL sửa 1/1 theo mô phỏng [#1920](https://github.com/nguyenvanhoang0/Lilikan/pull/1920). TL sửa 2/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/2030.md), mục 4.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N1) · **Mô phỏng** #1920 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F77](P-F77-don-sau-dot-1500.md) ([P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md) đã gộp #1786); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K32`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 276–336 | 276–336 | 292 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/review_commands.rs` | dòng 412–461 | 412–461 | 214 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 1–325 | 1–325 | 1.199 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/history.rs` | dòng 44–147 | 44–147 | 382 |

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
| 4 | Chỉ mất Chương mở đầu, bỏ qua; rồi cùng một lượt lấy lại Chương mở đầu và cất Chương kết thúc | — | mở lại: mốc mất nay là mốc khác, dù vẫn là một mốc |
| 5 | Bớt một bản ghi trong nhóm mâu thuẫn; rồi Hoàn tác việc bớt | — | im cả hai lần: căn cứ đã bỏ qua không co lại |
| 6 | Timeline tắt rồi bật lại, có mốc là cảnh | — | tắt thì chỉ so phần Chương; lần bật lại đầu tiên ghi thêm cảnh vào căn cứ mà không mở lại |
| 7 | Việc bỏ qua từ trước phiếu này | — | coi căn cứ hôm nay là lúc bỏ qua |
| 8 | Quan hệ ([P-G13](P-G13-chuyen-nguoi-giu-va-bao-khi-doi-chuong.md)) | — | cùng luật. Việc của bậc, kỹ năng do [P-G77](P-G77-cat-chuong-giu-moc-bac-ky-nang-quan-he.md) mở, phiếu đó dùng lại hàm này |
| 9 | Kho có việc đã bỏ qua từ trước, rồi nhập gói hay phục hồi và tính lại | giữa lượt ghi | giữ đúng trạng thái. Việc của M7, M3 không đi trong gói nên không có căn cứ nào từ gói vào |
| 10 | Bỏ qua khi mâu thuẫn với một bản ghi; tác giả sửa chính dữ kiện đó làm nó mâu thuẫn thêm bản ghi thứ hai | — | im: tác giả vừa tự sửa nên biết, và bản ghi thứ hai được **ghi thêm vào căn cứ**. Nay `review.rs` mở lại việc `dismissed` cả khi bên gọi không cho mở |
| 10b | Sau ca 10, dời một Chương không liên quan; dời Chương làm chồng thêm bản ghi thứ ba | — | vẫn im; mở lại |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/review.rs`, `crates/lilikan-core/src/modules/m07_facts/`, `m03_rel/` (chỗ mở việc quan hệ) và bộ thử. Không migration, không lệnh, không màn.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Căn cứ nằm trong `payload`: mã các bản ghi đang mâu thuẫn cùng, và danh sách mốc đang mất mà P-F77 đã ghi. Mọi lượt xét (dời mốc, sửa, tính lại) ghi sẵn căn cứ vào `payload` khi việc đang mở, và ở ca 6, ca 10 khi việc đã bỏ qua, nên lúc bỏ qua không phải chép gì và `review_commands.rs` giữ nguyên; việc mở từ trước mà chưa có căn cứ thì theo ca 7. Với quan hệ, căn cứ gồm cả cặp khoảng gây hở, giữ `was_gap` của P-G13. So theo tập: có phần tử mới thì mở lại. Danh sách xếp tăng dần để không ghi thừa.
- **Ca 6 khác ca 3:** lúc Timeline tắt, `payload` có dấu «chưa xét cảnh»; lượt bật lại đầu tiên thêm cảnh rồi gỡ dấu. Không có dấu mà có cảnh mới mất thì mở lại. Chỉ gắn dấu khi biết chắc Timeline tắt và việc đang mở; `refresh` chạy không kèm Timeline thì giữ nguyên dấu cũ.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** việc của mệnh đề ([P-E51](P-E51-nen-tren-man-menh-de.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4, 10 đỏ trước khi sửa.
- [ ] Bộ thử của P-M69, P-M70, P-G13 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách gom việc.

## Bàn giao

Điền trước khi mở PR.
