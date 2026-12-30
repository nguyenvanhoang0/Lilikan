# P-F62 · Bộ công cụ nói thật: phần nào chưa có, gói thêm những gì, bật riêng cho Quyển thì dùng được

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Bộ công cụ, trang Truyện, trang Quyển.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 10:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1016-bo-cong-cu.md), MD-133 đến MD-136; TL gom một phiếu để chỉ chạy CI một lần. TL đã đọc danh mục: `tien`, `mys`, `fanf`, `pov` có `tl.world` mà thiếu `tl.cal`. TL sửa 30/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md). TL sửa 30/12 theo [đối chiếu giao diện 11:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1111-timeline.md). Chủ dự án chốt 30/12 14:09 theo đề xuất.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E04](P-E04-noi-bo-cong-cu.md) đã gộp #1246); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F62`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 86–116 | 86–116 | 484 |
| 2 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 246–278 | 246–278 | 474 |
| 3 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 25–45 | 25–45 | 130 |

## Mục tiêu

Viết tiên hiệp, chọn gói «Tiên hiệp»: danh sách ghi gói này thêm gì, phần nào chưa có trong bản này; áp xong thì tạo được lịch tu chân. Nay ba công cụ sáng lên «Nâng cao» mà không có gì mới, và hàng Lịch bật nhưng không có chỗ tạo lịch.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | 13 tính năng chưa có màn, lệnh nào mà bật vẫn báo «Đã áp» (`wiki.cite`, `wiki.canon`, `wiki.relx`, `wiki.place`, `tl.multi`, `tl.series`, `search.scene`, `tl.calx`, `tl.warp`, `moc.know`, `tl.clue`, `search.state`, `jour.sched`) | danh mục có dấu «chưa có»; công cụ mà **mọi** phần Nâng cao đều chưa có thì nút Nâng cao mờ, kèm «Nâng cao chưa có trong bản này». Mức **hiện ở màn** chỉ tính tính năng đã có: áp gói «Tiên hiệp» xong thì Quan hệ, Dữ kiện theo mốc ghi «Cơ bản», kèm «Đã chọn trước: …, sẽ chạy khi có» |
| 2 | Xem trước gói, đổi mức chỉ ghi «Cơ bản → Nâng cao» | nêu tên phần thêm, phần bớt; một dòng riêng «Chưa có trong bản này: …» |
| 3 | Danh sách gói chỉ có 13 cái tên | mỗi gói một dòng phụ «Thêm …», lấy từ danh mục |
| 4 | Gói `tien`, `mys`, `fanf`, `pov` bật thời gian thế giới mà tạo lịch trả `module.off`; `mys` bật Quan hệ mà thêm quan hệ trả `module.off` | thêm `tl.cal` vào bốn gói, `wiki.rel` vào `mys`; áp từng gói trên Viết tự do rồi tạo được lịch, quan hệ |
| 5 | Truyện tắt Timeline, Quyển 3 bật riêng: báo đã bật mà không có đường mở | trang Truyện hiện Timeline khi Truyện **hoặc** một Quyển đang bật; trang Quyển có liên kết theo mức của Quyển; mở bằng địa chỉ cũng được. Trong màn, Quyển đang tắt chỉ xem; phần Arc mờ kèm «Bật Timeline cho cả Truyện để dùng Arc», vì mọi lệnh Arc xét ở Truyện. Có ca ghi cảnh ở Quyển 3 (được), ở Quyển 1 và thêm Arc (mờ) |
| 6 | Truyện đã bật sẵn tính năng nay mang dấu «chưa có» | giữ nguyên giá trị đã lưu; phiếu sau bỏ dấu thì tính năng chạy ngay |
| 7 | Timeline tắt: Thư viện › Timeline vẫn mở được, chỉ có câu «Tính năng này đang tắt ở đây.» | «Timeline đang tắt ở Truyện này.» kèm nút mở Bộ công cụ đúng dòng Timeline; ⋯ của Timeline có «Bộ công cụ của Truyện…» (HD-171) |
| 8 | Truyện mới đang theo «Kết hợp» thì chưa chọn được gói thể loại, phải tạo xong mới vào Bộ công cụ | hộp Truyện mới cho chọn gói **ngay** ở cả ba cách viết; chọn xong hiện dòng «Thêm …» như hàng 3 |
| 9 | Ở phạm vi Quyển bật, tắt được Quan hệ, Lịch, Mệnh đề, Dữ kiện theo mốc, mà bốn công cụ này chỉ chạy theo cả Truyện | bốn dòng đó khóa ở phạm vi Quyển, ghi «Theo cả Truyện» kèm lối mở Bộ công cụ của Truyện. Giá trị Quyển đã lưu trước đây: giữ trong kho, không dùng; lõi từ chối ghi mới bằng `input.invalid` |

## Phạm vi sửa

`docs/phat-trien/sqlite/danh_muc_ma.toml` (dấu «chưa có» ở 13 tính năng, năm gói ở ca 4; phiếu cho phép) và `kiem_tra.py`, `tools/gen_ts.py` nếu cần đọc dấu mới; `crates/lilikan-core/src/foundation/n6_framework/configuration/` (đọc dấu; từ chối bốn công cụ ở phạm vi Quyển; ca thử); `app/src/app/App.svelte` (chỗ hiện liên kết theo tính năng); `app/src/lib/features/toolset/`, hộp Truyện mới ở `app/src/lib/features/library/`, `app/src/lib/features/timeline/`, liên kết Timeline ở trang Truyện, trang Quyển; `docs/phat-trien/hop-dong/` phần `mau-cong-cu/`; cầu mẫu, tệp sinh, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- **Ca kiểm danh mục mới:** một bảng «tính năng cần tính năng», kiểm ở **mọi** mức của cách viết và gói: `tl.world`, `tl.calx`, `tl.warp` cần `tl.cal`; `wiki.relx`, `wiki.place` cần `wiki.rel`; `lang.term` cần `lang.pair`; `jour.sched` cần `lib.pub`.
- **Làm sớm:** lượt áp chỉ lưu tên gói, nên đổi nội dung gói sau khi có người dùng thì Truyện của họ đổi theo.
- Phiếu nào làm xong tính năng thì bỏ dấu ở danh mục: thêm câu này vào chú thích đầu bảng tính năng.
- Hàng 8, 9: chủ dự án chốt 30/12 14:09; hàng 8 thay chốt 26/12.
- [P-F18](P-F18-trang-truyen-co-tab.md), [P-E91](P-E91-sap-lai-trang-quyen.md) cũng sửa trang Truyện, trang Quyển: bên gộp sau lấy `main`.
- Danh sách theo công cụ, không bật từng tính năng, giữ như A1.2 #109.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** gợi ý công cụ đúng lúc, mức kiểm tra, «Bộ của tôi» (N6 bước 2, đợt 6).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 4, 5 đỏ trước khi sửa, chạy qua lệnh thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** xem hình trên Windows.

## Không làm

Làm chính các tính năng còn thiếu.

## Bàn giao

Điền trước khi mở PR.
