# P-G33 · Lấy lại Quyển vừa cất: hồ sơ, ý tưởng, cảnh dự kiến về lại Quyển (lõi)

- **Tạo lúc** 2026-12-30 14:30 (UTC+07:00)
- **Ảnh hưởng đến** Lưu trữ, Wiki, Ý tưởng, Timeline.
- **Bản sửa của** Không có. Câu hỏi 1 của [đối chiếu mục đích 30/12 13:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1311-luu-tru-xoa.md). Chủ dự án chốt 30/12 14:09 theo đề xuất, thay Bất biến 4 (câu cuối) của [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md) và ca 6 của [P-A32](P-A32-diem-noi-vong-doi-quyen.md). TL sửa 30/12 theo mô phỏng [#1431](https://github.com/nguyenvanhoang0/Lilikan/pull/1431). TL sửa 30/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1430.md). TL chốt 30/12 theo mô phỏng vòng 2 [#1439](https://github.com/nguyenvanhoang0/Lilikan/pull/1439).

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N2) · **Mô phỏng** #1439 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-A32](P-A32-diem-noi-vong-doi-quyen.md), [P-A60](P-A60-luu-tru-chuong-va-bao-mo-dun.md), [P-M87](P-M87-ho-so-wiki-theo-quyen.md) đã gộp); **Mở khóa** [P-A95](P-A95-hai-lua-chon-khi-xoa-luu-tru-quyen.md)

## Mục lục đọc

**11 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G33`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/volume_lifecycle.rs` | dòng 1–108 | 1–108 | 490 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/volume_undo.rs` | dòng 1–202 | 1–202 | 643 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/volume_lifecycle.rs` | dòng 15–130 | 15–130 | 387 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/placement.rs` | dòng 120–214 | 120–214 | 327 |
| 5 | `crates/lilikan-core/src/modules/m01_idea/placement.rs` | dòng 80–160 | 80–160 | 283 |
| 6 | `crates/lilikan-core/src/foundation/n2_library/volume.rs` | dòng 290–336 | 290–336 | 129 |
| 7 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 178–228 | 178–228 | 120 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 368–461 | 368–461 | 293 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 146–163 | 146–163 | 55 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/volume_restore_items.rs` | dòng 38–123 | 38–123 | 268 |
| 11 | `src-tauri/src/library.rs` | dòng 582–587 | 582–587 | 18 |

## Mục tiêu

Quyển 2 có sáu Chương, hai hồ sơ riêng, ba ý, bốn cảnh dự kiến. Bấm nhầm «Lưu trữ cả Quyển» rồi Hoàn tác, hoặc tuần sau vào Lưu trữ khôi phục: mọi thứ đứng lại đúng Quyển 2. Nay chỉ Chương và bản thảo về, còn hồ sơ, ý, cảnh dự kiến nằm lại ở Truyện.

## Bất biến

1. Lúc Quyển đang ở Lưu trữ, hồ sơ, ý, cảnh dự kiến của nó vẫn dùng được ở Truyện, như nay.
2. Lấy lại Quyển thì chỉ trả những mục **chưa bị dời tiếp**; mục tác giả đã đưa sang chỗ khác giữ chỗ mới.
3. Mỗi lượt trả đúng các mục do **lượt cất đó** dời, không trả mục của lượt khác.
4. Lấy lại Quyển và trả mục nằm trong một giao dịch.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, Hoàn tác ngay; khôi phục sau khi mở lại kho | như Mục tiêu; cảnh giữ khóa xếp và Arc |
| 2 | Trong lúc cất, một cảnh dời sang Quyển 3, một ý đưa vào Lưu trữ | cảnh ở lại Quyển 3; ý về Quyển 2, vẫn ở Lưu trữ |
| 2b | Trong lúc cất, một ý sang Quyển 3 rồi trở về Truyện | ở lại Truyện: tác giả đã tự đặt chỗ |
| 3 | Một cảnh được gắn vào Chương trong lúc cất, hoặc không còn là dự kiến | giữ chỗ mới. Trên `main` chưa có lệnh đổi `planning_code` sang `written`: phần đó dựng bằng SQL như `m04_tl/tests.rs` dòng 1206 |
| 4 | Cất, lấy lại, cất lần hai, lấy lại | mỗi lượt đúng tập của nó |
| 4b | Cất, khôi phục, hoàn tác lượt khôi phục, khôi phục lại | đủ như đầu; hồ sơ hay ý vừa dời đi không chặn lượt hoàn tác |
| 5 | Kho cũ: Quyển cất trước phiếu này | như nay, ba loại ở lại Truyện, không lỗi: lượt cũ không biết mục nào đã dời tiếp |
| 6 | Sao lưu, phục hồi khi Quyển đang ở Lưu trữ, rồi khôi phục | gói không mang lịch sử cấu trúc: Quyển và Chương về, ba loại kia ở Truyện; không lỗi |
| 7 | Timeline hay Wiki đang tắt | vẫn trả về Quyển |
| 8 | Gửi lại cùng `op_id`; một điểm nối trả lỗi | một lượt; cả lượt quay lui |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/`; điểm nối vòng đời Quyển ở `m01_idea/`, `m02_wiki/`, `m04_tl/`; bộ thử; `src-tauri/src/library.rs` (`vault_restore` truyền điểm nối của ba mô-đun; thiếu chỗ này thì app thật không trả gì), `src-tauri/src/tests/wiki_volumes.rs`, bộ thử của `n4_versions/` (chữ ký `restore_volume`); `app/src/lib/features/archive/vi.json`, `app/tests/archive.spec.js` (câu báo thành «Hồ sơ, ý tưởng và cảnh dự kiến của Quyển chuyển lên Truyện; khôi phục Quyển thì chúng về lại.», giữ nguyên câu sau về cảnh neo). Dòng trỏ ở P-A32, P-A60 do TL ghi khi đóng phiếu. Không migration, không lệnh mới.

## Hợp đồng

- Dùng lại đường của hoàn tác xóa Quyển: lượt cất ghi mục đã dời vào lịch sử cấu trúc, `VolumeLifecycleAction` có thêm một hành động trả về khi khôi phục.
- Lượt cất nay **đã ghi đủ** mục đã dời (`volume.rs`, `narrative.rs`), chưa ghi dấu «đã dời tiếp». Lượt cất mới (`VolumeLifecycleAction::Archive`) ghi sẵn `moved_again: false` ở từng mục; lượt **xóa** Quyển giữ như nay, không ghi khóa này, vì `volume_undo.rs` dòng 177 chỉ nhận mục chưa có khóa; thiếu khóa này là lượt cũ, bỏ qua (ca 5). Câu đánh dấu nay chỉ khớp khi khóa **chưa có**: với lượt cất phải khớp cả `false`.
- `invalidate_volume_undo_placement` nhận thêm lượt `volume_archive`, và với lượt đó **không** đòi `undo_of_op_id IS NULL`: cất lại bằng hoàn tác khôi phục cũng ghi `volume_archive` có cột này (ca 4). Trên `main` chưa có lệnh gắn cảnh dự kiến có sẵn vào bản văn; lệnh nào làm việc đó sau này thì gọi hàm này.
- Đọc đúng lượt ở `archive_op_id` của Quyển; không có dòng lịch sử thì trả rỗng, không báo lỗi (ca 5, 6).
- Chỉ trả cảnh còn `planning_code = 'planned'`.
- Phép so khi hoàn tác khôi phục (`volume_restore_items.rs`) vẫn chỉ xét Chương và bản thảo.
- #1296 sửa cùng các tệp `n2_library/`, `library.rs`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** chọn cho mục đi theo vào Lưu trữ (P-A95).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1 đỏ ở cả ba mô-đun trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1458 đã duyệt Đạt.

## Không làm

Đổi hộp Lưu trữ.

## Bàn giao

- **Đã đọc:** 11/11 mục của phiếu, 12/12 mục `bat-dau`, 1/1 mục `ma-rust`. Ngoài mục lục: `narrative.rs` dòng 1–368 (đường `apply` và gửi lại), `archive_commands.rs` dòng 60–345, `m04_tl/scene.rs` dòng 285–335 (chỗ gọi dấu dời tiếp), mô phỏng #1431, #1439.
- **Trạng thái:** `cho_duyet`, PR #1458. CI chưa chạy xong lúc ghi, nên ô cuối của Nghiệm thu để trống.
- **Đã làm:** `VolumeLifecycleAction::Restore`; `restore_volume`, `vault_restore` nhận điểm nối Quyển và gọi chúng sau khi Quyển đã rời Lưu trữ, trong cùng giao dịch. Lượt cất ghi `moved_again: false`; `previous_placements` dùng chung cho hoàn tác xóa (khóa chưa có) và khôi phục (khóa bằng `false`). `invalidate_volume_undo_placement` nhận thêm `volume_archive`, kể cả lượt cất sinh ra từ hoàn tác khôi phục. Hoàn tác khôi phục chỉ so Chương và bản thảo. Câu ở hộp Lưu trữ đổi như phiếu.
- **Ca đỏ → xanh:** 13 ca đỏ trên mã cũ (11 ở lõi, 2 ở `src-tauri`), hồi quy ca 5, 6. Gỡ tạm từng điều kiện mới (sáu kiểu) thì đúng ca của nó đỏ lại.
- **Sửa kỳ vọng cũ:** `undo_volume_restore_ipc` (P-A81) và `archiving_a_volume_releases_its_profiles` (P-M87) khẳng định ba loại ở lại Truyện sau khôi phục, trái quyết định 30/12; `every_archive_and_restore_is_reported_once` (P-A84) nay có thêm lời báo `volume restore`.
- **Ngoài Phạm vi sửa:** `src-tauri/src/tests.rs`, `src-tauri/src/tests/module_hooks.rs`, chỉ là bộ thử, vì lý do trên.
- **Hình:** chỉ đổi một câu chữ, không đổi khối nào, nên không lập nợ hình.
- **Chạm #1296** ở `n2_library/` và `library.rs`: bên gộp sau lấy `main`. Lời gọi `restore_volume`, `vault_restore` mới cần thêm đối số điểm nối.
- **Điểm nối:** lệnh gắn cảnh có sẵn vào bản văn sau này gọi `invalidate_volume_undo_placement`.
- **Câu hỏi cho TL:** cảnh tạo từ vùng chọn của Chương trên `main` vẫn mang `planning_code = 'planned'`, nên khôi phục cũng trả nó về Quyển cùng Chương của nó. Tôi giữ vậy vì khớp Mục tiêu; đúng ý chứ?
- **Tiêu hao:** 1 phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 30/12):** PR #1458 đã gộp vào `main` qua PR ghép #1500. Cảnh từ vùng chọn được trả về cùng Chương: đúng ý. Mục Nên sửa sang P-F77.
