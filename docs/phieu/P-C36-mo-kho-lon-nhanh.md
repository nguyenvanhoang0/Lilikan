# P-C36 · Mở kho 20 triệu từ không chờ kiểm tệp chỉ mục

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** mở app, [P-C30](P-C30-nghiem-thu-ung-vien-beta.md).
- **Bản sửa của** Không có. Từ số đo của [P-C28](P-C28-bo-do-kho-lon.md); [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1430.md), mục 5. [báo cáo định kỳ 16:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1630.md), mục 4 (TL 29/12). TL sửa 30/12 theo mô phỏng [#1352](https://github.com/nguyenvanhoang0/Lilikan/pull/1352). TL sửa 30/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0830.md), mục 1, 2. TL chốt 30/12 theo mô phỏng vòng 2 [#1373](https://github.com/nguyenvanhoang0/Lilikan/pull/1373).

- **Làn** C · **Bước** Đợt 5 (10-8, hiệu năng) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N5) · **Mô phỏng** #1373 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C28](P-C28-bo-do-kho-lon.md) đã gộp #1051) ([P-B54](P-B54-vong-doi-worker-tim-kiem.md) đã gộp #484) ([P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) đã gộp #1344); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**14 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C36`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` | dòng 9–45 | 9–45 | 954 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 688–751 | 688–751 | 219 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/storage/writer.rs` | dòng 225–275 | 225–275 | 138 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 136–170 | 136–170 | 124 |
| 5 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 79–84 | 79–84 | 114 |
| 6 | `src-tauri/src/search/worker.rs` | dòng 47–107 | 47–107 | 225 |
| 7 | `src-tauri/src/vault.rs` | dòng 333–346 | 333–346 | 65 |
| 8 | `src-tauri/src/state.rs` | dòng 266–276 | 266–276 | 69 |
| 9 | `crates/lilikan-core/src/foundation/n5_search/index.rs` | dòng 182–257 | 182–257 | 257 |
| 10 | `crates/lilikan-core/src/foundation/n5_search/tests/workflows/rebuild.rs` | dòng 100–136 | 100–136 | 113 |
| 11 | `app/src/lib/features/search/SearchPage.svelte` | dòng 282–301 | 282–301 | 41 |
| 12 | `crates/lilikan-core/src/foundation/n5_search/runner.rs` | dòng 8–24 | 8–24 | 83 |
| 13 | `crates/lilikan-core/tests/large_vault/vault.rs` | dòng 280–310 | 280–310 | 92 |
| 14 | `crates/lilikan-core/src/foundation/n5_search/tests/rebuild_jobs.rs` | dòng 205–249 | 205–249 | 139 |

## Mục tiêu

Kho 20 triệu từ mở tới Chương gần nhất dưới 2 giây trên máy chuẩn. Hôm nay riêng phần lõi mất khoảng 3,5 giây. Đã đo ([#1352](https://github.com/nguyenvanhoang0/Lilikan/pull/1352)): gần trọn thời gian là `PRAGMA quick_check` trên tệp chỉ mục, khoảng 93% do FTS5 tự kiểm; kiểm cấu trúc từng bảng của cùng tệp chỉ mất 0,33 giây ở máy đo chậm hơn (5,03 giây cho cả tệp).

## Bất biến

1. **Kho và nhật ký vẫn được kiểm như nay lúc mở:** đầu tệp, phiên bản, migration; không thêm `quick_check`. Chỉ đổi phép kiểm tệp **chỉ mục**, vì tệp này dựng lại được từ kho.
2. **Chỉ mục chưa kiểm đủ vẫn tìm ra kết quả, kèm trạng thái đang cập nhật;** không trả như đã đủ. Trong lúc chưa kiểm xong, lượt tìm ở cả hai đường đọc gặp tệp hỏng thì coi như phép kiểm báo hỏng.
3. Chỉ mục hỏng: dựng lại ở nền, app vẫn mở, viết và lưu được.
4. Không kiểm và dựng lại cùng lúc hai lượt trên một tệp; đóng kho khi đang kiểm thì dừng gọn.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mở kho cỡ vừa và cỡ lớn | ghi thời gian trước, sau; cỡ lớn ở lõi dưới 1 giây; một ca xác nhận lượt mở **không** chạm phép tự kiểm của FTS5 |
| 2 | Tệp chỉ mục cắt cụt, cả trang thành rác | biết **ngay lúc mở**, như nay; dựng lại, rồi tìm ra đủ |
| 2b | Tệp chỉ mục hỏng vài byte ở giữa trang | mở được; phép kiểm nền phát hiện, hạ cờ dùng được **trước** khi `publish` thay tệp; dựng lại, tìm ra đủ |
| 3 | Lưu Chương trong lúc đang kiểm | lưu được; chỉ mục bắt kịp sau đó |
| 4 | Đóng kho trong lúc đang kiểm; mở lại | dừng trong hạn 500 ms, trả `op.cancelled`, kể cả khi cờ hủy bật **trước** lúc câu kiểm bắt đầu; không ghi «đóng chậm», không ghi «Search index update failed» |
| 5 | Tệp kho hỏng (hồi quy) | báo như nay, không mở |
| 6 | Kho thường mở ra không gõ gì | tìm được ngay; phép kiểm nền xong thì hết «đang cập nhật». |
| 6b | Kho chỉ đọc | chỉ kiểm cấu trúc lúc mở, tìm được ngay, **không** kẹt «đang cập nhật»; hỏng cấu trúc thì báo như nay, không dựng lại; hỏng vài byte mà lượt tìm gặp lỗi thì trả lỗi có nghĩa, màn dùng câu «Chỉ mục chưa cập nhật được» |
| 6c | Bên nhận sự kiện đang tạm dừng mà chỉ mục chưa kiểm | vòng bắt kịp không quay mãi; trạng thái như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/storage/`, `crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `crates/lilikan-core/tests/large_vault/` (đo mở lại xong thì chạy một lượt `run_search_index`, không thì bộ đo treo); `docs/phat-trien/Lilikan-Do-kho-lon-2026-12-29.md` (thêm số sau khi sửa, sửa nhận định về `quick_check`); `src-tauri/src/tests/` (chỉ thêm ca: mở kho không gõ gì, đóng khi đang kiểm). Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Cách làm đã chốt: lúc mở chỉ `quick_check('<bảng>')` lần lượt mọi **bảng thường** của tệp chỉ mục, gồm các bảng phụ `search_postings_*`, **trừ** bảng ảo `search_postings`: gọi đúng tên bảng ảo thì FTS5 vẫn tự kiểm, tức đúng phần chiếm 93% thời gian; phép kiểm đủ chạy một lần ở nền, trong `update_batch`, trước khi đọc sự kiện, giữ khóa `update` của N5.
- Nhận ra bảng thường: `rootpage` lớn hơn 0 trong `sqlite_schema`.
- **Cờ hủy xem bằng `progress_handler`** (`rusqlite` đã bật `hooks`), không bằng luồng phụ gọi `interrupt`.
- **Vòng bắt kịp hỏi «còn việc»** bằng một phép nội bộ, tách khỏi `updating` mà màn đọc: `runner.rs:18` nay dùng chung một giá trị cho hai vai.
- N1 thêm một hàm kiểm đủ nhận cờ hủy. `open_vault_index` nay gọi `index_is_corrupt` hai lần: đổi cả hai.
- Worker của [P-B54](P-B54-vong-doi-worker-tim-kiem.md) đã được đánh thức ngay khi mở kho (`src-tauri/src/vault.rs`), không phải sửa adapter. Kho chỉ đọc không có worker.
- Sau `quick_check` ở `writer.rs` lúc dựng xong chỉ mục thì giữ.
- Kho chỉ đọc mà chỉ mục chưa đủ: trạng thái theo ca 10 của [P-G26](P-G26-chi-muc-loi-de-lai-dau.md) (`stalled` đúng), màn không ghi «Đang cập nhật» mãi.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-08; tới 20 triệu từ.
- **Ngoài miền:** lượt tìm gặp tệp hỏng **sau khi** phép kiểm nền đã xong (chờ lượt lưu kế); thời gian khởi động cửa sổ và WebView; kiểm tệp kho ở nền.

## Tiến độ

- [x] Kế hoạch (không nộp riêng, theo `lam-tu-dong.md` mục 4)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt.
- [ ] Bộ thử mở kho, chỉ mục hỏng sẵn có đạt, không đổi kỳ vọng; riêng `p_c13_reports_manual_rebuild_while_old_generation_serves_queries` được chạy một lượt cập nhật sau khi mở lại, giữ các kỳ vọng khác.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1513 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1513 đã duyệt Đạt.
- [ ] **Người kiểm:** đo trên một máy Windows 8 GB.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Đổi luật kiểm tệp kho.

## Bàn giao

- **Đã đọc** 14/14 mục phiếu, 12/12 bước bắt đầu, 1/1 Rust, báo cáo #1352 và #1373. Đọc thêm: `search/indexing.rs` (trạng thái kẹt), `m01_idea/search.rs` (đường đọc thứ hai).
- **Đã xong** Mở kho 20 triệu từ ở lõi còn 0,39 giây, luật cũ 4,08 giây trên cùng máy. Phép kiểm đủ chạy một lần ở nền, đầu `update_batch`; số đo ở [Lilikan-Do-kho-lon](../phat-trien/Lilikan-Do-kho-lon-2026-12-29.md).
- **Cách làm** `IndexAccess` có thêm cờ «đã kiểm đủ». Chưa kiểm mà lượt đọc gặp tệp hỏng thì bỏ chỉ mục rồi dựng lại; tệp khác hỏng (ví dụ tệp kho) thì không quy cho chỉ mục. Vòng bắt kịp hỏi `has_pending_work`, tách khỏi `updating`.
- **Ca đỏ** Cấy từng lỗi một vào bản tạm (kiểm cả tệp lúc mở, kiểm cả bảng ảo, không xem cờ hủy, không hạ cờ, kẹt ở kho chỉ đọc, quay mãi khi tạm dừng…): 11 lỗi, lỗi nào cũng có ca đỏ. Ca 5 là hồi quy, xanh trên mã cũ.
- **Ngoài phạm vi** `src-tauri/src/search/worker.rs`, một dòng kiểu tham số: `progress_handler` của `rusqlite` đòi cờ hủy sống độc lập, nên `run_search_index` nhận `&Arc<AtomicBool>`. Vì vậy sửa cách gọi ở bộ thử `m01_idea`, `m02_wiki`.
- **Kỳ vọng cũ đã đổi**, ngoài ca P-C13 phiếu cho phép, vì Bất biến 2: `p_b87_old_index_rebuilds_once_for_added_sources` (mở lại thì còn «đang cập nhật» tới khi kiểm xong) và `a_refused_thread_does_not_block_the_vault` của P-G26 (không có luồng thì không ai kiểm, nên `updating` đúng; `stalled` vẫn đúng).
- **Kiểm** Bộ kiểm ở `AGENTS.md` đạt trên Linux; ba ca `rebuild_faults` về tệp chỉ đọc đỏ khi chạy bằng root, đạt bằng người dùng thường. Chưa chạy Windows tại máy, chưa đo cỡ «một Truyện».
- **Tiêu hao** 1 phiên; không đo được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp)

1. `INDEX_CHECK_STEPS` = 1.000 bước SQLite giữa hai lần xem cờ hủy: để trong mã, không đưa vào `tham_so_mac_dinh.toml`.
2. Kho chỉ đọc hỏng vài byte: lượt tìm đầu trả `io.unreadable`, các lượt sau trả trống kèm `stalled` đúng, như tệp hỏng cấu trúc hôm nay. Giữ vậy không?

**Đóng phiếu (TL, 30/12):** PR #1513 đã gộp vào `main` qua PR ghép #1560. Hai ca đổi kỳ vọng theo phiếu: `p_b87_old_index_rebuilds_once_for_added_sources`, `a_refused_thread_does_not_block_the_vault`. Tìm ý gặp chỉ mục hỏng: P-F77 hàng 8b.
