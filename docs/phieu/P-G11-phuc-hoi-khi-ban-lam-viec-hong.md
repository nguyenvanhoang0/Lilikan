# P-G11 · Bản làm việc hỏng hoặc mất thì phục hồi được bản sao lưu ngay trên máy này

- **Tạo lúc** 2026-12-30 03:50 (UTC+07:00)
- **Ảnh hưởng đến** Kho, sao lưu, màn Chưa mở kho.
- **Bản sửa của** Không có. [Báo cáo định kỳ 30/12 2:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0230.md), mục 1 (đỏ, TL đã đọc `check_restore`, `reserve` ở `restore.rs` xác nhận). **Làm trước bản cho người ngoài.** TL sửa 30/12 theo [báo cáo định kỳ 4:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0430.md), mục 10. TL sửa 30/12 theo [đối chiếu mục đích 11:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1112-cai-dat.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 30/12 theo [đối chiếu mục đích 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1710-rieng-tu.md).

- **Làn** A · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md) ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) đã gộp #1283); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**3 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G11`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault/restore.rs` | dòng 1–294 | 1–294 | 842 |
| 2 | `docs/phieu/P-E71-mo-kho-nhan-ra-ban-sao-luu.md` | dòng 66–95 | 66–95 | 708 |
| 3 | `app/src/app/VaultGate.svelte` | dòng 1–67 | 1–67 | 251 |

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
| 6c | Kho mở được mà đọc một Chương thì báo hỏng | chạy phép kiểm; hỏng thật thì cho phục hồi, hộp nói phần nào còn đọc được |
| 7 | Gói của kho khác; gói một Truyện | báo khác kho, không phục hồi đè; dẫn sang tạo kho rồi Nhập gói |
| 8 | Phục hồi lần hai sau khi bản mới lại hỏng | hai bản cũ cùng còn, không đè nhau |
| 9 | Bản cũ còn đọc được một phần, có chữ mới hơn bản sao lưu | hộp nói rõ bản sao lưu lúc nào, chữ viết sau giờ đó nằm ở bản cũ đã cất |
| 10 | Phục hồi, kể cả «Phục hồi toàn Thư viện…» sang kho mới, khi máy có thiết lập riêng | thiết lập hiển thị theo sang; nơi sao lưu riêng thì màn «Đã phục hồi» hỏi một dòng «Trước đây bạn sao lưu vào E:\Sao luu» với «Dùng tiếp», «Chọn nơi khác…». Nay mất hết và không nói (MD-139) |
| 10b | Kho cũ hỏng, không đọc được thiết lập | lấy từ **một tệp chép mọi thiết lập của máy cho từng kho**, đặt cạnh sổ kho, chép lại mỗi khi thiết lập đổi (phiếu này làm; bản chép hiện có chỉ giữ chủ đề và thanh cuộn). Có ca «hỏng kho, nơi sao lưu riêng ở ổ E». Kho chưa có tệp thì nói rõ đang dùng mặc định. Phục hồi sang kho mới: lấy từ kho đang mở, không có thì mặc định |

## Phạm vi sửa

`src-tauri/src/vault/` (`restore`, sổ kho), `src-tauri/src/backup.rs`, `jobs.rs`; `crates/lilikan-core/src/foundation/n1_vault/` (phần phục hồi) và bộ thử; `app/src/app/` (`VaultGate`, `App`), `app/src/lib/features/settings/`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không migration.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch,** nêu: chỗ gọi phép kiểm hỏng, chỗ cất bản cũ, thứ tự các bước và cách làm nốt sau khi ngắt.
- **Thế nào là hỏng:** mã `io.unreadable` chưa đủ (tệp hỏng và tệp đang bị phần mềm khác giữ cùng một mã). Mở lỗi mã đó thì thử lại, rồi chạy một phép kiểm chỉ đọc như `index_is_corrupt` đang làm cho chỉ mục; chỉ kết quả «hỏng» mới mở đường này.
- `check_restore`, `reserve` nay từ chối khi sổ có mã kho của gói hoặc thư mục bản làm việc còn đó: chỉ nới cho đúng ca hỏng hoặc mất.
- Dùng lại hộp phục hồi và phần chạy việc của [P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md); lối vào ở màn kho hỏng của [P-F28](P-F28-man-su-co-va-hop-dong-noi-dung.md), hàng 6. Với kho hỏng thì **không** hiện «Mở kho đang có».
- Dòng nói nơi cất bản cũ có nút mở thư mục.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06; kho 3.000 Chương; đường dẫn có dấu tiếng Việt.
- **Ngoài miền:** vá cơ sở dữ liệu hỏng; ghép chữ mới hơn từ bản cũ; dọn các bản đã cất.

## Phần 2 · Lưu, sao lưu, phục hồi lỗi thì để lại một dòng để tìm nguyên nhân

### Mục tiêu

Người thử báo «thỉnh thoảng chưa lưu được rồi tự hết»: mở tệp báo lỗi thấy đúng tối đó có ba đợt, mã lỗi gì, thử mấy lần, bao lâu thì hết. Nay không còn dấu nào (MD-182; 05 DL-03, DL-04, DL-09).

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Lưu lỗi, app tự thử lại rồi được; thử mãi không được | một dòng cho cả đợt: mã lỗi, số lần thử, thời gian, kết cục |
| 2 | Sao lưu lỗi; phục hồi lỗi | một dòng mỗi lượt |
| 3 | Không ghi được tệp báo lỗi | bỏ qua, không ảnh hưởng việc lưu |
| 4 | Đọc lại tệp | không có chữ của truyện, tên Truyện hay đường dẫn |

### Hợp đồng

- Theo khuôn của [P-G26](P-G26-chi-muc-loi-de-lai-dau.md): bộ ghi chẩn đoán của N6, mã trong `danh_muc_ma.toml` (phiếu cho phép). Phạm vi thêm: `src-tauri/src/editor.rs`, `backup/`, `n6_framework/diagnostics/`.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Phần 2
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa; ca 5 ngắt ở từng bước.
- [ ] **Người kiểm:** trên Windows, làm hỏng tệp của một kho thử rồi đi hết Mục tiêu.
- [ ] Phần 2: mọi ca; ca 1 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Quay kho đang tốt về một bản sao lưu cũ.

## Bàn giao

Điền trước khi mở PR.
