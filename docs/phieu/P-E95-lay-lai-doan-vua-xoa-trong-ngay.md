# P-E95 · Lấy lại đoạn lỡ xóa trong hôm nay: các mốc mỗi 10 phút

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** cột Phiên bản, dọn lịch sử.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md), MD-13. Luật giữ phải đổi **trước** khi có phiếu nối `prune_history`. TL sửa 30/12 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1330.md). TL sửa 31/12 theo mô phỏng [#1540](https://github.com/nguyenvanhoang0/Lilikan/pull/1540). TL sửa 31/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0430.md). [kiểm định mã nguồn 31/12 15:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/1548.md), mục 1. TL sửa 31/12 theo mô phỏng [#1623](https://github.com/nguyenvanhoang0/Lilikan/pull/1623).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N4), UI/UX · **Mô phỏng** #1623 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E25](P-E25-noi-cot-phien-ban.md) đã gộp #1262); **Mở khóa** [P-G70](P-G70-don-lich-su-chay-that.md)

## Mục lục đọc

**6 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E95`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n4_versions/retention.rs` | dòng 20–344 | 20–344 | 971 |
| 2 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 16–27 | 16–27 | 262 |
| 3 | `docs/phieu/P-E25-noi-cot-phien-ban.md` | dòng 75–95 | 75–95 | 468 |
| 4 | `crates/lilikan-core/src/foundation/n4_versions/list.rs` | dòng 22–166 | 22–166 | 514 |
| 5 | `app/src/lib/features/versions/VersionsPanel.svelte` | dòng 195–235 | 195–235 | 77 |
| 6 | `app/src/lib/features/versions/live-versions.svelte.ts` | dòng 260–280 | 260–280 | 90 |

## Mục tiêu

20:00 viết xong cảnh chia tay, 20:30 bôi nhầm cả cảnh rồi xóa, tới 21:00 mới thấy thiếu. Mở cột Phiên bản › «Các mốc» › «24 giờ qua»: có mốc 20:20, mở ra còn đủ cảnh, chép lại hoặc khôi phục. Nay hoàn tác chỉ tới khoảng 100 nhịp gõ, và khi dọn lịch sử thì chỉ giữ 12 lần tự lưu sau cùng, tức khoảng hai phút.

## Bất biến

1. Trong 24 giờ gần nhất, mỗi 10 phút có viết thì giữ **bản sau cùng** của 10 phút đó, tính trên **mọi** bản, kể cả bản đầu và cuối phiên; cộng 12 lần tự lưu mới nhất như nay.
2. Ngoài phần đã giữ theo Bất biến 1, luật giữ mốc cuối phiên, mốc có tham chiếu nghiệp vụ, phiên bản không đổi.
3. Ngân sách dung lượng vẫn là trần; vượt trần thì bỏ theo thứ tự: mốc 10 phút cũ nhất, rồi mốc phiên cũ nhất, sau cùng mới tới 12 lần tự lưu mới nhất.
4. Khôi phục từ mốc trong ngày đi đúng đường khôi phục của [P-E25](P-E25-noi-cot-phien-ban.md): bản ngay trước lúc khôi phục còn nguyên.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | có mốc trước lúc xóa |
| 2 | 60 lần tự lưu có cảnh, 30 lần sau khi xóa, rồi dọn | còn ít nhất một bản có cảnh |
| 3 | Viết liên tục 8 giờ | tối đa 6 mốc mỗi giờ, cộng 12 bản mới nhất |
| 3b | Vượt trần dung lượng, có mốc phiên cũ hơn mốc 10 phút | bỏ mốc 10 phút trước, mốc phiên còn |
| 4 | Mốc quá 24 giờ | dọn theo luật ngày, tuần như nay |
| 5 | Đồng hồ máy lùi | không mất bản mới nhất, không giữ dồn |
| 6 | Hai phiên bản của một Doc cùng viết trong ngày | mỗi phiên bản tính riêng |
| 7 | Mở mốc vừa bị dọn | `notfound.object`, đọc lại danh sách |
| 8 | Xóa nhầm lúc 23:50, mở lúc 0:20 | mốc 23:40 còn trong «24 giờ qua», ghi «hôm qua» |
| 9 | Viết 8 giờ, chưa dọn lần nào | tối đa 48 dòng, không phải hàng trăm |
| 10 | Ba phiên ngắn trong một ngày, kết thúc ở ba khung 10 phút khác nhau, xóa nhầm ở phiên ba, rồi dọn | bản cuối của phiên một và phiên hai còn (nay luật chỉ giữ một phiên mỗi ngày) |
| 11 | Viết 20:21 đến 20:28, xóa nhầm, tắt app, 20:31 mở lại | bản còn đủ chữ thấy được trong «Vài phút gần nhất» |
| 12 | Truyện 1.000 Chương, 302.700 mốc: mỗi lần tự lưu, `ver_list` đọc mốc của **cả Truyện**, khoảng 155 ms | dưới 10 ms ở bản phát hành: hai câu nối thêm `doc_id`; `ver_revision_get` không gọi cả danh sách để biết bài có ở Lưu trữ không. Ca kiểm kế hoạch truy vấn không đi qua `ix_doc_revisions_context` |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n4_versions/retention.rs` và phần đọc mốc của `ver_list` (`list.rs`), `src-tauri/src/version.rs` (ca 12), bộ thử; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (một tham số, phiếu cho phép); 17 §5.3; `app/src/lib/features/versions/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- Tham số `[lich_su] moc_trong_ngay_moi = 10` phút, `thu`, nguồn «TL 29/12, P-E95».
- **«24 giờ qua»** là một nhóm đóng sẵn trong «Các mốc», tách khỏi mốc cuối phiên, ghi giờ và số tiếng chênh với bản đang viết; mốc của hôm trước ghi thêm «hôm qua».
- **Số tiếng chênh** không có sẵn trong kho: nhóm hiện giờ trước, rồi màn đọc lần lượt từng mốc **đang thấy** bằng đường mở mốc sẵn có và đếm bằng bộ đếm tiếng của app; đọc xong mốc nào điền mốc đó, đóng nhóm thì thôi đọc. Không thêm cột, không giải nén trong `ver_list`.
- Mốc 10 phút là một **revision**, không phải `CheckpointInfo`: thêm lời gọi mở nhận revision, không dựng mốc giả. Chưa có trong bản thiết kế: dựng theo kiểu nhóm sẵn có của cột Phiên bản, ghi nợ hình.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- **Danh sách tự gom:** app chưa chạy lượt dọn nào nên kho còn mọi lần tự lưu. `ver_list` trả thêm một danh sách riêng cho 24 giờ qua, gom ở lõi bằng **đúng hàm** của lượt dọn; danh sách `revisions` cũ giữ nguyên; 12 lần tự lưu cuối nằm ở dòng «Vài phút gần nhất (12)» đầu nhóm, đóng sẵn, mở ra mới kê; ca 9 không tính phần này.
- Phiếu này **không** nối lượt dọn vào app: [P-G70](P-G70-don-lich-su-chay-that.md) nối.
- `ver_list` giữ nguyên chữ ký, lấy giờ từ đồng hồ chung (`common/clock.rs`); thêm hàm nhận giờ cho bộ thử. Bốn chỗ gọi khác không phải sửa.
- `countWords` nhận chữ thuần: trích chữ từ nội dung mốc rồi mới đếm.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Doc 20.000 tiếng; 200 mốc.
- **Ngoài miền:** hoàn tác qua lần mở app; chép riêng một đoạn sang bản đang viết bằng một nút.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [x] Bộ thử dọn lịch sử sẵn có đạt; ca đếm đúng 12 bản đổi theo Bất biến 1, kể tên ở Bàn giao.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1636 đã duyệt Đạt.

## Không làm

Đổi số bước hoàn tác của trình soạn.

## Bàn giao

- **Trạng thái:** đủ Bảng ca, PR [#1636](https://github.com/nguyenvanhoang0/Lilikan/pull/1636). Đã đọc 6/6.
- **Lõi:** `retention.rs` có `select_day_history`, chọn mốc 10 phút và 12 lần tự lưu cuối; lượt dọn và `ver_list` cùng gọi. `ver_list` trả thêm `last_day`; `ver_list_at` nhận giờ cho bộ thử. Vượt trần thì bỏ mốc 10 phút, rồi mốc phiên, rồi lần tự lưu.
- **Mốc cuối phiên** gắn vào bản được giữ trong ngày thì ở lại cùng. Bỏ riêng mốc phiên thì lượt dọn sau coi bản đó là lần tự lưu thường và đẩy mất một lần tự lưu khác.
- **Ca 12:** hai câu nối thêm `doc_id`; `ver_revision_get` chỉ đọc đầu Doc. Đo ở bản phát hành, Truyện 1.000 Doc, 303.000 mốc: trung vị khoảng 5 ms, lâu nhất 7,8 ms.
- **Giao diện:** `DayMarks.svelte` trong «Các mốc»; đọc lần lượt mốc nằm trong vùng thấy được, đóng nhóm là thôi. Bản đang viết đọc lỗi thì đọc lại đúng một lần, vì thiếu nó thì không hàng nào có số chênh. Bản cuối của phiên bản không kê vì là chữ đang có. `content-words.ts` trích chữ từ JSON rồi đếm.
- **Ca đỏ:** ca 1, 2, 3, 3b, 5, 8, 10 đỏ khi bỏ phần mốc 10 phút khỏi lượt dọn (luật cũ), ca 12 đỏ khi bỏ `doc_id`. Ca 4, 6, 11 là hồi quy, xanh cả khi bỏ. Ca 9 kiểm danh sách mới, mã cũ chưa có. Ca 7 ở `versions-live.spec.js`.
- **Bộ thử cũ:** hai ca đếm của P-A08 không phải đổi, vì 12 lần tự lưu nằm chung một khung 10 phút. `review_a08_q1_…` dọn muộn thêm 5 giờ: trong 24 giờ, phiên cũ nay được giữ theo Bất biến 1.
- **Cầu mẫu và lõi:** cùng đọc `app/tests/fixtures/versions-last-day.json` (thêm một dòng ở `tools/ci_scope.sh`).
- **Duyệt vòng 1:** ca 3.000 Chương của `studio-palette.spec.js` tràn `sessionStorage` vì sổ mẫu giữ thêm mốc; `openStory` nay bỏ sổ phiên bản khi nhân Doc, vẫn 3.000 Chương. Ca đó và hai ca «P-E95: … current text», «… keeps failing» đỏ trước khi sửa; ba ca mới lặp 10/10.
- **Đọc ngoài mục lục:** `n4_versions/{mod,storage,restore,relocation}.rs`, `retention/storage.rs`, vì phiếu sửa phần này.
- **Chỗ lệch bản sao:** nhóm mới chưa có mẫu. Nợ hình: [P-E95](../phat-trien/no-hinh/P-E95.md).
- **Câu hỏi cho TL:**
  1. Đồng hồ lùi để lại mốc mang giờ tương lai. Tôi giữ từng khung tới 24 giờ phía trước, xa hơn thì dồn vào một khung. Đồng ý không?
  2. `ver_list` không xét ghim và neo khi đếm 12 lần tự lưu cuối, vì phải đọc nhiều bảng; mốc có ghim, neo luôn được giữ nên không kê mốc sắp mất. Đủ chưa?
- **Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 1/1):** PR #1636 đã gộp vào `main` qua PR ghép #1761. Các mốc trong hôm nay, mỗi 10 phút. TL đồng ý hai câu ở Bàn giao: giờ tương lai giữ tới 24 giờ, không xét ghim khi đếm 12 lần tự lưu cuối.
