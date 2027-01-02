# P-G76 · Nhập gói: kiểm chéo cả mệnh đề và bản dịch trước khi ghi; màn nhập kể mục bị kéo theo

- **Tạo lúc** 2027-01-01 03:00 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói; [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md) không ảnh hưởng.
- **Bản sửa của** Không có. Ba câu của lượt duyệt [#1650](https://github.com/nguyenvanhoang0/Lilikan/pull/1650) ([P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md)): phần M6, M10 chưa nối, và màn chưa đọc `pulled_items`. TL sửa 1/1 theo [kiểm định mã nguồn 1/1 5:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0548.md), mục 3. TL sửa 1/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1230.md). TL sửa 1/1 theo mô phỏng [#1873](https://github.com/nguyenvanhoang0/Lilikan/pull/1873). TL sửa 1/1 theo mô phỏng [#1882](https://github.com/nguyenvanhoang0/Lilikan/pull/1882).

- **Làn** A · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, M6), Hợp đồng, UI/UX · **Mô phỏng** #1882 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md) ([P-A89](P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md) đã gộp #1650) ([P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md) đã gộp #1903); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G76`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/package/mod.rs` | dòng 1–120 | 1–120 | 391 |
| 2 | `app/src/lib/features/transfer/import-source.ts` | dòng 95–193 | 95–193 | 362 |
| 3 | `docs/phieu/P-A89-kiem-cheo-quyet-dinh-truoc-khi-nhap.md` | dòng 24–75 | 24–75 | 742 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply/choices.rs` | dòng 40–135 | 40–135 | 317 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 575–655 | 575–655 | 279 |
| 6 | `crates/lilikan-core/src/modules/m02_wiki/package/incoming.rs` | dòng 170–186 | 170–186 | 65 |
| 7 | `crates/lilikan-core/src/modules/m10_tr/codec.rs` | dòng 60–195 | 60–195 | 415 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 1–200 | 1–200 | 973 |

## Mục tiêu

Nhập gói, chọn Lấy «Ai đốt ghe», Giữ «Chìa khóa», mà máy này thiếu một đáp án «Ai đốt ghe» cần: app nói ngay chỗ thiếu, kho chưa đổi gì. Nay lượt nhập bị từ chối ở giữa, chữ của gói đã vào kho.

## Bất biến

1. Từ chối thì từ chối trước lô đầu, kho không đổi một hàng.
2. Gói nào nhập được trước phiếu này thì vẫn nhập được với cùng lựa chọn.
3. Trạng thái gộp hồ sơ theo máy.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | `conflict.state`, `fields` nêu loại và ID của mục thiếu; kho không đổi |
| 2 | Bản dịch và Thuật ngữ (M10): Lấy mục cần một mục **không có** trong kho và cũng không được nhận | — | Thuật ngữ như ca 1; bản dịch thì theo ca 10 của [P-G90](P-G90-ban-dich-di-theo-khi-doi-va-nhap.md). Bản gốc có trong kho, đang Giữ thì **nhận được** |
| 3 | Một lần giữ bậc (`rel_rank_holdings`) ở máy thuộc Hạnh, trong gói thuộc Lan: Lấy Lan, Giữ Hạnh | — | như ca 1; ca thử cũ khóa câu lỗi ở lô mô-đun thì đổi kỳ vọng, kể tên |
| 4 | Mệnh đề **mới** của gói trỏ hồ sơ đã gộp ở máy | — | trỏ sang hồ sơ được giữ; trùng người liên quan thì bỏ trùng |
| 5 | Lấy mệnh đề đang có mà gói trỏ hồ sơ đã gộp | — | từ chối như nay, `fields` nêu thêm loại của đích; xem trước đã mờ «Lấy» kèm lý do |
| 6 | Sao chép một mệnh đề kéo theo mệnh đề khác | — | màn kể mục bị kéo, chọn sẵn «Giữ bản máy», đổi được; nhập xong. Nay màn không kể và lượt nhập báo lỗi |
| 7 | Nhập lại đúng gói; chạy tiếp sau khi ngắt | giữa hai lô | không hỏi thêm mục nào; kiểm lại như lượt đầu |
| 7b | Luật «bản ghi con có được nạp không» đang viết hai lần: lúc kiểm trước (`choices.rs`, `loads_children`) và lúc ghi (`children.rs`) | — | gom về một hàm; chưa gom được thì một ca so hai bên ở mọi kiểu lựa chọn của mục cha |
| 8 | 5.000 bản ghi | — | phép kiểm thêm dưới 0,5 giây; ghi số đo |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `n1_vault/package/codecs.rs`, `crates/lilikan-core/src/modules/m06_prop/package/`, `m10_tr/codec.rs`, `m10_tr/codec/`, `m02_wiki/package/` (trả đích của hồ sơ đã gộp, ca 4), `m03_rel/package/` và bộ thử; `src-tauri/src/import_export.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả, phiếu cho phép); `app/src/lib/features/transfer/`, `app/src/lib/bridge/`, `app/tests/import-package.spec.js`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Dùng các điểm nối P-A89 đã mở (`missing_choice`, `refused_target`), không viết phép kiểm thứ hai.
- **Ca 4 cần một điểm nối mới** ở `RestoreCodec`: Wiki trả «hồ sơ đã gộp này nay là hồ sơ nào», lần hết chuỗi gộp. `refused_target` chỉ nói có bị từ chối hay không, và `asks_target_owners` chỉ chạy khi thay bản ở máy, không chạy cho mục mới. N1 đổi đích trước khi giao cho M6, kể cả khi Sao chép; M6 không đọc bảng của Wiki. Hai người liên quan cùng thành một hồ sơ thì bỏ trùng **sau** bước đổi đích và trước `validate` lần hai; gói gốc có dòng trùng vẫn bị từ chối như nay.
- **Ca 5:** lượt xem trước (`import/items.rs`) gọi `asks_target_owners` và `refused_target` như `apply/choices.rs` để mờ «Lấy» kèm lý do (một khóa lý do mới ở `TAKE_REASONS`, người làm đặt tên); `apply/choices.rs` gắn `fields` dạng loại và mã như `missing_choice`.
- `pulled_items` là danh sách riêng, `items` giữ nghĩa cũ.
- Mục kéo theo hiện ở nhóm riêng dưới mục đã chọn: chưa có trong bản thiết kế, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06, MHT-07.
- **Ngoài miền:** gộp hồ sơ ngay trong lúc nhập.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 4, 6 đỏ trước khi sửa.
- [ ] Bộ thử của P-A89, P-E28 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi luật Lấy, Giữ, Sao chép.

## Bàn giao

Điền trước khi mở PR.
