# P-M91 · Đóng mệnh đề tại một cảnh, gợi ý đóng và báo cần mở lại

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** màn Mệnh đề ([P-E21](P-E21-man-menh-de.md)); codec [P-M86](P-M86-codec-goi-menh-de.md); lệnh Mệnh đề (8C-7).
- **Bản sửa của** Bản 28/12. TL chốt 29/12 theo mô phỏng [#1019](https://github.com/nguyenvanhoang0/Lilikan/pull/1019): vị trí chỗ đóng, mức của «Không phải X», lượt ngụ ý vào mệnh đề đã đóng. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phần chính của hàng 8C-3b, [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md) (luật R21–R24 của A8). Điểm bắt đầu «Nền» và kiểm tra `prop.answer_conflict` tách ra, xem Không làm.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N0), Schema · **Mô phỏng** #1019 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md), [P-M70](P-M70-luot-menh-de-mat-canh.md) đã gộp); **Mở khóa** «Nền» của mệnh đề (dự kiến)

## Mục lục đọc

**12 mục · khoảng 6.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M91`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 1–140 | 1–140 | 519 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/answers/load.rs` | dòng 1–126 | 1–126 | 485 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/turn_read.rs` | dòng 1–252 | 1–252 | 873 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 242–280 | 242–280 | 170 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 340–378 | 340–378 | 152 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 14–75 | 14–75 | 179 |
| 7 | `docs/phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md` | dòng 36–88 | 36–88 | 1.371 |
| 8 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 8–22 | 8–22 | 79 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 140–348 | 140–348 | 690 |
| 10 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 75–260 | 75–260 | 607 |
| 11 | `crates/lilikan-core/src/modules/m06_prop/validation.rs` | dòng 165–217 | 165–217 | 168 |
| 12 | `docs/thiet-ke/bang/A8-Menh-de.dc.html` | dòng 1735–1772 | 1735–1772 | 990 |

## Mục tiêu

«Ai làm vỡ chậu cây?» có đáp án cuối là Dũng. Tới cảnh 22.4, Lan, Minh, Độc giả đều Biết, Ông lão vẫn Tin sai: app chưa gợi ý, tác giả chọn đóng «Bỏ ngỏ» tại 22.4. Lượt thêm ở 23.1 không đổi bảng và được báo. Đổi đáp án cuối sang Minh thì mệnh đề báo «Cần mở lại», không tự mở.

## Bất biến

1. **Chỉ tác giả đóng.** App chỉ gợi ý. Đóng ghi chỗ đóng (cảnh, hoặc Chương khi chưa chia cảnh), kiểu đóng và tập đáp án cuối lúc đóng.
2. **Thành viên** là người có hàng ở bảng của P-M67 tính **tới hết chỗ đang xét**, trừ người «không biết có câu hỏi». Độc giả tính theo tùy chọn, mặc định có tính.
3. **Mức của mỗi người** đọc từ nhãn của ô (tin thật, không phải thể hiện):

   | Nhãn | Mức |
   |---|---|
   | biết | đủ |
   | đúng mà căn cứ sai, đang giữ một đáp án hoặc sự thật | đủ; tùy chọn «chưa tính» thì chưa biết |
   | đúng mà căn cứ sai, đang giữ «Không phải X» | một phần; tùy chọn «chưa tính» thì chưa biết (A8, `gradeOf`) |
   | biết một phần; nghi, đúng | một phần |
   | tin sai; tin sai, tin cứng; nghi, sai | sai |
   | chưa rõ; tin hoặc nghi, chưa xác định | chưa biết |

4. **Gợi ý.** Chưa có đáp án cuối hoặc chưa có thành viên: không gợi ý. Mọi người ở mức đủ: gợi ý «sáng tỏ». Không ai sai hay chưa biết, có người một phần: «sáng tỏ một phần». Còn lại: đang mở, kèm danh sách người còn thiếu. Ví dụ ba người đủ, một người một phần → sáng tỏ một phần.
5. **Kiểu đóng.** «Sáng tỏ», «sáng tỏ một phần» chỉ nhận khi đúng gợi ý tại chỗ đó; sai thì `input.invalid`, trường `kind`. «Bỏ ngỏ», «hết liên quan» nhận mọi lúc.
6. **Sau chỗ đóng** (R23): lượt ở chỗ kể sau đó không tính vào bảng của mệnh đề, và ngụ ý của nó cũng không tác động mệnh đề khác. Lượt cùng chỗ với chỗ đóng vẫn tính; chỗ đóng là cả Chương thì tính tới **hết** Chương đó. Chiều ngược lại cũng vậy: P đã đóng thì lượt của Q sau chỗ đóng của P không ngụ ý vào P nữa, vẫn tính ở Q. Danh sách lượt không tính chỉ gồm lượt của chính mệnh đề.
7. **Vị trí tính lại mỗi lần đọc.** Dời cảnh hay Chương thì trước, sau đổi theo thứ tự kể mới; không lưu thứ tự. Chỗ đóng còn vị trí khi Chương đang dùng và, nếu Timeline bật, cảnh còn trong thứ tự kể. Timeline tắt thì xét theo Chương đã lưu, không báo mất chỗ.
8. **Cần mở lại** (R24) khi tập đáp án cuối hiện nay khác lúc đóng (so ID, không so chữ), hoặc chỗ đóng không còn vị trí kể (Lưu trữ, cảnh bị xóa). Chỗ đóng mất vị trí thì mọi lượt lại được tính. Không tự mở.
9. **Mở lại** bỏ bản ghi đóng và tính lại mọi lượt. **Giữ đóng** chỉ thay tập đáp án cuối đã lưu bằng tập hiện nay.
10. **Dữ liệu cũ:** mệnh đề đã đóng bằng `set_closed` không có chỗ đóng: là đã đóng, mọi lượt vẫn tính, không báo cần mở lại.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, mở lại kho giữa các bước | như Mục tiêu |
| 2 | Mọi người Biết tại 22.4; hỏi gợi ý tại 22.3 và 22.4 | đang mở; sáng tỏ |
| 3 | Một người «Không phải Minh» đúng, còn lại Biết | sáng tỏ một phần |
| 4 | Người duy nhất chưa biết là Độc giả; tùy chọn có tính, không tính | đang mở; sáng tỏ |
| 5 | Một người đúng mà căn cứ sai; hai giá trị của tùy chọn | sáng tỏ; đang mở |
| 6 | Người đang Giả vờ không biết nhưng tin thật là đúng | tính là đủ |
| 7 | Bỏ hết đáp án cuối | không gợi ý; đóng «bỏ ngỏ» vẫn được |
| 8 | Đóng «sáng tỏ» khi còn người Tin sai | `input.invalid` (`kind`), không ghi |
| 9 | Đóng tại 22.4, có lượt ở 22.4 và 23.1 | chỉ 23.1 không tính và được liệt kê |
| 10 | Lượt 23.1 của Q ngụ ý P: Q đã đóng ở 22.4; P đã đóng ở 22.4 còn Q mở | cả hai lần bảng của P không đổi; lần sau vẫn tính ở Q |
| 11 | Ca 9, dời cảnh 23.1 lên trước 22.4; dời về | được tính; lại không tính |
| 12 | Đổi đáp án cuối rồi đổi về như cũ | cần mở lại; hết báo |
| 13 | Sửa chữ của đáp án cuối | không báo cần mở lại |
| 14 | Lưu trữ Chương chứa chỗ đóng; khôi phục | cần mở lại, lượt sau lại tính; về như trước |
| 15 | Giữ đóng sau ca 12; mở lại | hết báo; mọi lượt tính lại |
| 16 | Đóng lại cùng chỗ, kiểu và tập đáp án cuối; khác một trong ba | không đổi giờ đóng; thay cả bản ghi, hết báo cần mở lại |
| 17 | Mệnh đề đóng trước phiếu này | Bất biến 10 |
| 18 | Tắt `wiki.prop`; mệnh đề ở Lưu trữ | ghi `module.off`, `notfound.object`; đọc vẫn được |
| 19 | Tắt Timeline sau khi đóng ở một cảnh; dời cảnh sang Chương khác rồi mới tắt | xét theo Chương chứa cảnh, ca sau theo Chương mới; không báo `place_lost` |
| 20 | 200 lượt, 100 người | một lượt đọc; số câu SQL không tăng theo lượt hay người |
| 21 | Sáu ca còn thiếu của P-M67 (báo cáo duyệt #987): bốn ý của Bất biến 10, đặt lại thể hiện ở Bất biến 7, lượt ẩn của mệnh đề nguồn | theo P-M67 |
| 22 | Sự thật là Dũng; Ông lão tin «không phải Minh» nhờ một lời nói dối, còn lại Biết | sáng tỏ một phần |
| 23 | Đóng ở cả Chương 22 chưa chia cảnh, sau đó chia ba cảnh có lượt | lượt ở cả ba cảnh vẫn tính |
| 24 | Đang đóng ở 22.4, hỏi gợi ý tại 25.1 | tính như chưa đóng: gồm lượt 23.1 |
| 25 | Đã đóng, Ông lão còn tin sai tại chỗ đóng | `closing_state` nêu Ông lão; sửa lượt cũ thì danh sách đổi theo |
| 26 | `set_closed(true)` khi đã có bản ghi đóng | giữ nguyên bản ghi |
| 27 | Đóng «sáng tỏ», đổi đáp án cuối, Mở lại rồi Hoàn tác; Hoàn tác khi đã có lượt đóng khác xen vào | về đúng trạng thái cần mở lại; `conflict.state` |

## Phạm vi sửa

`docs/phat-trien/sqlite/workspace/m06_prop/` (một migration mới), `crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `docs/phat-trien/sqlite/danh_muc_ma.toml`: một dòng mã kiểu đóng ở `[m06.prop]`; `cot_json.toml`: cột `final_answers`; `so_chu_so_huu.toml`: sinh lại bằng `kiem_tra.py --tao-so` (phiếu cho phép cả ba). Không lệnh Tauri, không giao diện.

## Hợp đồng

- Migration thêm bảng `prop_closings`, khóa chính `(context_id, proposition_id)` trỏ `prop_propositions`: `chapter_id`, `scene_id` + `scene_kind` (ít nhất một có giá trị), `kind_code`, `final_answers` (mảng JSON các `answer_id`, xếp tăng dần), `closed_utc_ms`. `places.rs` cập nhật `chapter_id` của bảng này cùng lúc với lượt khi cảnh đổi Chương. Không dựng lại bảng cũ. `prop_endpoints` để nguyên, không dùng.
- `closed_reason` ghi `author` như nay. Mã kiểu đóng mới `closing_kind`: `resolved`, `partial`, `left_open`, `irrelevant`. App kiểm, DDL không `CHECK IN`.
- `suggest_closing(tx, timeline, ctx, id, at, options)`, `options { count_reader, count_lucky }`, mặc định cả hai là `true`; tùy chọn do bên gọi đưa, không lưu. Lấy từ trạng thái sau khi cắt tại chỗ hỏi, không từ bước cuối của `answer_table`: chưa có lượt nào thì `steps` rỗng mà người tham gia vẫn là thành viên. Bỏ qua bản ghi đóng của chính mệnh đề, vẫn theo bản ghi của mệnh đề khác; bước kiểm `kind` lúc đóng dùng cùng hàm.
- `at { chapter_id, scene_id? }`; chỗ không có thật hoặc trước điểm bắt đầu trả `input.invalid`, trường `at`.
- `close_proposition(vault, timeline, ctx, id, at, kind, options, now)`, `reopen_proposition(…)`, `keep_closed(…)`; `closing_state(tx, timeline, ctx, id)` trả chỗ, kiểu, giờ, lượt không tính, người còn tin sai tại chỗ đóng (tính khi đọc, không lưu), lý do cần mở lại (`final_changed`, `place_lost`). `status` cập nhật cùng giao dịch. `set_closed(false)` cũng bỏ bản ghi đóng.
- `answer_table` cắt lượt theo Bất biến 6; thêm hàm đọc tới một chỗ cho gợi ý, dùng chung phần chạy lượt, không viết luật lần hai.
- [P-M86](P-M86-codec-goi-menh-de.md) phải mang bảng này: phiếu nào gộp sau thì thêm; ghi vào Bàn giao.

- **Hoàn tác** (TL 29/12): `close_proposition`, `reopen_proposition`, `keep_closed` trả bản ghi đóng trước đó; `restore_closing(…, previous: Option<ClosingRecord>, seen: Option<ClosingRecord>)` đặt lại nguyên bản ghi đó, không kiểm gợi ý; hiện trạng khác `seen` thì `conflict.state`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; mệnh đề tới 200 lượt, 100 người.
- **Ngoài miền:** mệnh đề lồng, phụ thuộc, lượng từ, Đánh giá (R25), vỏ bọc (R9), sự thật theo mốc (R18); người đã chết hay vắng mặt (R4).

## Tiến độ

- [x] Kế hoạch: không nộp riêng, viết mã ngay theo `lam-tu-dong.md` §4 mục 5; DDL ở thân PR
- [x] Ca đỏ theo Bảng ca
- [x] Migration, gợi ý, đóng và mở lại
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca đạt. Sáu ca ở ca 21 dự kiến xanh sẵn: chứng minh có tác dụng bằng cách đảo luật tạm ở máy, không commit.
- [x] Các ca của P-M67, P-M70 vẫn đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1039 đã duyệt Đạt, PR ghép #1072 CI xanh cả tám job.

## Không làm

Điểm bắt đầu «Nền» (phải dựng lại `prop_propositions` và `prop_turns`, phiếu sau); kiểm tra `prop.answer_conflict` (chưa chốt thế nào là mâu thuẫn); lệnh Tauri (8C-7); giao diện.

## Bàn giao

- **Đã đọc** 12/12. Đọc thêm: `turns.rs` (cách lượt kiểm chỗ), báo cáo mô phỏng #1019 (sáu ca của ca 21), bộ thử của P-M41, P-M67, P-M70 (dùng lại truyện mẫu).
- **Đã xong** Ca 1 đến 27. Mã mới ở `closings.rs`; cắt lượt ở `answers/load.rs`; `places.rs` làm mới Chương của chỗ đóng, kể cả khi cảnh đó không có lượt nào. Gợi ý, trạng thái đóng và `answer_table` dùng chung một phần chạy lượt.
- **Ca đỏ** Hàm mới chưa có trên mã cũ, nên gài tạm 37 lỗi riêng lẻ ở máy: lỗi nào cũng bị đúng ca của nó bắt, gồm sáu luật của ca 21. Bảng ở thân PR.
- **Số câu SQL** gợi ý và trạng thái đóng không đổi giữa một lượt và 200 lượt, 100 người, 20 mệnh đề nguồn đã đóng.
- **Kiểm** Mọi lệnh đạt, trừ ba ca `p_c13_round_*` của N5 đỏ khi máy chạy bằng root; chạy lại bằng người dùng thường thì xanh.
- **Điểm nối** `ClosingRecord` có hai dạng: `Placed` và `Unplaced`. `Unplaced` là đóng kiểu cũ; thiếu dạng này thì Hoàn tác một lần đóng trên mệnh đề cũ sẽ thành mở. Lấy `seen` cho `restore_closing` từ `closing_state` sau thao tác. So `seen` bỏ qua Chương khi có cảnh, để dời cảnh không chặn Hoàn tác.
- **Ngoài Phạm vi sửa** `app/src/lib/types/gen/codes.ts`: `gen_ts.py` sinh lại vì đổi danh mục, chỉ khác mã băm.
- **Còn mở** [P-M86](P-M86-codec-goi-menh-de.md) chưa gộp, phải mang bảng `prop_closings`. «Nền» (P-K03) dựng lại `prop_propositions` thì phải dựng lại bảng này.
- **Câu hỏi cho TL** (đã chọn cách hẹp nhất)
  1. Cảnh bị gỡ khỏi Chương nhưng chưa xóa: báo `place_lost`, và không nhận làm chỗ đóng.
  2. Timeline tắt: chỉ nhận cả Chương hoặc đúng cảnh đang lưu, cảnh khác trả `module.off` như lượt (TL 23/12).
  3. `keep_closed` khi đang mở trả `conflict.state`; mệnh đề đóng kiểu cũ thì giữ nguyên.
  4. Danh sách người còn thiếu chỉ gồm người sai và chưa biết, như A8; người một phần không nằm trong đó.
- **Câu hỏi cho chủ dự án** Không có.
- **Tiêu hao** 1 phiên. Không có số đo hạn mức.

**Đóng phiếu (TL, 29/12):** PR #1039 đã gộp vào `main` qua PR ghép #1072. TL trả lời bốn câu ở Bàn giao: đồng ý cả bốn cách đã chọn. Bảng `prop_closings` vào gói theo [P-M86](P-M86-codec-goi-menh-de.md).
