# P-K03 · Mệnh đề và lượt bắt đầu ở «Nền», trước Chương đầu

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** bảng câu trả lời, màn Mệnh đề.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0230.md), mục 7. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0430.md), mục 10. TL sửa 29/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0630.md), mục 3, 9, 10. TL sửa theo mô phỏng [#1142](https://github.com/nguyenvanhoang0/Lilikan/pull/1142) 29/12.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), Schema · **Mô phỏng** #1142 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M91](P-M91-dong-menh-de-va-goi-y-dong.md) đã gộp) ([P-M92](P-M92-hop-dong-doc-prop-v1.md) đã gộp #1122) ([P-M86](P-M86-codec-goi-menh-de.md) đã gộp #1183); **Mở khóa** [P-E51](P-E51-nen-tren-man-menh-de.md)

## Mục lục đọc

**12 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K03`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 85–122 | 85–122 | 378 |
| 2 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 1–60 | 1–60 | 365 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 14–75 | 14–75 | 156 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 1–140 | 1–140 | 580 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/turns.rs` | dòng 119–245 | 119–245 | 510 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 72–82 | 72–82 | 58 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 245–254 | 245–254 | 70 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/answers/load.rs` | dòng 100–148 | 100–148 | 152 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 45–49 | 45–49 | 16 |
| 10 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 189–227 | 189–227 | 132 |
| 11 | `crates/lilikan-core/src/modules/m06_prop/validation.rs` | dòng 173–220 | 173–220 | 181 |
| 12 | `docs/phat-trien/sqlite/workspace/m06_prop/0003_luot_mat_canh.sql` | dòng 36–61 | 36–61 | 126 |

## Mục tiêu

Trước Chương 1, Ông Sáu đã biết lá thư ở đâu. Tác giả ghi lượt «Nền» cho Ông Sáu; ở cột đầu của bảng, Ông Sáu là «Biết» ngay cả khi Chương 1 chưa có lượt nào.

## Bất biến

1. Nền luôn đứng trước Chương đầu, kể cả khi thêm Chương mới lên đầu.
2. Lượt Nền không bao giờ thành lượt mất cảnh.
3. Migration giữ nguyên mọi hàng, khóa ngoại, ID và thứ tự `rowid` (`automatic_sort` dựa vào đó).
4. **Nền nhận nhiều lượt của một mệnh đề,** là ngoại lệ của «mỗi chỗ một lượt» (MD-02, hàm `vacant`): Nền là nơi ghi nhiều điều đã biết từ trước, không phải một cảnh. Chương và cảnh vẫn một lượt mỗi chỗ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Hai lượt Nền của cùng một người, bỏ trống `sort`; có gửi `sort`; một lượt đang tắt | xếp theo thứ tự ghi; theo `sort`, bằng nhau thì theo ID; vẫn ghi được |
| 3 | Thêm Chương mới trước Chương 1 | Nền vẫn đầu bảng |
| 4 | Lưu trữ mọi Chương | lượt Nền còn, bảng có một cột |
| 5 | Mệnh đề bắt đầu ở Chương 1, Chương 3, hoặc chỉ lưu cảnh khi Timeline tắt, nhận lượt Nền | `input.invalid`, `location`, vì trước điểm bắt đầu |
| 6 | `restore_closing` với bản ghi thiếu cả Chương lẫn cảnh | `input.invalid`, không ghi |
| 7 | Kho cũ có mệnh đề, lượt, lượt mất cảnh | migration giữ nguyên |
| 8 | Sao lưu, phục hồi có lượt Nền | như cũ |
| 9 | Chuyển điểm bắt đầu về Nền rồi ghi lượt Nền; chuyển từ Nền sang Chương 1 khi có lượt Nền; từ Chương 1 tới Chương 3 khi có lượt ở Chương 2, kể cả đang tắt; gửi lại lượt đã xong | được; `conflict.state` cả hai; thành công, không ghi |
| 10 | Mệnh đề đóng ở Chương 3, dời điểm bắt đầu tới Chương 5 | `conflict.state`, không đổi gì |
| 11 | Đọc `prop.v1` một mệnh đề Nền: thẻ; lọc «tới Chương 5»; lọc «từ Chương 2» | `before_story`; khớp; chỉ khớp nếu có lượt khác trong khoảng |
| 12 | Lùi điểm bắt đầu làm lượt `scene_moved` hết mất chỗ | lượt về bình thường, việc Cần xử lý đóng |
| 13 | Mệnh đề đóng ở Chương 3 có lượt Nền | lượt vẫn tính trong bảng câu trả lời |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m06_prop/` (một migration mới dựng lại tám bảng: `prop_propositions`, `prop_turns` và sáu bảng trỏ tới chúng là `prop_answers`, `prop_participants`, `prop_pins`, `prop_endpoints`, `prop_turn_people`, `prop_closings`), `crates/lilikan-core/src/modules/m06_prop/` gồm codec, bộ thử; `prop.v1` của [P-M92](P-M92-hop-dong-doc-prop-v1.md): `docs/phat-trien/hop-dong/doc/prop.v1.toml`, schema, bản giả, `contracts/prop.rs`, `docs/phat-trien/hop-dong/kiem_hop_dong.py` (chỉ thêm mã và cách tính của Nền, phiếu cho phép).

## Hợp đồng

- Chỗ của mệnh đề và lượt là một kiểu liệt kê **ba dạng**: Nền, Chương, cảnh. Bên gọi quên gửi Chương thì bị từ chối, không lặng lẽ thành Nền. Trong kho, Nền là không có cả hai ID kèm cột cờ: `start_before_story` ở `prop_propositions`, `before_story` ở `prop_turns`. Bên đọc trả dạng rõ ràng, vì khi Timeline tắt `list_turns` xóa `scene`, lượt chỉ lưu cảnh trông giống lượt Nền.
- Vị trí Nền đứng trước mọi Chương ở mọi phép xếp và phép cắt: nay lượt trống vị trí bị xếp cuối (`turn_read.rs`) và bị coi là sau chỗ đóng (`answers/load.rs`).
- `create_proposition`, `create_turn`, `update_turn` nhận Nền; `answer_table` xếp Nền trước mọi đơn vị kể.
- `set_proposition_start(vault, timeline, context_id, id, seen, place, now)`: đổi điểm bắt đầu của mệnh đề đã có. Đang ở đúng chỗ đích thì thành công, không ghi, xét **trước** `seen`, nên hàm lõi không cần `op_id`. Ghi xong thì tính lại lượt mất cảnh của mệnh đề (`PropositionPlaces::recalculate`). Lượt không còn vị trí kể thì không chặn. Từ chối `conflict.state` khi đã có lượt (kể cả đang tắt) hoặc chỗ đóng đứng trước chỗ mới. Nhờ vậy mệnh đề đã tạo ở Chương 1 chuyển về Nền được.
- `prop.v1`: thêm `before_story` vào `start_kind`, `start` khi đó trống cả hai ID; lượt Nền khớp bộ lọc khoảng Chương khi khoảng không có đầu dưới; `answers_at` ở mọi chỗ đều tính lượt Nền.
- Codec [P-M86](P-M86-codec-goi-menh-de.md) mang dạng mới; gói cũ đọc như trước.
- Không đóng mệnh đề tại Nền: chỗ đóng giữ kiểu bắt buộc có Chương; `restore_closing` nhận bản ghi thiếu cả Chương lẫn cảnh thì `input.invalid`, không để lỗi ràng buộc của SQLite đi ra. Khóa ngoại của `prop_closings` ([P-M91](P-M91-dong-menh-de-va-goi-y-dong.md)) trỏ tới `prop_propositions`: đổi tên bảng cha làm khóa ngoại của mọi bảng con chuyển theo bảng cũ, nên dựng lại đủ sáu bảng con, theo khuôn `0003_luot_mat_canh.sql` (chép `ORDER BY rowid`), giữ nguyên từng hàng; `PRAGMA foreign_key_check` rỗng. Người làm dò lại danh sách bảng con ở DDL lúc bắt đầu.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** nhiều mốc trước truyện có thứ tự riêng; giờ của Nền.

## Tiến độ

- [x] Kế hoạch (không nộp, theo lam-tu-dong.md §4; bảng ca ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt, đỏ trước khi sửa.
- [x] Bộ thử [P-M41](P-M41-menh-de-luot.md), [P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md), [P-M70](P-M70-luot-menh-de-mat-canh.md), [P-M91](P-M91-dong-menh-de-va-goi-y-dong.md) đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1274 đã duyệt Đạt.

## Không làm

Lệnh, giao diện.

## Bàn giao

- **Đã đọc:** 12/12. Đọc thêm phần còn lại của `m06_prop/` và `contracts/prop.rs`, vì phiếu đổi kiểu chỗ mà mọi tệp ở đó dùng.
- **Đã xong:** kiểu `NarrativePlace` (Nền, Chương, cảnh) cho `create_proposition`, `create_turn`, `update_turn`; `set_proposition_start`; migration `0005` dựng lại tám bảng; bảng câu trả lời, `prop.v1` và gói nhận Nền. Bên đọc có cờ `before_story` ở `Proposition`, `Turn`.
- **Gói:** cờ Nền chỉ ghi khi bật, `codec_version` giữ 1. Gói không có Nền không đổi chữ nào; app cũ gặp gói có Nền thì báo không đọc được.
- **Kiểm:** clippy, DDL (2463), hợp đồng (775), `tools/check_*` đạt. `cargo test`: ba ca `p_c13_round_*` của N5 đỏ khi chạy bằng root, xanh khi chạy bằng người dùng thường. Vòng 1 chạy lại mọi lệnh sau khi lấy `main` (kể cả `src-tauri`), thêm bộ kiểm `app/`: svelte-check, lint, prettier, 583 ca Node và 304 ca Playwright ở chín tệp dùng dữ liệu mẫu đạt; Playwright đầy đủ để CI.
- **Bộ thử cũ:** chỉ đổi cách dựng dữ liệu sang kiểu mới, không đổi kỳ vọng của P-M41, P-M67, P-M70, P-M91. Hai ca nâng cấp (`upgrade`, `closed_before_this_version`) ghi thẳng hàng cũ, vì lệnh hiện hành cần lược đồ hiện hành. Một ca P-M92 lấy `before_story` làm ví dụ mã lạ, đổi sang `after_story`.
- **Ngoài phạm vi:** `contracts/fixture/tests.rs` (ca P-M92 ở trên), hai từ ở bảng từ `quy-uoc-ma.md`. Bản giả `gia/prop.v1.json` không đổi: mẫu tính từ `du_lieu_mau`, ngoài phạm vi; ca Nền nằm ở `check_prop`.
- **Sửa vòng 1:** đã lấy `main`. (A) `workspace.json` thêm hai cột mới cho 2 mệnh đề, 4 lượt mẫu; ca `P-D07 round-four tables match the SQLite columns…` đỏ trước, xanh sau. (B) `src-tauri/src/tests/module_hooks.rs` dựng chỗ bằng `NarrativePlace`; sáu lỗi E0560 trước, biên dịch được sau. Cả hai tệp ngoài Phạm vi sửa: chúng dùng cột và kiểu mà phiếu đổi. Thêm hai ca kề bên theo Gợi ý (chỗ đóng ở cảnh; Timeline tắt mà dời cảnh về Nền), xanh ngay vì mã đã đúng.
- **Còn mở:** [P-E51](P-E51-nen-tren-man-menh-de.md) nối lệnh và màn.
- **Tiêu hao:** một phiên; không đo được phần trăm hạn mức và ngữ cảnh, ước đã quá mốc 150k token.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. Timeline tắt mà đổi điểm bắt đầu sang cảnh khác: trả `module.off` (`tl.lin`) như `update_turn`, vì không biết thứ tự cảnh. Đúng ý không?
2. Lượt ở Chương đã Lưu trữ coi là không còn vị trí kể nên không chặn dời điểm bắt đầu. Khôi phục Chương thì lượt có thể thành `scene_moved` và vào Cần xử lý. Có cần chặn không?

**Đóng phiếu (TL, 30/12):** PR #1274 đã gộp vào `main` qua PR ghép #1355. TL trả lời: (1) đúng ý; (2) không chặn, khôi phục rồi vào Cần xử lý là đủ.
