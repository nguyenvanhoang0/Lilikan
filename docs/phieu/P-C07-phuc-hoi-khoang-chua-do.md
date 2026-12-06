# P-C07 · Khoảng chưa đo được khép đúng sau khi ứng dụng bị ngắt

- **Làn** C · **Bước** S3 · **Cỡ** S · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** [P-C03](P-C03-bo-ghi-phien.md) · **Mở khóa** —

## Mục tiêu

Bất biến 5 của khoảng chưa đo (17 §6.6): kho bị ngắt mà không kịp đóng thì lần mở sau khép khoảng còn mở theo dấu vết bền cuối và đánh dấu ước lượng. P-C03 đã gộp mà chưa có phần này vì DDL journal 0002 chưa lưu mốc quan sát bền và dấu kết thúc ước lượng (duyệt vòng 5 PR #23). Ca `review_interrupted_gap_closes_at_the_last_durable_observation` từng bị bỏ qua trước P-C07 và đã được bật lại trong phiếu này.

## Đọc

- [17 · Thiết kế hợp nhất](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §6.6, khối **Khoảng chưa đo theo vòng đời kho**
- [mien-ho-tro.md](../quy-trinh/mien-ho-tro.md) MHT-02, MHT-04
- Duyệt vòng 5 của [PR #23](https://github.com/nguyenvanhoang0/Lilikan/pull/23), mục 4
- Mã `n6_framework/session_recorder` của P-C03

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/session_recorder/`; migration `docs/phat-trien/sqlite/journal/nen/0003_…` và `so_chu_so_huu.toml` sinh lại (làn TL, phiếu này được phép, ghi lý do ở PR); bộ thử N1 đếm migration journal (3 → 4).

## Hợp đồng

Thay đổi hợp đồng giới hạn ở kiểu Rust công khai của bộ ghi phiên, ngoài phạm vi IPC. `unmeasured_gaps` trả `UnmeasuredGap` có thêm trường `end_estimated: bool`. Bên dựng `UnmeasuredGap` bằng struct literal cần điền trường này. Với hàng đã khép trước journal 0003, `false` nghĩa là “không có dấu ước lượng đã lưu” theo bất biến 8 của 17 §6.6.

## Dữ liệu

Migration `journal/nen/0003` thêm hai cột theo quyết định ở [PR #52](https://github.com/nguyenvanhoang0/Lilikan/pull/52).

```sql
ALTER TABLE act_unmeasured ADD COLUMN last_seen_utc_ms INTEGER;
ALTER TABLE act_unmeasured ADD COLUMN end_estimated INTEGER NOT NULL DEFAULT 0 CHECK (end_estimated IN (0, 1));
```

- `last_seen_utc_ms` = mốc đầu + thời gian trôi theo đồng hồ đơn điệu, cập nhật ở mỗi lần `flush` khi khoảng còn mở. Vì tính theo đồng hồ đơn điệu nên luôn lớn hơn hoặc bằng mốc đầu, kể cả khi đồng hồ lịch lùi.
- Khi mở kho, mọi khoảng còn mở từ lần mở trước được khép với `end_utc_ms = COALESCE(last_seen_utc_ms, start_utc_ms)` và `end_estimated = 1`. Nếu phạm vi vẫn tắt ghi thì mở khoảng mới (bất biến 3).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04; ngắt ở bất kỳ điểm nào giữa hai lần `flush`; đồng hồ lùi trước lúc ngắt.
- Chỉ phục hồi dấu vết đã ghi bền. Ngắt trước khi dòng mở khoảng được ghi bền thì lần mở lại không có khoảng để khép. Thời gian từ lần `flush` bền cuối tới lúc ngắt nằm ngoài miền đo được (bất biến 7 của 17 §6.6).
- Khoảng dài 0 hợp lệ khi tắt rồi bật trong cùng một mili giây, hoặc khi phục hồi từ mốc đầu là dấu vết bền duy nhất với `end_estimated = 1` (bất biến 6 của 17 §6.6).

## Tiến độ

- [x] Migration 0003, sinh lại sổ chủ sở hữu, cập nhật số migration trong bộ thử N1
- [x] Cập nhật `last_seen_utc_ms` khi `flush`; khép khi mở kho
- [x] Bỏ cờ bỏ qua ở ca phục hồi, thêm ca chỉ có mốc đầu

## Nghiệm thu

- [x] `review_interrupted_gap_closes_at_the_last_durable_observation` đạt: khoảng khép tại mốc 10:02 đã `flush`, có cờ ước lượng
- [x] Mốc đầu đã ghi bền, kho bị ngắt trước lần cập nhật mốc kế tiếp: khép tại mốc đầu, có cờ ước lượng
- [x] Đồng hồ lùi rồi ngắt: mốc cuối không nhỏ hơn mốc đầu
- [x] Các ca của P-C03 vẫn đạt; bốn lệnh kiểm ở `AGENTS.md` đạt

## Không làm

Không đổi cách khép phiên (đã có ở P-C03). Không đọc cấu hình trong bộ ghi.

## Bàn giao

- Commit thực hiện sau rebase `a6307cd`.
- Rebase lên `23a562d` sau khi PR #52 gộp. Bộ thử N1 dùng 17 migration workspace và 4 migration journal.
- Ca phục hồi đã tái hiện trên `ebd2951` bằng `cargo test --locked -p lilikan-core review_interrupted_gap_closes_at_the_last_durable_observation -- --ignored`. Kết quả trước sửa là `None` ở mốc cuối, thay vì 10:02.
- Sau rebase, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` và `cargo test -q` đều đạt. Bộ thử Rust đạt 127 ca, gồm 28 ca của bộ ghi phiên.
- `kiem_tra.py --tao-so` đã sinh lại sổ chủ sở hữu. Sổ ghi migration tạo bảng nên `journal.act_unmeasured` vẫn có chủ N6 và nguồn 0002.
- `python3 docs/phat-trien/sqlite/kiem_tra.py` đạt 1864 ca. `python3 docs/phat-trien/hop-dong/kiem_hop_dong.py` đạt 211 ca. `tools/check_boundaries.py` đạt 112 ca và `tools/check_generated_ts.py` xác nhận kiểu sinh khớp nguồn.
- `pnpm run check`, `pnpm run lint` và `pnpm run format:check` trong `app/` đều đạt.
- Phiếu kế theo mục Mở khóa · —.

**Quyết định cho các câu hỏi sau duyệt vòng 1** đã ghi vào 17 §6.6. [Quyết định của chủ dự án](https://github.com/nguyenvanhoang0/Lilikan/pull/51#issuecomment-7453792316) · [PR #52](https://github.com/nguyenvanhoang0/Lilikan/pull/52)

- **C07-1** Chốt hai cột của migration 0003. Khi mốc đầu là dấu vết bền duy nhất, bất biến 6 cho phép khoảng dài 0 với `end_estimated = 1`.
- **C07-2** Ca nghiệm thu dùng mốc đầu đã ghi bền và ngắt trước lần cập nhật kế tiếp. Nếu ngắt trước khi dòng mở khoảng ghi bền, kết quả đọc rỗng theo bất biến 7. Bộ thử `interrupted_gap_closes_at_start_when_only_start_is_durable` kiểm cả hai ca.
- **C07-3** Với hàng đã khép trước journal 0003, `end_estimated = 0` nghĩa là “không có dấu ước lượng đã lưu”. Bất biến 8 không dùng giá trị này để xác nhận độ chính xác của mốc cuối.
- Ca tự động nâng kho 0002 lên 0003 thuộc mục Nên sửa, dành cho lượt dọn dẹp theo kết luận duyệt vòng 1. [Duyệt vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/51#pullrequestreview-6207464481)
