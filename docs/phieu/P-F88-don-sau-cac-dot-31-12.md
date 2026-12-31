# P-F88 · Dọn sau các đợt gộp 31/12: phục hồi gặp gói hỏng thì chọn được gói khác, lần đầu mở app không để lại thư mục trống, các ca thử còn thiếu

- **Tạo lúc** 2026-12-31 11:50 (UTC+07:00)
- **Ảnh hưởng đến** màn Chưa mở kho, Cài đặt › Dữ liệu, Soạn thảo, Wiki, bộ thử.
- **Bản sửa của** Không có. [đối chiếu giao diện 31/12 11:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/1115-su-co.md), HD-339; các mục Nên sửa ở lượt duyệt #1521 (P-F63), #1577 (P-E78), #1581 (P-F16), #1275 (P-B89).

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F63](P-F63-soan-thao-sat-mep-bot-tang.md), [P-E78](P-E78-lan-dau-mo-app-viet-ngay.md), [P-G43](P-G43-phuc-hoi-canh-kho-dang-mo-va-mo-kho-khac.md); **Mở khóa** —

## Mục lục đọc

**2 mục · khoảng 500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F88`; không mở cả tệp. Đọc đủ 2/2 mục trước khi sửa, ghi "Đã đọc 2/2" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings/VaultRestore.svelte` | dòng 60–204 | 60–204 | 378 |
| 2 | `app/src/lib/features/settings/backup-text.ts` | dòng 180–229 | 180–229 | 164 |

## Mục tiêu

Phục hồi từ một thư mục có ba gói, gói mới nhất hỏng: bấm «Chọn bản khác…», gói hỏng ghi «không đọc được», gói kế được chọn sẵn, bấm Phục hồi là xong. Nay nút «Chọn tệp khác…» mở lại đúng danh sách cũ và vẫn chọn sẵn gói vừa hỏng.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Phục hồi lỗi `io.unreadable`: «Không đọc được tệp này», nút đưa lại gói vừa hỏng (HD-339) | «Không đọc được bản sao lưu này.»; còn gói khác thì «Chọn bản khác…», gói hỏng có nhãn và không chọn sẵn; hết gói thì «Chọn thư mục khác…», mở hộp chọn thư mục. Cả ở Cài đặt › Dữ liệu. Nhập gói giữ câu cũ |
| 2 | Lần đầu mở app: tạo được `Documents\Lilikan` nhưng ghi thử lỗi thì để lại thư mục trống | xóa thư mục đó nếu chính lượt này tạo ra và còn trống |
| 3 | Ca `synced_documents_fall_back_to_the_profile` tạo sẵn thư mục nên không giữ được lỗi trên Windows | chạy thêm một lượt không tạo sẵn |
| 4 | Thư mục có dấu «bản sao» của P-G43: P-E78 chưa có ca (11b) | lần đầu mở app không tự mở kho mang dấu đó |
| 5 | Phục hồi xong, chọn «Mở kho mới», đóng app, mở lại | mở đúng kho vừa phục hồi; có ca đi hết đường này ở `first-run.spec.js` |
| 6 | Xuất từ khung phụ; tab đang chứa một màn; tiêu đề cửa sổ với tên 191 ký tự: chạy đúng mà chưa có ca | mỗi điều một ca ở `studio-flush.spec.js` |
| 7 | Khung bản cũ có lệnh Xuất, tên ở đầu menu là bản cũ mà tệp ra là bản chính | dòng phụ dưới lệnh: «Xuất bản chính hiện tại» |
| 8 | Sao chép hồ sơ sang Truyện khác: danh sách trường bị bỏ chưa từng hiện trong bộ thử vì cầu mẫu luôn trả rỗng | cầu mẫu bỏ được một trường khác kiểu; có ca cho danh sách đó, cho «Hồ sơ đã xóa», và một ca so cầu mẫu với lõi thật cho ba lệnh của P-F16 |
| 9 | Báo cáo mở lại cửa sổ ghi `inconclusive` khi thiếu bộ nghe | chú thích ở `report` nói đọc `marks`; quyết định «đủ điểm kiểm» tách thành hàm có ca thử |
| 10 | Nhóm ca `package_jobs` trên Windows hết hạn 15 giây khi máy CI chậm; `editor.spec.js:602` đỏ lẻ | chờ theo tiến độ của lượt, hạn tổng 60 giây; ca 602 chờ đúng dấu đã lưu, không chờ theo giờ. Chạy 20 lượt không đỏ |

## Phạm vi sửa

`app/src/lib/features/settings/`, `app/src/lib/features/studio/` hoặc nơi đặt menu tài liệu của P-F63, `app/src/lib/bridge/`, `app/src/lib/i18n/vi.json`, `app/tests/`; `src-tauri/src/vault/first_run.rs`, `src-tauri/src/tests/`; `docs/phat-trien/Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md` (dòng 42, 43: máy chưa từng mở kho nay ra sao, phiếu cho phép); một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- Ca 1: B4 dòng 267 viết chung cho nhập gói và phục hồi: ghi Chỗ lệch, chờ sửa thiết kế.
- Hai hằng ở `sample-commands.ts` do P-E78 thêm đang chen giữa chú thích `ten_toi_da` và `TITLE_LIMIT`: dời lên trên.
- `fitsComparison` của P-F63 và `planComparison` của [P-F69](P-F69-phien-ban-va-so-sanh-doc-duoc.md) là một luật: còn cả hai thì giữ `planComparison`.
- Ca 10 không nới hạn của mã app, chỉ của bộ thử.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử ca 1 trên Windows với một gói bị sửa hỏng.

## Không làm

Sửa cách sao lưu.

## Bàn giao

Điền trước khi mở PR.
