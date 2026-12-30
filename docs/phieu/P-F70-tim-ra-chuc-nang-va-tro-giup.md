# P-F70 · Gõ «sao lưu», «trợ giúp» là tới; Trợ giúp chỉ đúng chỗ khi cần lấy lại chữ, đổi máy

- **Tạo lúc** 2026-12-30 17:00 (UTC+07:00)
- **Ảnh hưởng đến** Bảng lệnh, Trợ giúp, câu ở màn trống.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 16:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/1610-hoc-cach-dung.md), MD-174, MD-176, MD-177, MD-178.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md), [P-C39](P-C39-danh-sach-giay-phep-phan-mem.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F70`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/command-palette/commands.ts` | dòng 55–160 | 55–160 | 354 |
| 2 | `app/src/lib/features/command-palette/palette.ts` | dòng 76–90 | 76–90 | 60 |
| 3 | `app/src/lib/features/command-palette/palette.ts` | dòng 190–239 | 190–239 | 212 |
| 4 | `app/src/lib/features/command-palette/studio-commands.ts` | dòng 1–60 | 1–60 | 271 |
| 5 | `app/src/lib/features/settings-general/HelpGroup.svelte` | dòng 1–120 | 1–120 | 443 |
| 6 | `app/src/lib/features/settings-general/vi.json` | dòng 48–75 | 48–75 | 232 |
| 7 | `docs/thiet-ke/van-ban/A22-Cong-cu-va-Cai-dat.md` | dòng 160–170 | 160–170 | 60 |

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
| 7 | Mở Trợ giúp khi kho chưa mở được ([P-E67](P-E67-phien-ban-o-tro-giup.md)) | đọc được; nút dẫn tới trang cần kho thì mờ, kèm «Cần mở kho trước» |
| 8 | Truyện 40 Chương, không có bài rời | «Chưa có bài nào để ngoài Chương.» thay «Chưa có bản thảo nào.»; ở Thư viện giữ câu cũ |
| 9 | Màn Tìm kiếm | «Tìm trong Chương và bản thảo»; đầu nhóm kết quả «Chương và bản thảo» |
| 10 | Tab Timeline rỗng ở Thư viện | thêm câu «Xếp cảnh theo thứ tự kể, hoặc ghi lịch sử của thế giới trước khi có Chương.» |

## Phạm vi sửa

`app/src/lib/features/command-palette/`, `app/src/app/` (nối đích của lệnh), `app/src/lib/features/settings-general/`, `app/src/lib/i18n/vi.json`, `app/src/lib/features/scene-forms/` (chỉ câu ở ca 10), `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

## Hợp đồng

- Lệnh mới dẫn bằng địa chỉ màn sẵn có, không dựng màn thứ hai.
- Nội dung năm mục viết cho người không rành máy, đúng với app lúc gộp: tra lại đường bấm thật từng câu, ghi ở Bàn giao. [P-E75](P-E75-thu-muc-kho-la-noi-sao-luu-dau-tien.md) (#1412) đổi cách có nơi sao lưu đầu tiên: bên gộp sau sửa câu theo.
- «Báo lỗi»: cách sao chép số phiên bản và chỗ gửi. Chỗ gửi chưa chốt thì chỉ nói phần đầu, ghi ở Bàn giao.
- Trang «Thư viện chức năng» chờ chủ dự án (câu 19, [Kế hoạch đợt 5 và 6](../phat-trien/Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md)).
- Lối mở Bảng lệnh bằng chuột: [P-F05](P-F05-menu-tai-lieu-du-lenh.md). Tìm trong Cài đặt: [P-F33](P-F33-cai-dat-chung-tim-duoc-dat-lai-duoc.md).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** hướng dẫn từng bước đè lên màn; hướng dẫn trên web.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đếm số lần dùng chức năng; nhắc tác giả thử công cụ.

## Bàn giao

Điền trước khi mở PR.
