# P-C07 · Khoảng chưa đo được khép đúng sau khi ứng dụng bị ngắt

- **Làn** C · **Bước** S3 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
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

- [x] Migration 0003, sinh lại sổ chủ sở hữu, cập nhật số migration trong bộ thử N1
- [x] Cập nhật `last_seen_utc_ms` khi `flush`; khép khi mở kho
- [x] Bỏ cờ bỏ qua ở ca phục hồi, thêm ca chỉ có mốc đầu

## Nghiệm thu

- [x] `review_interrupted_gap_closes_at_the_last_durable_observation` đạt: khoảng khép tại mốc 10:02 đã `flush`, có cờ ước lượng
- [ ] Ngắt trước lần `flush` đầu tiên của khoảng: khép tại mốc đầu, có cờ ước lượng
- [x] Đồng hồ lùi rồi ngắt: mốc cuối không nhỏ hơn mốc đầu
- [x] Các ca của P-C03 vẫn đạt; bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi cách khép phiên (đã có ở P-C03). Không đọc cấu hình trong bộ ghi.

## Bàn giao

- Commit thực hiện `c5f3ce3`.
- Ca phục hồi đã tái hiện trên `ebd2951` bằng `cargo test --locked -p lilikan-core review_interrupted_gap_closes_at_the_last_durable_observation -- --ignored`. Kết quả trước sửa là `None` ở mốc cuối, thay vì 10:02.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` đều đạt. Bộ thử Rust đạt 121 ca, gồm 28 ca của bộ ghi phiên.
- `kiem_tra.py --tao-so` đã sinh lại sổ chủ sở hữu. Sổ ghi migration tạo bảng nên `journal.act_unmeasured` vẫn có chủ N6 và nguồn 0002.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1860 ca. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 ca. `tools/check_boundaries.py` đạt 111 ca và `tools/check_generated_ts.py` xác nhận kiểu sinh khớp nguồn.
- `pnpm run check`, `pnpm run lint` và `pnpm run format:check` trong `app/` đều đạt.
- Phiếu kế theo mục Mở khóa · —.

**Câu hỏi cho chủ dự án:**

- **P-C07-1** Có chốt thiết kế hai cột của migration 0003 và ghi ngoại lệ này vào bất biến 6 của 17 §6.6 không? Khi mốc đầu là dấu vết bền duy nhất, bất biến 5 yêu cầu khép ngay tại mốc đó. Bản sửa lưu khoảng dài 0 với `end_estimated = 1`. Bất biến 6 hiện chỉ nêu ca tắt rồi bật trong cùng một mili giây.
- **P-C07-2** Nghiệm thu “trước lần `flush` đầu tiên” có phải là trước lần cập nhật mốc quan sát đầu tiên sau khi mốc đầu đã ghi bền? Bộ thử xác nhận phục hồi tại mốc đầu ở ca này và ở hàng cũ từ migration 0002. Nếu kho bị ngắt trước khi cả mốc đầu được ghi bền, kết quả đọc rỗng theo nguyên tắc chỉ phục hồi dấu vết bền.

**Đã tra** mục Dữ liệu, Miền hỗ trợ và Nghiệm thu của P-C07, MHT-02 và MHT-04, 17 §6.6, mục 4 duyệt vòng 5 và DDL journal 0002. [17 §6.6](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#66-phiên-và-bộ-đếm-của-tác-giả) · [PR #23](https://github.com/nguyenvanhoang0/Lilikan/pull/23)
