# P-M17 · Ý tưởng: vòng đời, lượt dùng có trạng thái riêng, đặt theo Quyển, Dùng chung và sao chép

- **Tạo lúc** 2026-12-17 20:20 (UTC+07:00)
- **Ảnh hưởng đến** phiếu duyệt thẻ (P-M26, dự kiến), lệnh Tauri Ý tưởng (P-B41, dự kiến).
- **Bản sửa của** Không có. Bước 7A §2 của [15](../hien-hanh/Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md), danh sách đợt 3 ngày 17/12.

- **Làn** D · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-M16](P-M16-y-tuong-ghi-nhanh-tag-danh-sach-tim.md) (đã xong), [P-A34](P-A34-dung-chung-va-ban-sao-co-nguon.md); **Mở khóa** P-M26, P-B41 (dự kiến)

## Mục lục đọc

**5 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M17`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 600–640 | 600–640 | 975 |
| 2 | `docs/phat-trien/sqlite/workspace/m01_idea/0001_khoi_tao.sql` | toàn tệp | 1–81 | 474 |
| 3 | `docs/phat-trien/sqlite/README.md` | dòng 1–48 | 1–48 | 769 |
| 4 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | dòng 76–82 | 76–82 | 259 |
| 5 | `docs/phieu/P-A34-dung-chung-va-ban-sao-co-nguon.md` | Hợp đồng | 29–34 | 115 |

## Mục tiêu

Tác giả đặt vòng đời Mới / Giữ / Để sau cho ý, gắn một ý vào nhiều đích với trạng thái riêng (Tham khảo → Dự định dùng → Đã dùng), đặt ý của Truyện vào Quyển, dùng ý ở Thư viện trong nhiều Truyện bằng tham chiếu, và sao chép thành bản riêng có nguồn. Kiểm bằng: ý ở Thư viện gắn vào hai bản thảo rời, một «Đã dùng», một «Dự định dùng»; tóm tắt đọc ra «Đã dùng ở 1 nơi · Dự định dùng ở 1 nơi».

## Điểm nối

- `P-M16` (#322) → `modules/m01_idea/ideas.rs` (`create_idea`, `edit_idea`, `read_idea`, `list_ideas`), `lifecycle.rs` (Lưu trữ qua N1), `search.rs` (bộ chiếu), `tests.rs`.
- `P-A34` → ca dùng tham chiếu Dùng chung (N2) và dấu nguồn (N1); TL điền tên khi P-A34 gộp.

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` và migration mới `docs/phat-trien/sqlite/workspace/m01_idea/0002_<mô-tả>.sql` kèm bản nhúng theo `docs/phat-trien/sqlite/README.md`. Không sửa 0001.

## Quyết định TL 17/12 (chủ dự án đồng ý)

DDL 0001 lệch 09 M1 §3 ở hai chỗ; migration 0002 sửa:

- **Vòng đời:** thêm cột `ideas.lifecycle_code TEXT NOT NULL DEFAULT 'new'`, mã ở `[m01.idea] lifecycle_code` của `danh_muc_ma.toml` (`new`, `keep`, `later`); **không** `CHECK IN` (tập còn có thể tăng), ca dùng kiểm theo danh mục. Lưu trữ vẫn qua `objects`.
- **Lượt dùng:** dựng lại `idea_uses` để bỏ `CHECK (use_code IN ('planned', 'used'))`, mã ở `[m01.idea] use_code` (`reference`, `planned`, `used`); giữ mọi cột, khóa, chỉ mục và hàng cũ. Dựng lại bằng bảng mới, chép, bỏ bảng cũ, đổi tên, tạo lại chỉ mục trong một giao dịch; nếu khóa ngoại chặn (như P-M03 gặp) thì dừng và hỏi TL, không tự đổi cách.
- `ideas.status_code` giữ nguyên, không ghi ở phiếu này; trạng thái dùng tổng đọc dẫn xuất từ `idea_uses` (09 M1 §3 «Trạng thái sử dụng theo nhánh»).

## Hợp đồng

- **Vòng đời:** đổi Mới → Giữ hoặc Để sau và ngược lại; ý Lưu trữ không đổi được (`conflict.state`).
- **Lượt dùng:** gắn ý vào đích (`objects` có thật: bản thảo, Chương, cảnh) với `use_code = reference` mặc định; đổi trạng thái lượt; gỡ lượt (giữ lịch sử theo 09 M1 §3, cách giữ ghi ở Bàn giao); đích Lưu trữ hoặc mất vẫn đọc được lượt kèm tình trạng đích. Neo (`anchor_id`) để trống ở phiếu này.
- **Đặt theo Quyển:** `idea_placements` cho ý của Truyện, Quyển cùng Truyện (17 dòng 76–82); khác Truyện → `input.invalid`.
- **Dùng chung:** ý ở Thư viện dùng trong Truyện bằng tham chiếu của P-A34; danh sách Ý tưởng của Truyện hiện ý tham chiếu kèm nguồn «Dùng chung».
- **Sao chép:** chép ý (tiêu đề, nội dung Doc, tag) sang phạm vi khác thành ID mới, ghi dấu nguồn `copy` qua P-A34; lượt dùng cũ giữ đích cũ.
- **Tóm tắt dùng:** theo ý: số nơi Đã dùng, Dự định dùng, Tham khảo.
- Ghi kiểm `idea.review` cho vòng đời, `idea.quick` cho lượt dùng, đặt chỗ, sao chép.

## Miền hỗ trợ

Chỉ các mã MHT. **Ngoài miền:** neo đoạn của lượt dùng (sau P-A33), nhánh phụ, đưa ý vào Wiki (P-M26 và sau).

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Migration 0002 và bộ kiểm DDL
- [ ] Vòng đời, lượt dùng, đặt theo Quyển
- [ ] Dùng chung và sao chép
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Kho có `idea_uses` cũ (`planned`, `used`) nâng cấp lên 0002: hàng giữ nguyên; thêm lượt `reference` được.
- [ ] Ý gắn hai bản thảo rời, một Đã dùng, một Dự định dùng: tóm tắt «Đã dùng 1 · Dự định dùng 1».
- [ ] Đổi vòng đời Mới → Để sau → Giữ; mã ngoài danh mục: `input.invalid`.
- [ ] Đặt ý của Truyện A vào Quyển của Truyện B: `input.invalid`.
- [ ] Ý ở Thư viện tham chiếu từ Truyện A: hiện trong danh sách của A với nguồn Dùng chung, cùng ID.
- [ ] Sao chép ý sang Truyện C: ID mới, tag và nội dung giống, dấu nguồn trỏ ý gốc; sửa bản sao không đổi bản gốc.
- [ ] Bản thảo đích Lưu trữ: lượt dùng còn đọc được kèm tình trạng; khôi phục bản thảo thì lượt hoạt động lại.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Duyệt thẻ, hàng đợi (P-M26); neo đoạn; đưa vào Wiki; lệnh Tauri, giao diện.

## Bàn giao

