# P-M58 · Lịch sử thay đổi của dữ kiện theo mốc

- **Tạo lúc** 2026-12-23 10:00 (UTC+07:00)
- **Ảnh hưởng đến** `moc.v1` ([P-M59](P-M59-hop-dong-doc-moc-v1.md)), mục Tình trạng của hồ sơ, màn Wiki × Timeline.
- **Bản sửa của** Không có. Phần lịch sử của hàng 9-3, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md); chủ dự án đồng ý 23/12 09:24. Phần báo khi dời mốc chờ [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md). Sửa 23/12 (TL) theo báo cáo định kì 10:30, chủ dự án đồng ý 14:01: `conflicting` theo đúng `state_at`.

- **Làn** D · **Bước** Đợt 4 (9) · **Cỡ** S · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M47](P-M47-trang-thai-theo-moc.md) đã gộp); **Mở khóa** P-M59

## Mục lục đọc

**5 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M58`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 80–141 | 80–141 | 210 |
| 2 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 142–150 | 142–150 | 30 |
| 3 | `crates/lilikan-core/src/modules/m07_facts/mod.rs` | dòng 218–258 | 218–258 | 152 |
| 4 | `crates/lilikan-core/src/modules/m07_facts/storage.rs` | dòng 1–43 | 1–43 | 143 |
| 5 | `docs/phieu/P-M47-trang-thai-theo-moc.md` | Bất biến | 28–43 | 864 |

## Mục tiêu

Nghề của cha Hạnh: chài lưới từ Chương 1, buôn ghe từ cảnh 2.2, chưa quyết từ Chương 4. Tác giả mở lịch sử thấy ba dòng theo đúng thứ tự kể. Dời Chương 4 lên trước Chương 2 thì thứ tự đổi theo, không hàng nào bị ghi lại.

## Bất biến

1. **Lịch sử là chuỗi bản ghi theo mốc**, không phải nhật ký các lần sửa (Kế hoạch đợt 4, 9-3).
2. **Thứ tự tính lúc đọc**, đúng quy tắc của `fact_history` ở `docs/phat-trien/hop-dong/doc/moc.v1.toml`: đầu `unknown` trước, rồi vị trí tăng dần, rồi biên đã mất, cuối cùng `fact_id`.
3. **Không giấu chỗ hỏng.** Bản ghi mất biên vẫn có trong danh sách, vị trí để trống. `conflicting` khi có ít nhất một đơn vị mà `state_at` trả `conflict` và bản ghi phủ **chắc chắn** đơn vị đó với giá trị khác `null`, để lịch sử và tra cứu nói cùng một điều. Không lấy cả `fact_ids`: tập đó gồm mọi bản ghi đã xét, kể cả bản ghi không chắc.
4. **Một chỗ đọc.** Dùng lại `view` và cách so biên của `state_at`; không viết câu SQL thứ hai cho cùng tập bản ghi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Hai thuộc tính, không cho mã | gom theo mã, mỗi mã đúng thứ tự |
| 3 | Đầu `unknown` và đầu Chương 1 | `unknown` đứng trước |
| 4 | Cảnh 2.2 vào Lưu trữ | dòng «buôn ghe» còn, vị trí trống, xếp cuối |
| 5 | Ông Sáu giữ Chương 3–5, Bà ngoại giữ từ cảnh 2.2 | cả hai `conflicting` |
| 6 | Gọi bằng ID hồ sơ đã gộp | lịch sử của hồ sơ hiện hành |
| 7 | Hồ sơ đang Lưu trữ | vẫn đọc được |
| 8 | Hồ sơ không có bản ghi; hồ sơ không có | danh sách rỗng; `notfound.object` |
| 9 | `wiki.time` tắt; `tl.lin` tắt | `module.off` như `state_at` |
| 10 | Chài lưới Chương 3–5 chắc chắn, một khoảng biên không chắc «buôn ghe» chồng lên | không dòng nào `conflicting` |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m07_facts/`. Không migration, không lệnh Tauri.

## Hợp đồng

`history(tx, timeline, wiki, context_id, profile_id, attribute_code: Option<&str>) -> Vec<HistoryItem>`: `fact_id`, `attribute_code`, `value`, `start`, `end`, `start_index`, `end_index`, `conflicting`. Đọc các chế độ biên mà P-M47 nhận.

## Miền hỗ trợ

MHT-01, MHT-02, MHT-05. Hồ sơ tới 500 bản ghi, Truyện 3.000 đơn vị kể.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Hàm đọc, Bàn giao

## Nghiệm thu

- [ ] Mười ca của Bảng ca đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Việc `moc_shift_impact` khi dời hoặc Lưu trữ mốc (phiếu sau P-A60); biên theo neo, thế giới, sự kiện; căn cứ trong bản văn; giao diện.

## Bàn giao
