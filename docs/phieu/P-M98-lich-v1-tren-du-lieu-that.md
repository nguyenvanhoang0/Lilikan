# P-M98 · Hợp đồng đọc Lịch `lich.v1` chạy trên dữ liệu thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Quan hệ, Dữ kiện theo mốc, Timeline, Tìm kiếm.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 2, 12. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL sửa 29/12 08:15 theo [tổng hợp #539](https://github.com/nguyenvanhoang0/Lilikan/pull/539). TL soát và mở 29/12 08:45: phiếu trước đã gộp, số dòng tính lại; chưa mô phỏng.

- **Làn** D · **Bước** Đợt 4 (8B) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M89](P-M89-gio-cua-canh.md) đã gộp #1031) ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md) đã gộp); **Mở khóa** [P-T07](P-T07-thiet-ke-canvas-tim-chuyen-sau.md) (phần Lịch), [P-K01](P-K01-du-kien-theo-moc-the-gioi.md)

## Mục lục đọc

**4 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M98`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/hop-dong/doc/lich.v1.toml` | dòng 1–34 | 1–34 | 247 |
| 2 | `crates/lilikan-core/src/contracts/calendar.rs` | dòng 1–191 | 1–191 | 882 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/reader.rs` | dòng 1–120 | 1–120 | 320 |
| 4 | `docs/phieu/P-M89-gio-cua-canh.md` | dòng 90–101 | 90–101 | 459 |

## Mục tiêu

Mô-đun khác hỏi giờ của ba cảnh, nhận đầu, cuối (cuối suy ra có `end_inferred = true`) và ID dòng chính đã giải; hỏi sự kiện trong một khoảng và nhãn của một phút theo lịch Âm dương.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m05_cal/` (bên cung cấp), `contracts/calendar.rs`, `contracts/fixture.rs`, `docs/phat-trien/hop-dong/doc/lich.v1.toml` và schema khi phải chỉnh cho khớp dữ liệu thật (phiếu cho phép), bộ thử.

## Hợp đồng

- [P-M97](P-M97-bo-lich-dang-dung.md), [P-M99](P-M99-codec-goi-lich.md), [P-E39](P-E39-lenh-tauri-lich.md) cùng sửa `m05_cal/`: ai gộp sau lấy `main`.
- Khuôn [P-M59](P-M59-hop-dong-doc-moc-v1.md): bên thật và bản giả cùng đạt một bộ ca.
- `scene_times` dùng đúng luật suy cuối của [P-M89](P-M89-gio-cua-canh.md), không viết lần hai. `line_id` trống trong kho được trả là ID dòng chính.
- **Viết lại câu suy cuối ở `lich.v1.toml`** và ở Hợp đồng giao tiếp v0 §6 theo P-M89: cuối trống lấy đầu của cảnh liền sau theo thứ tự kể, chỉ khi cảnh đó đã gắn đầu, cùng dòng, không sớm hơn và cách không quá `gap_threshold_min`; không thì `null`. Hai chỗ nay thiếu ca hồi tưởng và ca quá ngưỡng.
- `SceneTime` thêm trường tùy chọn `calendar_link_hidden`, vẫn là v1: bên đọc phân biệt lịch đã bỏ với cảnh chưa từng theo lịch nào.
- Giờ sự kiện và mốc gốc chỉ có phút ([P-M90](P-M90-su-kien-va-moc-goc-cua-truyen.md)). Lịch ở Lưu trữ: `format` trả `notfound.archived`.
- **Thêm `events_get`** `{ context_id, event_ids (1–500) }`: mỗi sự kiện trả hai phút (trống được), `lifecycle`; ID lạ trả ở `missing`. [P-K01](P-K01-du-kien-theo-moc-the-gioi.md) dùng để hỏi giờ theo ID, không quét cả Truyện.
- `events_in_range` khớp khi hai khoảng chạm nhau, tính cả hai đầu, nên trả cả sự kiện bắt đầu trước khoảng hỏi; không trả sự kiện ở Lưu trữ.
- `format` cần `tl.cal`: tắt thì `contract.provider_off`, không để lọt `module.off`. Tắt cả hai công tắc: mọi phương thức `contract.provider_off`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 500 cảnh mỗi lượt, 10.000 sự kiện.
- **Ngoài miền:** nhiều dòng thời gian; sự kiện lặp.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] `scene_times`: cảnh sau là hồi tưởng, cảnh sau quá ngưỡng thì cuối `null`; cảnh theo lịch đã bỏ có `calendar_link_hidden`, cảnh chỉ gắn phút thì không.
- [ ] `events_get` với sự kiện có giờ, chỉ có thứ tự, ở Lưu trữ, ID lạ; sự kiện kéo dài chạm khoảng hỏi; chỉ bật `tl.world` mà gọi `format`.
- [ ] Ca ở Mục tiêu trên kho thật có Timeline.
- [ ] 500 cảnh: số câu SQL không tăng theo số cảnh.
- [ ] Bản giả khớp bên thật.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nối vào Tìm kiếm.

## Bàn giao

Điền trước khi mở PR.
