# P-U03 · Thay kho hỏng: chữ viết sau bản sao lưu được xuất ra để lấy lại

- **Tạo lúc** 2027-01-01 23:33 (UTC+07:00)
- **Ảnh hưởng đến** Phục hồi khi bản làm việc hỏng, Cài đặt › Dữ liệu.
- **Bản sửa của** Không có. [đối chiếu mục đích 1/1 23:22](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2027-01-01/2322-giu-ban-thao.md), MD-385. TL sửa 2/1 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/2330.md). TL sửa 1/1 theo mô phỏng [#1921](https://github.com/nguyenvanhoang0/Lilikan/pull/1921). TL sửa 2/1 theo [báo cáo định kỳ 1:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/0130.md). TL sửa 1/1 theo mô phỏng [#1926](https://github.com/nguyenvanhoang0/Lilikan/pull/1926). TL sửa 2/1 theo [báo cáo định kỳ 20:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/2030.md), mục 3, 8.

- **Làn** A · **Bước** Đợt 5 (trước beta) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Mô phỏng** #1926 đã duyệt 1/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-G72](P-G72-phuc-hoi-du-buoi-viet-cuoi.md); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**12 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U03`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault/restore.rs` | dòng 206–237 | 206–237 | 130 |
| 2 | `src-tauri/src/vault/restore.rs` | dòng 356–446 | 356–446 | 260 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/rebuild/replace.rs` | dòng 1–70 | 1–70 | 412 |
| 4 | `docs/phieu/P-G11-phuc-hoi-khi-ban-lam-viec-hong.md` | dòng 30–80 | 30–80 | 1.070 |
| 5 | `src-tauri/src/vault/restore.rs` | dòng 38–60 | 38–60 | 123 |
| 6 | `src-tauri/src/vault/replaced.rs` | dòng 147–209 | 147–209 | 266 |
| 7 | `src-tauri/src/jobs.rs` | dòng 326–345 | 326–345 | 50 |
| 8 | `crates/lilikan-core/src/foundation/n1_vault/export/markdown.rs` | dòng 1–38 | 1–38 | 119 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/export/files.rs` | dòng 43–65 | 43–65 | 69 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/storage/probe.rs` | dòng 199–215 | 199–215 | 54 |
| 11 | `src-tauri/src/vault/restore.rs` | dòng 590–620 | 590–620 | 86 |
| 12 | `crates/lilikan-core/src/foundation/n1_vault/export/mod.rs` | dòng 1–12 | 1–12 | 35 |

## Mục tiêu

Ổ sao lưu để quên ở nhà ba tuần. Ổ máy lỗi, Chương 12 không mở được, 40 Chương kia vẫn đọc được. Tác giả bấm phục hồi: kho về đúng chỗ, hộp ghi «9 Chương, 2 bản thảo, 5 ý tưởng viết sau bản sao lưu đã được xuất ra Markdown», nút mở đúng thư mục đó. Nay app nói chữ mới «nằm ở bản cũ» nhưng trong app không có lối nào đọc bản đó: ba tuần chữ coi như mất.

## Bất biến

1. Bản cũ không bị ghi vào, không bị sửa, từng byte của `workspace.sqlite3` và tệp `-wal`: đọc trên một bản chép.
2. Xuất hỏng hay không đọc được gì thì vẫn phục hồi được, và nói đúng là không lấy lại được.
3. Không tự ghép chữ cũ vào kho vừa phục hồi.
4. Không nói «đã cất» hay «đã xuất» khi chưa kiểm là tệp có thật.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | mỗi bài một tệp, đúng chữ mới nhất; tên tệp có số và tên Chương, kèm giờ lưu |
| 1b | Bản thảo, bản dịch, ý tưởng, bài viết ở hồ sơ Wiki; bài ở Lưu trữ | — | xuất đủ, mỗi loại một thư mục con; bản dịch kèm mã ngôn ngữ viết hoa ở tên tệp; bài đã cất, hay thuộc Chương, Truyện, ý, hồ sơ đã cất, nằm ở thư mục «Lưu trữ» |
| 1c | Các phần khác sửa sau bản sao lưu | — | một câu chung, không dò từng phần: «Chỉ lấy lại được chữ của Chương, bản thảo, bản dịch, ý tưởng và bài viết ở hồ sơ. Ghi chú, Timeline, quan hệ và các phần khác sửa sau giờ đó không lấy lại được.» |
| 1d | Chương có v1, v2: sau lần sao lưu cuối sửa v1 hai tuần rồi chuyển sang viết v2; hoặc chỉ v1 đổi | — | mỗi **phiên bản** có chữ mới hơn ra một tệp, tên kèm «v1», «v2» khi bài có hơn một phiên bản; số ở hộp vẫn đếm theo bài |
| 2 | Bài không đổi từ bản sao lưu | — | không xuất: cùng ngữ cảnh, cùng bài và mọi mốc cuối ở `doc_version_tips` của bài đều có trong kho vừa dựng. Bài không có ở kho vừa dựng thì luôn xuất |
| 3 | Chương có trang dữ liệu hỏng | — | xuất các bài khác, nêu tên Chương không đọc được; mốc cũ hơn của chính Chương đó mà đọc được, vẫn mới hơn bản sao lưu, thì xuất mốc ấy: lùi theo `parent_revision_id` |
| 4 | Cả tệp không mở được; bản làm việc không còn | — | «Lilikan không đọc được bản cũ nên không lấy lại được chữ viết sau …»; phục hồi vẫn chạy |
| 5 | Đầy ổ, thư mục chỉ đọc | giữa lượt xuất | nói xuất được mấy trên mấy bài, có «Thử lại» và «Chọn nơi khác…»; phục hồi không bị chặn |
| 5b | Bấm «Thử lại» khi kho mới đã mở | — | đọc từ bản đã cất, xuất tiếp phần thiếu theo tệp kê, **không** so lại với kho mới |
| 5c | Viết tiếp ba Chương ở kho mới rồi mới «Thử lại» | — | không xuất thêm ba Chương đó |
| 6 | App tắt | giữa lượt xuất; sau khi xuất, trước khi thay | mở lại làm tiếp, một thư mục, không tệp nào trùng |
| 7 | [P-G72](P-G72-phuc-hoi-du-buoi-viet-cuoi.md) đã lấy thêm gói Truyện mới hơn | — | chỉ xuất bài còn mới hơn cả gói đó |
| 8 | Chữ đã lưu còn nằm ở `workspace.sqlite3-wal` vì app tắt ngang | — | nằm trong tệp xuất |
| 9 | Đóng hộp, hôm sau mới nhớ | — | Cài đặt › Dữ liệu còn một dòng «Chữ lấy lại ngày …» có nút mở thư mục, tới khi tác giả bỏ dòng đó; bỏ dòng chỉ ẩn, không xóa tệp |
| 10 | Hai lần hỏng | — | hai thư mục, hai dòng, mỗi nút mở đúng thư mục của nó |
| 11 | 3.000 bài mới hơn | — | có tiến độ, không giữ hết trong bộ nhớ |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/rebuild/` (một tệp mới), `n1_vault/export/` (dùng lại chỗ ghi Markdown, không đổi khuôn) và bộ thử; `src-tauri/src/vault/restore.rs`, `vault/`, `backup.rs`, `backup/`, `jobs.rs`, `main.rs` và bộ thử; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (biên nhận ở `vault_job_status` và bốn lệnh ở Hợp đồng, phiếu cho phép); `app/src/lib/features/settings/`, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- Một hàm chung «xuất bài mới hơn mốc này từ một kho mở chỉ đọc»; [P-G73](P-G73-giu-ban-truoc-khi-nang-cap-kho.md) ca 7c dùng lại.
- **Thứ tự:** xuất **sau** khi sổ `restores` ghi `Verified` và **trước** khi dời bản cũ; đó là chỗ app đã biết làm nốt khi mở lại. Trước `Verified` thì lượt dở bị dọn khỏi sổ. Tên thư mục ghi vào `replaces` trước khi xuất, số bài ghi sau.
- **Tệp kê:** ngay lượt đầu ghi danh sách bài cần xuất (bài, mốc, tên tệp, đã xong chưa) vào thư mục xuất; nơi xuất không ghi được thì đặt cạnh bản cất. Giờ ở tên tệp lấy từ `saved_utc_ms` của mốc nên không đổi giữa các lần thử.
- **Xếp loại:** `n1_vault/rebuild/` được **đọc** `ideas.body_doc_id`, `wiki_profiles.body_doc_id`, `wiki_sections.body_doc_id` bằng SQL khi bảng có trong bản chép, không import mô-đun nào. `safe_name` nâng lên `pub(in crate::foundation::n1_vault)`, không chép hàm.
- **Đọc:** chép `workspace.sqlite3`, `-wal`, `-shm` vào một thư mục tạm **trong nơi xuất**, mở bản chép, xong thì xóa. Mở thẳng bản cũ thì SQLite để lại tệp phụ, mở kiểu bất biến thì bỏ sót `-wal`. Hết chỗ để chép là lỗi xuất của ca 5.
- Chữ của mọi loại bài đều là Doc nên lấy cùng một lượt. Dùng lại `to_markdown`, `safe_name` của `n1_vault/export/`; phần đặt tên cho bài không phải Chương viết ở tệp mới.
- **Bốn lệnh:** `vault_rescued_list` (đọc); `vault_rescued_export` { `op_id`, mã lượt, nơi xuất không bắt buộc }; `vault_rescued_folder_show` { mã lượt }; `vault_rescued_dismiss` { `op_id`, mã lượt }. Lệnh mở thư mục đang có chỉ mở bản cất gần nhất nên không dùng cho ca 10. Giao diện không gửi đường dẫn nào ngoài nơi tác giả vừa chọn.
- Kết quả nằm ở biên nhận của việc và ở sổ `restores`, để mở lại app vẫn đọc được.
- Thư mục đặt ở một chỗ riêng `<dữ liệu app>/rescued/<vault_id>/`, mỗi lần một thư mục có ngày giờ; không đặt trong chỗ cất bản cũ, vì `latest_kept` chọn thư mục có tên lớn nhất ở đó.
- Chữ: ba câu đang hứa chữ nằm ở bản cũ (`settings.restore.replace.chapter`, `.complete`, `.loss`) đổi theo kết quả thật. Trước khi bấm Phục hồi thì nói «Lilikan sẽ xuất chữ viết sau giờ đó ra Markdown nếu còn đọc được.»

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-07; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** ghép chữ vào kho; cứu trường hồ sơ, Timeline, quan hệ từ bản cũ; sửa tệp SQLite hỏng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 1b, 3, 8 đỏ trước khi sửa, trên tệp bị làm hỏng thật; ca so từng byte của bản cũ, gồm `-wal`, `-shm` nếu có, trước và sau.
- [ ] **Người kiểm:** làm hỏng một trang của kho thử trên Windows rồi phục hồi.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách phục hồi của P-G11.

## Bàn giao

Điền trước khi mở PR.
