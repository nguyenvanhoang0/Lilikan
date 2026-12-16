# P-A30 · Thêm Bản thảo trong Quyển: chỗ chứa, vị trí và mở lại

- **Tạo lúc** 2026-12-15 16:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-A29](P-A29-tao-hoac-mo-lai-muc-trong.md) (tách từ quyết định TL 15/12: Bản thảo trong Quyển làm ở phiếu riêng), [17 §6.10](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) (dòng «Trống» của Quyển thiếu vế Bản thảo; dòng «Gửi lại cùng `op_id`» ghi lần gửi lại Bản thảo chỉ so loại và ngữ cảnh, còn phiếu này so thêm `volume_id`), `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `ed_doc_create`), `docs/phieu/README.md`
- **Bản sửa của** Không có; bổ sung cho [P-A29](P-A29-tao-hoac-mo-lai-muc-trong.md), Bất biến 5: «Bản thảo trong Quyển chưa có lệnh Thêm nên ngoài phiếu này».

- **Làn** A · **Bước** Đợt 2 (dọn nền) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N2, N3) · **Trạng thái** cho_duyet · **Nhận** Nam349256
- **Cần có trước** [P-A29](P-A29-tao-hoac-mo-lai-muc-trong.md) (phải gộp: phiếu này dùng phép kiểm «trống» và tham số `volume` của `empty_draft`); **Mở khóa** phiếu giao diện nút Thêm Bản thảo ở trang Quyển (chưa viết)

> 09 N2 ghi Bản thảo có thể «đặt trực tiếp» ở Truyện hoặc Quyển, và DDL đã có `doc_placements.volume_id`, nhưng `ed_doc_create` chỉ nhận `context_id` và không ghi dòng vị trí nào. Phiếu này cho lệnh nhận `volume_id` tùy chọn, ghi vị trí qua N2 và áp quy tắc mở lại ở đúng chỗ chứa. Không đổi DDL.

## Mục lục đọc

**5 mục · khoảng 4.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A30`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 6.10. Tạo-hoặc-mở lại mục trống | 549–564 | 1.068 |
| 2 | `docs/phat-trien/sqlite/workspace/nen/0005_n2_vi_tri_anh_can_xu_ly.sql` | dòng 5–35 | 5–35 | 194 |
| 3 | `docs/phieu/P-A29-tao-hoac-mo-lai-muc-trong.md` | Bất biến | 28–38 | 633 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 224–229 | 224–229 | 81 |
| 5 | `docs/quy-trinh/mien-ho-tro.md` | Các dòng đã chốt | 23–40 | 2.109 |

Ngoài bảng: Bàn giao của P-A29 sau khi gộp (tên hàm, chữ ký, chỗ đặt `empty_draft` và `draft_sort_key`; không mở lại mã); hàm `create_doc` ở `foundation/n3_editor/mod.rs`, `empty_items.rs` (kiểm Quyển trống) và `storage.rs` (`sort_key_between`) ở `foundation/n2_library/`: đọc đúng các hàm đó, không đọc cả tệp.

## Mục tiêu

`ed_doc_create` nhận `volume_id` tùy chọn: có thì Bản thảo mới đặt trực tiếp trong Quyển đó (một dòng `doc_placements` do N2 ghi, cùng giao dịch với Doc), cuối thứ tự Bản thảo của Quyển; Thêm ở Quyển chỉ nhận lại Bản thảo trống nằm đúng Quyển đó. Một Quyển có Bản thảo không còn bị coi là Quyển trống. Kiểm bằng bộ thử 14 ca bên dưới, đỏ trước khi sửa.

## Bất biến

1. **Chỗ chứa theo `volume_id`.** Quyển phải thuộc cùng Truyện với `context_id`. Quyển không có → `notfound.object`; Quyển đã lưu trữ → `notfound.archived`; Quyển của Truyện khác, hoặc `context_id` là Thư viện mà có `volume_id` → `input.invalid` (`fields` nêu `volume_id`). Lỗi thì chưa ghi gì. Không có `volume_id` thì hành vi như P-A29: Bản thảo trực tiếp trong ngữ cảnh, không ghi dòng vị trí. Ví dụ: `volume_id` của Quyển Truyện B gửi kèm `context_id` Truyện A → `input.invalid`, số dòng không đổi.
2. **Một chủ ghi, một giao dịch.** `doc_placements` do N2 ghi (`so_chu_so_huu.toml`): N3 gọi ca dùng của N2, không `INSERT` vào bảng đó. Doc, bản trắng v1, sự kiện `doc.created` và dòng vị trí cùng có hoặc cùng không. Ví dụ: lỗi tiêm sau khi tạo Doc, trước khi ghi vị trí → không còn Doc, không vị trí, không sự kiện.
3. **Vị trí cuối thứ tự Bản thảo của Quyển.** Khóa thứ tự mới lớn hơn mọi khóa của Bản thảo đã đặt trong cùng Quyển; Chương trong Quyển không tính; Quyển chưa có Bản thảo thì lấy khóa đầu. Dùng hàm sinh khóa đã có của N2, không tự đặt kiểu khóa. Ví dụ: Quyển có Bản thảo khóa `a` và `b`, thêm một Bản thảo → khóa lớn hơn `b`.
4. **Mở lại theo đúng chỗ chứa.** Thêm Bản thảo ở Quyển Q chỉ nhận Bản thảo trống đặt trong Q. Bản thảo trống trực tiếp trong Truyện, hoặc trong Quyển khác, không được nhận; Thêm ở Truyện không nhận Bản thảo đang nằm trong Quyển. Nhiều mục trống thì nhận mục tạo gần nhất, hòa theo khóa thứ tự lớn hơn (P-A29 bất biến 6). Mở lại không ghi dòng vị trí, đối tượng hay sự kiện (P-A29 bất biến 3). Ví dụ: Bản thảo trống ở Q1, Thêm ở Q2 → tạo mới ở Q2, Q1 giữ nguyên.
5. **Quyển có Bản thảo không phải Quyển trống.** Phép kiểm «Quyển trống» thêm vế *không có Bản thảo đặt trong Quyển* (`doc_placements.volume_id`), cạnh vế «không có Chương»; thiếu vế thì Thêm Quyển có thể mở lại một Quyển đang chứa Bản thảo. Dữ liệu nhập gói hoặc dựng lại có thể đã có Bản thảo trong Quyển, nên đây là lỗ hổng thật của phép kiểm hiện có. Ví dụ: Quyển tên `''`, không Chương, một Bản thảo → Thêm Quyển tạo Quyển mới. TL sửa dòng «Trống» ở 17 §6.10 khi duyệt kế hoạch.
6. **Gửi lại cùng `op_id`.** Lệnh đã tạo mới: trả cùng Doc và `reused = false`, kể cả sau khi viết hay đóng, mở lại kho, và không thêm dòng vị trí; gửi lại với `volume_id` khác lần đầu → `conflict.state`. Lệnh đã mở lại: chạy lại phép kiểm như P-A29 bất biến 4. Ví dụ: tạo trong Q, gõ chữ, gửi lại cùng `op_id` và `volume_id` → cùng Doc, `reused = false`, một dòng vị trí.
7. **Vị trí đi theo sao lưu và dựng lại.** Không đổi DDL; bộ tệp đã có bản ghi `doc_placement`. Dựng lại hoặc phục hồi giữ đúng `volume_id` và khóa thứ tự. Ví dụ: tạo trong Q, ghi bộ tệp, dựng kho từ bộ tệp → Bản thảo vẫn trong Q, cùng khóa.

## Bảng ca

| # | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|
| 1 | Thêm Bản thảo trong Quyển chưa có Bản thảo | không ngắt | Một Doc, một bản trắng v1, một dòng vị trí (đúng Quyển, khóa đầu), một `doc.created`; `reused = false` |
| 2 | Thêm lần hai khi Bản thảo trống còn nguyên | không ngắt | Cùng Doc, `reused = true`; số dòng và số sự kiện không đổi |
| 3 | Bản thảo trống ở Q1, Thêm ở Q2 | không ngắt | Tạo mới ở Q2; Q1 giữ nguyên |
| 4 | Bản thảo trống trực tiếp trong Truyện rồi Thêm ở Quyển; Bản thảo trống trong Quyển rồi Thêm ở Truyện | hai chiều | Mỗi chiều tạo mới; mục trống kia giữ nguyên |
| 5 | Ba Bản thảo trống trong Q (dữ liệu cũ), hai cái cùng mốc tạo | hòa mốc tạo | Nhận cái tạo sau cùng, hòa thì khóa thứ tự lớn hơn; cả ba còn nguyên |
| 6 | Q có hai Bản thảo đã viết và một Chương; thêm Bản thảo | không ngắt | Khóa lớn hơn cả hai khóa Bản thảo; Chương không ảnh hưởng |
| 7 | `volume_id` của Truyện khác; kèm Thư viện; không tồn tại; đã lưu trữ | từng lỗi | `input.invalid`, `input.invalid`, `notfound.object`, `notfound.archived`; chưa ghi gì |
| 8 | Lỗi tiêm giữa tạo Doc và ghi vị trí | điểm ngắt | Rollback: không Doc, không vị trí, không sự kiện |
| 9 | Gửi lại cùng `op_id` sau tạo mới: trước viết, sau viết, sau đóng và mở kho; một lần khác `volume_id` | từng lần | Cùng Doc, `reused = false`, một dòng vị trí; khác `volume_id` → `conflict.state` |
| 10 | Gửi lại cùng `op_id` sau mở lại: còn trống; đã viết | hai nhánh | Còn trống → cùng Doc, `reused = true`; đã viết → Doc mới, `reused = false` |
| 11 | Quyển chỉ chứa Bản thảo (tên `''`, không Chương): Thêm Quyển; xóa Quyển | hai thao tác | Thêm Quyển tạo Quyển mới; xóa Quyển xử lý như Quyển có nội dung (hành vi cũ), không như Quyển rỗng |
| 12 | Hai cửa sổ cùng Thêm Bản thảo ở Q chưa có (giữ giao dịch ghi như ca 14 của P-A29) | song song | Một Doc, một bên `reused = true` |
| 13 | Tạo trong Q, ghi bộ tệp, dựng kho từ bộ tệp, Thêm Bản thảo ở Q | qua dựng lại | Bản thảo còn trong Q cùng khóa; Thêm nhận lại đúng Bản thảo trống đó |
| 14 | Hồi quy: Thêm Bản thảo độc lập và trong Truyện (không `volume_id`) | không ngắt | Như P-A29; không dòng vị trí mới |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n3_editor/` (`EdDocCreateReq`, `create_doc`, kiểm Bản thảo trống), `crates/lilikan-core/src/foundation/n2_library/` (ca dùng ghi vị trí Bản thảo; vế Bản thảo ở kiểm Quyển trống) và bộ thử. Kiểu TypeScript sinh lại bằng `cargo test`; bản sao `ERROR_CODES` nếu có. Điểm nối N3 → N2: ghi lý do trong PR. Không chạm `src-tauri/`, `app/` (ngoài kiểu sinh), migration.

## Hợp đồng

Đổi: `EdDocCreateReq` thêm `volume_id` tùy chọn (không có thì như cũ, tương thích). Tên lệnh, mã lỗi, `EdDocCreateRes` không đổi (`reused` do P-A29 thêm). TL sửa mô tả lệnh `ed_doc_create` ở `lenh_nen_v0.toml` và hai dòng «Trống» (Quyển), «Gửi lại cùng `op_id`» ở 17 §6.10 khi duyệt kế hoạch; người làm không tự thêm mã hay lệnh.

## Điểm nối

- `P-A29` (PR #247, đã gộp 4838fc2) → `n3_editor/empty_drafts.rs`: `empty_draft(conn, context, kind)` chưa nhận Quyển, thêm tham số `volume: Option<VolumeId>` và lọc theo chỗ chứa. `n2_library/empty_items.rs`: `draft_sort_key(conn, context, doc)` chỉ đọc Bản thảo đặt trực tiếp ở Thư viện hoặc Truyện, thêm nhánh đọc vị trí trong Quyển. Phép kiểm Quyển trống `empty_volume` chỉ xét `chapter_placements`: thêm vế Bản thảo đặt trong Quyển (Bất biến 5).
- `create_doc(tx, EdDocCreateReq)` ở `n3_editor/mod.rs`: `EdDocCreateReq` có `op_id`, `context_id`, `title`, `doc_kind`, `language_tag`; thêm `volume_id` tùy chọn. `EdDocCreateRes` đã có `reused` do P-A29.
- Ghi vị trí: `doc_placements` (chủ N2, migration 0005) qua ca dùng của N2 trong cùng giao dịch với `docs`, `doc_heads`; N3 không ghi trực tiếp.
- Bàn giao P-A29: `contracts::doc_references` đọc theo khóa ngoại và sổ chủ bảng trong giao dịch của bên gọi, kể cả mô-đun tắt; kiểm «trống» của Bản thảo dùng cùng đường đọc này.

## Dữ liệu

Không migration. Ghi `doc_placements` (chủ N2) trong cùng giao dịch với `docs`, `doc_heads`.

## Miền hỗ trợ

- Trong miền: Quyển của một Truyện, 0 đến nhiều Bản thảo; tiêu đề `''`; gửi lại cùng `op_id` (MHT-06); nhiều cửa sổ cùng Thêm (MHT-05); Unicode hợp lệ.
- **Ngoài miền:** dời Bản thảo giữa Truyện, Quyển hoặc ra Thư viện (chưa có lệnh); sắp xếp tay Bản thảo; gửi lại mã mở lại sau mutation khác hoặc sau khi mở lại kho (theo P-A29).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, phien-code.md §2): bất biến, ca đỏ ứng 14 ca, chỗ nghi ngờ, điểm nối N3 → N2
- [x] Vị trí ghi qua N2 và `volume_id` (ca 1, 3, 6–9, 14)
- [x] Mở lại đúng chỗ chứa, Quyển trống thêm vế Bản thảo (ca 2, 4, 5, 10–12)
- [x] Dựng lại giữ vị trí, Bàn giao (ca 13)

## Nghiệm thu

- [x] 14 ca có bộ thử, đỏ trước khi sửa (ca 14 và các ca hồi quy xanh sẵn)
- [x] Mở lại không ghi dòng nào; không `INSERT` vào `doc_placements` ngoài N2
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Nút Thêm Bản thảo ở trang Quyển và dòng báo «Đã mở lại …» (phiếu giao diện); lệnh dời hay sắp xếp Bản thảo; nhập gói (P-A25); `lib_draft_to_chapter`; đổi DDL; tự dọn hay gộp mục trống; đổi `EdDocCreateRes`.

## Bàn giao

- Đã đọc 12/12 mục bước + 5/5 mục phiếu + 1/1 mục Rust, thêm 5/5 mục tiếp tục. Đọc Bàn giao P-A29, các quyết định #247, #262, #270, #271 và danh sách duyệt §1–6, L3 để đối chiếu phạm vi. Tra sổ chủ bảng, danh mục và chữ ký gọi. Đọc các hàm liên quan trong N2 `empty_items.rs`, `storage.rs`, `volume.rs`, `chapter.rs` và N3 `mod.rs`, `empty_drafts.rs` để xác định điểm sửa. Xem fixture N2 giữ hàng ghi, dựng lại và fixture N1 tiêm lỗi để chạm đúng thứ tự và điểm ngắt. Dùng mẫu PR và khung Bàn giao.
- Đã xong — `6074fa6`. Thêm Bản thảo cuối thứ tự của Quyển qua N2, cùng giao dịch với Doc, v1 và sự kiện. Mở lại đúng chỗ chứa, kiểm lượt gửi lại theo vị trí và loại Quyển có Bản thảo khỏi danh sách Quyển trống. Sinh kiểu TypeScript. Sáu fixture N1/N4/N5 bổ sung `volume_id: None` để biên dịch.
- Kiểm — 17 phép thử cho 14 ô, gồm 14 đỏ ở `07f16f9` và 3 hồi quy xanh sẵn. Hiện 17/17 đạt. Điều kiện duyệt đã kiểm khóa kế tiếp của `b`, hai lỗi nêu `volume_id` trong `fields` và 0 ghi, cùng cả lượt Thêm → xuất → dựng lại → Thêm lẫn dữ liệu gieo trước khi xuất. `quick_check.py` 10/10, SQLite 2.313/2.313, hợp đồng 222/222, `git diff --check` đạt. Xem CI trên PR.
- Còn mở — TL cập nhật «Trống», «Gửi lại cùng `op_id`» ở 17 §6.10 và mô tả `ed_doc_create`. Đăng ký IPC Tauri và nút Thêm ở trang Quyển thuộc phiếu giao diện kế tiếp.
- Tiêu hao — 2 phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo.

**Câu hỏi cho chủ dự án** — Ca 10 xét lại mục sau ghi chữ theo Bất biến 6, trong khi Miền hỗ trợ loại gửi lại sau mutation khác. Lượt tạo đã ghi, gửi lại với Quyển khác Truyện trả `conflict.state` trước kiểm đích mới. Hai cách này có cần ghi rõ khi cập nhật §6.10 không?
