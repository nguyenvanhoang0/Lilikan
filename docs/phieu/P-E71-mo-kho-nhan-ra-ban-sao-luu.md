# P-E71 · Mở kho: nhận ra thư mục có bản sao lưu, lần đầu không bật hộp chọn

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** màn Chưa mở kho; ca «đổi máy» của [P-C30](P-C30-nghiem-thu-ung-vien-beta.md); [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) sửa chữ của cùng màn.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 17:34](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/1734-bat-dau-viet.md), MD-02, MD-03; TL đã kiểm lại trong mã.

- **Làn** B · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B22](P-B22-man-chua-mo-kho-theo-a19.md), [P-B36](P-B36-man-4c-mo-kho-khac-khi-chua-co-ban-lam-viec.md) đã gộp); **Mở khóa** [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 1.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E71`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault.rs` | dòng 107–196 | 107–196 | 458 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/backup/mod.rs` | dòng 190–212 | 190–212 | 152 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/backup/publications.rs` | dòng 225–290 | 225–290 | 198 |
| 4 | `src-tauri/src/backup.rs` | dòng 66–145 | 66–145 | 239 |
| 5 | `app/src/app/VaultGate.svelte` | dòng 40–200 | 40–200 | 353 |
| 6 | `docs/thiet-ke/van-ban/A19-Khung-cua-so-va-su-co.md` | dòng 146–172 | 146–172 | 259 |

## Mục tiêu

Tác giả thay máy, chép thư mục kho sang, bấm «Mở kho…» và chọn đúng thư mục đó. App nói «Thư mục này có bản sao lưu Lilikan», kèm số Truyện và ngày; bấm «Phục hồi từ bản này…» thì thấy đủ truyện. Nay app dựng một kho trống và hiện «Chưa có gì trong Thư viện», không báo gì.

## Bất biến

1. **Không dựng kho trống mà không nói.** Thư mục chưa có trong sổ kho của máy thì chỉ dựng kho khi tác giả đã chọn «Tạo kho mới».
2. **Chỉ đọc khi dò.** Dò bộ tệp không ghi, không đổi thư mục, không ghi vào sổ kho.
3. Bản sao lưu trong thư mục không bị xóa hay ghi đè bởi lượt tạo kho mới ở đó.
4. **Chưa từng mở kho nào thì khởi động không bật hộp chọn thư mục:** vào thẳng màn Chưa mở kho, nơi có lời giải thích.
5. Kho đã có trong sổ mở như nay, cùng số bước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, vùng dữ liệu của app trống | hỏi, nêu số Truyện và ngày; phục hồi xong mở được, đủ Truyện |
| 2 | «Mở kho…» vào thư mục không có gì của Lilikan (trống, hoặc chỉ có tệp .docx) | hỏi «Tạo kho mới ở đây?», chưa dựng gì; Hủy thì về màn cũ |
| 3 | «Tạo kho mới…» vào thư mục không có gì | dựng và mở ngay, không hỏi thêm |
| 4 | «Tạo kho mới…» vào thư mục có bản sao lưu | hỏi như ca 1, có thêm «Vẫn tạo kho mới»; tạo xong bản sao lưu cũ còn nguyên từng tệp |
| 5 | Bộ tệp hỏng, dở dang, hoặc của bản app mới hơn | nêu đúng lý do, không coi là thư mục trống, không dựng kho |
| 6 | Mở app lần đầu, sổ kho trống; hoặc kho duy nhất dựng dở, chưa mở lần nào | thẳng màn Chưa mở kho, không hộp chọn; focus ở «Tạo kho mới…» |
| 7 | Đã có kho, mở kho gần nhất được | như nay |
| 8 | Mất phản hồi rồi gửi lại cùng `op_id`, cả khi đã chọn tạo | một kho |
| 9 | Phục hồi lỗi hay hủy giữa chừng từ màn này | về màn Chưa mở kho kèm lỗi, làm lại được |

## Phạm vi sửa

`src-tauri/src/vault.rs` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/backup/` (một hàm đọc kê khai của một thư mục khi chưa mở kho nào); `app/src/app/VaultGate.svelte`, `App.svelte` (phần mở kho), `app/src/lib/features/settings/RestoreDialog.svelte` (dùng lại từ màn Chưa mở kho), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`; `app/tests/vault-gate.spec.js`; dòng «Khởi động không chỉ định kho» ở `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md`; mô tả `vault_open` ở `lenh_nen_v0.toml`; tệp sinh (phiếu cho phép). Không migration, không lệnh mới.

## Hợp đồng

- `VaultOpenReq` thêm `create_new` (mặc định sai). Thư mục chưa có trong sổ và `create_new` sai: trả `VaultOpenRes::Unknown { vault_folder, backup }`, không ghi gì. `backup` trống, hoặc gồm thư mục gói, số Truyện, ngày của thế hệ Toàn Thư viện mới nhất, hoặc mã lỗi đọc được (ca 5).
- Dò bằng `foreign_library_manifest` sẵn có, bỏ điều kiện phải có kho đang mở. Chỉ có gói một Truyện, không có gói Toàn Thư viện: nêu là «có gói Truyện», lối ra là tạo kho rồi Nhập gói.
- «Phục hồi từ bản này…» gọi `vault_backup_restore`: lệnh này không cần kho đang mở. Thư mục kho mới do tác giả chọn ở hộp phục hồi, không mặc định đè lên chính thư mục đang có bản sao lưu.
- Màn Chưa mở kho có thêm liên kết «Phục hồi từ bản sao lưu…». Khi chưa từng có kho, «Tạo kho mới…» là nút chính; đã từng có thì «Mở kho…» như nay.
- Kho gần nhất mất thư mục: [P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) làm (chủ dự án chốt 29/12 18:17: vẫn viết được). Lần đầu tạo sẵn kho: [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md).
- Bản thiết kế A19 hình 4a chưa vẽ hai câu hỏi: dựng theo khuôn hộp của A11, ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-05, MHT-06; Windows; thư mục 100 GB có nhiều tệp lạ vẫn dò xong dưới 2 giây (chỉ nhìn đúng nơi bộ tệp nằm).
- **Ngoài miền:** mở kho khác ở chế độ chỉ đọc (KHO-05); chuyển kho; nơi sao lưu mặc định ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md)); gói Toàn Thư viện tự động ([P-A92](P-A92-tu-sao-luu-ca-thu-vien.md)).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca đạt, qua IPC thật; ca 1, 2, 5, 6 đỏ trước khi sửa. Ca `startup_shows_the_picker_when_the_only_vault_was_never_opened` đổi kỳ vọng theo ca 6 (phiếu cho phép).
- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím, trên cầu mẫu.
- [ ] **Người kiểm:** trên hai máy Windows thật, chép thư mục kho từ máy này sang máy kia.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Chữ giải thích kho là gì ([P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md)).

## Bàn giao

Điền trước khi mở PR.
