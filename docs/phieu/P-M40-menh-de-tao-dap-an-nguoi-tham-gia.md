# P-M40 · Mệnh đề: tạo mệnh đề, đáp án có phiên bản, người tham gia và danh sách

- **Tạo lúc** 2026-12-20 22:10 (UTC+07:00)
- **Ảnh hưởng đến** các phiếu sau của 8C (lượt và luật R01–R25, lượt mất cảnh, codec `m06_prop`, lệnh Tauri, giao diện theo P-T15), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), 09 M6 (MD-01, MD-03).
- **Bản sửa của** Không có. Phiếu đầu của bước 8C (15 §4), viết 20/12 theo lệnh chủ dự án 21:49. Chỉ phần DDL `m06_prop/0001` đã đủ: mệnh đề, đáp án, người tham gia. Lượt (MD-02) chưa viết vì `prop_turns` thiếu cột loại lượt, người nói, người nghe mà A8 cần (hợp đồng D-03 còn mở, xem Kế hoạch đợt 4). Sửa 21/12 theo báo cáo định kì 00:30 và 07:30: chặn trùng giữ dấu, luôn ghi Chương bắt đầu, phiên bản đáp án chép `is_final`, Độc giả là người tham gia ngầm, đáp án gắn hồ sơ để P-M41. Sửa 21/12 theo mô phỏng #496: bỏ dấu câu cuối câu khi so trùng, cho khớp ví dụ ở Mục tiêu. Sửa 21/12 theo mô phỏng (nhóm 3): kiểm phạm vi hồ sơ qua `objects` trước `wiki.v1.profile_get`. Sửa 21/12 theo mô phỏng #496 (nhóm 4): mục Chốt 21/12 ở Hợp đồng. Sửa 21/12 theo báo cáo định kì 09:30: sửa câu hỏi và khôi phục cũng chặn trùng. Sửa 21/12 theo lựa chọn B1 (chủ dự án 13:54): «Nền» để 8C-3.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Trạng thái** xong · **Nhận** linhLan22
- **Cần có trước** — ([P-M19](P-M19-hop-dong-doc-wiki-v1-that.md) đã gộp: đọc hồ sơ qua `wiki.v1`); **Mở khóa** phiếu lượt mệnh đề, codec `m06_prop` (Kế hoạch đợt 4)

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M40`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | M6. Mệnh đề | 987–1016 | 504 |
| 2 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 84–121 | 84–121 | 378 |
| 3 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 1–46 | 1–46 | 279 |
| 4 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 150–183 | 150–183 | 207 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/mod.rs` | dòng 1–70 | 1–70 | 203 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 10–25 | 10–25 | 80 |

## Mục tiêu

Trong Truyện A (Wiki bật, `wiki.prop` bật), tác giả tạo mệnh đề «Ai làm vỡ chậu cây?» bắt đầu ở Chương 3, với đáp án «Dũng», «Mèo» và người tham gia Dũng (`subject`), bà Tư (`knower`). Sửa đáp án «Mèo» thành «Con mèo mướp» (phiên bản 2, giữ phiên bản 1), đánh dấu «Dũng» là đáp án cuối, đóng mệnh đề rồi mở lại. Danh sách mệnh đề đang mở của Truyện A lọc theo người tham gia Dũng ra đúng mệnh đề này. Tạo thêm «ai  làm vỡ chậu cây» thì bị chặn, kèm ID mệnh đề đã có; tạo «Ai làm vợ chậu cây?» thì được, vì khác dấu là khác câu.

## Bất biến

1. **Một mệnh đề một đối tượng.** ID mệnh đề là `op_id`, ghi dòng `objects` loại `prop_proposition` (chủ `m06_prop`, phạm vi là Truyện của ngữ cảnh) và hàng `prop_propositions` trong cùng giao dịch; gửi lại cùng `op_id` cùng nội dung trả cùng ID, khác nội dung trả `conflict.state`.
2. **Câu hỏi không trùng.** Câu hỏi sau chuẩn hóa NFC, bỏ khoảng trắng đầu cuối, gộp khoảng trắng, bỏ dấu câu ở cuối câu (ký tự loại Unicode `P` sau chữ cuối, như «?», «.», «!», «…») và hạ hoa thường (**giữ dấu thanh, dấu chữ**) trùng với một mệnh đề chưa Lưu trữ của cùng ngữ cảnh: `conflict.state` kèm ID mệnh đề có sẵn, không ghi. Không dùng `bo_dau` để chặn, vì bỏ dấu gộp những câu khác nghĩa («vỡ», «vợ»); trùng chỉ sau `bo_dau` vẫn tạo được (giao diện có thể gợi ý «Mở cái đã có», phiếu sau). Sửa câu hỏi và khôi phục cũng kiểm trùng như khi tạo (khôi phục kiểm trước khi gọi `restore` của N1): trùng thì `conflict.state` kèm ID mệnh đề đang có, không ghi. Câu hỏi rỗng: `input.invalid`.
3. **Điểm bắt đầu hợp lệ.** Luôn ghi `start_chapter_id` (Chương thuộc Truyện của ngữ cảnh), như `prop_turns.chapter_id`, để lọc theo Chương và hiện được khi Timeline tắt. Bắt đầu ở cảnh thì ghi thêm `start_scene_id` và `start_scene_kind = 'tl_scene'` (dòng `objects` cùng phạm vi, đọc qua sổ N1, không import M4). Khi Timeline bật, Chương bên gọi gửi phải khớp Chương của cảnh theo `timeline.v1.scene_get` (cảnh chưa có vị trí thì nhận Chương bên gọi gửi); Timeline tắt (`contract.provider_off`) thì nhận Chương bên gọi gửi. Sai thì `input.invalid` với trường tương ứng. Bộ thử dùng bản giả `timeline.v1` cho tới khi P-M22 gộp.
4. **Đáp án có phiên bản.** Thêm đáp án tạo phiên bản 1; sửa chữ tạo phiên bản kế tiếp, giữ phiên bản cũ (bên đọc lấy phiên bản lớn nhất). Đánh dấu đáp án cuối ghi `is_final` ở phiên bản hiện hành; phiên bản mới do sửa chữ chép `is_final` của phiên bản trước; nhiều đáp án cuối được. «Chưa rõ» không lưu thành đáp án.
5. **Người tham gia là hồ sơ.** Hồ sơ phải được `wiki.v1.profile_get` trả về trong phạm vi Truyện; lưu ID hiện hành sau `resolve` (hồ sơ đã gộp ghi ID đích). **Kiểm phạm vi hồ sơ** (sửa 21/12, mô phỏng #496, #499, #501): `wiki.v1` không trả phạm vi của hồ sơ, và `profile_get` trả `contract.provider_off` khi phạm vi chủ của hồ sơ tắt Wiki. Vì vậy, trước khi gọi `profile_get`, tra bảng `objects` của N1 trong giao dịch (khuôn `m02_wiki/mod.rs` dòng 58–68): hồ sơ phải có `owner_scope_id` là Truyện của ngữ cảnh, `presence = 'present'` và không Lưu trữ khi thêm mới; sai thì `input.invalid` với trường tương ứng. Hồ sơ Dùng chung của Thư viện chưa nhận ở phiếu này (chờ quy tắc sau P-M27). `role_code` theo DDL và `[m06.prop] participant_role`; một hồ sơ có thể giữ nhiều vai. **Độc giả** là người tham gia ngầm của mọi mệnh đề, không lưu ở `prop_participants` (A8 §3–4; cờ Độc giả trong lượt thuộc P-M41).
6. **Trạng thái do tác giả đổi.** Đóng (`closed_reason = 'author'`) và mở lại chỉ đổi `status`, không đụng đáp án. Đóng theo điểm kết thúc (luật) thuộc phiếu sau.
7. **Lưu trữ qua N1** (`archive`, `restore` với `ArchiveOperation`); mệnh đề Lưu trữ không vào danh sách mặc định, không chặn trùng câu hỏi.
8. **Tính năng.** Ghi kiểm `wiki.prof` và `wiki.prop` ở Truyện; tắt trả `module.off` với `detail` là khóa đang tắt. Đọc không chặn khi tắt.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đủ như Mục tiêu |
| 2 | Câu hỏi trùng, chỉ khác hoa thường, khoảng trắng và dấu câu cuối («Ai làm vỡ chậu cây?» với «ai  làm vỡ chậu cây») | `conflict.state` kèm ID đã có |
| 2b | Câu hỏi chỉ khác dấu («vỡ», «vợ») | tạo được |
| 3 | Câu hỏi trùng một mệnh đề đã Lưu trữ | tạo được |
| 4 | Bắt đầu ở cảnh của Truyện khác | `input.invalid` (`start_scene_id`) |
| 5 | Không có Chương bắt đầu (kể cả khi có cảnh) | `input.invalid` (`start_chapter_id`) |
| 5b | Bắt đầu ở cảnh 3.2, Chương gửi kèm là Chương 4 (Timeline bật, bản giả) | `input.invalid` (`start_chapter_id`) |
| 5c | Bắt đầu ở cảnh 3.2, Chương 3; lọc danh sách theo Chương 3 | ra mệnh đề này |
| 6 | Sửa đáp án hai lần | phiên bản 1, 2, 3 đều còn; đọc ra phiên bản 3 |
| 6b | Đánh dấu «Dũng» là đáp án cuối rồi sửa thành «Lê Dũng» | phiên bản 2 vẫn là đáp án cuối |
| 7 | Người tham gia là hồ sơ đã gộp vào hồ sơ khác | lưu ID hồ sơ đích |
| 8 | Người tham gia là hồ sơ của Truyện khác | `input.invalid` |
| 9 | Gửi lại tạo mệnh đề cùng `op_id` | một mệnh đề |
| 10 | `wiki.prop` tắt | ghi trả `module.off` (`detail = "wiki.prop"`), danh sách vẫn đọc |
| 11 | Lưu trữ rồi khôi phục | khỏi danh sách rồi trở lại, đáp án và người tham gia giữ nguyên |
| 12 | Danh sách lọc đóng/mở, người tham gia, Chương bắt đầu | đúng tập, xếp theo thời điểm tạo rồi ID |
| 13 | Lưu trữ X, tạo Y cùng câu hỏi, khôi phục X | `conflict.state` kèm ID của Y |
| 14 | Sửa câu hỏi của Y cho trùng Z | `conflict.state` kèm ID của Z, câu của Y không đổi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (tệp mới cho mệnh đề, đáp án, người tham gia, danh sách và bộ thử). Đọc hồ sơ chỉ qua `crate::contracts::wiki`. Không migration, không lệnh Tauri.

## Hợp đồng

- Ca dùng (tên người làm đặt theo `quy-uoc-ma.md`): tạo mệnh đề, sửa câu hỏi, thêm và sửa đáp án, đánh dấu đáp án cuối, thêm và bỏ người tham gia, đóng và mở lại, Lưu trữ và khôi phục, đọc một mệnh đề, danh sách theo ngữ cảnh.
- Sau phiếu này, sao lưu Truyện có mệnh đề thất bại có lý do `missing_codec` (P-A40) cho tới khi có codec `m06_prop`: đúng quy tắc, chưa có lệnh cho tác giả.
- Mã vai và lý do đóng lấy từ `[m06.prop]` của `danh_muc_ma.toml` (`participant_role`, `closed_reason`, TL thêm 21/12); cần mã khác thì hỏi TL, không tự đặt.

**Chốt 21/12** (mô phỏng #496, chủ dự án đồng ý 09:03):

- **«Chưa rõ»:** đáp án có chữ, sau bỏ khoảng trắng đầu cuối và `bo_dau` v1, bằng «chua ro» thì trả `input.invalid` (`answer_text`).
- **Khôi phục khi đã có câu trùng:** khôi phục mệnh đề Lưu trữ khi đã có mệnh đề chưa Lưu trữ trùng câu hỏi (theo Bất biến 2) trả `conflict.state` kèm ID mệnh đề đang có; kiểm trong `validate` của `archive::restore`.
- **Điểm bắt đầu đã Lưu trữ:** Chương hoặc cảnh bắt đầu không còn hoạt động trả `input.invalid`.
- **Tạo một lần:** tạo mệnh đề nhận câu hỏi, điểm bắt đầu, đáp án và người tham gia ban đầu trong cùng giao dịch; gửi lại cùng `op_id` so đủ bộ nội dung đó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện vài trăm mệnh đề.
- Ngoài miền: lượt, ngụ ý, luật R01–R25, điểm kết thúc, mẫu câu hỏi và gộp câu cùng ý (A8 §5–6), lớp ai biết theo mốc (M7).

## Tiến độ

- [x] Ca đỏ theo Bảng ca (tái dựng theo quyết định vòng 1)
- [x] Mệnh đề, đáp án, người tham gia
- [x] Danh sách, Lưu trữ
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười tám ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa. (Bằng chứng tái dựng theo quyết định vòng 1, xem Bàn giao.)
- [x] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lượt và luật (phiếu lượt mệnh đề); lượt mất cảnh (MD-04); điểm bắt đầu «Nền» trước Chương đầu (A8 §4; chủ dự án chốt 21/12, lựa chọn B1: để phiếu luật 8C-3 thêm migration khi «Nền» có ý nghĩa trong luật); đáp án gắn hồ sơ Wiki (P-M41 thêm cột, phiếu này chỉ lưu chữ); gộp người tham gia khi gộp hồ sơ; codec, lệnh Tauri, giao diện.

## Bàn giao

- **Đã đọc 6/6 mục bước sửa + 6/6 mục phiếu**, 12/12 mục bước đầu và 1/1 Rust. Đọc thêm kiểu Timeline, chữ ký N1, N6, bộ bỏ dấu N5, kiểm Wiki M2 và DDL Chương để xác thực trong giao dịch. Tra bộ thử M3, M4 để dựng kho, riêng `m04_tl/tests/reader.rs` để tái hiện cảnh bị lọc bằng P-M22 thật.
- **Đã xong** Tạo trọn bộ, so nội dung gửi lại, sửa câu, đáp án có phiên bản, vai, đóng/mở, lọc và Lưu trữ qua N1. Timeline bật phải tìm thấy cảnh trong thứ tự kể. Cảnh bị lọc báo `start_scene_id`, đặt sai Chương báo `start_chapter_id`. Cảnh chưa đặt hoặc Timeline tắt nhận Chương hợp lệ bên gọi gửi.
- **Kiểm** `cargo test --lib filtered_scene_cannot_borrow_a_chapter` đỏ trên `88930c0` vì nhận Ok thay vì lỗi. Chương trình thử tạm gọi P-M22 thật xác nhận cảnh 3.2 chuyển cut, gửi Chương 4, trước sửa ghi cả hai dòng, sau sửa trả `input.invalid` và không ghi dòng nào. Đối chứng chưa đặt đạt. M6 xanh 28/28. [Bằng chứng 18 ca đỏ tái dựng và ca thứ tự tạo](https://github.com/nguyenvanhoang0/Lilikan/pull/530#issuecomment-7908602454) theo quyết định vòng 1. Bản đầu chưa có bằng chứng đỏ trực tiếp cho 18 ca. Đã kiểm toàn workspace Rust, SQLite, hợp đồng, mọi `tools/check_*.py` và ba lệnh pnpm.
- **Đã gộp** PR #530 (`acba57a`), lethihaha Đạt vòng 2 trên `97e8d94`, [CI 5/5](https://github.com/nguyenvanhoang0/Lilikan/actions/runs/50778216649).
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc đỉnh ngữ cảnh.
- **Câu hỏi cho chủ dự án** Không còn.
