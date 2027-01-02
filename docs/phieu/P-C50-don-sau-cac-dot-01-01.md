# P-C50 · Dọn sau các đợt gộp 1/1: xuất gói có câu riêng, tìm gói đúng chỗ, bốn ca thử bắt được lỗi cũ

- **Tạo lúc** 2027-01-01 21:31 (UTC+07:00)
- **Ảnh hưởng đến** Người xuất gói Truyện; người chọn gói ở thư mục sao lưu.
- **Bản sửa của** Không có. Các mục Nên sửa trong báo cáo duyệt của [#1698](https://github.com/nguyenvanhoang0/Lilikan/pull/1698), [#1822](https://github.com/nguyenvanhoang0/Lilikan/pull/1822), [#1836](https://github.com/nguyenvanhoang0/Lilikan/pull/1836), [#1835](https://github.com/nguyenvanhoang0/Lilikan/pull/1835). TL sửa 1/1 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2130.md). [kiểm định mã nguồn 2/1 1:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-02/0148.md), mục 1; [duyệt #1834](https://github.com/nguyenvanhoang0/Lilikan/pull/1834), [duyệt #1894](https://github.com/nguyenvanhoang0/Lilikan/pull/1894). TL sửa 2/1 theo [báo cáo định kỳ 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0230.md). [duyệt #1679](https://github.com/nguyenvanhoang0/Lilikan/pull/1679). [đối chiếu giao diện 2/1 5:13](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2027-01-02/0513-phien-ban.md), HD-530, HD-532 đến HD-535. [Duyệt #1913](https://github.com/nguyenvanhoang0/Lilikan/pull/1913). Hàng 26 từ lượt CI của [#1963](https://github.com/nguyenvanhoang0/Lilikan/pull/1963).

- **Làn** C · **Bước** Đợt 5 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** — ([P-A90](P-A90-xuat-mot-truyen-thanh-goi-zip.md) đã gộp #1840) ([P-G82](P-G82-ban-rieng-nhan-cho-noi-cua-truyen.md) đã gộp #1822) ([P-F98](P-F98-nhap-goi-noi-that-ve-ban-bi-thay.md) đã gộp #1836) ([P-G84](P-G84-su-kien-chi-biet-nam.md) đã gộp #1835) ([P-G61](P-G61-chuong-da-sua-sau-khi-dang.md) đã gộp #1848) ([P-G69](P-G69-hop-cai-dat-cua-truyen.md) đã gộp #1816) ([P-G80](P-G80-doi-quyen-thi-chuong-di-theo.md) đã gộp #1834) ([P-F44](P-F44-khep-phien-luon-co-moc.md) đã gộp #1894) ([P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) đã gộp #1679); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C50`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/discovery.rs` | dòng 100–200 | 100–200 | 351 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/export/package_archive.rs` | dòng 120–200 | 120–200 | 266 |

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Xuất gói: chọn tên còn trống, tệp cùng tên xuất hiện trước lúc ghi. Mã đúng nhưng không ca nào giữ | thêm ca: lượt xuất báo đã có tệp, tệp đó còn nguyên |
| 2 | Bỏ lần kiểm đích thứ hai ở `package_archive.rs` mà mọi ca vẫn xanh | thêm ca: tệp đích xuất hiện trong lúc chờ đồng bộ |
| 3 | Chọn thư mục gói mà gói mới nhất hỏng bảng kê: mở thẳng gói cũ hơn, không nói gì | nói có gói mới hơn nhưng không đọc được, như `newer_unreadable` ở màn phục hồi: trường cho từng gói trong danh sách, và cho bản xem trước mở thẳng khi thư mục chỉ có gói của một Truyện |
| 4 | Chọn đúng thư mục `backup` hay `backup/<kho>` bên trong nơi lưu: «Chưa thấy gói nào ở đây» | nhận ra cả hai bậc đó |
| 5 | Gói quá lớn lúc **xuất** ghi «Nội dung quá lớn để lưu một lần»; thiếu phần đọc ghi «Chưa sao lưu được…» | màn xuất có câu riêng |
| 6 | Đã đồng ý thay tệp, lượt xuất lỗi, bấm «Thử lại» thì hỏi lại lần nữa | nhớ lời đồng ý cho đúng tệp đó trong hộp đang mở |
| 7 | Sau khi chuyển chỗ nối sang bản riêng (P-G82), danh sách lượt gộp cũ vẫn ghi hoàn tác được | `can_undo` tắt kèm lý do khi hoàn tác sẽ bị từ chối; thêm ca 7b đi cùng ca 9a của phiếu đó |
| 8 | Nhập gói thay hẳn hồ sơ mà không giữ gì của máy (P-F98): chưa có ca | thêm ca «không còn gì để giữ» |
| 9 | Ca 6 của P-G84 có lúc xanh cả trên mã cũ vì ID ngẫu nhiên | đặt ID để mã cũ luôn đỏ; thêm một phép so ở `events_in_range` |
| 10 | Đang xuất gói mà đóng app hay app sập: không hỏi gì, để lại tệp `.tmp` lớn trong thư mục tác giả chọn ([kiểm định mã nguồn 1/1 21:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2027-01-01/2148.md), mục 2) | đóng cửa sổ thì hỏi «Dừng xuất và đóng?», hủy rồi chờ dọn xong. App sập thì nơi tệp tạm đã ghi ở dữ liệu máy (không ghi vào kho), lần mở sau dọn |
| 11 | P-G61 ([#1848](https://github.com/nguyenvanhoang0/Lilikan/pull/1848)): hoàn tác một lượt đặt nhãn bị chặn mãi khi nhãn đặt sau **đã thu hồi**; cầu mẫu chưa trả giờ lưu, số và tên bản đã xác nhận | chỉ chặn khi nhãn sau còn hiệu lực; cầu mẫu trả đủ ba trường |
| 12 | P-G69 ([#1816](https://github.com/nguyenvanhoang0/Lilikan/pull/1816)): ghi kiểu ngoặc lỗi sau khi đã đóng hộp thì mất im lặng; đọc thiết lập lỗi thì khung gõ theo kiểu của máy mà không nói | có thông báo kèm «Thử lại»; đọc lại hoặc báo. Thêm ca: tệp xuất ra đúng số Chương |
| 14 | P-G80: đổi thứ tự ưu tiên mốc neo ở `group_seat` mà 17 ca vẫn xanh | thêm ca `(3, [0, OUT, 1, 2], (2, Some(1)))` ra `[0, 1, 3, 2]`, cả ở `volume-moves.json` |
| 15 | Hai chú thích ở `DocPane.svelte`, `src-tauri/src/editor.rs` còn nói không gửi mốc cuối phiên khi chữ đã tự lưu (P-F44 đã đổi) | sửa chú thích |
| 16 | P-G65: kho hỏng mất luôn bản chép thiết lập mà nhật ký tại máy còn: việc tắt ghi hoạt động lấy theo **gói**, trong khi hộp nói «thiết lập mặc định» | lấy theo nhật ký tại máy (`keep_recording_off`); gói chỉ dùng khi nhật ký cũng mất |
| 17 | `import-package.spec.js:143` chập chờn, làm đỏ CI của PR không liên quan | tìm nguyên nhân rồi sửa phép chờ; không tăng hạn giờ |
| 19 | P-C45: bỏ `fail-fast: false` hay `!cancelled()` ở bước `--doc` mà bộ thử vẫn xanh | bộ thử phần chia job kiểm cả hai |
| 20 | Đổi tên phiên bản: ô chỉ rộng 41 đến 100 px, gõ tên thường không đọc lại được (HD-530) | ô chiếm trọn một dòng, nhãn và ⋯ xuống dòng dưới |
| 21 | Phiên bản có tên: ⋯ rơi xuống một dòng riêng, hàng cao 176 px (HD-532) | ⋯ ở góc phải dòng tên |
| 22 | Khung bản cũ ở 1.440 px mất 130 đến 174 px cho đầu khung và lệnh (HD-533) | hai lệnh chung một dòng, nhãn ngắn («So với bản đang viết», «Viết bản mới…»); lý do chỉ đọc vào chú giải |
| 23 | Bản cũ không thụt đầu dòng, khoảng giữa đoạn 20 px, trong khi khung bên cạnh thụt 26 px, cách 8 px (HD-534) | dùng cùng thụt dòng và khoảng cách của vùng viết; So sánh giữ như nay |
| 24 | Tương phản cao: chữ khác trong đoạn «Sửa» không còn dấu gì (HD-535) | `del`, `ins` có `outline` hoặc nền `Highlight` khi `forced-colors` |
| 25 | (sau khi #1963 gộp) P-G95: «Câu liền mở đầu giống nhau» còn hai cụm mà dòng ghi «còn 1 nơi»; biến thử tên `cô` | đếm đúng số cụm còn lại; đổi tên biến sang tiếng Anh |
| 26 | P-C45, CI: hai nửa của mỗi bộ thử lệch nhau. Đợt #1963: Giao diện Windows 76 và 46 phút, Giao diện Linux 49 và 35, Lõi Linux 43 và 23. Lượt gộp chờ job lâu nhất | chia theo số phút đo được thay vì theo thứ tự tệp; hai nửa lệch không quá 15%; ghi số đo trước và sau |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/discovery.rs`, `n1_vault/import/`, `n1_vault/export/`, `n2_library/progress_batch.rs` (hàng 11), `n2_library/tests/` (hàng 14), `src-tauri/src/vault/restore.rs` (hàng 16), `src-tauri/src/editor.rs` và `app/src/app/DocPane.svelte` (hàng 15), `tools/test_generated_ts.py` (hàng 19, sau #1963), `m02_wiki/` (hàng 7), bộ thử của `m02_wiki/`, `m01_idea/`, `m05_cal/`; `src-tauri/src/import_export.rs` và luồng đóng cửa sổ (hàng 10), bộ thử; `app/src/lib/bridge/`, `app/src/lib/workspace/`, `app/src/lib/features/versions/` (hàng 20 đến 24), `writing-checks/` (hàng 25), `app/src/lib/features/library/`, `app/src/app/story-quotes.svelte.ts`; `app/src/lib/features/transfer/`, `app/src/lib/i18n/vi.json`, `app/tests/`. Tệp sinh. Không migration, không lệnh mới.

## Hợp đồng

- Hàng nào không dựng lại được ca đỏ thì ghi rõ ở PR, không sửa đoán.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07.
- **Ngoài miền:** đổi cách đặt tên và xếp thư mục của gói.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi hàng đạt; hàng 3, 4, 5, 7 đỏ trước khi sửa. Hàng 26 chưa làm, TL chuyển sang phiếu dọn sau (bình luận TL 2/1 08:42).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chức năng mới.

## Bàn giao

- **Đã đọc:** 2/2; đọc thêm lời duyệt gốc và hai báo cáo nêu ở đầu phiếu, vì bảng chỉ tóm tắt.
- **Đã xong:** hàng 1 đến 12, 14 đến 17, 19 đến 25. Bảng «hàng → bộ thử → đỏ trên mã cũ» ở thân PR.
- **Cách làm đáng chú ý:**
  - Hàng 3: tệp `.lilikan` rời bị hỏng thì vẫn im như trước, vì không đọc được nó thuộc Truyện nào.
  - Hàng 4: màn mở kho và phục hồi cũng nhận ra hai bậc đó, vì dùng chung cách nhìn thư mục.
  - Hàng 10: lượt xuất chỉ dừng khi cửa sổ thật sự đóng. Chờ dọn quá hạn thì vẫn đóng, lần mở sau dọn nốt. Nơi tệp tạm nhớ ở `package-exports/` trong dữ liệu máy; ổ đang rút ra thì giữ lời nhắn cho lần sau.
  - Hàng 16: đóng kho khép luôn khoảng tắt ghi, nên `keep_recording_off` một mình sẽ bật ghi lại cho người đang tắt. Khoảng khép mà sau đó nhật ký chưa ghi gì được coi là đang tắt.
  - Hàng 17: bảy lượt CI đỏ cùng một lỗi: `check({ force: true })` bỏ bước chờ nút đứng yên nên bấm trượt khi danh sách còn dời. Bỏ `force`.
- **Sửa vòng 1** (báo cáo 2/1 14:22):
  - Chặn A: hộp «Dừng xuất và đóng?» chỉ dựng từ lần hỏi đầu, như `LeaveQuestion`. Ba ca cũ ở `vault.spec.js`, `progress.spec.js` đỏ trước khi sửa, nay xanh, không đổi ca nào; thêm ca «the question is not in the page until it is asked».
  - Chặn B: ca hàng 20 đến 23 chạy với hai phông. Phông thường (Segoe UI, Liberation Sans) thì một dòng như phiếu; phông rộng thì được xuống dòng, nhưng nhãn không gãy và không ra ngoài khung. Hai nhãn ở DejaVu Sans cần hơn 232 px trong hàng 221 px nên không thể chung dòng.
  - Nên sửa: lõi không trả lời thì cửa sổ vẫn đóng sau hạn chờ; gói thiếu phần không rõ tên có câu riêng của lượt xuất. Cả hai có ca đỏ trên mã cũ.
  - CI của vòng 1 đỏ một ca P-F89 mới gộp (`draft-move-side.spec.js` ca 5): nút ⋯ đứng trước tên trong cây HTML. Nay ⋯ đứng sau tên và nhãn, chỗ hiện không đổi; ca hàng 21 giữ thêm thứ tự này.
- **Ngoài Phạm vi sửa:** `n1_vault/rebuild/`, `session_recorder/` (hàng 16); `app/src/app/`, `lib/bridge/unsupported-parts.ts`, `features/settings/backup-text.ts` (hàng 5, 10: hai màn không được import nhau); mô tả hai lệnh ở `lenh_nen_v0.toml`.
- **Chỗ lệch bản sao:** A24 chưa vẽ ô đổi tên và hàng lệnh của bản cũ; B4 chưa vẽ câu về bản hỏng và hộp «Dừng xuất và đóng?». Phần hình: `docs/phat-trien/no-hinh/P-C50.md`.
- **Kiểm:** xem thân PR.
- **Còn mở:** hàng 26.
- **Tiêu hao:** 2 phiên; không đo được % hạn mức.

**Câu hỏi cho TL:**

1. Hàng 16: bật ghi lại rồi chưa viết gì thì kho hỏng: nhật ký không phân biệt được với đang tắt. Đã chọn giữ tắt, vì ghi khi tác giả đã tắt thì khó chấp nhận hơn. Đồng ý không?
2. Hàng 10: phiếu chỉ nói xuất gói. Xuất Markdown và nhập gói đang chạy mà đóng app thì vẫn không hỏi. Có cần hàng riêng không?
