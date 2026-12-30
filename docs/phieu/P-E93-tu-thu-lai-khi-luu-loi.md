# P-E93 · Lưu lỗi thoáng qua thì tự thử lại; chép được chữ khi chưa lưu được

- **Tạo lúc** 2026-12-29 19:50 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo, tự lưu.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 19:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1918-giu-ban-thao.md), MD-11 (mức đỏ, TL đã đọc mã xác nhận) và MD-14. **Làm sớm:** đang có thể mất chữ. TL sửa 30/12 theo mô phỏng [#1311](https://github.com/nguyenvanhoang0/Lilikan/pull/1311).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N3), UI/UX · **Mô phỏng** #1311 đã duyệt 30/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**14 mục · khoảng 2.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E93`; không mở cả tệp. Đọc đủ 14/14 mục trước khi sửa, ghi "Đã đọc 14/14" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/workspace/autosave.ts` | dòng 125–286 | 125–286 | 708 |
| 2 | `app/src/app/DocPane.svelte` | dòng 200–230 | 200–230 | 103 |
| 3 | `app/src/app/StudioPage.svelte` | dòng 1206–1265 | 1206–1265 | 293 |
| 4 | `app/src/app/StudioPage.svelte` | dòng 1428–1460 | 1428–1460 | 114 |
| 5 | `app/src/lib/features/resume/StatusBar.svelte` | dòng 120–202 | 120–202 | 287 |
| 6 | `docs/phat-trien/Lilikan-Xu-ly-duyet-vong-1-dot-4-2026-12-06.md` | dòng 81–81 | 81–81 | 45 |
| 7 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 6–13 | 6–13 | 203 |
| 8 | `app/src/lib/workspace/autosave.ts` | dòng 48–50 | 48–50 | 24 |
| 9 | `app/src/app/DocPane.svelte` | dòng 287–306 | 287–306 | 55 |
| 10 | `app/src/app/StudioStatus.svelte` | dòng 214–234 | 214–234 | 49 |
| 11 | `app/src/app/doc-pane.ts` | dòng 21–53 | 21–53 | 209 |
| 12 | `app/src/lib/workspace/writing-session.ts` | dòng 291–303 | 291–303 | 33 |
| 13 | `app/src/lib/workspace/writing-session.ts` | dòng 376–391 | 376–391 | 113 |
| 14 | `app/src/app/StudioPage.svelte` | dòng 1758–1769 | 1758–1769 | 34 |

## Mục tiêu

Windows cập nhật làm ổ C đầy lúc 21:00, 21:05 lại có chỗ. Tác giả vẫn viết tới 22:30. Lúc 21:05 app tự lưu lại được, câu lỗi tự hết. Nay từ lượt lỗi thứ tư app **thôi tự lưu hẳn** tới khi tác giả bấm «Thử lại»: mất điện lúc 22:30 là mất một tiếng rưỡi chữ, trong khi thanh trạng thái ghi «vẫn được giữ lại».

## Bất biến

1. **Còn chữ chưa ghi thì còn một lượt thử được hẹn,** khi lỗi thuộc loại `retry = true`. Lỗi `retry = false` dừng như nay (B05-Q8 giữ nguyên lý do).
2. Mỗi lượt gửi lại giữ đúng `op_id` và nội dung của lượt lỗi; phần gõ thêm đi ở lượt sau. Không tạo hai revision cho một lượt.
3. Không gửi dồn: một lúc chỉ một lượt, thưa dần tới mức trần.
4. **Câu trên màn nói đúng điều app đang làm.**
5. Chữ chưa lưu luôn có lối mang đi mà không cần kho.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu: `db.disk_full` 5 phút rồi hết, viết tiếp | tự lưu, câu lỗi hết, đủ chữ sau khi mở lại |
| 2 | `db.busy` liên tục 2 phút, không gõ | khoảng cách giữa hai lượt là 5, 10, 20, 40, rồi mỗi 60 giây |
| 2b | Như ca 2 mà vẫn gõ, 4 giây một lần | cùng dãy nhịp, không dày hơn (mô phỏng: chỉ đổi giờ hẹn thì gõ tiếp kéo về 30 lượt trong 2 phút) |
| 2c | Đang trong chuỗi lỗi | câu trên thanh không nhấp nháy giữa «Đang lưu…» và câu lỗi, trình đọc màn hình đọc một lần |
| 3 | Lỗi `retry = false` | dừng, câu lỗi như nay, có «Thử lại»; riêng `internal.bug` vẫn thử nhanh ba lượt rồi mới dừng, như nay |
| 4 | Lượt thử lại thật ra đã ghi ở lần trước mà mất phản hồi | nhận kết quả cũ, một revision, mỗi dấu gửi một lần |
| 5 | Bấm «Thử lại» khi đang hẹn; đổi Chương; đóng cửa sổ | gửi ngay, hẹn cũ bỏ; qua cổng kết phiên như nay; cổng lỗi thì vẫn còn một lượt được hẹn (`flush` nay xóa mọi hẹn) |
| 6 | Máy ngủ rồi dậy khi đang hẹn | thử lại một lượt, không dồn |
| 7 | Đang lỗi, bấm «Sao chép văn bản thuần» | chép đúng chữ đang trên màn, báo «Đã sao chép phần đang viết, gồm chữ chưa lưu» |
| 8 | Đang lỗi, bấm «Sao chép Markdown» | có câu báo vì sao chưa chép được, clipboard giữ nguyên |
| 9 | Đóng cửa sổ lần hai khi vẫn lỗi | hộp có thêm «Sao chép phần đang viết»; chép chữ của khung đang giữ phiên chưa lưu, không phải khung chính; bấm xong hộp còn mở |

## Phạm vi sửa

`app/src/lib/workspace/autosave.ts`, `writing-session.ts` và bộ thử, `app/src/app/DocPane.svelte`, `doc-pane.ts`, `StudioStatus.svelte`, `StudioPage.svelte`, `app/src/lib/features/resume/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (hai tham số, phiếu cho phép) và tệp sinh; dòng B05-Q8 ở tài liệu 06/12; dòng 44 của Hợp đồng giao tiếp v0. Không Rust.

## Hợp đồng

- Hai tham số `[luu] thu_lai_khi_loi_dau = 5000`, `thu_lai_khi_loi_tran = 60000` ms, `thu`, nguồn «TL 30/12, P-E93»; mỗi lần gấp đôi tới mức trần (bộ sinh tham số không nhận danh sách).
- Lõi trả lỗi `retry = true` thì vào nhịp ngay từ lượt lỗi đầu, bỏ ba lượt gửi dồn. Quá hạn (`op.timeout`) giữ ba lượt gửi ngay rồi mới vào nhịp.
- Một biến hẹn riêng cho lượt lỗi: `change()` thấy đang có hẹn này thì chỉ nhận chữ, không đặt hẹn 1,5 giây.
- Báo «Chưa lưu được» từ lượt lỗi **thứ hai** liền nhau; giờ trong câu là giờ của lượt lỗi đầu tiên trong chuỗi.
- Câu ở thanh: «Chưa lưu được từ 21:00. Lilikan đang thử lại.» Lỗi không tự hết được: giữ câu nay và nêu nguyên nhân.
- Dòng nguyên nhân ở đầu bài không cuộn mất khi còn lỗi.
- Cổng kết phiên, chuyển quyền sửa giữ nghĩa hiện tại: đang hẹn vẫn tính là **chưa lưu xong**.
- Trùng tệp với #1259 (P-E70), #1284, #1294: nên nhận sau khi #1259 gộp; bên gộp sau lấy `main`. [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md) cũng sửa hộp đóng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06; Telex, VNI; Doc 20.000 tiếng.
- **Ngoài miền:** ghi chữ ra bộ đệm cứu khi kho không ghi được; mất điện trong lúc ổ vẫn đầy.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2, 2b, 7, 8, 9 đỏ trước khi sửa; dùng đồng hồ giả, không chờ thật.
- [x] Bộ thử phiên viết, chuyển quyền, đóng cửa sổ sẵn có đạt; ca nào đòi «dừng sau 3 lần» với lỗi `retry = true` thì đổi theo Bất biến 1, kể tên ở Bàn giao.
- [ ] **Người kiểm:** làm đầy một ổ ảo trên Windows rồi giải phóng, xem chữ tự lưu lại.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1324 đã duyệt Đạt.

## Không làm

Đổi nhịp tự lưu lúc bình thường.

## Bàn giao

PR #1324. Đã đọc 14/14. Đọc thêm: `FindBar.svelte` (vị trí dính, để dòng nguyên nhân không đè thanh tìm), `edit-handover.ts`, các bộ thử sẵn có.

- **Kết quả:** lỗi `retry = true` không còn làm vòng lưu dừng. Lượt lỗi giữ `op_id` và nội dung, gửi lại sau 5, 10, 20, 40, rồi mỗi 60 giây; gõ thêm chỉ chờ theo sau. Quá hạn gửi ngay ba lượt rồi vào nhịp đó. `internal.bug` và lỗi khác như cũ. Bỏ phiên thì không gửi lại nữa.
- **Câu trên màn:** báo từ lượt lỗi thứ hai, kèm giờ của lượt đầu, đứng yên tới khi lưu được hoặc dừng. Cổng kết phiên, sao chép và «Thử lại» báo ngay từ lượt đầu, vì tác giả đang chờ câu trả lời.
- **Sao chép:** đang lỗi thì chữ thuần lấy thẳng từ trình soạn. Hộp đóng chép chữ của khung đang giữ phiên.
- **Bộ thử:** 14 ca ở `autosave.test.js`, 10 ca ở `app/tests/save-retry.spec.js`; bảng ô → ca ở thân PR.
- **Ca cũ đổi theo Bất biến 1:** `session_end flush resends a save left unanswered…` (thêm lượt thứ năm), `accepts a late success after a retryable error…` (lượt ba không còn ở 16,7 giây), `lost replies end in the error…` ở `resume.spec.js` (câu mới). `B13-1`, `B59-8 a failed leave…` (`drafts.spec.js`) và `case 11` (`studio-frames.spec.js`) chỉ nới hạn chờ từ 5 lên 10 giây, vì lượt thử lại nay cách 5 giây.
- **Khung tạm:** bản sao A24, L3; nợ hình ở `docs/phat-trien/no-hinh/P-E93.md`.
- **Người kiểm:** ổ ảo đầy trên Windows, chưa làm. Lõi ghi lại được sau khi ổ đầy rồi có chỗ chỉ mới kiểm với lỗi giả ở bộ lệnh mẫu.
- **Sửa sau duyệt vòng 1:** nới hạn chờ hai ca trên (CI đỏ); thêm ca bấm «Đóng cửa sổ» sau khi app lưu xong phía sau hộp; lượt không có phản hồi cũng thôi gửi lại khi đã bỏ phiên (ca mới, đỏ trên mã cũ: 4 lượt gửi thay vì 1). Đã lấy `main`.

**Câu hỏi cho TL** (TL trả lời 29/12: giữ cả hai)

1. Hộp đóng đổi câu khi app vừa lưu xong lúc hộp còn mở: «Phần vừa sửa đã lưu xong. Đóng bây giờ không mất chữ nào.», nút «Đóng cửa sổ». P-F28 theo.
2. «Thử lại» gửi ngay một lượt rồi theo tiếp dãy nhịp, không về 5 giây.

**Đóng phiếu (TL, 30/12):** PR #1324 đã gộp vào `main` qua PR ghép #1377. giữ cả hai câu của hộp đóng và cách «Thử lại».
