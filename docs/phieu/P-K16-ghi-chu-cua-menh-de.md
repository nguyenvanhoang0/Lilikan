# P-K16 · Mệnh đề có ghi chú của tác giả, đi theo sao lưu và nhập gói

- **Tạo lúc** 2026-12-29 19:30 (UTC+07:00)
- **Ảnh hưởng đến** [P-E41](P-E41-lenh-tauri-menh-de.md), [P-E42](P-E42-noi-man-menh-de.md).
- **Bản sửa của** Không có. Chủ dự án chốt 29/12 19:11: giữ ô «Ghi chú» ở hộp Thêm mệnh đề, câu 9 của mô phỏng [#1203](https://github.com/nguyenvanhoang0/Lilikan/pull/1203). Kho chưa có cột nào giữ. TL sửa 30/12 theo mô phỏng [#1290](https://github.com/nguyenvanhoang0/Lilikan/pull/1290). Vòng 2 [#1300](https://github.com/nguyenvanhoang0/Lilikan/pull/1300): TL chốt nốt; TL dời số dòng khi P-K03 gộp.

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1300 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M86](P-M86-codec-goi-menh-de.md) đã gộp #1183) ([P-K03](P-K03-menh-de-bat-dau-o-nen.md) đã gộp #1274); **Mở khóa** [P-G09](P-G09-mot-canh-nhieu-viec-cua-menh-de.md)

## Mục lục đọc

**9 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K16`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 22–56 | 22–56 | 180 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 158–240 | 158–240 | 309 |
| 3 | `docs/phat-trien/sqlite/workspace/m06_prop/0001_khoi_tao.sql` | dòng 6–23 | 6–23 | 99 |
| 4 | `docs/thiet-ke/van-ban/A8-Menh-de.md` | dòng 104–115 | 104–115 | 127 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 244–290 | 244–290 | 204 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/read.rs` | dòng 8–32 | 8–32 | 67 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/package/record.rs` | dòng 152–180 | 152–180 | 115 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/package/storage.rs` | dòng 97–123 | 97–123 | 93 |
| 9 | `crates/lilikan-core/src/modules/m06_prop/package/storage.rs` | dòng 382–407 | 382–407 | 66 |

## Mục tiêu

Tác giả thêm mệnh đề «Ai đốt ghe của ông Sáu?» và ghi chú «Để tới Chương 40 mới hé, nhớ gài mùi dầu ở Chương 12.» Mở lại app, sao lưu rồi phục hồi ở máy khác: ghi chú còn nguyên. Sửa hoặc xóa ghi chú không đụng câu hỏi, đáp án hay lượt nào.

## Bất biến

1. Ghi chú là chữ riêng của tác giả: không vào bảng ai biết gì, không ảnh hưởng gợi ý đóng, tìm trùng câu hỏi hay điểm đóng.
2. **Chữ giữ nguyên như gõ:** xuống dòng, khoảng trắng, NFD. Không cắt, không chuẩn hóa.
3. Kho cũ mở ra thì mọi mệnh đề có ghi chú trống; không mệnh đề nào đổi.
4. Gói cũ không có trường này vẫn nhập và phục hồi được, ghi chú trống.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: tạo kèm ghi chú, mở lại, sao lưu, phục hồi | còn nguyên từng ký tự |
| 2 | Tạo không có ghi chú | trống, như trước khi có phiếu này |
| 3 | Sửa, xóa trống, áp lại cùng chữ | thành công; lượt áp lại không đổi gì |
| 4 | Gửi lại lượt tạo với ghi chú khác, cùng `op_id` | `conflict.state` |
| 5 | Mệnh đề đã đóng; ở Lưu trữ | đã đóng vẫn sửa được; ở Lưu trữ `notfound.object` như sửa câu hỏi |
| 6 | `wiki.prop` tắt; kho chỉ đọc | `module.off`; `vault.read_only` |
| 7 | Nhập gói, hai bên chỉ khác ghi chú | tính là khác; Giữ thì giữ máy, Lấy thì theo gói, Sao chép thì mang theo |
| 8 | Gói cũ thiếu trường; gói có `note` là `null` hay sai kiểu | nhập được, ghi chú trống; `io.unreadable` trước khi ghi |
| 9 | Kho ở số migration trước, mở bằng bản mới; bản cũ mở kho mới | lên đúng; `vault.format_newer`, không ghi |
| 10 | Chụp kho không có ghi chú nào | các tệp bản ghi giống từng byte bản trước, không tệp nào có khóa `note`; `manifest.json` luôn khác vì mang mã gói và giờ chụp |
| 11 | Máy có ghi chú, gói không có trường, chọn Lấy | ghi chú trên máy thành trống: Lấy là theo trọn gói |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` (gồm phần gói của P-M86) và bộ thử; một migration mới, số kế tiếp ở `docs/phat-trien/sqlite/workspace/m06_prop/`; `crates/lilikan-core/tests/`, `src-tauri/src/tests/module_hooks.rs` (chỉ thêm trường khi dựng dữ liệu). Không lệnh Tauri.

## Hợp đồng

- Cột `note TEXT NOT NULL DEFAULT ''` ở `prop_propositions`, thêm bằng `ALTER TABLE`; không dựng lại bảng.
- `CreateProposition` và `Proposition` thêm `note`; hàm mới `edit_note(v, ctx, id, note)` theo đúng khuôn `edit_question`, bỏ phần kiểm trùng và kiểm rỗng.
- Phép so lượt gửi lại của `create_proposition` tính cả ghi chú.
- Trường trong gói để tùy chọn khi đọc, **chỉ ghi khi khác rỗng**, như cờ Nền của [P-K03](P-K03-menh-de-bat-dau-o-nen.md); `codec_version` giữ 1. Gói không có ghi chú nào thì app cũ vẫn mở được.
- **Làm sau P-K03:** phiếu đó dựng lại chính bảng này bằng migration `0005`, chép theo danh sách cột cố định; thêm cột trước thì mất ghi chú (mô phỏng đã thử). Phiếu này là số kế tiếp.
- Không chặn, không cắt ghi chú dài; bộ thử có một ca đúng 10.000 chữ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; ghi chú tới 10.000 chữ.
- **Ngoài miền:** định dạng, ảnh, liên kết trong ghi chú; tìm kiếm trong ghi chú; ghi chú của từng lượt.

## Tiến độ

- [x] Kế hoạch (không nộp, theo lam-tu-dong.md §4; bảng ca ở thân PR)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 4, 7 đỏ trước khi sửa trên mã đã thêm cột mà chưa nối.
- [x] Bộ thử M6 sẵn có đạt; `kiem_tra.py` đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1385 đã duyệt Đạt.

## Không làm

Giao diện; lệnh Tauri ([P-E41](P-E41-lenh-tauri-menh-de.md)).

## Bàn giao

- **Đã đọc:** 9/9, và báo cáo mô phỏng hai vòng. Đọc thêm: `0005_nen_truoc_chuong_dau.sql` (bảng hiện hành, mục 3 trỏ bản cũ); `package/record.rs` phần đầu (khuôn «chỉ ghi khi có»); bộ thử gói của P-M86; Bàn giao của P-K03.
- **Đã xong:** migration `0006_ghi_chu_menh_de.sql` thêm cột `note`; trường `note` ở `CreateProposition`, `Proposition`; hàm `edit_note`; phép so lượt gửi lại; bản ghi gói.
- **Điểm nối cho [P-E41](P-E41-lenh-tauri-menh-de.md):** `create_proposition` nhận `note` (rỗng là không có), `edit_note(v, ctx, id, note)`, đọc ở `Proposition.note`. Lõi không chặn và không cắt độ dài.
- **Gói:** `note` chỉ ghi khi khác rỗng, `codec_version` giữ 1. Thiếu trường là trống; `null` hay sai kiểu là `io.unreadable` trước khi ghi. App cũ gặp gói **có** ghi chú thì báo không đọc được, không bỏ ghi chú lặng lẽ (suy từ `deny_unknown_fields`, chưa chạy app cũ thật).
- **Ca đỏ:** chạy trên mã đã thêm cột và trường mà chưa nối: ca 1, 3, 4, 5, 7, 9, 10, 11 đỏ. Ca 2, 6, 8 là hồi quy. Ca 8 (`null`) và ca 10 (khóa rỗng) thử thêm bằng một lỗi cố ý tạm thời, đều đỏ đúng chỗ.
- **Ngoài phạm vi:** `app/src/lib/samples/workspace.json` thêm `"note": ""` cho hai mệnh đề mẫu. Bộ thử `P-D07 round-four tables match the SQLite columns…` so dữ liệu mẫu với cột thật nên thêm cột là đỏ; P-K03 cũng gặp. Phiếu sau thêm cột ở bảng `prop_*` nên ghi sẵn tệp này vào Phạm vi sửa.
- **Kiểm:** fmt, clippy, DDL (2466), hợp đồng (795), mọi `tools/check_*` đạt. `cargo test` đạt cả lõi và `src-tauri`, trừ ba ca `p_c13_round_*` của N5 đỏ vì máy này chạy bằng root; chạy lại ba ca đó bằng người dùng thường thì xanh. `app/`: check, lint, prettier, 603 ca Node đạt; Playwright để CI.
- **Còn mở:** lệnh Tauri ([P-E41](P-E41-lenh-tauri-menh-de.md)), ô nhập ([P-E42](P-E42-noi-man-menh-de.md)).
- **Tiêu hao:** một phiên; không đo được phần trăm hạn mức.

**Câu hỏi cho TL:** không có.

**Đóng phiếu (TL, 30/12):** PR #1385 đã gộp vào `main` qua PR ghép #1415. Không còn câu hỏi. [P-G09](P-G09-mot-canh-nhieu-viec-cua-menh-de.md) thêm cột cùng kiểu: kê `app/src/lib/samples/workspace.json` ở Phạm vi sửa.
