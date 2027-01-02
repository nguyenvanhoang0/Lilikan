# P-K33 · Bản dịch cần rà hay không: danh sách và khung đọc trả lời như nhau

- **Tạo lúc** 2027-01-01 22:55 (UTC+07:00)
- **Ảnh hưởng đến** Đối chiếu bản dịch.
- **Bản sửa của** Không có. [kiểm định mã nguồn 1/1 21:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/2148.md), mục 1. TL sửa 2/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2330.md).

- **Làn** D · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-F59](P-F59-noi-ra-ban-dich.md)

## Mục lục đọc

**3 mục · khoảng 1.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K33`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m10_tr/story_status.rs` | dòng 1–111 | 1–111 | 500 |
| 2 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 1–80 | 1–80 | 333 |
| 3 | `crates/lilikan-core/src/modules/m10_tr/comparison.rs` | dòng 183–227 | 183–227 | 150 |

## Mục tiêu

Bản dịch Chương 12 rà theo v1. Tác giả tạo v2 và viết tiếp ở đó. Danh sách của Truyện ghi «Cần rà», mở bản dịch ra đầu khung cũng ghi «Cần rà · nguồn đã có v2». Nay khung ghi «Đã rà với VI v1».

## Luật (TL chốt)

Bản dịch gắn phiên bản **cũ hơn** bản chính thì so với bản chính; không thì so với chính phiên bản đã gắn. Chữ khác mốc đã rà thì cần rà, giống thì không, dù đã đổi phiên bản.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | hai lệnh cùng trả «cần rà» |
| 2 | Tạo v2 từ v1, chưa sửa gì | hai lệnh cùng trả «đã rà» |
| 3 | v2 có chữ khác nhưng bản chính vẫn là v1 | «đã rà»; gợi ý «Nguồn đã có v2» như nay |
| 3b | Bản chính là v1, đang viết ở v2, bản dịch gắn và đã rà theo v2 | «đã rà»; sửa tiếp ở v2 thì «cần rà» |
| 4 | Gõ rồi xóa ở bản gốc, chữ về như cũ | «đã rà» |
| 5 | Ở ca 1, đổi nguồn sang v2 (`tr_source_set`) rồi xác nhận (`tr_review_record`) | cả hai trả «đã rà». `record_review` vẫn từ chối mốc của phiên bản khác |
| 5b | Bản dịch còn trống, bản gốc sửa tiếp | cả hai trả «chưa rà»; nay khung ghi «Cần rà» |
| 6 | Bản nguồn mất, chưa có nguồn, chưa rà lần nào | như nay, hai lệnh như nhau |
| 7 | Mọi tình huống trên | một ca thử so hai lệnh với nhau |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m10_tr/` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/lib/bridge/` (cầu mẫu, nếu lệch); tệp sinh. Không migration.

## Hợp đồng

- Trả kèm phiên bản đang đem ra so, để «Xem chỗ đã đổi» của [P-F59](P-F59-noi-ra-ban-dich.md) so đúng bản đó.
- Một hàm chung tính trạng thái, hai lệnh cùng gọi. `a_newer_source_version_does_not_ask_for_a_review` đổi kỳ vọng theo ca 1 và 3.

## Miền hỗ trợ

- Trong miền: MHT-05.
- **Ngoài miền:** chữ trên màn ([P-F59](P-F59-noi-ra-ban-dich.md), [P-F60](P-F60-dich-ca-truyen.md)).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Rà theo từng đoạn.

## Bàn giao

Đã đọc 3/3, thêm `types.rs`, `review.rs`, `versions.rs` của `m10_tr`, bảng `doc_heads` và `ver_set_main` của N4 (bản chính lấy ở đâu), Hợp đồng của P-B50.

- **Đã làm:** `m10_tr/status.rs` giữ cả phép nối SQL lẫn hàm tính trạng thái; `tr_source_list`, `tr_translation_list`, `tr_story_status` cùng dùng. Bản gốc có bản chính mới hơn phiên bản đã gắn thì so với bản chính, không thì so với phiên bản đã gắn.
- **Hợp đồng đổi:** `ActiveSource` thêm `compared_version` (trống khi nguồn mất hoặc là nguồn ngoài); `SourceStatus` thêm `unreviewed`, chỉ dùng khi bản dịch trống mà nguồn đã đổi. Không migration, không lệnh mới.
- **Điểm nối cho P-F59:** «Xem chỗ đã đổi» so mốc đang đúng (`review.source_revision_id`, chưa rà thì `reference`) với đầu của `compared_version`, lấy ở `ver_list`. `status = unreviewed` thì hiện «Chưa rà» dù có `review`: bản từng rà rồi bị xóa hết chữ vẫn còn lượt rà cũ.
- **Bộ thử:** `tests/status.rs`, mọi ca đọc qua một hàm so danh sách với khung (ca 7). Đỏ trên mã cũ: ca 1, 3, 5b. Ca 2, 3b, 4, 5, 6 là hồi quy: trạng thái của chúng đã đúng từ trước.
- **Kỳ vọng cũ phải đổi:** ca P-M74 nêu ở Hợp đồng, và `binds_the_selected_revision_only_to_the_requested_translation_version` của P-M25, vì ca đó có VI v2 đã viết (ca 1). Ba ca P-M25, P-M38 dùng bản dịch trống để thử «cần rà»: nay cho bản dịch có chữ, kỳ vọng giữ nguyên.
- **Ngoài phạm vi:** `app/src/lib/features/translation/sample.ts` thêm `compared_version` để khớp kiểu; màn mẫu không đổi cách hiện. `src-tauri/src/tests/translation.rs`: ca P-B45 dùng bản dịch trống, nay cho có chữ, kỳ vọng giữ nguyên, kiểm thêm `compared_version` qua lệnh thật.
- **Số đo** (bản debug, 1.001 Chương, 20.001 bản dịch): `tr_story_status` từ 0,63–0,80 giây lên 0,91–1,09 giây, vẫn một câu SQL.
- **Kiểm:** bộ kiểm đầy đủ chạy trước khi lấy `main`. Ba ca `p_c13_*` về chỉ mục chỉ đọc đỏ vì máy chạy bằng `root`, chạy bằng người dùng thường thì đạt. Sau khi lấy `main` chạy lại clippy, các bộ kiểm tĩnh, ca `m10_tr`, `chapter_split` và ca bản dịch của adapter.
- **Câu hỏi cho TL:**
  1. Đặc tả 09, M10 viết đổi bản chính «có thể gợi ý xem lại nguồn». Theo luật của phiếu thì đổi bản chính sang v2 khác chữ làm bản dịch thành «Cần rà», không chỉ gợi ý. Có cần sửa câu đó không?
  2. Bản chính là v2 mà tác giả quay về viết ở v1: trạng thái so với v2, còn dấu `source_has_newer_version` vẫn theo bản đang viết nên tắt. Giữ như nay theo ca 3.
- **Bước kế:** P-F59.
