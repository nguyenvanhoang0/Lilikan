# P-A47 · Soạn thảo: dò neo bị chạm khi lưu Doc và mở việc Cần gắn lại

- **Tạo lúc** 2026-12-20 20:20 (UTC+07:00)
- **Ảnh hưởng đến** [P-M21](P-M21-timeline-phan-canh-co-neo.md) (đã gộp; mục Không làm «để phiếu bên dò neo sau» là phiếu này), [P-A33](P-A33-neo-van-ban-tao-doc-gan-lai.md) (đã gộp; «không tự dò neo khi lưu Doc»), [P-M35](P-M35-codec-goi-timeline.md) (cùng hàm ghi việc `anchor_relink`), P-M22, P-B43 (dự kiến), 15 §4 bước 7C, 17 §6.1.
- **Bản sửa của** Không có. Báo cáo định kì 16:30 ngày 20/12 mục 🟠 2 ([#409](https://github.com/nguyenvanhoang0/Lilikan/pull/409)): phần còn lại của 7C chưa có phiếu; M4 chỉ nhận báo từ bên gọi nên sửa Chương làm phần cảnh trỏ sai chữ mà không mở việc nào. Chủ dự án đồng ý mở phiếu 20/12 20:10.

- **Làn** A · **Bước** Đợt 3 (7C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Trạng thái** xong · **Nhận** linhLan22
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

1. **Dò ở N3, trong cùng giao dịch ghi Doc.** Khi lượt lưu (`write_doc`) hoặc khôi phục mốc (`Editor::with_restore`) ghi revision có nội dung đổi, N3 so lần gắn hiện hành không `lost` với revision mới theo ID đoạn, trong đúng Doc và ngữ cảnh. Neo **không bị chạm** khi hai đoạn biên còn và chữ tại vùng theo offset cũ vẫn khớp dấu biên `boundary_excerpt`. Khi đó giữ nguyên lần gắn dù dấu ấy còn xuất hiện ở vị trí khác.
2. **Tự gắn lại khi đủ căn cứ** (17 §6.1): đoạn biên còn và dấu biên của lần gắn cũ xuất hiện **đúng một lần** trong các đoạn biên ở revision mới thì gắn lại qua `anchor::relink` với vị trí mới (`relinked`). Không đủ căn cứ: đoạn biên mất hoặc dấu biên không còn là **mất** (`Lost`); dấu biên xuất hiện nhiều lần là **mơ hồ** (`Ambiguous`).
3. **N3 không gọi mô-đun.** N3 khai một điểm nối theo khuôn `VolumeLifecycleHook`: trait cho phần sở hữu neo nhận báo (neo, lần gắn gốc, lần gắn mới hoặc `Lost`/`Ambiguous`) trong cùng giao dịch, kèm cách hỏi phần đó có đang nhận dò ở phạm vi này không. N3 chỉ báo neo có `owner_part` khớp điểm nối đã đăng ký; không có điểm nối khớp thì không đổi neo đó. Lỗi của điểm nối làm quay lui cả lượt lưu.
4. **M4 cài điểm nối:** khi tự gắn lại, chuyển mọi vai của phần cảnh đang trỏ lần gắn gốc sang lần gắn mới. Với mỗi neo được báo mất hoặc mơ hồ, gọi `parts::issues::report(…, problem, now)` cho mọi phần cảnh đang trỏ lần gắn đó (để có lần gắn `lost` theo P-M21 Bất biến 4 và trả việc đang mở khi báo lặp), ghi việc `anchor_relink` (danh mục `[review_item]`, chủ `m04_tl`, khóa `anchor:<anchor_id>`, đích là cảnh) qua hàm ghi việc của N2, và thêm sự kiện `tl.anchor_lost` (phiên bản 1) qua `append_core_event`. Tất cả trong giao dịch ghi Doc, theo điều kiện bật tắt ở Bất biến 5.
5. **Timeline tắt** (`tl.lin` tắt ở Truyện): vẫn dò, tự gắn lại và ghi lần `lost` cùng hàng `tl_anchor_issues` theo P-M21 Bất biến 6. Khi tắt thì bỏ việc `anchor_relink` của N2 và sự kiện `tl.anchor_lost`. Việc bắt kịp khi bật lại thuộc phiếu sau.
6. Gửi lại lượt lưu hoặc khôi phục cùng `op_id` trả revision đã ghi. Lượt nội dung không đổi và lượt gửi lại bỏ qua phép dò. Lưu hai lần liên tiếp cùng làm mất một neo chỉ có một việc mở.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Sửa đoạn khác, không chạm p3 | neo không đổi, không ghi gì |
| 2 | Thêm chữ ở đầu p3, ngoài vùng neo | lần gắn mới `relinked` đúng vùng dời, không mở việc, mọi vai ở phần cảnh chuyển sang lần mới và không còn hàng `tl_scene_parts` trỏ lần cũ |
| 3 | Xóa đoạn p3 | lần gắn `lost`, một hàng `tl_anchor_issues` `lost`, một việc `anchor_relink`, một sự kiện `tl.anchor_lost`, cùng giao dịch lưu |
| 4 | Sửa chữ bên trong vùng neo (dấu biên không còn) | như ca 3 |
| 5 | Dán bản sao vào cùng đoạn, tạo hai vị trí khớp dấu biên | Nếu dấu tại vùng cũ vẫn khớp thì giữ neo và không ghi thêm. Nếu vùng cũ khác dấu thì `Ambiguous`: hàng `ambiguous`, việc `anchor_relink` khi Timeline bật |
| 6 | Lưu lần hai sau ca 3, vẫn thiếu p3 | không thêm việc, không thêm lần gắn `lost` |
| 7 | `tl.lin` tắt, xóa p3 | một lần `lost`, một hàng `tl_anchor_issues`, không sự kiện và không việc N2. Bật lại giữ hàng Timeline đang mở |
| 8 | Hai phần cảnh cùng trỏ một lần gắn, xóa đoạn | mỗi phần một hàng `tl_anchor_issues`, một việc `anchor_relink` cho neo |
| 9 | Điểm nối trả lỗi | lượt lưu quay lui, revision không ghi |
| 10 | Lưu lặp cùng `op_id` sau ca 3 | không dò lại, không ghi thêm |
| 11 | Khôi phục mốc cũ thật sự thiếu p3 | như ca 3, trong giao dịch khôi phục. Điểm nối lỗi làm quay lui như ca 9, gửi lại giữ kết quả như ca 10 |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (dò neo trong lưu và khôi phục, điểm nối, bộ thử), `crates/lilikan-core/src/modules/m04_tl/` (cài điểm nối, bộ thử), `crates/lilikan-core/src/foundation/n2_library/review.rs` (hàm ghi việc `anchor_relink`; nếu [P-M35](P-M35-codec-goi-timeline.md) đã gộp hàm này thì dùng lại, phiếu gộp sau không thêm hàm thứ hai), `crates/lilikan-core/src/foundation/n4_versions/restore.rs` (truyền revision mới có nội dung đổi và thời điểm khôi phục cho N3), `src-tauri/src/editor.rs` (truyền điểm nối của M4 vào lượt lưu; không nghiệp vụ). Phạm vi được bổ sung theo quyết định TL 21/12. [Đính chính của TL](https://github.com/nguyenvanhoang0/Lilikan/pull/486#issuecomment-7898010187)

## Hợp đồng

- Không đổi lệnh, không migration. Dùng mã có sẵn: `anchor_relink`, `tl.anchor_lost`, `lost`/`ambiguous` của `tl_anchor_issues`.
- Payload `tl.anchor_lost`: `{anchor_id, binding_no, scene_ids, problem}`; nêu trong Bàn giao để TL ghi vào danh mục nếu cần.
- Dò dùng revision mới và dữ liệu của lần gắn hiện hành (ID đoạn, offset Unicode scalar, `boundary_excerpt`); không cần bản đồ sửa của ProseMirror ở v0 (17 §6.1 «thử theo ID đoạn trước, rồi so dấu vùng»).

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

- [x] Mười một ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh (PR #486, Hà Đạt vòng 2, CI 5/5 sau hai lần chạy lại b33, gộp `dc65e08` 21/12).

## Không làm

Bắt kịp khi bật lại `tl.lin` (cần ghi mốc đã kiểm theo Doc; phiếu sau); dùng bản đồ sửa của editor; neo của mô-đun khác (M6, M7 khi có); giao diện Cần xử lý; lệnh Tauri mới.

## Bàn giao

- **Đã đọc** 12/12 mục bắt đầu, 5/5 mục tiếp tục, 6/6 mục sửa góp ý, 8/8 mục phiếu và 1/1 mục Rust. Đã rà báo cáo vòng 1 và các quyết định trên PR. Đọc thêm đường khôi phục N4, chữ ký tạo phiên bản và fixture Workspace để tái hiện B1–B3. [Quyết định vòng 1](https://github.com/nguyenvanhoang0/Lilikan/pull/486#issuecomment-7904306095)
- **Đã xong** Tại `5ea74b9d`, dò so lần gắn hiện hành với revision mới. Dấu tại vùng cũ còn khớp thì giữ neo. Tự gắn lại chuyển mọi vai phần cảnh sang lần mới. Timeline tắt vẫn ghi dấu mất và việc Timeline, hoãn việc N2 và sự kiện. `with_restore` dò bằng điểm nối đăng ký trong cùng giao dịch. N4 chuyển revision mới có nội dung đổi và thời điểm ghi để N3 phân biệt lượt ghi thật với gửi lại và nội dung y nguyên. Nhập `main` và chạy bộ sinh để xử lý xung đột TypeScript.
- **Danh mục** TL cho phép mục `tl.anchor_lost` ở `[event_kind]` và TypeScript sinh ra. Payload v1 gồm `anchor_id`, `binding_no`, `scene_ids`, `problem`. [Quyết định của TL](https://github.com/nguyenvanhoang0/Lilikan/pull/486#issuecomment-7897414247)
- **Kiểm** `cargo test -p lilikan-core modules::m04_tl::tests::anchor_save` tái hiện 5 lỗi trước sửa. Sau sửa 21 ca đạt, gồm rollback khôi phục sau khi đã ghi việc và sự kiện, gửi lại, cả hai vai phần cảnh và hai vị trí dán. `python3 tools/quick_check.py` đạt 11/11, gồm bộ thử Rust đầy đủ, Clippy, DDL và pnpm. Kiểm hợp đồng đạt 337 mục.
- **Còn mở** Duyệt vòng 2. Việc bắt kịp khi bật Timeline có phiếu riêng.
- **Tiêu hao** Số phiên 4. Chưa có số đo hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án.** Các câu hỏi của vòng 1 đã được chốt trên PR.
