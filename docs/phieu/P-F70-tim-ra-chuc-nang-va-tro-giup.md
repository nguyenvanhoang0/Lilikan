# P-F70 · Tìm ra chức năng bằng Bảng lệnh; Trợ giúp đủ mục, đọc được khi kho chưa mở, giấy phép đúng

- **Tạo lúc** 2026-12-30 17:00 (UTC+07:00)
- **Ảnh hưởng đến** Bảng lệnh, Trợ giúp, câu ở màn trống.
- **Bản sửa của** Không có. Gộp P-E67, P-C41 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. [Đối chiếu mục đích 30/12 16:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1610-hoc-cach-dung.md), MD-174, MD-176, MD-177, MD-178.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md), [P-C39](P-C39-danh-sach-giay-phep-phan-mem.md) đã gộp); **Mở khóa** [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**10 mục · khoảng 2.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F70`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/command-palette/commands.ts` | dòng 55–160 | 55–160 | 354 |
| 2 | `app/src/lib/features/command-palette/palette.ts` | dòng 76–90 | 76–90 | 60 |
| 3 | `app/src/lib/features/command-palette/palette.ts` | dòng 190–239 | 190–239 | 212 |
| 4 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 1–60 | 1–60 | 271 |
| 5 | `app/src/lib/features/settings-general/HelpGroup.svelte` | dòng 1–120 | 1–120 | 443 |
| 6 | `app/src/lib/features/settings-general/vi.json` | dòng 48–75 | 48–75 | 232 |
| 7 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 160–170 | 160–170 | 60 |
| 8 | `app/src/lib/features/settings-general/HelpGroup.svelte` | dòng 1–182 | 1–182 | 572 |
| 9 | `src-tauri/src/main.rs` | dòng 321–366 | 321–366 | 139 |
| 10 | `docs/phieu/P-C39-danh-sach-giay-phep-phan-mem.md` | dòng 25–68 | 25–68 | 605 |

## Mục tiêu

Trước khi tắt máy muốn sao lưu, gõ Ctrl+Shift+P, «sao lưu», Enter: tới đúng trang. Lỡ xóa một Chương, vào Trợ giúp: có mục «Lấy lại chữ đã xóa», hai câu và nút «Mở Lưu trữ». Nay Bảng lệnh đáp «Không có kết quả khớp», còn Trợ giúp có bốn câu và không nhắc Lưu trữ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Bảng lệnh, gõ «thư viện», «tìm kiếm», «cài đặt», «phím tắt», «sao lưu», «trợ giúp», «lưu trữ»; có dấu và không dấu | mỗi từ ra một lệnh, Enter tới đúng trang, đúng nhóm |
| 2 | Gõ «>» chưa có chữ | hiện **hết** lệnh, cuộn được; gõ vào thì lọc như nay |
| 3 | Rời Soạn thảo bằng các lệnh ở ca 1 khi còn chữ chưa lưu | qua cổng rời màn sẵn có |
| 4 | Lệnh của việc chưa mở được (kho chỉ đọc, công cụ tắt) | theo luật sẵn có của Bảng lệnh |
| 5 | «Bắt đầu với Lilikan» | bỏ «và Ảnh»; câu sao lưu nói đúng: chọn nơi lưu rồi app mới tự sao lưu |
| 6 | Trợ giúp có thêm năm mục | «Sao lưu ở đâu», «Lấy lại chữ đã xóa», «Đổi sang máy khác», «Bật thêm công cụ», «Báo lỗi»; mỗi mục hai, ba câu và một nút mở đúng trang; đọc được khi mất mạng |
| 7 | Mở Trợ giúp khi kho chưa mở được (Phần 2) | đọc được; nút dẫn tới trang cần kho thì mờ, kèm «Cần mở kho trước» |
| 8 | Truyện 40 Chương, không có bài rời | «Chưa có bài nào để ngoài Chương.» thay «Chưa có bản thảo nào.»; ở Thư viện giữ câu cũ |
| 9 | Màn Tìm kiếm | «Tìm trong Chương và bản thảo»; đầu nhóm kết quả «Chương và bản thảo» |
| 10 | Tab Timeline rỗng ở Thư viện | thêm câu «Xếp cảnh theo thứ tự kể, hoặc ghi lịch sử của thế giới trước khi có Chương.» |

## Phạm vi sửa

`app/src/lib/features/command-palette/`, `app/src/app/` (nối đích của lệnh), `app/src/lib/features/settings-general/`, `app/src/lib/i18n/vi.json`, `app/src/lib/features/scene-forms/` (chỉ câu ở ca 10), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- Lệnh mới dẫn bằng địa chỉ màn sẵn có, không dựng màn thứ hai.
- Nội dung năm mục viết cho người không rành máy, đúng với app lúc gộp: tra lại đường bấm thật từng câu, ghi ở Bàn giao. [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) (#1412) đổi cách có nơi sao lưu đầu tiên: bên gộp sau sửa câu theo.
- «Báo lỗi»: cách sao chép số phiên bản và chỗ gửi. Chỗ gửi chưa chốt thì chỉ nói phần đầu, ghi ở Bàn giao.
- Trang «Thư viện chức năng» chờ chủ dự án (câu 19, [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)).
- Lối mở Bảng lệnh bằng chuột: [P-F05](P-F05-menu-tai-lieu-du-lenh.md). Tìm trong Cài đặt: [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** hướng dẫn từng bước đè lên màn; hướng dẫn trên web.

## Phần 2 · Trợ giúp hiện phiên bản và mã bản dựng (từ P-E67 cũ)

### Mục tiêu

Người thử mở Cài đặt › Trợ giúp, thấy «Lilikan 0.1.0 · a1b2c3d», bấm Sao chép rồi dán vào báo lỗi.

### Phạm vi sửa

`app/src/app/Navbar.svelte`, `App.svelte` (mở Trợ giúp khi chưa có kho); `app/src/lib/features/settings-general/HelpGroup.svelte`, `vi.json` của thư mục, `app/src/lib/bridge/`, cầu mẫu, `app/tests/`; `src-tauri/src/main.rs`: đưa số phiên bản và commit vào thông tin khởi động sẵn có, không thêm lệnh nếu có chỗ (nêu ở PR); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (thêm đúng các tên ở Hợp đồng, phiếu cho phép), tệp sinh bằng `gen_ts.py` và `cargo test` nếu phải thêm.

### Hợp đồng

- Một dòng: tên app, phiên bản, commit bảy ký tự; nút Sao chép dòng đó. Bản dựng trên máy người làm không có commit thì ghi «bản thử trên máy».
- Hiện cả khi kho khóa hay mất mạng. **Kho chưa mở được thì nút «Trợ giúp» trên thanh điều hướng bấm được,** mở nhóm Trợ giúp ngay trên màn đó, có lối quay lại. Nay nút luôn mờ, đúng lúc tác giả cần nhất (MD-172). Cài đặt vẫn mờ kèm lý do như [P-F22](P-F22-thanh-dieu-huong-ro-dang-o-dau.md) (#1397): bên gộp sau lấy `main`.
- Ca thử: lần đầu dùng, kho bị chương trình khác giữ, kho hỏng; mỗi ca mở Trợ giúp, sao chép dòng phiên bản, quay lại đúng màn.

### Miền hỗ trợ

- Trong miền: MHT-05; sáu chủ đề.
- **Ngoài miền:** kiểm bản mới; ghi chú phát hành.

## Phần 3 · Giấy phép: bỏ văn bản thừa, thêm hai phần của bộ cài, phép kiểm không sót tệp (từ P-C41 cũ)

### Mục tiêu

Danh sách giấy phép trong Trợ giúp đủ và đúng cho bản beta: không hiện GPL cho phần mà app dùng theo BSD, và có cả những phần nằm trong bộ cài.

### Việc

1. **`zstd`:** thư viện cho chọn BSD hoặc GPL-2.0; app dùng theo **BSD**. Bỏ văn bản `zstd/COPYING`, ghi một dòng «dùng theo giấy phép BSD».
2. **WebView2 Runtime:** bộ cài mang trình cài của Microsoft: thêm một mục ghi tay, tên và liên kết điều khoản của Microsoft, ghi rõ là phần của Microsoft, không phải mã nguồn mở.
3. **`nsis_tauri_utils`:** thêm một mục ghi tay kèm văn bản giấy phép của đúng bản đang dùng.
4. `tools/gen_licenses.py` nhận thêm tên tệp `THIRD_PARTY_LICENSES`, `THIRD-PARTY-NOTICES`, `NOTICES`; tệp trông như giấy phép mà bị bỏ qua thì in tên ra.
5. `tools/check_licenses.py` so danh sách tệp kê khai với mọi `Cargo.toml`, `package.json` trong repo; thiếu thì đỏ.
6. Bấm «Thử lại» bằng bàn phím xong, focus vào danh sách, không rơi về đầu trang.

### Phạm vi sửa

`tools/gen_licenses.py`, `tools/check_licenses.py`, `app/public/licenses.json`, `app/src/lib/features/settings-general/` (chỉ mục 6), `app/tests/`.

### Miền hỗ trợ

- Trong miền: MHT-02.
- **Ngoài miền:** giấy phép của phông (đã có hộp riêng).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Phần 2
- [ ] Phần 3
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Phần 2: Ca ở Mục tiêu; kho chưa mở vẫn hiện.
- [ ] Phần 2: Số ở Trợ giúp bằng số ghi trong tệp chẩn đoán và số ghi vào kho.
- [ ] Phần 3: Mỗi việc 1 đến 5 có một phép kiểm đỏ trước khi sửa; việc 6 có một ca Playwright.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đếm số lần dùng chức năng; nhắc tác giả thử công cụ.

## Bàn giao

Điền trước khi mở PR.
