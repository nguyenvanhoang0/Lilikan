# P-E05 · Tạo hồ sơ Wiki, đổi tên, tên khác, nhãn và Lưu trữ trên kho thật

- **Tạo lúc** 2026-12-25 17:50 (UTC+07:00)
- **Ảnh hưởng đến** danh sách và trang hồ sơ Wiki; phiếu nối trang soạn hồ sơ (dự kiến).
- **Bản sửa của** Không có. Phiếu nối đầu tiên có ghi của Wiki: dùng bảy lệnh đã có từ [P-B42](P-B42-lenh-tauri-wiki.md), nên không phải chờ lõi. Mục và trường ở [P-M81](P-M81-lenh-ghi-muc-va-truong-wiki.md); chủ dự án đồng ý 25/12 17:46.

- **Làn** B · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) (cùng thư mục, cùng trang hồ sơ); **Mở khóa** phiếu nối trang soạn hồ sơ (dự kiến)

## Mục lục đọc

**11 mục · khoảng 4.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E05`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 88–133 | 88–133 | 123 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 300–440 | 300–440 | 403 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/commands.rs` | dòng 440–576 | 440–576 | 376 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/profile/names.rs` | dòng 24–170 | 24–170 | 594 |
| 5 | `app/src/lib/features/wiki-edit/ProfileEditor.svelte` | dòng 45–130 | 45–130 | 328 |
| 6 | `app/src/lib/features/wiki-edit/profile.ts` | dòng 90–222 | 90–222 | 494 |
| 7 | `app/src/lib/features/wiki-usage/RenameDialog.svelte` | dòng 1–138 | 1–138 | 402 |
| 8 | `app/src/lib/features/wiki-usage/ArchiveDialog.svelte` | dòng 1–63 | 1–63 | 169 |
| 9 | `app/src/lib/features/wiki-usage/UsageDialog.svelte` | dòng 1–110 | 1–110 | 395 |
| 10 | `docs/phieu/P-B66-wiki-tao-va-soan-ho-so.md` | dòng 42–60 | 42–60 | 702 |
| 11 | `docs/phieu/P-B47-noi-danh-sach-va-trang-ho-so-wiki.md` | dòng 33–55 | 33–55 | 540 |


## Mục tiêu

Trong app thật, ở Thư viện › Wiki tác giả bấm «+ Tạo hồ sơ», chọn «Mùa gió chướng», gõ «Hạnh», gắn nhãn Nhân vật. Hồ sơ mở ra, thêm tên khác «Hạt». Hôm sau đổi tên thành «Hạnh Bến Gió»: tên cũ thành tên khác, tìm «hạnh» vẫn ra. Lưu trữ rồi Hoàn tác. Gõ «Ông Sáu» khi tạo hồ sơ mới thì được báo tên đã có.

## Phạm vi sửa

`app/src/lib/features/wiki-browse/` (nơi P-B47 đăng ký màn thật), `app/src/lib/bridge/`, cầu mẫu, `app/tests/`. Thành phần dùng cho cả hai màn thì dời sang `app/src/lib/features/wiki-browse/`, không để hai thư mục tính năng import nhau. Bản mẫu của P-B66, P-B67 giữ nguyên hành vi. Không đổi Rust, không lệnh mới.

## Thiết kế

`docs/thiet-ke/bang/` A15 mục 1, A20 mục 2, A23 mục 3. Khung tạm; phần hình đã có ở P-B65, P-B66, P-B67.

## Hợp đồng

- **Tạo:** trang `wiki-new` mở như một tài liệu: ô «Thuộc về» (Dùng chung hoặc từng Truyện; mở từ danh sách đang lọc một Truyện thì chọn sẵn Truyện đó, không lọc thì chọn Truyện mở gần nhất, không có thì Dùng chung), ô tên, nhãn. Theo P-B66: vào danh sách khi ô tên có chữ và nhấn Enter hoặc rời ô; đang có dải trùng tên thì chờ «Vẫn tạo hồ sơ mới»; rời hẳn trang, đổi cửa sổ, đang ghép vần thì không tự tạo. Tạo xong mở trang hồ sơ, thay địa chỉ để Quay lại không về trang trống.
- **`op_id`** cấp một lần cho mỗi lượt tạo; hết hạn chờ thì gửi lại cùng `op_id` nên chỉ có một hồ sơ. Đang gửi thì ô tên khóa.
- **Trùng tên:** `wiki_profile_find` trong đúng phạm vi đã chọn, sau 200 ms ngưng gõ và một lần nữa ngay trước khi tạo; kết quả về trễ của tên cũ bị bỏ. Chỉ báo khi **cả tên** khớp sau `foldVi`, khớp đủ dấu xếp trước. Không tự gộp.
- **Danh sách và trang hồ sơ** nhận lại «+ Tạo hồ sơ», «⋯» mà P-B47 đã ẩn: Đổi tên…, Nhãn…, Tên khác…, Lưu trữ… (Khôi phục khi đang ở Lưu trữ). «Gộp với hồ sơ khác…», «Đổi biểu tượng…», «Soạn» **không** hiện vì chưa nối được.
- **Đổi tên:** lõi luôn giữ tên cũ làm tên khác, nên không có ô chọn «Giữ tên cũ»; hộp ghi câu «Tên cũ vẫn tìm được, nằm ở Tên khác.». «Thay chữ trong bản văn» không hiện vì lõi chưa có (ghi Chỗ lệch). Hoàn tác: đổi về tên cũ rồi gỡ đúng tên khác mà lượt đổi vừa sinh ra; tên khác có từ trước thì giữ.
- **Tên khác…:** hộp danh sách có thêm, sửa, gỡ. Chỉ sửa, gỡ được tên của chính hồ sơ (`aliases`); tên đến từ hồ sơ đã gộp hiện mờ, ghi «từ hồ sơ đã gộp». Thêm mà lõi trả trống thì báo «Trùng tên chính», trả ID có sẵn thì báo «Đã có tên này»; `conflict.state` khi sửa thì báo tại ô.
- **Nhãn…:** chọn nhiều trong danh mục của phạm vi hồ sơ; nhãn đang ẩn chỉ hiện khi hồ sơ đang mang. Bỏ hết nhãn được.
- **Lưu trữ…:** hộp hỏi xác nhận ghi «Hồ sơ rời danh sách. Chỗ đang trỏ tới vẫn giữ và hiện tên cũ.»; **không** ghi số chỗ dùng, vì lõi chưa trả. Có Hoàn tác bằng `wiki_profile_restore`, `op_id` mới.
- **Sau mỗi lượt ghi** đọc lại hồ sơ từ lõi rồi mới vẽ, và báo cho danh sách đang nhớ để hàng đó đổi theo.
- **Wiki tắt, kho chỉ đọc:** nút ghi mờ kèm câu giải thích. Tạo ở Truyện có Wiki tắt thì lõi trả `module.off`: hiện `loi.module.off`, chữ đang gõ còn nguyên.
- `op_id` mới cho mỗi thao tác; mỗi lúc một lượt ghi cho mỗi hồ sơ.

## Miền hỗ trợ

- Trong miền: 5.000 hồ sơ, 500 Truyện; cửa sổ từ 840 px; Telex, VNI; MHT-05, MHT-06.
- Ngoài miền: soạn mục, trường, nội dung; gộp; xóa vĩnh viễn; chuyển hồ sơ sang phạm vi khác; hai cửa sổ cùng sửa một hồ sơ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu trên cầu mẫu
- [ ] Tạo hồ sơ
- [ ] Đổi tên, tên khác, nhãn, Lưu trữ
- [ ] Bộ kiểm đầy đủ, ảnh chụp, Bàn giao

## Nghiệm thu

- [ ] Ca ở Mục tiêu, kiểm thân yêu cầu gửi đi; tải lại trang giữa các bước.
- [ ] Trùng tên: khớp tên chính, khớp tên khác, khớp không dấu; đổi «Thuộc về» thì tra lại; hồ sơ trùng ở Truyện khác không báo.
- [ ] Hết hạn chờ khi tạo rồi gửi lại: một hồ sơ. Enter khi đang ghép Telex không tạo.
- [ ] Đổi tên rồi Hoàn tác: tên và danh sách tên khác như trước, kể cả khi tên cũ vốn đã là tên khác.
- [ ] Sửa tên khác thành tên đã có; thêm tên trùng tên chính sau khi bỏ dấu.
- [ ] Hồ sơ Dùng chung; hồ sơ mở qua địa chỉ của hồ sơ đã gộp (ghi vào hồ sơ giữ lại).
- [ ] Wiki tắt ở Truyện, kho chỉ đọc, hồ sơ ở Lưu trữ.
- [ ] Đóng hộp bằng Esc thì focus về ⋯. Không có nút nào bấm mà không làm gì.
- [ ] Các lệnh kiểm ở `AGENTS.md`, `kiem_hop_dong.py`, ba lệnh `pnpm`, Node và Playwright đạt; CI xanh.
- [ ] **Người kiểm:** tạo, đổi tên, lưu trữ một hồ sơ trên Windows bằng Unikey. Kho mới cần [P-C24](P-C24-truyen-moi-mac-dinh-ket-hop.md) gộp để Wiki bật sẵn.

## Không làm

Trang soạn hồ sơ; gộp hồ sơ; số chỗ dùng.

## Bàn giao
