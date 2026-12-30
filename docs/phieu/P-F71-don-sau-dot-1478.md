# P-F71 · Dọn lỗi nhỏ sau đợt gộp 30/12: nơi sao lưu, về Timeline, chỗ tô kẹt, mốc «Đã đăng» sót

- **Tạo lúc** 2026-12-30 19:50 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt › Dữ liệu, Timeline, Tiến độ, bộ thử.
- **Bản sửa của** Không có. Các mục Nên sửa trong báo cáo duyệt của [#1412](https://github.com/nguyenvanhoang0/Lilikan/pull/1412), [#1423](https://github.com/nguyenvanhoang0/Lilikan/pull/1423), [#1424](https://github.com/nguyenvanhoang0/Lilikan/pull/1424), [#1397](https://github.com/nguyenvanhoang0/Lilikan/pull/1397). TL sửa 30/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1930.md).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F71`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 235–410 | 235–410 | 570 |
| 2 | `app/src/lib/features/settings/SettingsPage.svelte` | dòng 700–745 | 700–745 | 68 |
| 3 | `app/src/app/App.svelte` | dòng 915–985 | 915–985 | 395 |
| 4 | `app/src/app/StudioPage.svelte` | dòng 825–870 | 825–870 | 177 |
| 5 | `crates/lilikan-core/src/modules/m09_pub/marks.rs` | dòng 150–194 | 150–194 | 160 |
| 6 | `app/tests/studio-tab-states.spec.js` | dòng 238–275 | 238–275 | 165 |

## Mục tiêu

Rút ổ chứa thư mục kho khi Cài đặt đang mở rồi bấm «Sao lưu ngay»: hàng ghi «Chờ sao lưu» như khi mở lại Cài đặt. Từ Timeline mở cảnh của chính Chương vừa viết thì lối về vẫn là «← Timeline».

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Thư mục kho mất khi Cài đặt đang mở, «Sao lưu ngay» ghi «Sao lưu lỗi», không có dòng tạm chờ | đọc lại trạng thái sau lượt lỗi khi đang theo thư mục kho: «Chờ sao lưu» kèm dòng tạm chờ |
| 2 | Kho nằm trong OneDrive, bấm «Dùng thư mục kho» là hết nơi lưu mà không nói | `vault_backup_list` trả thêm lý do của chính thư mục kho; có lý do thì ẩn nút, nói vì sao |
| 3 | Bấm «Dùng thư mục kho» xong focus về `body` | về «Đổi nơi lưu…» |
| 4 | Chưa có ca thử: sao lưu tay cả Thư viện mất thư mục kho giữa lượt; ổ đầy ở thư mục kho | hai ca lõi: chờ, không ghi lỗi; `io.disk_full` đúng lý do |
| 5 | Đang viết Chương 12, mở Timeline, bấm cảnh 12.1: lối về thành «← Truyện» | «← Timeline», về đúng chỗ cuộn |
| 6 | Mở cảnh từ Timeline, sang Chương 13, quay lại Chương 12: chỗ tô kẹt, bấm vào bài không mất | rời bài thì bỏ tô |
| 7 | `use-targets.ts` import `../timeline/labels` | hàm nhãn cảnh chuyển sang `app/src/lib/text/`; `tools/check_boundaries.py` xét cả đường dẫn tương đối, chỗ cũ còn sót thì liệt kê ngoại lệ |
| 8 | Hai lần đăng ghi từ bản cũ, không có giờ ghi, bỏ cả hai: Chương vẫn «Đã đăng» | mốc trở lại đúng; thêm ca có sửa bản trước khi bỏ |
| 9 | Ca «đúng 4 giờ vẫn là một buổi» không bắt được khi đổi `>` thành `>=` | đòi bản lưu thứ nhất vắng mặt trong danh sách đầy đủ |
| 10 | Phục hồi xong, bỏ lần đăng có thể không trả lại mốc tác giả đặt trước | `undo_progress` (và `lib_progress_undo`) tìm mốc bị thay bằng **giờ xác nhận** trước, trùng giờ mới xét thứ tự ghi; chữa được cả gói cũ, không đổi định dạng gói. Ca sao lưu, phục hồi, bỏ chạy với cả hai thứ tự ID |
| 11 | `studio-tab-states.spec.js`, hàng 3, đỏ chập chờn | chờ khung có chỗ cuộn khác 0 rồi mới kiểm con trỏ; chạy 40 lượt không đỏ |

## Phạm vi sửa

`app/src/lib/features/settings/`, `timeline/`, `ideas/use-targets.ts`, `app/src/lib/text/`, `app/src/app/` (`App.svelte`, `StudioPage.svelte`), `app/src/lib/i18n/vi.json`, `app/tests/`; `crates/lilikan-core/src/foundation/n1_vault/backup/`, `n2_library/` (hàng 10), `crates/lilikan-core/src/modules/m09_pub/`; `tools/check_boundaries.py`; mô tả `vault_backup_list` (ba trường của P-E75 và trường ở hàng 2), `search_status` (`stalled`) ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); tệp sinh; một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Mỗi hàng một ca thử, trừ hàng 7. Hàng nào vướng thì để lại, ghi ở Bàn giao, không giữ các hàng khác.
- #1387, #1410, #1413, #1425, #1435 đang sửa Soạn thảo hay `App.svelte`: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-10, MHT-11; 1.100 và 1.440 px; chuột, bàn phím.
- **Ngoài miền:** đổi cách chọn nơi sao lưu.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Lõi: hàng 2, 4, 8, 9, 10
- [ ] Màn: hàng 1, 3, 5, 6, 7, 11
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi hàng của Bảng ca; hàng 1, 3, 5, 6, 8 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của Cài đặt, Timeline.

## Bàn giao

Điền trước khi mở PR.
