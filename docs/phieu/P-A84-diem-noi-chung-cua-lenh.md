# P-A84 · Điểm nối chung: lệnh dời, Lưu trữ, khôi phục báo cho mọi mô-đun

- **Tạo lúc** 2026-12-29 07:00 (UTC+07:00)
- **Ảnh hưởng đến** lệnh Tauri của Lịch, Mệnh đề, Dữ kiện theo mốc ([P-E39](P-E39-lenh-tauri-lich.md), [P-E41](P-E41-lenh-tauri-menh-de.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)); [P-E04](P-E04-noi-bo-cong-cu.md).
- **Bản sửa của** Không có. Viết theo mô phỏng [#1080](https://github.com/nguyenvanhoang0/Lilikan/pull/1080), câu 1 đến 3 (TL 29/12): ba phiếu lệnh cùng cần, làm riêng thì sửa trùng tệp. **Bản đầu**: TL kiểm lại số dòng khi P-A81 đã vào `main`. TL sửa 29/12 08:15 theo [báo cáo định kỳ 7:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0730.md), mục 2, 3.

- **Làn** A · **Bước** Đợt 4 (lệnh) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N2) · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A81](P-A81-hoan-tac-khoi-phuc-quyen.md) (cùng đổi `vault_archive`); **Mở khóa** [P-E39](P-E39-lenh-tauri-lich.md), [P-E41](P-E41-lenh-tauri-menh-de.md), [P-E43](P-E43-lenh-tauri-du-kien-theo-moc.md)

## Mục lục đọc

**8 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A84`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 393–415 | 393–415 | 100 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/archive_commands.rs` | dòng 84–165 | 84–165 | 298 |
| 3 | `crates/lilikan-core/src/modules/m04_tl/commands.rs` | dòng 430–490 | 430–490 | 202 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/narrative.rs` | dòng 40–68 | 40–68 | 109 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/places.rs` | dòng 180–196 | 180–196 | 57 |
| 6 | `crates/lilikan-core/src/modules/m07_facts/shift.rs` | dòng 1–60 | 1–60 | 214 |
| 7 | `src-tauri/src/library.rs` | dòng 55–110 | 55–110 | 113 |
| 8 | `src-tauri/src/vault.rs` | dòng 250–290 | 250–290 | 205 |

## Mục tiêu

Cửa sổ thật đưa cảnh 20.4, Chương 12, rồi cả Quyển 2 vào Lưu trữ và khôi phục. Mỗi mô-đun đã đăng ký nhận đúng một lần báo cho mỗi việc, trong cùng giao dịch; hôm nay `vault_archive`, `vault_restore` và ba lệnh cảnh gọi lõi với danh sách rỗng nên không mô-đun nào biết.

## Bất biến

1. **Một danh sách ở một chỗ.** Adapter có một tệp giữ mọi điểm nối; lệnh nào dời, Lưu trữ, khôi phục, xóa Chương, Quyển, cảnh cũng lấy từ đó. Thêm mô-đun là thêm một dòng.
2. **Cùng giao dịch.** Điểm nối lỗi thì cả lượt quay lui, mã lỗi đi nguyên.
3. **Một việc, một lần báo.** Gửi lại cùng `op_id` không báo lần nữa.
4. **Lệnh đọc đi đường chỉ đọc.** Hàm đọc của M5, M6, M7 nhận `&Transaction`; kho chỉ đọc vẫn gọi được, không mượn đường ghi.
5. **Xét lại cả kho** là một hàm chung, chạy sau khi nhập gói và sau khi bật lại công cụ. Chạy hai lần cho cùng kết quả.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu với điểm nối ghi lại lời gọi | mỗi việc một lần, đúng loại, đúng ID |
| 2 | Dời Chương trong Quyển, sang Quyển khác; dời cảnh | như ca 1 |
| 3 | Xóa Quyển, Lưu trữ cả Quyển, hoàn tác khôi phục Quyển (P-A81); hoàn tác xóa thử ở lõi, lệnh của nó thuộc [P-A83](P-A83-xem-truoc-khi-luu-tru.md) | như ca 1 |
| 4 | Điểm nối trả lỗi | lượt quay lui, Chương vẫn chỗ cũ, mã lỗi đi nguyên |
| 5 | Gửi lại cùng `op_id` | không báo lần hai |
| 6 | Mệnh đề có lượt ở cảnh 20.4 (bộ thử dựng), Lưu trữ cảnh qua IPC, rồi khôi phục | lượt thành mất cảnh; rồi về như cũ |
| 7 | Đọc bằng `&Transaction` ở kho chỉ đọc | được; cố ghi trong đó thì lỗi |
| 8 | Nhập gói rồi xét lại; xét lại lần nữa | giờ, lượt, dữ kiện đúng chỗ mới; lần hai không ghi |
| 9 | Tắt Mệnh đề, Lưu trữ cảnh | theo luật của từng mô-đun khi tắt; không lỗi |
| 10 | Nhập gói có dữ kiện ở Chương đang Lưu trữ; xét lại hai lần | đúng một việc Cần xử lý; lần hai không ghi |
| 11 | Dời cảnh làm mệnh đề mất chỗ | việc mang giờ của lượt dời |

## Phạm vi sửa

`src-tauri/src/` (tệp mới `module_hooks.rs`; `library.rs`, `timeline.rs`, `import_export.rs`, `vault.rs`) và bộ thử adapter; `n1_vault/storage/mod.rs`: chỉ nới `read_transaction` thành `pub(crate)`; `n2_library/archive_commands.rs`; `m04_tl/commands.rs`; `m07_facts/shift.rs` (một hàm xét lại) và bộ thử (làn D, phiếu cho phép); bộ thử. Không migration, không lệnh mới, không sửa luật của mô-đun nào.

## Hợp đồng

- `vault_archive`, `vault_restore` và ba hàm lệnh cảnh (`tl_scene_move`, `tl_scene_archive`, `tl_scene_restore`) nhận danh sách điểm nối; gọi các bản `_with_hooks` đã có của N2 và M4. Ba chỗ dễ sót:
  - `lib_volume_delete` nay gọi `lib_volume_delete_with_hooks`, chỉ báo cho điểm nối của Quyển. Đổi sang `lib_volume_delete_with_narrative_hooks` để M6, M7 cũng được báo khi Lưu trữ cả Quyển.
  - `lib_chapter_move` gọi bản không điểm nối. Đổi sang `lib_chapter_move_with_hooks`.
  - `tl_scene_move` ở M4 không nhận giờ và truyền số 0: thêm `now`, nếu không việc ở Cần xử lý mang giờ năm 1970.
- Danh sách chung có ba nhóm: `NarrativeChangeHook`, `VolumeLifecycleHook`, `SceneChangeHook`. Đăng ký ngay những mô-đun đã có điểm nối trên `main`: M1, M4 (`VolumeLifecycleHook`), `PropositionPlaces` của M6, `FactsShift` của M7. Của M5 thêm khi [P-M89](P-M89-gio-cua-canh.md) đã có.
- Hàm xét lại cả kho đặt cạnh `fill_wiki_defaults`, gọi ở cùng chỗ sau khi nhập gói: từng ngữ cảnh, gọi `recalculate` của M6 và hàm tương ứng của M7; của M5 nối khi P-M89 đã có. M7 chưa có hàm này (`refresh` chỉ tính lại việc đang có): thêm ở `shift.rs` một hàm công khai xét mọi bản ghi còn dùng của một ngữ cảnh, đọc mạch kể một lần. [P-E04](P-E04-noi-bo-cong-cu.md) gọi nó sau khi bật lại công cụ.
- Bộ thử có một ca quét mã: ngoài tệp chung, adapter không gọi hàm nào của N2, M4 mà hàm đó có bản `_with_hooks`. Tìm «danh sách rỗng» thì không bắt được `lib_chapter_move`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện 3.000 Chương, 1.000 mệnh đề.
- **Ngoài miền:** lệnh ghi của M5, M6, M7; điểm nối lúc lưu bản văn (đã có ở `Editor`).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, đỏ trước khi sửa; ca 9 hồi quy.
- [ ] Bộ thử Lưu trữ, khôi phục, dời sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; lệnh mới.

## Bàn giao

Điền trước khi mở PR.
