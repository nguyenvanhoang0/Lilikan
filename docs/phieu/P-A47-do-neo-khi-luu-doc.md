# P-A47 · Soạn thảo: dò neo bị chạm khi lưu Doc và mở việc Cần gắn lại

- **Tạo lúc** 2026-12-20 20:20 (UTC+07:00)
- **Ảnh hưởng đến** [P-M21](P-M21-timeline-phan-canh-co-neo.md) (đã gộp; mục Không làm «để phiếu bên dò neo sau» là phiếu này), [P-A33](P-A33-neo-van-ban-tao-doc-gan-lai.md) (đã gộp; «không tự dò neo khi lưu Doc»), [P-M35](P-M35-codec-goi-timeline.md) (cùng hàm ghi việc `anchor_relink`), P-M22, P-B43 (dự kiến), 15 §4 bước 7C, 17 §6.1.
- **Bản sửa của** Không có. Báo cáo định kì 16:30 ngày 20/12 mục 🟠 2 ([#409](https://github.com/nguyenvanhoang0/Lilikan/pull/409)): phần còn lại của 7C chưa có phiếu; M4 chỉ nhận báo từ bên gọi nên sửa Chương làm phần cảnh trỏ sai chữ mà không mở việc nào. Chủ dự án đồng ý mở phiếu 20/12 20:10.

- **Làn** A · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** cho_duyet · **Nhận** linhLan22
- **Cần có trước** — ([P-M21](P-M21-timeline-phan-canh-co-neo.md) đã gộp 20/12 #460, [P-A33](P-A33-neo-van-ban-tao-doc-gan-lai.md) đã gộp); **Mở khóa** phiếu bắt kịp neo khi bật lại Timeline (dự kiến)

## Mục lục đọc

**8 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A47`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.1. Neo văn bản và ba trục tự sự | 303–328 | 978 |
| 2 | `docs/phieu/P-M21-timeline-phan-canh-co-neo.md` | Bất biến | 27–35 | 382 |
| 3 | `crates/lilikan-core/src/foundation/n3_editor/anchor.rs` | dòng 1–160 | 1–160 | 491 |
| 4 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 400–470 | 400–470 | 240 |
| 5 | `crates/lilikan-core/src/modules/m04_tl/parts/issues.rs` | dòng 1–58 | 1–58 | 178 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 35–75 | 35–75 | 172 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/core_events.rs` | dòng 40–100 | 40–100 | 235 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/review.rs` | dòng 1–45 | 1–45 | 192 |

## Mục tiêu

Chương 1 có cảnh «Trả kiếm», phần cảnh có neo Bản văn trên đoạn p3, vùng [10, 40). Tác giả thêm chữ ở đầu p3 rồi lưu: neo dời đúng vùng mới, lần gắn `relinked`, không mở việc. Tác giả xóa hẳn đoạn p3 rồi lưu: trong cùng giao dịch lưu, neo có lần gắn `lost`, một hàng `tl_anchor_issues` và một việc Cần xử lý `anchor_relink` mở, sự kiện `tl.anchor_lost` được ghi. Hiện cả hai lần lưu không đụng tới neo.

## Bất biến

1. **Dò ở N3, trong giao dịch lưu.** Khi lượt lưu đổi nội dung (`write_doc`, `content_changed`), N3 so revision cha với revision mới theo ID đoạn cho mọi neo của Doc trong ngữ cảnh đó có lần gắn hiện hành không `lost`. Neo **không bị chạm** (hai đoạn biên còn, chữ trong vùng và dấu biên `boundary_excerpt` không đổi) thì giữ nguyên, không ghi gì.
2. **Tự gắn lại khi đủ căn cứ** (17 §6.1): đoạn biên còn và dấu biên của lần gắn cũ xuất hiện **đúng một lần** trong các đoạn biên ở revision mới thì gắn lại qua `anchor::relink` với vị trí mới (`relinked`). Không đủ căn cứ: đoạn biên mất hoặc dấu biên không còn là **mất** (`Lost`); dấu biên xuất hiện nhiều lần là **mơ hồ** (`Ambiguous`).
3. **N3 không gọi mô-đun.** N3 khai một điểm nối theo khuôn `VolumeLifecycleHook`: trait cho phần sở hữu neo nhận báo (neo, lần gắn gốc, `Lost`/`Ambiguous`) trong cùng giao dịch, kèm cách hỏi phần đó có đang nhận dò ở phạm vi này không. N3 chỉ báo neo có `owner_part` khớp điểm nối đã đăng ký; không có điểm nối khớp thì không đổi neo đó. Lỗi của điểm nối làm quay lui cả lượt lưu.
4. **M4 cài điểm nối:** với mỗi neo bị báo, gọi `parts::issues::report(…, problem, now)` cho mọi phần cảnh đang trỏ lần gắn đó (để có lần gắn `lost` theo P-M21 Bất biến 4 và trả việc đang mở khi báo lặp), ghi việc `anchor_relink` (danh mục `[review_item]`, chủ `m04_tl`, khóa `anchor:<anchor_id>`, đích là cảnh) qua hàm ghi việc của N2, và thêm sự kiện `tl.anchor_lost` (phiên bản 1) qua `append_core_event`. Tất cả trong giao dịch lưu.
5. **Timeline tắt** (`tl.lin` tắt ở Truyện): điểm nối của M4 trả «không nhận», N3 không đổi neo của M4, không mở việc. Bắt kịp khi bật lại không thuộc phiếu này.
6. Lưu lặp cùng `op_id` (trả lại revision cũ) và lưu không đổi nội dung không dò lại. Lưu hai lần liên tiếp cùng làm mất một neo chỉ có một việc mở.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Sửa đoạn khác, không chạm p3 | neo không đổi, không ghi gì |
| 2 | Thêm chữ ở đầu p3, ngoài vùng neo | lần gắn mới `relinked` đúng vùng dời, không mở việc |
| 3 | Xóa đoạn p3 | lần gắn `lost`, một hàng `tl_anchor_issues` `lost`, một việc `anchor_relink`, một sự kiện `tl.anchor_lost`, cùng giao dịch lưu |
| 4 | Sửa chữ bên trong vùng neo (dấu biên không còn) | như ca 3 |
| 5 | Dán thêm một bản sao của đoạn có vùng neo vào cùng đoạn (dấu biên xuất hiện hai lần) | `Ambiguous`: hàng `ambiguous`, việc `anchor_relink` |
| 6 | Lưu lần hai sau ca 3, vẫn thiếu p3 | không thêm việc, không thêm lần gắn `lost` |
| 7 | `tl.lin` tắt, xóa p3 | neo không đổi, không việc |
| 8 | Hai phần cảnh cùng trỏ một lần gắn, xóa đoạn | mỗi phần một hàng `tl_anchor_issues`, một việc `anchor_relink` cho neo |
| 9 | Điểm nối trả lỗi | lượt lưu quay lui, revision không ghi |
| 10 | Lưu lặp cùng `op_id` sau ca 3 | không dò lại, không ghi thêm |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (dò neo khi lưu, điểm nối, bộ thử), `crates/lilikan-core/src/modules/m04_tl/` (cài điểm nối, bộ thử), `crates/lilikan-core/src/foundation/n2_library/review.rs` (hàm ghi việc `anchor_relink`; nếu [P-M35](P-M35-codec-goi-timeline.md) đã gộp hàm này thì dùng lại, phiếu gộp sau không thêm hàm thứ hai), `src-tauri/src/editor.rs` (truyền điểm nối của M4 vào lượt lưu; không nghiệp vụ). Phiếu chạm ba phần: ghi lý do trong PR.

## Hợp đồng

- Không đổi lệnh, không migration. Dùng mã có sẵn: `anchor_relink`, `tl.anchor_lost`, `lost`/`ambiguous` của `tl_anchor_issues`.
- Payload `tl.anchor_lost`: `{anchor_id, binding_no, scene_ids, problem}`; nêu trong Bàn giao để TL ghi vào danh mục nếu cần.
- Dò chỉ dùng hai revision và dữ liệu neo (ID đoạn, offset Unicode scalar, `boundary_excerpt`); không cần bản đồ sửa của ProseMirror ở v0 (17 §6.1 «thử theo ID đoạn trước, rồi so dấu vùng»).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; Doc bản văn cỡ Chương tiểu thuyết, neo trên một hoặc hai đoạn, chữ tiếng Việt NFC và NFD.
- Ngoài miền: dò theo bản đồ sửa của editor; neo trải nhiều Doc; tự gắn lại khi đoạn biên đã đổi ID (tách, gộp đoạn): coi là mất; bắt kịp sau khi bật lại `tl.lin`.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Dò ở N3 và điểm nối
- [x] M4 cài điểm nối, nối adapter
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Bắt kịp khi bật lại `tl.lin` (cần ghi mốc đã kiểm theo Doc; phiếu sau); dùng bản đồ sửa của editor; neo của mô-đun khác (M6, M7 khi có); giao diện Cần xử lý; lệnh Tauri mới.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 8/8 mục phiếu và 1/1 mục Rust. Đã rà mọi quyết định trên [PR #486](https://github.com/nguyenvanhoang0/Lilikan/pull/486). Đọc thêm checklist tự duyệt, chữ ký và fixture N3/M4, DDL neo/cảnh/việc, đoạn sinh danh mục và cấu hình CI để viết ca, kiểm rollback và xử lý xung đột tệp sinh.
- **Đã xong** Dò neo ở giao dịch lưu N3, chuyển con trỏ phần cảnh khi tự gắn lại và giữ lần gắn gốc khi mất hay mơ hồ. Neo dùng chung ghi một lần `lost`, một việc Timeline cho mỗi phần/vai, một việc N2 cho cảnh có UUID nhỏ nhất và một sự kiện với đủ UUID cảnh đã sắp thứ tự.
- **Danh mục** TL cho phép thêm một mục `tl.anchor_lost` ở `[event_kind]` và tệp TypeScript sinh ra trong chính PR này. Giữ mục `[rule]` và payload v1 gồm `anchor_id`, `binding_no`, `scene_ids`, `problem`. [Quyết định của TL](https://github.com/nguyenvanhoang0/Lilikan/pull/486#issuecomment-7897414247)
- **Kiểm** Mã cũ có 8 ca đỏ đúng hành vi và 3 ca hồi quy xanh. Hiện 14 ca lưu neo đạt, gồm chèn NFD 3 scalar qua hai đoạn, cô lập ngữ cảnh, Timeline tắt, lưu không đổi, gửi lại và lỗi sau khi đã ghi việc N2 lẫn sự kiện. Đọc từ kết nối khác xác nhận rollback đầu Doc, revision, lần gắn, việc và sự kiện. `cargo test` đạt 1.316 ca với 3 ca được đánh dấu bỏ qua. Clippy, định dạng, DDL, hợp đồng, `tools/check_*.py` và ba lệnh pnpm đạt.
- **Còn mở** Duyệt độc lập. Việc bắt kịp khi bật lại Timeline thuộc phiếu sau.
- **Tiêu hao** Số phiên 3. Chưa có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án.** Các câu hỏi của P-A47 đã được chốt trên PR.
