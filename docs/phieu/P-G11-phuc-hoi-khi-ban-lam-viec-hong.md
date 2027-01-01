# P-G11 · Bản làm việc hỏng hoặc mất thì phục hồi được bản sao lưu ngay trên máy này

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Kho, sao lưu, màn Chưa mở kho.
- **Bản sửa của** Không có. [Báo cáo định kỳ 30/12 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 1 (đỏ, TL đã đọc `check_restore`, `reserve` ở `restore.rs` xác nhận). **Làm trước bản cho người ngoài.** TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 10. TL sửa 30/12 theo [đối chiếu mục đích 11:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1112-cai-dat.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 30/12 theo [đối chiếu mục đích 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md). Phần «lưu lỗi thì để lại một dòng» tách ra P-G41 (báo cáo 18:30 mục 6). TL sửa 30/12 theo [đối chiếu mục đích 20:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2018-giu-ban-thao.md). TL sửa 30/12 theo [báo cáo định kỳ 21:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2130.md). TL sửa 31/12 theo mô phỏng [#1658](https://github.com/nguyenvanhoang0/Lilikan/pull/1658). TL sửa 31/12 theo mô phỏng [#1670](https://github.com/nguyenvanhoang0/Lilikan/pull/1670).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Mô phỏng** #1670 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) đã gộp #1283) ([P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md) đã gộp #1535); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**10 mục · khoảng 3.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G11`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-E71-mo-kho-nhan-ra-ban-sao-luu.md` | dòng 66–97 | 66–97 | 720 |
| 2 | `src-tauri/src/vault/restore.rs` | dòng 1–366 | 1–366 | 1.343 |
| 3 | `app/src/app/VaultGate.svelte` | dòng 1–80 | 1–80 | 352 |
| 4 | `app/src/app/VaultGate.svelte` | dòng 155–360 | 155–360 | 437 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 545–565 | 545–565 | 67 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 835–855 | 835–855 | 94 |
| 7 | `src-tauri/src/configuration.rs` | dòng 50–90 | 50–90 | 105 |
| 8 | `src-tauri/src/backup/manual.rs` | dòng 90–130 | 90–130 | 132 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/configuration/local.rs` | dòng 60–190 | 60–190 | 502 |
| 10 | `app/src/lib/features/settings/RestoreDialog.svelte` | dòng 240–300 | 240–300 | 113 |

## Mục tiêu

Ổ C lỗi làm hỏng bản làm việc của kho «Truyện của tôi»; bản sao lưu sáng nay ở ổ D còn tốt. Mở app: màn báo kho hỏng, có «Phục hồi từ bản sao lưu…». Bấm, chọn bản sáng nay: vài phút sau kho mở lại, đúng tên, đúng thư mục. Nay app từ chối vì sổ đã có kho này, và mời mở lại đúng kho đang hỏng: bản sao lưu tốt chỉ dùng được ở máy khác.

## Bất biến

1. **Không xóa gì.** Bản làm việc cũ dời sang chỗ riêng trong thư mục dữ liệu, ghi rõ giờ; tác giả tự bỏ sau.
2. **Chỉ dời khi bản dựng mới đã kiểm đạt.** Gói hỏng, hết chỗ, bấm hủy: kho cũ còn đúng chỗ cũ.
3. Ngắt ở bất kỳ bước nào rồi mở lại: hoặc kho cũ như trước, hoặc kho mới dùng được; không bao giờ thiếu cả hai.
4. Kho mở được và phép kiểm không thấy hỏng thì vẫn từ chối như nay (`conflict.state`): đường này không phải cách quay về bản cũ.
5. Giữ mã kho, tên, thư mục kho, chỗ trong sổ và **thiết lập của máy** (chủ đề, cỡ chữ, nơi sao lưu); bản sao lưu nguồn chỉ đọc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu (cơ sở dữ liệu hỏng) | như Mục tiêu |
| 2 | Thư mục bản làm việc bị xóa hẳn, sổ còn | phục hồi được |
| 3 | Kho đang mở được; kho do bản mới hơn tạo; kho đang có tiến trình khác giữ | từ chối, nói đúng lý do; không coi là hỏng |
| 4 | Thư mục kho (nơi để bản sao lưu) cũng mất | chọn gói ở chỗ khác; sau đó như kho vắng thư mục (P-E76) |
| 5 | Ngắt lúc đang dựng; lúc vừa dời bản cũ; trước khi ghi sổ | theo Bất biến 3, mở lại thì làm nốt hoặc trả về |
| 6 | Tệp của bản làm việc cũ đang bị phần mềm diệt virus giữ | thử lại như các chỗ dời tệp khác, không được thì báo, kho cũ còn nguyên |
| 6b | Tệp bản làm việc bị chương trình khác giữ lúc mở kho | thử lại, báo chưa mở được; không coi là hỏng, không mời phục hồi |
| 6c | Kho mở được mà đọc một Chương thì báo hỏng | chạy phép kiểm; hỏng thật thì cho phục hồi. Hộp nêu Chương đang đọc lỗi và câu «Các Chương khác có thể vẫn đọc được ở bản cũ đã cất.»; không quét cả kho để đếm |
| 7 | Gói của kho khác; gói một Truyện | báo khác kho, không phục hồi đè; dẫn sang tạo kho rồi Nhập gói |
| 8 | Phục hồi lần hai sau khi bản mới lại hỏng | hai bản cũ cùng còn, không đè nhau |
| 9 | Bản cũ còn đọc được một phần, có chữ mới hơn bản sao lưu | hộp nói rõ bản sao lưu lúc nào, chữ viết sau giờ đó nằm ở bản cũ đã cất |
| 9b | Kho đang tốt, muốn dựng bản sao lưu thành kho thứ hai | không phải đường này: [P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md) |
| 10 | Phục hồi kho gốc **đã hỏng**, hoặc phục hồi trên máy chưa có kho đó, khi máy có thiết lập riêng (dựng bản sao cạnh kho đang tốt thì theo ca 10b của [P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md): không hỏi «Dùng tiếp») | thiết lập hiển thị theo sang; nơi sao lưu riêng thì bước «Đã phục hồi» của hộp Phục hồi hỏi một dòng «Trước đây bạn sao lưu vào E:\Sao luu» với «Dùng tiếp», «Chọn nơi khác…». Nay mất hết và không nói (MD-139) |
| 10b | Kho cũ hỏng, không đọc được thiết lập | lấy từ **một tệp chép mọi thiết lập của máy cho từng kho**, đặt cạnh sổ kho, chép lại mỗi khi thiết lập đổi (phiếu này làm; bản chép hiện có chỉ giữ chủ đề và thanh cuộn). Có ca «hỏng kho, nơi sao lưu riêng ở ổ E». Kho chưa có tệp thì nói rõ đang dùng mặc định. Phục hồi sang kho mới: thiết lập **hiển thị** lấy từ kho đang mở, không có thì mặc định; nơi sao lưu thì không mang sang |

## Phạm vi sửa

`src-tauri/src/vault.rs`, `vault/` (`restore`, sổ kho), `src-tauri/src/backup.rs`, `backup/manual.rs`, `configuration.rs` (cùng `vault/known.rs`: ba chỗ ghi thiết lập máy, ca 10b), `jobs.rs`, `main.rs`; `crates/lilikan-core/src/foundation/n6_framework/configuration/` (một hàm đọc mọi thiết lập của máy); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (hai lệnh ở Hợp đồng, phiếu cho phép), tệp sinh; `crates/lilikan-core/src/foundation/n1_vault/` (phần phục hồi) và bộ thử; `app/src/app/` (`VaultGate`, `App`), `app/src/lib/features/settings/`, `app/src/lib/bridge/` (cầu mẫu cho hai lệnh), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không migration.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4), nêu: chỗ gọi phép kiểm hỏng, chỗ cất bản cũ, thứ tự các bước và cách làm nốt sau khi ngắt.
- **Thế nào là hỏng:** mã `io.unreadable` chưa đủ (tệp hỏng và tệp đang bị phần mềm khác giữ cùng một mã). Mở lỗi mã đó thì thử lại, rồi chạy một phép kiểm chỉ đọc như `index_structure_is_corrupt` (`n1_vault/storage/mod.rs`) đang làm cho chỉ mục; chỉ kết quả «hỏng» mới mở đường này.
- `check_restore`, `reserve` nay từ chối khi sổ có mã kho của gói hoặc thư mục bản làm việc còn đó: chỉ nới cho đúng ca hỏng hoặc mất.
- Dùng lại hộp phục hồi và phần chạy việc của [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md); lối vào ở màn kho hỏng của [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md), hàng 6. Với kho hỏng thì **không** hiện «Mở kho đang có».
- Dòng nói nơi cất bản cũ có nút mở thư mục.
- Lệnh mới: `vault_workspace_check` (chỉ đọc) trả `ok`, `damaged` hoặc `busy`, màn lỗi đọc Chương gọi ở ca 6c; `vault_replaced_folder_show` (loại `query`, không ghi kho) mở bản cũ cất gần nhất của kho đang mở, không còn thì mở thư mục cất chung; lõi tự lấy đường dẫn, không nhận từ giao diện.
- **Nhật ký:** dời **nguyên** bản cũ, rồi chép `journal.sqlite3` của nó sang bản mới khi tệp mở được (kèm `-wal`, `-shm`, vì kho hỏng giữa phiên thì phần cuối còn nằm ở đó), như [P-G65](P-G65-phuc-hoi-nhan-lai-nhat-ky.md) cần. Không mở được thì để P-G65 lo.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06; kho 3.000 Chương; đường dẫn có dấu tiếng Việt.
- **Ngoài miền:** vá cơ sở dữ liệu hỏng; ghép chữ mới hơn từ bản cũ; dọn các bản đã cất.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa; ca 5 ngắt ở từng bước.
- [ ] **Người kiểm:** trên Windows, làm hỏng tệp của một kho thử rồi đi hết Mục tiêu.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1689 đã duyệt Đạt.

## Không làm

Quay kho đang tốt về một bản sao lưu cũ.

## Bàn giao

**Trạng thái:** vòng 2 đã Đạt; đã lấy `main` có cổng rời màn mới và sửa theo Quyết định TL 1/1 07:33, chờ duyệt phần này. Đã đọc 10/10.

**Sửa sau vòng 2** (`App.svelte`, bốn ca mới ở `damaged-vault.spec.js`, đều đỏ khi chỉ giữ cả hai bên)
- `leaveScreen` nay nói rõ đã rời, tác giả chọn ở lại, hay còn phần chưa lưu được. `leaveDamagedVault` chỉ hỏi thêm ở trường hợp cuối và đóng hộp hỏi chung ở mọi nhánh.
- Bỏ phần của màn khác rồi mà bản văn cũng không lưu được: hộp đầu đóng, hộp thứ hai hỏi về bản văn, vì là chữ khác.
- Đóng cửa sổ lúc đang hỏi: câu hỏi đóng cửa sổ thay câu cũ; ở lại thì lượt phục hồi dừng.

**Sửa vòng 1** (mỗi ca dưới đây đỏ trên mã trước khi sửa)
- C1: thay kho đang mở đi qua `leaveScreen`, cổng kết phiên chung; phần của màn khác không lưu được thì bản văn vẫn được ghi. Lưu không xong thì ở lại, giữ chữ và hỏi «Ở lại» hay «Phục hồi và bỏ phần chưa lưu»; phiên đã bỏ không gửi thêm lượt lưu nào. Ca ở `damaged-vault.spec.js` (lỗi dừng hẳn, lỗi tự thử lại, lượt lưu chưa trả lời) và `writing-session.test.js`.
- C2: `open_registered` kiểm cả khi lõi trả `input.invalid`; hỏng thì trả `io.unreadable`, nên màn lỗi có lối phục hồi. Ca `an_empty_workspace_left_by_an_older_build_counts_as_lost` đi từ lượt mở thật; thêm ca mở lúc khởi động.
- Thiết lập chỉ lấy ở bản cũ còn mang đúng mã kho, không thì lấy tệp chép.
- Ca 6 có thêm bộ thử riêng cho Windows: giữ tệp không cho đổi tên. Chỉ CI Windows chạy được ca này.
- Ngoài Phạm vi sửa: `app/src/lib/workspace/writing-session.ts`, một hàm bỏ phiên, vì cổng kết phiên nằm ở đó.
- Đã lấy `main` 1/1 3:00 và gỡ xung đột ở `App.svelte` (màn Trợ giúp của P-F70 bọc màn «Chưa mở được kho»), `sample-backup.ts` và tệp sinh `gen/commands.ts`: giữ đủ hai bên, không đổi cách làm.

**Cách làm**
- Phép kiểm hỏng: `Vault::check_workspace` (`storage/probe.rs`), trả `Sound`, `Damaged`, `Busy`. Chỉ `Damaged` mở đường thay kho; tệp bị giữ thì thử lại theo ngân sách sẵn có rồi trả `Busy`.
- Thay kho: `vault/restore.rs`, `finish_replacement`. Ghi ý định vào sổ → dời bản cũ sang `vaults.replaced/<mã kho>/<ngày giờ>` → đưa bản mới vào chỗ → chốt sổ. Ngắt ở đâu thì lần khóa sổ sau làm nốt; không dời được bản cũ thì bỏ lượt.
- Thiết lập: `vaults.settings/<mã kho>.json`, chép lại ở ba chỗ ghi thiết lập và mỗi lần mở kho.
- Giao diện: `vault-damage.svelte.ts` dùng chung cho màn lỗi mở kho và khung Chương đọc lỗi.

**Đọc ngoài mục lục:** `vault.rs`, `rebuild/restore.rs`, `probe.rs`, `state.rs`, `App.svelte`, `VaultRestore.svelte`, vì phiếu sửa chính các chỗ đó.

**Chạm phiếu khác:** #1706 (`VaultRestore.svelte`, `vault.rs`), #1637, #1570 (`backup/manual.rs`, `sample-backup.ts`), #1588 (`vault.rs`), các PR sửa `App.svelte`, `vi.json`, `lenh_nen_v0.toml`: bên gộp sau lấy `main`. P-G65 (#1679) cũng lo nhật ký sau phục hồi.

**Chỗ lệch bản sao:** A19 chưa vẽ trạng thái kho hỏng; lối phục hồi là liên kết dưới hai nút, đúng chỗ P-F28 đã chừa. Phần hình ở [nợ hình](../phat-trien/no-hinh/P-G11.md).

**Chưa kiểm:** Windows thật (dời thư mục khi phần mềm khác giữ tệp, mở Explorer); thời gian kiểm kho 3.000 Chương chưa đo.

**Câu hỏi cho TL**
1. Chỉ `journal.sqlite3` hỏng, bản văn còn lành: kho cũng không mở được nên nay coi là hỏng và mời phục hồi. Có nên dựng nhật ký mới thay vì thay cả kho?
2. Ổ có sector lỗi trả lỗi đọc chứ không báo hỏng, nên nay là «đang bị giữ», không mời phục hồi. Có coi mã lỗi CRC của Windows là hỏng không?
3. Thiết lập hiển thị mang sang kho mới là mọi khóa `ui.*`, `ed.*`; đúng ý chưa?

**Tiêu hao:** một phiên; không đo được % hạn mức; ngữ cảnh ước đã quá mốc 150k.

**Đóng phiếu (TL, 1/1):** PR #1689 đã gộp vào `main` qua PR ghép #1819. Bản làm việc hỏng hoặc mất thì phục hồi được bản sao lưu ngay trên máy. P-G72 nối tiếp ở hộp Phục hồi.
