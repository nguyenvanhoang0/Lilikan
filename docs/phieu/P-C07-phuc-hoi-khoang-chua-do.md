# P-C07 · Khoảng chưa đo được khép đúng sau khi ứng dụng bị ngắt

- **Làn** C · **Bước** S3 · **Cỡ** S · **Trạng thái** dang_lam · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-C03](P-C03-bo-ghi-phien.md) · **Mở khóa** —

## Mục tiêu

Bất biến 5 của khoảng chưa đo (17 §6.6): kho bị ngắt mà không kịp đóng thì lần mở sau khép khoảng còn mở theo dấu vết bền cuối và đánh dấu ước lượng. P-C03 đã gộp mà chưa có phần này. Lý do: DDL journal 0002 chưa lưu mốc quan sát bền của khoảng đang mở, cũng chưa có dấu kết thúc ước lượng (duyệt vòng 5 PR #23). Ca `review_interrupted_gap_closes_at_the_last_durable_observation` đang ở trạng thái bỏ qua.

## Đọc

- [17 · Thiết kế hợp nhất](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6, khối **Khoảng chưa đo theo vòng đời kho**
- [mien-ho-tro.md](../quy-trinh/mien-ho-tro.md) MHT-02, MHT-04
- Duyệt vòng 5 của [PR #23](https://github.com/nguyenvanhoang0/Lilikan/pull/23), mục 4
- Mã `n6_framework/session_recorder` của P-C03

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/session_recorder/`; migration `docs/phat-trien/sqlite/journal/nen/0003_…` và `so_chu_so_huu.toml` sinh lại (làn TL, phiếu này được phép, ghi lý do ở PR); bộ thử N1 đếm migration journal (3 → 4).

## Hợp đồng

Không đổi API công khai. `unmeasured_gaps` đọc ra thêm cờ ước lượng.

## Dữ liệu

Đề xuất, xem dòng Cần chốt: migration `journal/nen/0003`:

```sql
ALTER TABLE act_unmeasured ADD COLUMN last_seen_utc_ms INTEGER;
ALTER TABLE act_unmeasured ADD COLUMN end_estimated INTEGER NOT NULL DEFAULT 0 CHECK (end_estimated IN (0, 1));
```

- `last_seen_utc_ms` = mốc đầu + thời gian trôi theo đồng hồ đơn điệu, cập nhật ở mỗi lần `flush` khi khoảng còn mở. Vì tính theo đồng hồ đơn điệu nên luôn lớn hơn hoặc bằng mốc đầu, kể cả khi đồng hồ lịch lùi.
- Khi mở kho, mọi khoảng còn mở từ lần mở trước được khép với `end_utc_ms = COALESCE(last_seen_utc_ms, start_utc_ms)` và `end_estimated = 1`. Nếu phạm vi vẫn tắt ghi thì mở khoảng mới (bất biến 3).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04; ngắt ở bất kỳ điểm nào giữa hai lần `flush`; đồng hồ lùi trước lúc ngắt.
- Ngoài miền: thời gian giữa lần `flush` cuối và lúc ngắt không cần ghi lại (đây là phần ước lượng).
- Khoảng dài 0 hợp lệ khi có `end_estimated = 1` và chỉ còn mốc đầu, ngoài ca tắt và bật trong cùng một mili giây. Bất biến 6 của 17 §6.6 được nới đúng cho trường hợp này.
- **Cần chốt trước `san_sang`:** thiết kế ở mục Dữ liệu (hai cột qua migration 0003, cách khép khi mở kho, nới bất biến 6).

## Tiến độ

- [ ] Migration 0003, sinh lại sổ chủ sở hữu, cập nhật số migration trong bộ thử N1
- [ ] Cập nhật `last_seen_utc_ms` khi `flush`; khép khi mở kho
- [ ] Bỏ cờ bỏ qua ở ca phục hồi, thêm ca chỉ có mốc đầu

## Nghiệm thu

- [ ] `review_interrupted_gap_closes_at_the_last_durable_observation` đạt: khoảng khép tại mốc 10:02 đã `flush`, có cờ ước lượng
- [ ] Ngắt trước lần `flush` đầu tiên của khoảng: khép tại mốc đầu, có cờ ước lượng
- [ ] Đồng hồ lùi rồi ngắt: mốc cuối không nhỏ hơn mốc đầu
- [ ] Các ca của P-C03 vẫn đạt; bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi cách khép phiên (đã có ở P-C03). Không đọc cấu hình trong bộ ghi.

## Bàn giao

(Người làm điền khi xong: commit, kiểm đã chạy, phần còn mở có mã, phiếu kế.)
**Câu hỏi cho chủ dự án:**
