# P-M40 · Mệnh đề: tạo mệnh đề, đáp án có phiên bản, người tham gia và danh sách

- **Tạo lúc** 2026-12-20 22:10 (UTC+07:00)
- **Ảnh hưởng đến** các phiếu sau của 8C (lượt và luật R01–R25, lượt mất cảnh, codec `m06_prop`, lệnh Tauri, giao diện theo P-T15), [Kế hoạch đợt 4](../phat-trien/Lilikan-Ke-hoach-dot-4-2026-12-20.md), 09 M6 (MD-01, MD-03).
- **Bản sửa của** Không có. Phiếu đầu của bước 8C (15 §4), viết 20/12 theo lệnh chủ dự án 21:49. Chỉ phần DDL `m06_prop/0001` đã đủ: mệnh đề, đáp án, người tham gia. Lượt (MD-02) chưa viết vì `prop_turns` thiếu cột loại lượt, người nói, người nghe mà A8 cần (hợp đồng D-03 còn mở, xem Kế hoạch đợt 4).

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Thường · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M19](P-M19-hop-dong-doc-wiki-v1-that.md) đã gộp: đọc hồ sơ qua `wiki.v1`); **Mở khóa** phiếu lượt mệnh đề, codec `m06_prop` (Kế hoạch đợt 4)

## Mục lục đọc

**6 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M40`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | M6. Mệnh đề | 987–1014 | 446 |
| 2 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 84–121 | 84–121 | 378 |
| 3 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 1–46 | 1–46 | 279 |
| 4 | `crates/lilikan-core/src/contracts/wiki.rs` | dòng 150–183 | 150–183 | 207 |
| 5 | `crates/lilikan-core/src/modules/m03_rel/mod.rs` | dòng 1–70 | 1–70 | 203 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/archive.rs` | dòng 10–25 | 10–25 | 80 |

## Mục tiêu

Trong Truyện A (Wiki bật, `wiki.prop` bật), tác giả tạo mệnh đề «Ai làm vỡ chậu cây?» bắt đầu ở Chương 3, với đáp án «Dũng», «Mèo» và người tham gia Dũng (`subject`), bà Tư (`knower`). Sửa đáp án «Mèo» thành «Con mèo mướp» (phiên bản 2, giữ phiên bản 1), đánh dấu «Dũng» là đáp án cuối, đóng mệnh đề rồi mở lại. Danh sách mệnh đề đang mở của Truyện A lọc theo người tham gia Dũng ra đúng mệnh đề này. Tạo thêm «ai làm vỡ chậu cây» thì bị chặn, kèm ID mệnh đề đã có.

## Bất biến

1. **Một mệnh đề một đối tượng.** ID mệnh đề là `op_id`, ghi dòng `objects` loại `prop_proposition` (chủ `m06_prop`, phạm vi là Truyện của ngữ cảnh) và hàng `prop_propositions` trong cùng giao dịch; gửi lại cùng `op_id` cùng nội dung trả cùng ID, khác nội dung trả `conflict.state`.
2. **Câu hỏi không trùng.** Câu hỏi sau gộp khoảng trắng và `bo_dau` v1 trùng với một mệnh đề chưa Lưu trữ của cùng ngữ cảnh: `conflict.state` kèm ID mệnh đề có sẵn, không ghi. Câu hỏi rỗng: `input.invalid`.
3. **Điểm bắt đầu hợp lệ.** Đúng một trong Chương (thuộc Truyện của ngữ cảnh) hoặc cảnh (dòng `objects` loại `tl_scene` cùng phạm vi, đọc qua sổ N1, không import M4). Sai thì `input.invalid` với trường tương ứng.
4. **Đáp án có phiên bản.** Thêm đáp án tạo phiên bản 1; sửa chữ tạo phiên bản kế tiếp, giữ phiên bản cũ (bên đọc lấy phiên bản lớn nhất). Đánh dấu đáp án cuối ghi `is_final` ở phiên bản hiện hành; nhiều đáp án cuối được. «Chưa rõ» không lưu thành đáp án.
5. **Người tham gia là hồ sơ.** Hồ sơ phải được `wiki.v1.profile_get` trả về trong phạm vi Truyện; lưu ID hiện hành sau `resolve` (hồ sơ đã gộp ghi ID đích). `role_code` theo DDL; một hồ sơ có thể giữ nhiều vai.
6. **Trạng thái do tác giả đổi.** Đóng (`closed_reason = 'author'`) và mở lại chỉ đổi `status`, không đụng đáp án. Đóng theo điểm kết thúc (luật) thuộc phiếu sau.
7. **Lưu trữ qua N1** (`archive`, `restore` với `ArchiveOperation`); mệnh đề Lưu trữ không vào danh sách mặc định, không chặn trùng câu hỏi.
8. **Tính năng.** Ghi kiểm `wiki.prof` và `wiki.prop` ở Truyện; tắt trả `module.off` với `detail` là khóa đang tắt. Đọc không chặn khi tắt.

## Bảng ca

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | đủ như Mục tiêu |
| 2 | Câu hỏi trùng sau bỏ dấu, khác hoa thường và khoảng trắng | `conflict.state` kèm ID đã có |
| 3 | Câu hỏi trùng một mệnh đề đã Lưu trữ | tạo được |
| 4 | Bắt đầu ở cảnh của Truyện khác | `input.invalid` (`start_scene_id`) |
| 5 | Không có Chương lẫn cảnh bắt đầu | `input.invalid` |
| 6 | Sửa đáp án hai lần | phiên bản 1, 2, 3 đều còn; đọc ra phiên bản 3 |
| 7 | Người tham gia là hồ sơ đã gộp vào hồ sơ khác | lưu ID hồ sơ đích |
| 8 | Người tham gia là hồ sơ của Truyện khác | `input.invalid` |
| 9 | Gửi lại tạo mệnh đề cùng `op_id` | một mệnh đề |
| 10 | `wiki.prop` tắt | ghi trả `module.off` (`detail = "wiki.prop"`), danh sách vẫn đọc |
| 11 | Lưu trữ rồi khôi phục | khỏi danh sách rồi trở lại, đáp án và người tham gia giữ nguyên |
| 12 | Danh sách lọc đóng/mở, người tham gia, Chương bắt đầu | đúng tập, xếp theo thời điểm tạo rồi ID |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (tệp mới cho mệnh đề, đáp án, người tham gia, danh sách và bộ thử). Đọc hồ sơ chỉ qua `crate::contracts::wiki`. Không migration, không lệnh Tauri.

## Hợp đồng

- Ca dùng (tên người làm đặt theo `quy-uoc-ma.md`): tạo mệnh đề, sửa câu hỏi, thêm và sửa đáp án, đánh dấu đáp án cuối, thêm và bỏ người tham gia, đóng và mở lại, Lưu trữ và khôi phục, đọc một mệnh đề, danh sách theo ngữ cảnh.
- Sau phiếu này, sao lưu Truyện có mệnh đề thất bại có lý do `missing_codec` (P-A40) cho tới khi có codec `m06_prop`: đúng quy tắc, chưa có lệnh cho tác giả.
- Cần mã mới (vai, lý do đóng) thì TL thêm vào `danh_muc_ma.toml`; không tự đặt.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; Truyện vài trăm mệnh đề.
- Ngoài miền: lượt, ngụ ý, luật R01–R25, điểm kết thúc, mẫu câu hỏi và gộp câu cùng ý (A8 §5–6), lớp ai biết theo mốc (M7).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Mệnh đề, đáp án, người tham gia
- [ ] Danh sách, Lưu trữ
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười hai ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lượt và luật (phiếu lượt mệnh đề); lượt mất cảnh (MD-04); gộp người tham gia khi gộp hồ sơ; codec, lệnh Tauri, giao diện.

## Bàn giao
