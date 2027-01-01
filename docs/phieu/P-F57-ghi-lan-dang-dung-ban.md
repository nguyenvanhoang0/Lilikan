# P-F57 · Ghi lần đăng đúng bản, sửa được, ghi nhiều Chương một lượt; Tiến độ đếm đúng

- **Tạo lúc** 2026-12-30 08:55 (UTC+07:00)
- **Ảnh hưởng đến** Tiến độ.
- **Bản sửa của** Không có. Gộp P-F56 vào phiếu này 30/12 18:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu mục đích 30/12 8:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0815-tien-do-dang.md), MD-116, MD-117, MD-120, MD-121, MD-125. Lệnh đổi tên, đặt mặc định nơi đăng có sẵn, chưa màn nào gọi. TL sửa 30/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0930.md). TL sửa 30/12 theo [đối chiếu giao diện 18:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-30/1812-tien-do.md). TL sửa 30/12 theo [báo cáo định kỳ 18:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1830.md). TL sửa 31/12 theo [đối chiếu mục đích 9:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0912-tien-do-dang.md). Chủ dự án chốt 31/12 10:05, câu 13, 14 của [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md). TL sửa 31/12 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1030.md). TL sửa 31/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1230.md). TL sửa 31/12 theo [báo cáo định kỳ 14:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1430.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-G22](P-G22-lan-dang-dung-ban-va-sua-duoc.md) đã gộp #1423) ([P-F18](P-F18-trang-truyen-co-tab.md) đã gộp #1387) ([P-F73](P-F73-khung-danh-sach-va-trang-doc.md) đã gộp #1534); **Mở khóa** [P-G64](P-G64-nhieu-noi-dang-cung-luc.md)

## Mục lục đọc

**12 mục · khoảng 5.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F57`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/progress/RecordDialog.svelte` | dòng 30–240 | 30–240 | 656 |
| 2 | `app/src/lib/features/progress/StoryProgress.svelte` | dòng 1–332 | 1–332 | 1.090 |
| 3 | `app/src/lib/features/progress/progress-write.ts` | dòng 1–134 | 1–134 | 431 |
| 4 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 706–741 | 706–741 | 84 |
| 5 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 111–133 | 111–133 | 86 |
| 6 | `docs/thiet-ke/van-ban/A26-Theo-doi-quanh-Truyen.md` | dòng 293–301 | 293–301 | 169 |
| 7 | `app/src/lib/features/progress/progress.ts` | dòng 127–147 | 127–147 | 80 |
| 8 | `app/src/lib/features/progress/progress.ts` | dòng 217–443 | 217–443 | 870 |
| 9 | `app/src/lib/features/progress/ProgressPage.svelte` | dòng 373–433 | 373–433 | 165 |
| 10 | `app/src/lib/features/structure/stages.ts` | dòng 1–128 | 1–128 | 592 |
| 11 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 1198–1204 | 1198–1204 | 392 |
| 12 | `docs/phieu/P-M37-tien-do-dem-theo-muc-da-dat.md` | dòng 20–60 | 20–60 | 551 |

## Mục tiêu

Ngày 05 ghi lần đăng của tối 01/12: đổi ngày thì hộp tự chọn «v1, 01/12 21:40». Chọn nhầm Chương 13: ⋯ ở hàng đó có «Sửa…» và «Bỏ lần ghi nhầm…». Đưa 32 Chương đã đăng từ trước vào Lilikan bằng một lần ghi, không phải bấm gần trăm lần.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ngày 01/12 ở Mục tiêu | ô bản kê mốc kèm giờ, mới nhất trước; đổi ngày thì chọn sẵn mốc gần nhất trước hết ngày đó; tác giả đã tự chọn thì không đổi nữa |
| 2 | Chọn bản đã sửa sau ngày đăng | một câu «Bản này sửa sau ngày 01/12», vẫn cho ghi |
| 2b | Xác nhận sẵn sàng lúc 21:00, viết thêm một câu, rồi ghi lần đăng từ Kho (MD-250): nay nút mờ, bấm «Bản v1» thì ghi nhầm bản vừa sửa | ô bản luôn có bản đã xác nhận, chọn sẵn, ghi «v1 · đã xác nhận sẵn sàng 21:00», kể cả khi bản đó không có trong `saves` |
| 3 | Trang đọc của một lần đăng | «Mở bản v1», «Sửa ngày, liên kết, bản…», «Bỏ lần ghi nhầm…» (hỏi lại, có Hoàn tác) |
| 4 | «Ghi nhiều Chương đã đăng…» | từ Chương đến Chương, một nơi, một ngày chung hoặc ngày đầu kèm nhịp; xem trước danh sách kèm bản được chọn cho từng Chương; Chương không có bản nào trước ngày đó thì chọn sẵn **«Chưa rõ bản»**, đổi được từng Chương hoặc cả danh sách; Chương đã có lần đăng **ở nơi đang chọn** thì xem trước đã bỏ ra và nêu tên; Hoàn tác cả lượt |
| 4b | «Chưa rõ bản» ở hộp ghi một Chương; về sau tìm ra đúng bản | hàng ghi «Đã đăng 01/12 · chưa gắn bản»; trang đọc có «Gắn bản…», chọn một mốc đã lưu; «Mở bản» và so sánh mờ kèm lý do tới khi gắn |
| 5 | «Nơi đăng…» ở đầu trang | đổi tên, thêm nơi mới, đặt mặc định; lần cũ giữ nơi cũ. Đổi nơi mặc định khi còn Chương sẵn sàng ở nơi cũ: hỏi một lần có chuyển chúng sang nơi mới không. Chuyển thì xác nhận lại đúng bản đã xác nhận ở nơi cũ, không lấy bản đang viết; lỗi giữa chừng thì «Đã chuyển 9 trên 16 Chương» kèm Thử lại cho phần còn lại (TL 1/1) |
| 6 | Mất phản hồi, gửi lại; lỗi | theo hàng gửi của [P-E09](P-E09-noi-trang-tien-do.md); chữ và lựa chọn còn |
| 6b | Ghi 32 Chương một lượt, sửa ngày của Chương 5, rồi bấm Hoàn tác ở thông báo của lượt | nêu Chương 5 đã đổi sau lượt ghi, không bỏ nửa lượt; màn so giá trị đang có với giá trị lúc ghi trước khi gọi |
| 7 | Kho chỉ đọc; Đăng kỳ tắt | mờ kèm lý do; như nay |
| 8 | Ghi lần đăng cho Chương đã đăng (MD-351, TL 1/1 10:40) | dưới ô Chương có câu «Đã đăng v1 ngày 01/12. Ghi tiếp là bản cập nhật.», ở mọi Truyện; ở danh sách Lần đăng, lần thứ hai trở đi tại cùng nơi ghi «Bản cập nhật» |

## Phạm vi sửa

`app/src/lib/features/progress/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Hình theo A26 bản 30/12: danh sách và trang đọc, nút và ⋯ chỉ ở trang đọc. Phiếu này nhận luôn phần đổi hình của Tiến độ, trên khung danh sách dùng chung của [P-F73](P-F73-khung-danh-sach-va-trang-doc.md).
- «Chưa rõ bản»: gửi lần đăng không có revision, lõi đã nhận; gắn sau bằng `pub_record_bind`. Không bao giờ tự chọn khi có bản hợp ngày.
- Ghi lần đăng ở phiếu này vẫn vào nơi mặc định; nhiều nơi cùng lúc là [P-G64](P-G64-nhieu-noi-dang-cung-luc.md). P-G64 chưa gộp thì ca 4 chỉ hiện nơi mặc định, không cho đổi: lõi còn từ chối nơi khác. Đừng viết cứng «một nơi» vào câu chữ hay dữ liệu của hộp.
- Bỏ câu «Ngày lịch đến hạn không tự thành Đã đăng.»: app chưa có lịch đăng.
- Mở hộp từ Soạn thảo với Chương đang viết là việc của [P-F05](P-F05-menu-tai-lieu-du-lenh.md): hộp nhận sẵn Chương như nay.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** lịch đăng; gỡ và đăng lại; nhập danh sách từ tệp.

## Phần 2 · Tiến độ: 48 Chương đã biên tập thì ghi 48; kho tách Chương mới với bản cập nhật (từ P-F56 cũ)

### Mục tiêu

60 Chương xong nháp, 48 đã biên tập, 32 đã đăng, 16 sẵn sàng: đầu trang ghi «60 xong nháp · 48 đã biên tập · 32 đã đăng · 16 trong kho». Nay ghi «12 Xong nháp · 0 Đã biên tập», nên tưởng nhãn đã đặt bị mất. Có năm bản cập nhật chờ: kho ghi «Chưa đăng · 16» và «Bản cập nhật · 5», không phải «21 mục».

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca 60, 48, 32, 16 của đặc tả 09 | đúng câu ở Mục tiêu; mức có số 0 thì bỏ |
| 2 | Nhóm theo nhãn | số ở đầu nhóm khớp số hàng trong nhóm |
| 3 | Chương đã đăng v1, v2 sẵn sàng | ở Theo Chương ghi «Đã đăng v1 · v2 chờ đăng»; ở Kho nằm nhóm «Bản cập nhật» |
| 3b | Chương trong Kho đã sửa sau khi xác nhận; đã đặt lại «Đang viết» | hàng ghi «Đã sửa sau khi xác nhận» kèm «Xác nhận lại bản mới»; «Đang viết lại». Số trong kho giữ cách đếm của 09 |
| 3c | Sửa năm Chương đã đăng (MD-251) | dòng phụ «Đã đăng v1 · đã sửa sau khi đăng»; lọc được đúng năm Chương đó. Không tính vào kho, không vào Cần xử lý; ghi lần đăng mới thì hết |
| 3d | Lần đăng chưa gắn bản, nên không biết đã sửa hay chưa | «Chưa gắn bản nên chưa biết đã sửa hay chưa», kèm «Gắn bản…»; không nằm trong lọc «đã sửa sau khi đăng», không ghi là chưa sửa |
| 4 | Đã biên tập rồi đặt lại «Đang viết» | trang Truyện, trang Quyển, Tiến độ cùng ghi «Đang viết»; không tính vào đã biên tập |
| 5 | Đã đăng rồi đặt «Xong nháp» cho bản mới | nhãn «Xong nháp» kèm dấu «Đã đăng» ở cả ba trang |
| 6 | Chương có chữ, chưa đặt nhãn | «Đang viết» ở cả ba trang; Chương trống là «Dự kiến» |
| 7 | Quyển có Chương đã đăng vào Lưu trữ | Lần đăng vẫn có hàng đó kèm «Đang ở Lưu trữ», liên kết còn bấm được; đầu trang «33 đã đăng, 1 ở Lưu trữ» |
| 8 | Quyển, Chương chưa đặt tên; hai Quyển đều chưa tên | «Quyển 2 · chưa đặt tên», «Chương 3 · chưa đặt tên» ở hàng, ô lọc, hộp và ô chọn Chương; Quyển có tên thì «Quyển 2 · Gió chướng». Số Quyển theo thứ tự của `volumes`. Nay là chỗ trống (HD-234) |
| 9 | Thêm nơi đăng đầu tiên; «Bỏ lọc»; «Thử lại», «Tiếp tục» | focus không về `body`: thêm xong về «Ghi lần đăng…», còn lại về tiêu đề khi nút không còn (HD-236) |
| 10 | Hộp «Thêm nơi đăng»: gõ tên rồi Enter; ghi lỗi | thêm được bằng Enter, trừ lúc đang ghép chữ; lỗi theo kiểu lỗi của ô; «Thêm» là nút chính (HD-237) |
| 11 | Chỉ có một nơi đăng; chưa có nơi nào | hộp ghi chữ thường «Trang tác giả», không vẽ thành nút; ẩn bộ lọc Đích (HD-238) |
| 12 | «Đã đăng · chưa gắn bản» ở Giấy ấm | tương phản từ 4,5 : 1; nay 4,45 (HD-240) |

### Phạm vi sửa

`app/src/lib/features/progress/`, `app/src/lib/features/structure/stages.ts` và chỗ hiện nhãn ở trang Truyện, trang Quyển; `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

### Hợp đồng

- Mức của một Chương là mức **cao hơn** giữa nhãn hiện hành và lần đăng: Chương có lần đăng còn hiệu lực được tính là đã biên tập dù nhãn thấp hơn.
- Trang Truyện, trang Quyển lấy nhãn và dấu từ cùng lượt đọc `pub_story_progress_get`, không tự ghép.
- Đếm theo nhãn hiện hành **từ mức đó trở lên**; «đã đăng» đếm theo lần đăng, không theo nhãn. Một hàm dùng chung cho đầu trang và bộ thử.
- Nhãn, dấu đã đăng, cờ bản cập nhật lấy từ lượt đọc của P-G22; giao diện không tự suy lại.
- Ca 3b, 3c dùng hai cờ và giờ lưu của [P-G61](P-G61-chuong-da-sua-sau-khi-dang.md); chưa gộp thì để bên gộp sau nối. Ca 2b của Phần 1 làm được ngay, chỉ thiếu giờ.

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhiều ngôn ngữ, nhiều nơi đăng cùng lúc.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 3, 4 qua lệnh thật.
- [ ] **Người kiểm:** ca 1 trên Windows.
- [ ] Phần 2: Mọi ca của Bảng ca; ca 1, 4, 7 đỏ trước khi sửa.
- [ ] Phần 2: **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Nhiều ngôn ngữ, nhiều nơi đăng cùng lúc ở đầu trang.

## Bàn giao

**Làm dở, giữ nháp** ([#1725](https://github.com/nguyenvanhoang0/Lilikan/pull/1725)). Năm phiên đã dừng ở mốc ngữ cảnh; phiên sau nhận bằng `tiep-tuc`.

- **Đã đọc** 12/12. Đọc thêm: Bàn giao P-G22; `m09_pub/batch.rs`, `commands.rs`; `sample-commands.ts` phần `pub_`.
- **Đã xong**
  - Phần 1: ca 1, 2, 2b (thiếu giờ khi bản không có trong `saves`), 4, 4b (trừ «Mở bản», so sánh mờ kèm lý do), 5, 6, 6b, 8. Ca 3: hai lệnh sửa, bỏ nằm ở ⋯ của hàng Lần đăng.
  - Phần 2: ca 1, 3, 7, 8 (trong Tiến độ), 9, 10, 11, 12; ca 4, 5, 6 ở Tiến độ. Ca 4, 6 ở trang Truyện, trang Quyển cùng luật (`currentStage`), chưa có ca màn riêng.
  - TL báo 1/1 3:10: HD-424, 425, 426, 428.
- **Chưa làm**
  - Phần 1: «Mở bản v1» của ca 3 (đang ở #1678); hình mới theo A26 trên `ui/list-reader/`, khi đó hai lệnh ở ⋯ dời sang trang đọc.
  - Phần 2: ca 2 (nhóm theo nhãn, làm cùng `ui/list-reader/` vì phân trang làm số nhóm lệch số hàng); 3b, 3c, 3d (chờ cờ của P-G61); dấu «Đã đăng» của ca 5 ở trang Truyện, trang Quyển: đọc `published` của `pub_story_progress_get`.
  - Ca so cầu mẫu với lõi thật; ca 1, 3, 4 qua lệnh thật; nợ hình; ảnh chụp.
- **Điểm nối**
  - `record-choice.ts`: bản để chọn, bản chọn sẵn. `record-many.ts`: đoạn Chương và ngày theo nhịp. `levelCounts` ở `progress.ts` là hàm đếm duy nhất, gồm số ở Lưu trữ.
  - `labels.ts` `volumeName`, `chapterName` là chỗ duy nhất đặt tên Quyển, Chương. `RowView.group` là câu đầu nhóm: hàng có `group` tự thành một danh sách.
  - `chapterLabels` ở `progress.ts`: nhãn là mức đang viết, «Đã đăng», «Sẵn sàng đăng» là dấu đứng sau; bộ lọc Nhãn khớp cả hai. `updatedRecord`, `isUpdateRecord`: lần đăng nào là bản cập nhật. Cầu mẫu nay trả `stage` từ các nhãn đã đặt, như lõi.
  - `keepFocus` ở `ProgressPage`: gọi khi nút vừa bấm rời trang. `page-memory.ts` nhớ tab và bộ lọc, chưa nhớ trang và chỗ cuộn.
  - `TargetsDialog.svelte`: hộp «Nơi đăng»; `sendSteps` gửi lần lượt, lỗi thì gọi lại chỉ gửi phần còn thiếu, cùng `op_id`. Đặt mặc định đi trước, rồi mới xác nhận lại mốc sẵn sàng ở nơi mới, vì lõi chỉ nhận nơi mặc định.
  - Lượt nhiều Chương gửi ngay; «Hoàn tác cả lượt» nằm trong trang. `changedSince` so theo giá trị vì lõi đặt ID.
- **Ca đổi kỳ vọng** `progress.spec.js`, `story-progress.spec.js`: «Bổ sung bản…» thành «Gắn bản…», ô bản luôn là dropdown, câu đếm mới; lỗi thêm nơi đăng nằm ở ô; «Thử lại» có ở cả dải lỗi và hàng lỗi.
- **Kiểm** Xem thân PR.
- **Câu hỏi cho TL**
  1. Bản đã xác nhận được lưu **sau** ngày đăng vừa nhập: đang chọn mốc hợp ngày, không chọn bản đã xác nhận. Đúng ý không?
  2. Chương đặt lại «Đang viết» mà còn mốc sẵn sàng: đang tính vào kho, không tính vào đã biên tập. Đúng ý không?
  3. «Hoàn tác cả lượt» đặt ở một dòng trong trang thay cho thông báo nổi, vì thông báo nổi bị thay ngay khi tác giả sửa Chương 5. Đúng ý không?
  4. Lần đăng của Chương ở Lưu trữ: đang chỉ đọc được, «Sửa…», «Bỏ lần ghi nhầm…» mờ. Đúng ý không?
  5. Chương đã đăng đúng bản đó ở nơi mới thì không hỏi chuyển. «Giữ ở …» thì mốc vẫn ở kho của nơi cũ. Đúng ý không?
  6. Chương chưa đặt nhãn mà đã đăng hay sẵn sàng: chỉ hiện dấu, không thêm «Đang viết». Đúng ý không?
  7. Ghi bù một ngày trước lần đăng gần nhất thì không hiện câu «Ghi tiếp là bản cập nhật». Đúng ý không?
- **Tiêu hao** 5 phiên; không đọc được % hạn mức.
