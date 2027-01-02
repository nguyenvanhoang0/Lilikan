# P-G54 · Mệnh đề có hai đáp án cùng đúng: biết một là «Biết một phần»

- **Tạo lúc** 2026-12-31 08:30 (UTC+07:00)
- **Ảnh hưởng đến** Mệnh đề.
- **Bản sửa của** Không có. Chủ dự án chốt 31/12 08:03, câu 32 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). [Đối chiếu mục đích 31/12 4:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0413-menh-de.md), MD-230. TL sửa 31/12 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0830.md). TL sửa 1/1 theo [đối chiếu mục đích 1/1 5:16](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/0516-menh-de.md). TL sửa 31/12 theo mô phỏng [#1777](https://github.com/nguyenvanhoang0/Lilikan/pull/1777). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md). TL sửa 31/12 theo mô phỏng [#1783](https://github.com/nguyenvanhoang0/Lilikan/pull/1783). TL sửa 1/1 theo [báo cáo định kỳ 8:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0830.md).

- **Làn** D · **Bước** Đợt 4 (8C) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), Schema, Hợp đồng, UI/UX · **Mô phỏng** #1783 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-E42](P-E42-noi-man-menh-de.md) đã gộp #1878); **Mở khóa** —

## Mục lục đọc

**9 mục · khoảng 4.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G54`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md` | dòng 40–72 | 40–72 | 775 |
| 2 | `crates/lilikan-core/src/modules/m06_prop/answers.rs` | dòng 1–390 | 1–390 | 1.415 |
| 3 | `crates/lilikan-core/src/modules/m06_prop/answers/load.rs` | dòng 95–155 | 95–155 | 188 |
| 4 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 1–140 | 1–140 | 611 |
| 5 | `crates/lilikan-core/src/modules/m06_prop/closings.rs` | dòng 236–302 | 236–302 | 253 |
| 6 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 60–75 | 60–75 | 91 |
| 7 | `crates/lilikan-core/src/modules/m06_prop/mod.rs` | dòng 540–560 | 540–560 | 105 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/commands/values.rs` | dòng 90–210 | 90–210 | 328 |
| 9 | `docs/phat-trien/sqlite/workspace/m06_prop/0002_luot_va_nguoi.sql` | dòng 30–109 | 30–109 | 501 |

## Mục tiêu

«Ai giết ông Bảy?» có hai đáp án cuối: Dì Tư ra tay, Chú Năm tiếp tay. Chương 30 lộ Dì Tư: Lan và Độc giả là «Biết một phần (1 trên 2)», app chưa mời «Sáng tỏ». Chương 40 lộ Chú Năm: cả hai thành «Biết», app mới gợi ý «Sáng tỏ». Nay Chương 30 đã ghi mọi người biết hết, và Lan bênh Chú Năm thì bị gọi là «Nói dối».

## Bất biến

1. Mệnh đề có **một** đáp án cuối cho đúng bảng như nay, từng ô, trừ khi một người giữ **nhiều** điều «không phải» hoặc «nghi» (ca 11, 12).
2. Biết thêm một đáp án không làm mất đáp án đã biết; loại thêm hay nghi thêm một người cũng vậy. Điều mới chỉ thay điều **trái với nó**: «là X» trái với «không phải X» và «nghi X»; «không phải X» trái với «nghi X», cả hai chiều, điều sau thắng; «là X» trái với «là Y», «nghi Y» chỉ khi mệnh đề có tối đa một đáp án cuối, như Bất biến 8 của P-M67. «Là X» và «không phải Y» thì không trái nhau. App không tự suy ra người còn lại.
3. Kết quả bảng luôn tính lại, không lưu. Chỉ lưu điều tác giả nói: lượt chứng kiến đã thấy đáp án nào.
4. Câu «Không phải X» chỉ là «Nói dối» khi người nói **biết** X là đáp án.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Biết Dì Tư, tin thêm một người không phải đáp án | «Biết một phần», kèm điều tin sai |
| 3 | Biết Dì Tư, thật lòng nói «Không phải Chú Năm» | không là «Nói dối»: là nói sai mà không biết |
| 4 | Biết cả hai, nói «Không phải Chú Năm» | «Nói dối» |
| 5 | Chứng kiến, Bằng chứng khi có từ hai đáp án cuối | hộp hỏi đã thấy đáp án nào, chọn sẵn mọi đáp án như nay; ba đáp án mà thấy hai thì lưu đúng hai |
| 6 | Đổi từ hai đáp án cuối về một, rồi ngược lại | bảng tính lại; lượt đã ghi giữ nguyên |
| 7 | Gợi ý đóng khi Độc giả biết một trên hai | gợi ý «Sáng tỏ một phần» như luật nay cho người biết một phần; không gợi ý «Sáng tỏ» |
| 8 | Lọc «Biết đúng», «Tin sai» ở danh sách | người biết một phần không vào «Biết đúng»; có mục «Biết một phần» |
| 9 | Mệnh đề ngụ ý từ mệnh đề khác; gộp hồ sơ; gói | theo cùng luật; dữ liệu như cũ |
| 10 | 200 lượt, 20 người, 5 đáp án cuối | không chậm hơn nay, ghi số đo |
| 11 | Thám tử lần lượt loại Dũng ở Chương 12, Minh ở Chương 15, Chú Năm ở Chương 18 (MD-330) | bảng giữ cả ba «không phải»; nhắc lại điều đã loại là «Nói thật». Nay chỉ còn điều cuối, và câu cũ bị xếp «Nói bừa mà đúng» |
| 12 | Nghi Dũng rồi nghi thêm Minh; sau đó biết chắc là Minh | giữ cả hai người đang nghi, ô ghi đủ tên; biết chắc thì điều trái với nó bị thay |
| 12b | Nghi hai người, một đúng một sai | ô «Nghi», ghi cả hai tên, lọc như «nghi, chưa xác định» |
| 12c | Nghi Dũng và Minh, rồi loại Dũng; sau đó lại nghi Dũng | «Nghi Minh · đã loại Dũng», lọc như «nghi»; rồi «Nghi Dũng, Minh» |
| 12d | Đang nghi cả hai, người đó nói «Không phải Dũng» | trái với điều đang giữ: lời trái với **bất kỳ** điều đang giữ là trái |
| 12e | Chỉ có «không phải» | «Biết một phần»; có ít nhất một «nghi» thì là «Nghi» |
| 13 | Bỏ dấu đáp án cuối của Dì Tư sau khi đã có lượt thấy Dì Tư; xóa hẳn đáp án đó | người đó vẫn giữ điều đã thấy, bảng tính lại; xóa thì `conflict.state`, như lượt đang dùng đáp án |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m06_prop/` và bộ thử; `src-tauri/src/` (tệp lệnh Mệnh đề, kiểu trả về); `docs/phat-trien/sqlite/so_chu_so_huu.toml` (bảng con); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `prop_table_get`, `prop_list`, `prop_create` và các lệnh `prop_turn_*`, phiếu cho phép); `docs/phieu/P-M67-bang-cau-tra-loi-theo-nguoi.md` (đúng bốn chỗ kể ở Hợp đồng); `app/src/lib/features/propositions/`, `app/src/lib/bridge/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; **một** migration ở `docs/phat-trien/sqlite/workspace/m06_prop/` và phần gói; tệp sinh.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Chữ «Biết một phần» đã có ở lõi cho người biết «Không phải X» ([P-M67](P-M67-bang-cau-tra-loi-theo-nguoi.md)): dùng lại trạng thái đó, trả thêm số đáp án đã biết và tổng số.
- `prop.v1` không đổi: số đáp án đã biết và tổng số chỉ trả ở `prop_table_get`, `prop_list`. Chỉ biết «không phải X» thì vẫn «Biết một phần», số đã biết là 0.
- Đổi câu 2 trong Bất biến 2, Bất biến 3, 7 và ca 14 của P-M67; ghi một dòng trỏ sang phiếu này, kể tên ca đổi kỳ vọng ở Bàn giao.
- Ca 5: một bảng con giữ các đáp án đã thấy của lượt, đi theo gói; trống nghĩa là thấy đủ, nên lượt cũ như nay. Ô chọn chỉ hiện khi có từ hai đáp án cuối.
- **Lời của người biết một phần** (biết Dì Tư, chưa biết Chú Năm), mỗi dòng một ca:

| Lời nói | Xếp là |
|---|---|
| đổ cho Bác Ba, người ngoài | «Nói dối», như nay |
| nói «Chú Năm» mà trúng | «nói dối, vô tình đúng», như nay |
| «Không phải Chú Năm» | «hiểu lầm» |
| «Không phải Bác Ba» | «nói thật» |


## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** đáp án có thứ tự hay trọng số.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3, 7 đỏ trước khi sửa.
- [x] Bộ thử của P-M41, P-M67, P-K03, P-G09 đạt, trừ ca nêu ở Hợp đồng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi cách nhập đáp án.

## Bàn giao

- **Đã đọc** 9/9, thêm phần còn lại của `m06_prop` (lượt, gói, lệnh) vì bảng con đi qua cả ba.
- **Điểm nối:**
  - `answers/mind.rs` là luật thuần: một người giữ nhiều `Belief`, mỗi điều có mức và căn cứ riêng. `Cell.held` chỉ là điều đại diện, nên `prop.v1` không đổi.
  - Bảng con `prop_turn_seen_answers` (migration 0008). Gói ghi trường `seen_answers` chỉ khi tác giả chọn riêng, như `quote`; app cũ không đọc được gói có trường này.
  - Lệnh: `beliefs`, `known_count`, `total_count`; `seen_answer_ids`, `seen_indexes`, `seen_answers`; `standing` thêm `partial`.
- **Ca đổi kỳ vọng:** P-M67 ca 14 (`multiple_finals`). Theo ca 8: bốn ca P-K10 ở `standing.rs`, người biết một phần hay nghi đúng rời «biết đúng».
- **Bất biến 1** có ca so luật mới với bản chép luật cũ trên 6.000 kịch bản ngẫu nhiên (`single_final.rs`). Chỗ khác có chủ đích: câu hỏi 1.
- **Số đo ca 10:** bản release, 200 lượt, 20 người, 5 đáp án cuối: 4,7 ms, mã cũ 4,7 ms. Lọc 1.000 mệnh đề theo người: 49 ms, mã cũ 47 ms.
- **Ngoài Phạm vi sửa:** `src-tauri/src/tests/module_hooks.rs` và ba bộ thử ở `crates/lilikan-core/tests/` thêm trường mới để biên dịch.
- **Chỗ lệch bản sao:** A8 không có khung chọn đáp án đã thấy; dựng bằng ô chọn sẵn của app, dưới ô Người chứng kiến.
- **Kiểm:** `fmt`, `clippy`, bộ kiểm Python, svelte-check, eslint, prettier đạt; Node 819/819. Rust: lõi 5.176 ca và vỏ 971 ca đạt; ba ca `p_c13_round_*` đỏ vì máy chạy bằng root, chạy bằng tài khoản thường thì đạt. Sau bước tối ưu cuối chỉ chạy lại clippy và các bộ thử Mệnh đề. Ca giao diện Mệnh đề 104/104, năm ca mới lặp 10/10; chưa chạy trọn bộ giao diện (Chromium 1243, không phải bản ghim). Ca đỏ trên mã cũ: 1, 2, 3, 7, 11, 12b, 12c, 12d; ca 4 là hồi quy.
- **Tiêu hao:** một phiên; không đọc được % hạn mức.

**Câu hỏi cho TL:**

1. Một đáp án cuối, đang biết X, rồi Lật vỏ hay Tuyên truyền «không phải Y»: luật cũ làm mất X (Bất biến 1), Bất biến 2 nói không trái nhau. Đã giữ X. Đúng không?
2. Đang nghi X, nghe «là X» và Tin: vẫn là «nghi», như nay. Bất biến 2 có thể hiểu là lên «tin». Giữ vậy?
3. Một đáp án cuối, nghi cả Dũng và Minh mà nói «Là Dũng»: xếp là trái, theo chữ của ca 12d. Giữ vậy, hay coi là nói thật?
4. Mọi đáp án đã biết đều nghe từ lời dối: nhãn «Đúng, căn cứ sai (1 trên 2)», vào nhóm «biết một phần». Đúng ý không?
