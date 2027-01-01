# P-F44 · Khép phiên viết thì luôn có mốc cuối phiên, kể cả khi mọi chữ đã tự lưu

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Lịch sử bản văn, Soạn thảo.
- **Bản sửa của** Không có. Câu 2 của [#1262](https://github.com/nguyenvanhoang0/Lilikan/pull/1262) (P-E25): `Autosave.flush` không gửi gì khi hết chữ mới, nên phiên đã tự lưu xong thì khép mà không có mốc, trái A13 «cuối mỗi phiên có sửa». TL sửa 30/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0630.md), mục 6. TL sửa 1/1 theo mô phỏng [#1710](https://github.com/nguyenvanhoang0/Lilikan/pull/1710). TL sửa 1/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1030.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3) · **Mô phỏng** #1710 đã duyệt 1/1 · **Trạng thái** xong · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-E25](P-E25-noi-cot-phien-ban.md) đã gộp #1262) ([P-E93](P-E93-tu-thu-lai-khi-luu-loi.md) đã gộp #1324); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F44`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | dòng 1–60 | 1–60 | 709 |
| 2 | `app/src/lib/workspace/autosave.ts` | dòng 125–156 | 125–156 | 242 |
| 3 | `app/src/lib/workspace/autosave.ts` | dòng 260–385 | 260–385 | 523 |
| 4 | `app/src/lib/workspace/writing-session.ts` | dòng 269–306 | 269–306 | 235 |
| 5 | `app/src/lib/workspace/writing-session.ts` | dòng 372–472 | 372–472 | 508 |
| 6 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 540–578 | 540–578 | 84 |
| 7 | `crates/lilikan-core/src/foundation/n4_versions/mod.rs` | dòng 176–206 | 176–206 | 127 |

## Mục tiêu

Viết hai tiếng ở Chương 12, dừng vài giây rồi sang Chương khác. Cột Phiên bản có mốc «Cuối phiên 21:40» của buổi đó. Nay chỉ có mốc khi rời đúng lúc còn chữ chưa kịp tự lưu, nên phần lớn buổi viết không có mốc nào, và dọn lịch sử sau đó bỏ mất.

## Bất biến

1. Phiên **có sửa** thì khép có đúng một mốc cuối phiên, mang nội dung bản cuối.
2. Phiên không sửa gì thì không tạo mốc, không tạo revision, **không gắn mốc cho bản của phiên trước**.
3. Không chụp hai mốc cho cùng một bản; gửi lại cùng `op_id` vẫn một mốc.
4. Khép phiên không chậm hơn thấy được, không đổi điểm Viết tiếp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; chuyển Chương, về Thư viện, đóng cửa sổ | mỗi lối một mốc |
| 2 | Chỉ mở đọc; gõ rồi Hoàn tác hết trong lúc chưa lưu | không mốc |
| 3 | Rời khi còn chữ chưa lưu | như nay, một mốc |
| 4 | **Còn chữ chưa lưu**, lưu lỗi lúc khép | theo cổng kết phiên và nhịp của [P-E93](P-E93-tu-thu-lai-khi-luu-loi.md); lưu được thì có mốc |
| 4b | Chữ đã lưu hết, chỉ còn lượt ghi mốc; lượt đó lỗi, hoặc lõi im lặng | gửi **một** lượt, hết hạn ngắn thì vẫn đổi Chương, đóng cửa sổ được; không báo «chưa lưu», không hỏi bỏ. Phiên đó có thể thiếu mốc |
| 5 | Mất phản hồi, gửi lại; app sập giữa phiên rồi mở lại | một mốc; không tạo mốc giả cho phiên bị sập |
| 5b | Tối qua app sập, bản cuối chưa có mốc; hôm nay chỉ mở đọc, hoặc gõ rồi Hoàn tác hết | không gửi gì; bản tối qua không thành «Cuối phiên» với giờ hôm nay |
| 6 | Khôi phục phiên bản (P-E25) | vẫn đúng một mốc trước khi khôi phục |
| 7 | Sao lưu cuối phiên của P-B61, bản đếm chữ của Hành trình viết | không chạy thêm lượt, không đếm trùng |

## Phạm vi sửa

`app/src/lib/workspace/` và bộ thử; bộ thử adapter ở `src-tauri/src/tests/` (chỉ thêm ca); `app/tests/`. Không lệnh mới.

## Hợp đồng

- Lõi đã nhận lượt `session_end` không đổi chữ: không tạo revision, ghi mốc cho bản đang có nếu bản đó chưa có mốc. Phần thiếu chỉ ở giao diện.
- **Luật gửi:** chỉ gửi lượt chốt khi phiên này đã có ít nhất một lượt lưu ra revision mới, hoặc còn chữ khác bản đã lưu. Gõ rồi Hoàn tác về đúng bản đã lưu thì không gửi.
- P-A92 xóa dấu so sánh theo lượt này: [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) sửa để mốc không có chữ mới thì không xóa.
- **Còn chữ chưa lưu mà phiên chưa có lượt lưu nào ra revision mới:** gửi một lượt `auto` trước; lõi so bằng khóa nội dung nên gõ rồi Hoàn tác thì không ra revision. Ra revision mới mới gửi tiếp `session_end`. Không tự so JSON ở giao diện.
- Lượt `auto` đang bay lúc khép phiên: đợi xong rồi vẫn gửi `session_end`; `#drain` nay thoát sớm khi hết chữ chờ.
- **Giữ** `keepMark` ở `StudioPage.svelte`: Khôi phục khi phiên hôm nay chưa sửa gì (ca 6) không đi qua đường này.
- Ca 7: phần không chạy thêm lượt sao lưu là của P-E97 (đã gộp #1637); không sửa `src-tauri/src/editor.rs`.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05, MHT-06; Telex, VNI.
- **Ngoài miền:** số mốc giữ lại.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1 đỏ trước khi sửa, qua lệnh thật.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1894 đã duyệt Đạt).
- [ ] Bộ thử phiên viết, chuyển quyền, đóng cửa sổ, sao lưu cuối phiên đạt.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1894 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1894 đã duyệt Đạt.

## Không làm

Màn Phiên bản.

## Bàn giao

Đã đọc 7/7. Đọc thêm: `sample-versions.ts`, `DocPane.svelte` (`markSaved`, `leave`) để biết `keepMark` và lối đóng trang.

**Trạng thái.** Phiên có sửa khép thì bản cuối có đúng một mốc, kể cả khi chữ đã tự lưu hết. Lõi, lệnh, danh mục không đổi.

- `autosave.ts`: phiên chưa ghi ra bản nào thì chữ chưa lưu đi bằng `auto`; `markEnd` gửi một lượt `session_end` cho bản cuối do chính phiên ghi ra, lỗi hay hết hạn thì bỏ.
- `writing-session.ts`: lượt ghi mốc đi cùng lúc với điểm Viết tiếp.
- Giữ `keepMark` ở `StudioPage.svelte`, không sửa `editor.rs`.

**Bảng ca → bộ thử.** N là `session-end.test.js`, E là `session-mark.spec.js`, R là `src-tauri/src/tests/session_end.rs`. Chuỗi lượt lưu ở `p-f44/session-saves.json`: N so với phiên viết thật, R chạy lại trên lõi thật.

| Ca | Bộ thử | Trên mã cũ |
|---|---|---|
| 1 | N, E (ba lối rời), R | đỏ; R đỏ với chuỗi lượt lưu của mã cũ (0 mốc) |
| 2, 5b | N, E, R | đỏ: gõ rồi Hoàn tác gắn mốc cho bản tối qua |
| 3 | N, E, R | hồi quy; phiên chưa lưu lượt nào thì nay đi hai lượt |
| 4 | N | hồi quy |
| 4b | N (ba mã lỗi, lõi im lặng), E | đỏ |
| 5 | N, R | N đỏ; R hồi quy |
| 6 | E, `versions-live.spec.js` | hồi quy |
| 7 | R (nhật ký), `package_jobs/automatic/idle.rs` | hồi quy |

**Ca cũ phải đổi** vì chữ đầu tiên của phiên nay đi bằng `auto`: `writing-session.test.js`, `edit-handover.test.js`, `writing-flow`, `studio-frames`, `window-frame`, `draft-move`, `incident`, `studio-palette`. Chỉ đổi lượt lưu được chờ.

**Câu hỏi cho TL**

1. Ca 4b ghi «hết hạn ngắn» nhưng danh mục không có số riêng; đang dùng `[luu] cho_ket_qua_toi_da` (15 giây). Có thêm tham số ngắn hơn không?
2. Tác giả chọn bỏ phần chưa lưu: phiên đã có bản lưu trước đó cũng không được ghi mốc. Có cần không?

**Còn mở.** Hai chú thích ngoài Phạm vi sửa đã cũ: `DocPane.svelte` (trên `markSaved`) và `src-tauri/src/editor.rs` (trên `after_save`) ghi chữ đã tự lưu hết thì không có lượt chốt. #1678 cũng sửa `writing-session.test.js`: bên gộp sau lấy `main`.

Tiêu hao: một phiên; không đo được % hạn mức.

**Đóng phiếu (TL, 2/1):** PR #1894 đã gộp vào `main` qua PR ghép #1949. Khép phiên luôn có mốc cuối, kể cả khi chữ đã tự lưu. Hai chú thích cũ ở P-C50 hàng 15.
