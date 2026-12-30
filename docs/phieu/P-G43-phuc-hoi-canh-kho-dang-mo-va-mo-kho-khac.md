# P-G43 · Phục hồi bản sao lưu cạnh kho đang mở; mở kho khác, đổi qua lại

- **Tạo lúc** 2026-12-30 21:10 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md), [P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md).
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 20:18](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2018-giu-ban-thao.md), MD-190 (mức đỏ, TL đã đọc `check_restore` ở `restore.rs` xác nhận) và MD-191.

- **Làn** A · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1), UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E71](P-E71-mo-kho-nhan-ra-ban-sao-luu.md) đã gộp #1283) ([P-E76](P-E76-thu-muc-kho-vang-van-viet-duoc.md) đã gộp #1248); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**6 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G43`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/vault/restore.rs` | dòng 100–294 | 100–294 | 531 |
| 2 | `src-tauri/src/vault.rs` | dòng 237–345 | 237–345 | 538 |
| 3 | `docs/phieu/P-E71-mo-kho-nhan-ra-ban-sao-luu.md` | dòng 44–95 | 44–95 | 1.172 |
| 4 | `app/src/lib/features/settings/backup-text.ts` | dòng 145–170 | 145–170 | 59 |
| 5 | `app/src/lib/bridge/sample-backup.ts` | dòng 380–410 | 380–410 | 133 |
| 6 | `app/src/app/VaultGate.svelte` | dòng 1–67 | 1–67 | 251 |

## Mục tiêu

Tối qua lỡ xóa vĩnh viễn Chương 14. Sáng nay vào Cài đặt › Dữ liệu, chọn bản sao lưu chiều qua, chọn một thư mục trống: Lilikan dựng xong một kho thứ hai. Mở kho đó, chép Chương 14, rồi quay lại kho đang viết. Nay lần nào cũng báo «Chưa làm được việc này ở trạng thái hiện tại.», và app không có chỗ nào để đổi kho.

## Bất biến

1. Kho đang mở và bản sao lưu nguồn **không đổi một byte nào**.
2. Hai kho trên cùng máy không bao giờ chung mã kho, bản làm việc hay thư mục kho.
3. Bản sao mang mã kho **mới**; ID Truyện, Chương, phiên bản, mốc giữ nguyên.
4. Kho bản sao tự sao lưu vào thư mục của nó, không ghi vào chỗ của kho gốc.
5. Đổi kho đi qua cổng kết phiên sẵn có: chữ chưa lưu thì hỏi trước.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, sao lưu và phục hồi **trên cùng vùng dữ liệu**, qua lệnh thật | kho mới, mã mới, đủ Truyện; Chương 14 đọc được |
| 2 | Phục hồi hai lần từ cùng một gói vào hai thư mục | hai kho, hai mã |
| 3 | Gửi lại cùng việc; app tắt giữa chừng rồi mở lại | một kho; làm nốt hoặc dọn, như nay |
| 4 | Thư mục đích có tệp, trùng thư mục của một kho có sẵn, nằm trong nơi đồng bộ | từ chối trước khi đọc cả gói, câu nói đúng lý do, nút «Chọn thư mục khác…» |
| 5 | Mã kho của gói đã có trên máy nhưng kho đó hỏng hay mất bản làm việc | không làm ở phiếu này: theo [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md) |
| 6 | Phục hồi trên máy chưa có kho của gói | giữ mã kho của gói, như nay |
| 7 | Hộp phục hồi gợi ý tên thư mục | kèm ngày giờ của bản sao lưu, để không lẫn hai kho |
| 8 | Xong, bấm «Mở kho mới» rồi muốn về | Cài đặt › Dữ liệu, mục Kho có danh sách các kho trên máy: tên thư mục, lần mở cuối, «Mở»; kho đang mở có dấu |
| 9 | Bấm «Mở kho khác…», chỉ vào thư mục chép từ máy cũ, trên máy đã có một kho | nhận ra bản sao lưu, hỏi và phục hồi, đúng hộp của P-E71 |
| 10 | Kho trong danh sách có thư mục đang mất, hoặc tiến trình khác đang giữ | theo màn 4c, theo `vault.locked` như nay |
| 11 | Bản sao lưu của kho khác nằm cùng thư mục cha | không trộn vào danh sách gói của kho đang mở |
| 12 | Kho mẫu của bộ thử màn | từ chối và cho phép đúng luật của lõi, không luôn thành công |

## Phạm vi sửa

`src-tauri/src/vault/` (`restore.rs`, sổ kho), `src-tauri/src/vault.rs`, `backup.rs`, `main.rs` và bộ thử; `crates/lilikan-core/src/foundation/n1_vault/` (phần phục hồi, chỉ khi lõi chưa nhận mã kho khác mã của gói) và bộ thử; `app/src/lib/features/settings/`, `app/src/app/` (`App.svelte`, `VaultGate.svelte`), `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh ở Hợp đồng, phiếu cho phép); đặc tả 17 §7 (một câu, giữ nguyên số dòng); tệp sinh; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không migration.

## Hợp đồng

- Sổ đã có mã kho của gói và kho đó mở được thì cấp mã mới, như đường của gói không có mã đang chạy ở `reserve`. Phần còn lại của đường phục hồi giữ nguyên.
- Lệnh đọc mới `vault_registry_list`: các kho đã dựng xong trong sổ, thư mục, lần mở cuối, thư mục còn hay không. Không đọc nội dung kho nào.
- «Mở kho khác…» dùng lại hộp chọn và hộp hỏi của P-E71, không dựng hộp thứ hai. Bỏ câu «Kho mới đã thêm vào danh sách chọn kho» nếu chỗ đứng của nó không dẫn tới danh sách.
- 17 §7: «Dùng cùng ID và mốc theo manifest» thêm vế «phục hồi cạnh kho gốc trên cùng máy thì mã kho là mã mới».
- [P-G11](P-G11-phuc-hoi-khi-ban-lam-viec-hong.md), [P-E90](P-E90-noi-lai-thu-muc-kho.md) cùng sửa sổ kho: bên gộp sau lấy `main`. Lối «Đổi sang máy khác» ở Trợ giúp ([P-F70](P-F70-tim-ra-chuc-nang-va-tro-giup.md)) và menu ⋯ của Thư viện ([P-E73](P-E73-ke-tim-sap-xep-the-du-thong-tin.md)) dẫn về mục Kho này.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-04, MHT-05, MHT-06, MHT-07; đường dẫn có dấu tiếng Việt; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.
- **Ngoài miền:** mở chỉ đọc kho người khác chia sẻ; ghép hai kho; mở hai kho cùng lúc; đặt tên riêng cho kho.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Lõi và lệnh: ca 1 đến 6, 11
- [ ] Màn: ca 7 đến 10, 12
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4, 9 đỏ trước khi sửa. Ca 1 qua IPC thật, so từng byte kho gốc và gói nguồn trước, sau.
- [ ] **Người kiểm:** trên Windows, đi hết Mục tiêu với kho thật của mình.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Quay kho đang mở về một bản sao lưu cũ; lấy riêng một Truyện từ gói ([P-E28](P-E28-noi-man-nhap-goi.md)).

## Bàn giao

Điền trước khi mở PR.
