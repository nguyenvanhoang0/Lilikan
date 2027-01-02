# P-G59 · Sao lưu: một bản cũ không đọc được vẫn tạo được bản mới; hỏi trạng thái không đọc lại mọi gói

- **Tạo lúc** 2026-12-31 08:50 (UTC+07:00)
- **Ảnh hưởng đến** Sao lưu tự động, Cài đặt, thanh trạng thái.
- **Bản sửa của** Không có. [Kiểm định mã 31/12 7:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0748.md), mục 1, 2, 3. TL sửa 31/12 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0930.md). TL sửa 31/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1130.md). TL sửa 31/12 theo mô phỏng [#1760](https://github.com/nguyenvanhoang0/Lilikan/pull/1760). TL sửa 1/1 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0630.md). TL sửa 1/1 theo mô phỏng [#1957](https://github.com/nguyenvanhoang0/Lilikan/pull/1957). TL sửa 31/12 theo mô phỏng [#1957](https://github.com/nguyenvanhoang0/Lilikan/pull/1957). TL sửa 2/1 theo [báo cáo định kỳ 5:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0530.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N7), Hợp đồng · **Mô phỏng** #1957 đã duyệt 1/1 · **Trạng thái** cho_duyet · **Nhận** nguyenvanhoang0
- **Cần có trước** —; **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)
- **Gấp** (1/1): một bản sao lưu cũ không đọc được thì không tạo được bản mới; phải xong trước beta.

## Mục lục đọc

**6 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G59`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 365–434 | 365–434 | 263 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 460–638 | 460–638 | 632 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 142–266 | 142–266 | 665 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/backup/runner.rs` | dòng 64–125 | 64–125 | 207 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/backup/runner.rs` | dòng 279–338 | 279–338 | 190 |
| 6 | `src-tauri/src/backup/automatic.rs` | dòng 321–356 | 321–356 | 125 |

## Mục tiêu

USB có một chỗ hỏng, đúng ở tệp của bản sao lưu tuần trước. Tối nay sao lưu vẫn tạo được bản mới; Cài đặt nói «Một bản cũ chưa kiểm được: 24/12» (không đọc được cả kê khai thì ghi «bản số 12», lấy từ tên thư mục). Nay cả lượt dừng vì bản cũ đó, và tối nào cũng dừng ở đúng chỗ ấy. Mở app với 24 Truyện thì trạng thái sao lưu hiện ngay, không đọc lại các gói Toàn Thư viện 24 lần.

## Bất biến

1. Bản cũ không đọc được **không bao giờ** bị dọn, không được coi là tốt, không dùng để so trùng. Bản **chưa kiểm** cũng không bao giờ bị dọn.
2. Lỗi của chính nơi lưu (đầy ổ, mất quyền ghi, ổ biến mất) vẫn dừng như nay.
3. Bản mới công bố như nay; số thế hệ không bao giờ trùng, kể cả với bản không đọc được.
4. Màn không nói «đã kiểm» về một bản mới chỉ đọc kê khai.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu: một tệp của bản cũ nhất bị từ chối đọc | — | có bản mới, bản cũ còn nguyên, lượt kết thúc thành công kèm ghi chú |
| 1b | Như ca 1, rồi đóng app, mở lại | — | ghi chú còn, không phải kiểm lại gói |
| 2 | Bản **mới nhất** không đọc được | — | có bản mới với số kế tiếp; coi như nội dung đã đổi |
| 3 | Cả kê khai cũng không đọc được | — | như ca 1; số lấy từ tên thư mục |
| 4 | Vượt số bản giữ lại (`the_he_sao_luu` của mỗi Truyện, `the_he_toan_thu_vien` của Toàn Thư viện) mà có 2 bản không đọc được | — | dọn trong các bản đã kiểm; hai bản kia không tính vào số đó, không bị xóa |
| 4b | Đang vượt số bản giữ lại, hỏi trạng thái mười lần | — | không mất bản nào |
| 4c | Lỗi đọc đĩa ở một tệp của bản cũ, thư mục của phạm vi còn liệt kê được | — | như ca 1 |
| 5 | Lần sau đọc lại được | — | trở lại bình thường, hết ghi chú |
| 6 | Nơi lưu mất giữa lúc kiểm bản cũ | ngay sau tệp đầu | dừng, báo mất nơi lưu, không ghi gì |
| 7 | Bản cũ sai băm; riêng tệp nhật ký sai băm | — | như nay; theo ca 4b của [P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md). Riêng tệp nhật ký **không đọc được** thì cũng chỉ đánh dấu nhật ký hỏng, gói truyện vẫn dùng được; vẫn liệt kê lại thư mục để nhận ra ca 6 |
| 8 | Hỏi trạng thái của một Truyện, của Toàn Thư viện | — | chỉ đọc kê khai, không ghi, không dọn, không đổi chỉ dấu; phép kiểm đủ chỉ chạy lúc tạo bản và phục hồi |
| 9 | 24 Truyện báo «đã đổi» liền nhau | — | giao diện hỏi lại Toàn Thư viện **một** lần |
| 8b | Ngắt ngay sau khi công bố, mở lại | ngay sau công bố | lượt sao lưu kế ghi độ phủ đúng một lần |
| 8c | Bản **mới nhất** sai băm, đóng app, mở lại | — | giờ «Sao lưu gần nhất» lấy ở bản tốt gần nhất, không lấy bản đã biết là hỏng |
| 8d | Hỏi trạng thái mười lần; gói có nhật ký 62 MB; gói đã biết nhật ký hỏng, mở lại app | — | không đọc tệp nhật ký nào, chỉ xem còn hay mất; «hỏng» lấy từ kết quả kiểm gần nhất ở biên nhận, cùng chỗ với `checked`. Nay mỗi lần hỏi lõi đọc hết nhật ký của từng gói để so băm (P-G65) |
| 10 | Truyện không có gì mới, trạng thái lỗi, tạm dừng, ghi chú cũng không đổi | — | không báo «đã đổi» |
| 10b | Lượt trước lỗi đầy ổ, lượt này dùng lại bản cũ vì không có chữ mới | — | báo «đã đổi»: dòng lỗi mất ngay |
| 11 | Phục hồi từ bản chưa kiểm | — | kiểm đủ trước khi phục hồi, như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/backup/` và bộ thử; `src-tauri/src/backup/`; `src-tauri/src/main.rs`, `crates/lilikan-core/src/foundation/n1_vault/package/manifest.rs` (Phần 2); `crates/lilikan-core/src/common/` (hàm đọc tham số ở Phần 2); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (mô tả `vault_backup_list`, phiếu cho phép); `docs/phieu/P-A16-sao-luu-cuoi-phien-va-tao-bu.md` (một câu); `app/src/app/App.svelte`, `StudioStatus.svelte`, `studio-status.ts`, `app/src/lib/features/settings/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4). Kèm số đo trước và sau: 24 Truyện, 7 gói Toàn Thư viện ở kho 2 triệu từ, số byte đọc và thời gian lúc mở app.
- Tách «lỗi gần nhất» (`readBackupFailure`) khỏi phép kiểm gói. `vault_backup_list` giữ `generations` chỉ gồm bản có kê khai hợp lệ, mỗi bản thêm `checked` (đã kiểm đủ hay chưa); thêm mảng riêng `unreadable` { `number`, `published_utc_ms?`, `reason`: `read_failed` hoặc `invalid` } để ca 3 không phải bịa ngày. `backup_state` không đổi.
- Lượt sao lưu ghi kết quả kiểm của từng bản (số, đã kiểm, không đọc được, sai băm) vào biên nhận sẵn có của việc nền; `vault_backup_list` ghép kết quả gần nhất với kê khai (ca 1b, 8c). Biên nhận giữ nguyên các trường gốc của `BackupGeneration`, kết quả kiểm là một khóa phụ; chỉ lấy biên nhận `done` của `vault_backup_now` có cùng thư mục gốc (Toàn Thư viện và Truyện dùng chung `scope_id`, và tác giả có thể đổi nơi lưu); ghép từng bản theo (số, mã). Bản đã biết là hỏng hay không đọc được **chuyển hẳn** sang `unreadable`, không còn ở `generations`.
- Ba nhóm khi dọn: đã kiểm và **sai băm** theo luật nay; **không đọc được** và **chưa kiểm** thì bỏ qua hẳn (ca 4, 4b, 7).
- Ghi chú của bản cũ nằm ở kết quả của đúng phạm vi đó: Cài đặt hiện ở dòng Truyện, thanh trạng thái chỉ hiện của Truyện đang viết và Toàn Thư viện. Gom ở `App.svelte` cho ca 9; ca 10 chặn từ lõi.
- Bản không đọc được để lâu chiếm chỗ: app không xóa, tác giả tự xóa ngoài app.
- Câu của P-A16 «gặp lỗi đọc thì hoãn dọn» còn đúng cho **riêng** bản đó; ghi câu mới ở phiếu đó.
- #1667, #1734, #1814, #1931 đang mở và sửa cùng `backup/`, Cài đặt: bên gộp sau lấy `main`.
- [P-E97](P-E97-tu-sao-luu-khi-ngung-go.md) làm tăng số lần báo: bên gộp sau lấy `main` và chạy ca 9.

## Phần 2 · Một hàm đọc tham số chung

Bảy tệp ở lõi và `default_parameter` ở vỏ Tauri mỗi nơi tự nhúng, tự phân tích `tham_so_mac_dinh.toml`. Thêm một hàm ở `common/`, phân tích một lần; phiếu này đổi các tệp nó đã chạm (`backup/support.rs`, vỏ Tauri), các tệp khác để phiếu sau. Phiên bản định dạng gói chỉ còn đọc ở một nơi.
- **Phân biệt bản hỏng và nơi lưu hỏng:** đọc một bản cũ lỗi thì liệt kê lại thư mục của phạm vi. Liệt kê được thì đánh dấu bản đó và đi tiếp; không được thì dừng. Lỗi khi **ghi** bản mới luôn là lỗi của nơi lưu. Không suy từ mã lỗi.
- Dọn, đổi chỉ dấu, ghi độ phủ chỉ chạy ở lượt sao lưu, sau khi kiểm đủ.
- Nơi lưu trùng thư mục kho rồi kho được nối sang chỗ khác: việc của [P-A93](P-A93-chuyen-thu-muc-kho.md) ca 7b, không làm ở đây.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06, MHT-07; ổ USB.
- **Ngoài miền:** sửa bản cũ bị hỏng.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca, đúng các chỗ ngắt; ca 1, 2, 9 đỏ trước khi sửa.
- [ ] Bộ thử của P-A16, P-B61, P-E90, P-E94, P-G15 đạt.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi số bản giữ lại.

## Bàn giao

- **Đã đọc** 6/6, cộng bước `bat-dau`, `ma-rust`, `ma-ts`. Đọc thêm vì phiếu sửa chính các chỗ đó: phần còn lại của `backup/`, `reader.rs`, `jobs.rs`, `automatic.rs`, `manual.rs`, `SettingsPage`, `StudioStatus`, `StatusBar`.
- **Đã xong** Một bản cũ không đọc được không còn chặn bản mới và không bao giờ bị dọn. Hỏi trạng thái chỉ đọc kê khai. Kết quả kiểm nằm ở khóa phụ `checks` của biên nhận. Lượt không có gì khác thì không báo; giao diện gom các lần báo liền nhau. Phần 2: `common/defaults.rs`, phiên bản định dạng gói chỉ đọc ở `package/manifest.rs`.
- **Số đo** kho 2 triệu từ, 24 Truyện, 7 gói Toàn Thư viện, `--release` trên Linux. Một lần hỏi Toàn Thư viện: 162 MB, 1,58 giây → 1,1 MB, 11 ms. Hỏi đủ 24 Truyện: 38,6 MB, 357 ms → 21,0 MB, 205 ms.
- **Kiểm** ở thân PR #1982. Người kiểm (Windows) còn chờ.
- **Ngoài phạm vi ghi** `import/limits.rs` (đọc phiên bản gói ở một nơi), `m02_wiki/shared_stamp/tests.rs` (hai chỗ gọi `status`, nay bớt một tham số).
- **Ca cũ đổi** 12 ca lõi của P-A16, P-G15, P-G65 từng nhờ lượt hỏi trạng thái để dọn và hòa giải, nay gọi thẳng phần đầu của lượt sao lưu; `c21` tiêm lỗi vào kê khai thay vì gói. Ba ca đổi kỳ vọng vì một bản không đọc được không còn làm dừng lượt (c20, hai ca `review_r2`).
- **Sửa vòng 1 (2/1)** lấy `main`, sinh lại `gen/commands.ts`; Cài đặt nói thêm «Một bản cũ bị hỏng: 24/12» ở cùng dòng, thanh trạng thái không nói (TL câu 1). Ba ca giao diện đỏ trước khi sửa.
- **Sửa CI đỏ (2/1)** `c14_prunes_only_after_new_pointer_can_be_read` đỏ trên Windows vì lượt hỏi trong ca chạy ngay khi dọn xong, trước lúc biên nhận ghi kết quả kiểm, nên `checked` còn `false`. Chỉ sửa ca thử: không đòi `checked` ở lượt hỏi chen giữa, và hỏi lại sau khi việc xong thì phải là `true`. Giao diện chưa dùng `checked`.
- **Chỗ lệch bản sao** ba câu ghi chú không có trong bản sao; [nợ hình](../phat-trien/no-hinh/P-G59.md).
- **Xung đột** #1667, #1734, #1814, #1931, #1960: bên gộp sau lấy `main`. `Backup::status` bớt tham số `codecs`, nên ca mới của các PR đó có thể phải sửa chỗ gọi.
- **Tiêu hao** 1 phiên; hạn mức không đo được trong phiên này.

**Câu hỏi cho TL**

Ba câu đầu TL đã trả lời 2/1: bản hỏng nói ở Cài đặt (đã làm); mục «Sao lưu gần nhất» tắt thì không hiện; không thêm tham số. Còn một câu:

4. Gói do bản Lilikan mới hơn tạo đang được lõi xếp là sai nội dung (có từ trước phiếu này), nên Cài đặt cũng ghi là «bị hỏng» và gói đó vẫn bị dọn. Chỉ gặp khi tác giả cài lùi bản. Có cần tách riêng ở phiếu sau không?
