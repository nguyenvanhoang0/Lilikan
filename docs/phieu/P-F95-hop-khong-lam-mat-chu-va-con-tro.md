# P-F95 · Hộp gửi lỗi không mất chữ, đóng hộp thì con trỏ về đúng chỗ

- **Tạo lúc** 2027-01-01 03:55 (UTC+07:00)
- **Ảnh hưởng đến** Mọi hộp nhập, Soạn thảo.
- **Bản sửa của** Không có. Ba việc có sẵn mà [P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md) để lại ở Bàn giao và báo cáo duyệt [#1635](https://github.com/nguyenvanhoang0/Lilikan/pull/1635), gom một phiếu. TL sửa 1/1 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0430.md). TL sửa 1/1 theo [kiểm định mã nguồn 1/1 7:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/0748.md). TL sửa 1/1 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0930.md). TL sửa 1/1 theo [báo cáo định kỳ 17:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1730.md). TL sửa 2/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0330.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-F25](P-F25-hop-nhap-con-lai-qua-cong-cho.md) đã gộp #1635) ([P-F46](P-F46-cot-phien-ban-luot-hai.md) đã gộp #1678); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)
- **Gấp** (1/1): hộp gửi lỗi làm mất chữ đã nhập; phải xong trước beta.

## Mục lục đọc

**4 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F95`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/ui/overlay/modal.ts` | dòng 1–60 | 1–60 | 371 |
| 2 | `app/src/lib/features/versions/CreateVersionDialog.svelte` | dòng 1–70 | 1–70 | 334 |
| 3 | `app/src/lib/features/journey/GoalDialog.svelte` | dòng 1–60 | 1–60 | 234 |
| 4 | `docs/phieu/P-F25-hop-nhap-con-lai-qua-cong-cho.md` | dòng 24–60 | 24–60 | 697 |

## Mục tiêu

Gõ tên cho một phiên bản, bấm lưu, ổ vừa bị rút: hộp còn nguyên với chữ đã gõ, báo lỗi và Thử lại. Nay hộp đóng trước khi gửi nên chữ mất. Đang gõ ở ô tìm, mở rồi đóng một hộp bằng chuột: gõ tiếp vào đúng chỗ cũ. Nay ô có focus mà không có con trỏ, phím gõ bị bỏ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ghi lỗi ở: tạo phiên bản, tạo cột mốc, đổi tên cột mốc, Mục tiêu viết | hộp **còn mở**, chữ còn, có câu lỗi **trong hộp** và Thử lại, không hiện lỗi lần hai ở cột phía sau; ghi xong mới đóng. Đang gửi thì nút chạy, Esc không đóng |
| 1c | Tạo phiên bản khi phần đang viết chưa lưu được | trong hộp ghi «Chương chưa lưu được nên chưa tạo phiên bản.», tên còn nguyên |
| 1b | Thử lại sau lỗi không rõ đã ghi chưa | cùng `op_id`, không ra hai mục. Sửa chữ sau một lỗi **chắc chắn chưa ghi** thì dùng `op_id` mới; chưa rõ đã ghi chưa thì đọc lại danh sách trước khi gửi |
| 1d | Hộp Tạo phiên bản ghi hai lệnh: v2 đã tạo mà đặt tên cho v1 lỗi | đóng hộp, hàng v1 mở sẵn ô đổi tên với chữ đã gõ, kèm lỗi và Thử lại; không tạo thêm phiên bản |
| 2 | Con trỏ ở giữa một ô không tự lưu (ô tìm), mở hộp rồi đóng bằng chuột, Esc, Enter | con trỏ về đúng chỗ, đoạn đang chọn còn nguyên; gõ tiếp vào ô, không vào bài |
| 2a | Đang gõ dở tên Chương (ô tự lưu khi mất focus), mở hộp rồi đóng | lưu được: tên mới đã vào, focus về nút tên. Lưu lỗi: ô còn mở, con trỏ về đúng chỗ |
| 2b | Như 2 mà ô cũ đã biến mất, hoặc tác giả đã bấm sang chỗ khác | không kéo focus về |
| 2c | Con trỏ ở trong bài | như nay, bài tự giữ con trỏ; gõ Telex ngay sau khi đóng hộp không mất dấu |
| 3 | Bị hỏi khi đổi màn, chọn «Ở lại», rồi bấm Lùi | một lần là về màn trước. Nay lịch sử có hai mục cùng địa chỉ |
| 4 | Gõ dở ở hộp Cảnh dự kiến, hộp Timeline mới, hộp đổi tên hồ sơ rồi đóng cửa sổ hay đổi màn | được hỏi như các hộp của P-F25 |
| 4b | Như ca 4 ở hộp «Tên khác», tạo tag, tạo trường mới, tên mục nhỏ, và trang Tạo hồ sơ | được hỏi. Đăng ký đặt ở hai khung chung `ProfileDialog`, `FormDialog`, hộp chỉ báo «đã gõ gì chưa»; một ca quét `features/` tìm hộp có ô chữ mà không đăng ký |
| 4c | Đang gõ tên mới của phiên bản ở hàng trong cột Phiên bản ([P-F46](P-F46-cot-phien-ban-luot-hai.md) ca 9) rồi đóng cửa sổ hay đổi màn | tên được lưu trước khi đi, lưu lỗi thì hỏi như ca 4 |
| 4d | Đang Tập trung, khung mở bản chính để đọc vì bản đang viết là bản khác (P-F46 ca 12c) | dải «Mở v2», «Viết bản này» vẫn hiện; nay dải bị cất nên gõ không ra chữ mà không biết vì sao |

## Phạm vi sửa

`app/src/lib/ui/overlay/`; `app/src/lib/features/versions/`, `journey/`, `wiki-browse/`, `wiki-usage/`, `wiki-edit/`, `scene-forms/`, `studio-frames/` (chỉ các chỗ ở Bảng ca); `app/src/app/` và nơi giữ lịch sử màn (ca 3); `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Ca 2 sửa **một chỗ** ở `ModalFocus`: nhớ vùng chọn của ô lúc mở, trả lại khi đóng. Phần `LeaveQuestion.svelte` của P-F25 đang tự làm việc này: bỏ, dùng chung.
- Ca 1 theo cách của `wiki-browse/ProfileDialog.svelte` (đã ở lại khi ghi lỗi, giữ `op_id`); không viết cách thứ hai. [P-F51](P-F51-muc-tieu-theo-ky.md) (#1714) đang sửa `GoalDialog`: bên gộp sau lấy `main`.
- Đổi lựa chọn mà không gõ chữ nào thì rời màn vẫn không hỏi: TL chốt 1/1.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-07; 1.100 và 1.440 px; Telex, VNI; chuột, bàn phím.
- **Ngoài miền:** giữ chữ dở của hộp qua lần mở app.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca đạt; ca 1, 2, 3 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình các hộp.

## Bàn giao

- **Trạng thái:** đủ các ca của Bảng ca, kể cả 1d. Đã đọc 4/4. Đọc thêm `live-versions.svelte.ts`, `version-writer.ts`, `App.svelte` (đổi màn), `EditableTitle.svelte` vì phải nối vào đó.
- **Đã làm**
  - Tạo phiên bản, Mục tiêu viết: gửi khi hộp còn mở, lỗi và «Thử lại» trong hộp. Chưa rõ đã ghi chưa thì ô khóa và gửi lại đúng lượt cũ.
  - Cột mốc: `MilestoneList`, `RenameDialog`, `write-problem.ts` chép nguyên từ P-F49 (#1876, ca 14) để không có hai cách làm.
  - `ModalFocus` nhớ con trỏ của ô nhập; `LeaveQuestion` bỏ phần tự làm.
  - Chọn «Ở lại» thì lịch sử về đúng mục cũ (`returnTo` ở `router.ts`), không viết đè địa chỉ.
  - Cổng chờ lưu nối ở `ProfileDialog`, `FormDialog`, `UsageDialog` (prop `dirty`), hộp tag, Cảnh, Timeline mới, trang Tạo hồ sơ. Ô đổi tên ở hàng phiên bản đăng ký như `EditableTitle`.
- **Kiểm:** `dialogs-keep-words.spec.js`, 45 ca, chạy lặp 10/10. Trên mã cũ 31 đỏ, 14 hồi quy (đóng hộp bằng Esc, Enter; 2b; 2c; hộp để nguyên thì không hỏi; tên Chương của ca 2a).
- **Ca cũ đổi kỳ vọng:** `versions-live` ca 8, 9 (lỗi nằm trong hộp), 12c (dải còn hiện khi Tập trung), «no frame takes the edit right» (hộp che nút nên gọi thẳng); `wiki-write` (mới gõ tên cũng được hỏi); `live-journey` P-E56 ca 7 (focus về hàng); `period-goal` «a refused archive during a switch» (lỗi trong hộp).
- **Ngoài Phạm vi:** một thuộc tính `data-title-edit` ở `ui/basic/EditableTitle.svelte`, để ca 2a tìm lại nút tên.
- **Đã lấy `main` có P-F51 (#1714):** hộp Mục tiêu viết giữ đủ phút, tuần, tạm dừng, hạn chờ của P-F51 và ở lại khi ghi lỗi theo ca 1, kể cả Tạm dừng, Tiếp tục. Đổi cách đo hay kỳ mà mục tiêu cũ không bỏ được: mục tiêu mới được bỏ như P-F51, nhưng hộp ở lại với điều đã nhập thay vì đóng rồi báo ở góc. Chỉ khi lượt bỏ đó cũng lỗi thì hộp mới đóng, thông báo có «Thử lại».
- **Chạm:** #1876 ở `journey/` (ba tệp giống hệt; `Journal`, `JourneyPage`, `DailyGoal` xung đột). Bên gộp sau lấy `main`; ở `DailyGoal` giữ `submit`, `start`, `closed` của PR này.
- **Phần hình:** [P-F95](../phat-trien/no-hinh/P-F95.md).
- **Tiêu hao:** hai phiên (phiên hai lấy `main`); không đo được % hạn mức.

**Câu hỏi cho TL**

1. Trang Tạo hồ sơ: đổi màn thì hộp «Bỏ trang hồ sơ mới?» của trang hỏi; đóng cửa sổ, đổi kho thì hộp chung hỏi. Nút «Tạo hồ sơ» trong hộp để P-F54 ca 12. Đúng ý không?
2. «Kho đang bận» được coi là chưa rõ kết quả, như `daily-goal` đang làm, nên ô khóa tới khi thử lại hay bỏ. Có muốn cho sửa chữ ngay ở lỗi này không?
