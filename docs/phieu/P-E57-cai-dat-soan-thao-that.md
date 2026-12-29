# P-E57 · Cài đặt soạn thảo chạy thật: phông, cỡ chữ, độ dài Chương dự kiến

- **Tạo lúc** 2026-12-29 09:50 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, vùng viết, thanh trạng thái.
- **Bản sửa của** Không có. Phần «nối nhóm Soạn thảo» mà [P-E03](P-E03-cai-dat-giao-dien-that.md) để lại, chưa có phiếu nào nhận; TL viết 29/12 khi xét mô phỏng [#1119](https://github.com/nguyenvanhoang0/Lilikan/pull/1119). **Bản đầu**: TL kiểm lại số dòng trước khi chuyển `san_sang`.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E26](P-E26-noi-viet-tiep.md) (khóa `ed.chapter_length`, mục trên thanh) ([P-B78](P-B78-cai-dat-soan-thao-va-mac-dinh-truyen-moi.md), [P-E03](P-E03-cai-dat-giao-dien-that.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**8 mục · khoảng 1.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E57`; không mở cả tệp. Đọc đủ 8/8 mục trước khi sửa, ghi "Đã đọc 8/8" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/settings-writing/WritingSettings.svelte` | dòng 1–120 | 1–120 | 254 |
| 2 | `app/src/lib/features/settings-writing/choices.ts` | dòng 1–16 | 1–16 | 78 |
| 3 | `app/src/lib/features/settings-general/live.ts` | dòng 1–160 | 1–160 | 601 |
| 4 | `app/src/lib/features/settings-general/SettingsGeneral.svelte` | dòng 22–90 | 22–90 | 266 |
| 5 | `app/src/lib/editor/DocEditor.svelte` | dòng 66–100 | 66–100 | 61 |
| 6 | `app/src/app/DocPane.svelte` | dòng 570–595 | 570–595 | 70 |
| 7 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 274–280 | 274–280 | 188 |
| 8 | `docs/thiet-ke/van-ban/P10b-Danh-muc-cai-dat.md` | dòng 30–43 | 30–43 | 360 |

## Mục tiêu

Ở Cài đặt › Soạn thảo, tác giả đổi phông sang Segoe UI, cỡ chữ Lớn, độ dài Chương dự kiến 3.000 tiếng. Chương 12 đang mở đổi phông, cỡ ngay; thanh trạng thái ghi «Độ dài 50 %» khi Chương có 1.500 tiếng. Đóng app mở lại vẫn vậy.

## Bất biến

1. Đổi phông, cỡ không đổi nội dung, không tạo lượt lưu, không mất chỗ con trỏ hay chữ đang ghép.
2. Mọi vùng viết cùng một phông, cỡ: khung chính, khung phụ, bài ý tưởng, bài hồ sơ.
3. Ghi lỗi thì màn và vùng viết về giá trị đã lưu, có câu báo và Thử lại.

## Phạm vi sửa

`app/src/lib/features/settings-writing/` (bản thật của nhóm Soạn thảo), `app/src/lib/features/settings-general/live.ts` và chỗ truyền `write`, `app/src/lib/editor/DocEditor.svelte`, `app/src/app/DocPane.svelte`, `app/src/lib/ui/token/` nếu cần đổi biến chữ của vùng viết, `app/tests/settings-writing.spec.js`. Không sửa lõi, không thêm khóa.

## Hợp đồng

- Khóa theo máy đã có: `ed.font`, `ed.font_size`, `ed.chapter_length`. Đọc, ghi bằng `cfg_local_get`, `cfg_local_set`, dùng lại cách giữ thứ tự, hoàn về và Thử lại của `live.ts`, không viết bộ thứ hai.
- Đổi phông, cỡ bằng biến `--font-writing`, `--font-size-writing` ở vùng viết. Tiêu đề trong Cài đặt cũng dùng `--font-writing`: không để nó đổi theo.
- Độ dài Chương dự kiến: ô số, 100 đến 50.000 tiếng, kèm câu «Dùng cho mục Độ dài chương dự kiến trên thanh trạng thái.» Số ngoài khoảng thì báo tại ô, không lưu. Bản sao A22 không vẽ ô này (P10b có): ghi Chỗ lệch.
- Bản thật **chỉ hiện** khối Chữ và ô độ dài. Quy ước biên tập, Bộ danh sách của Thư viện, Bộ công cụ chưa có lõi hoặc thuộc phiếu khác: không hiện, không để nút chết. Màn mẫu giữ nguyên.
- Nhóm Soạn thảo nay bị lọc khỏi ô tìm trong Cài đặt: cho tìm ra ba thiết lập này.
- Kho chỉ đọc: thiết lập theo máy vẫn đổi được hay không thì làm đúng như nhóm Giao diện của P-E03.

## Miền hỗ trợ

- Trong miền: MHT-04, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Doc 20.000 tiếng.
- **Ngoài miền:** phông tự cài; giãn dòng, bề rộng cột chữ; giấy kẻ.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu trên kho thật; mở lại app còn đúng.
- [ ] Đổi cỡ khi đang gõ ở Chương: con trỏ, chữ chưa lưu và hoàn tác còn nguyên; không có lượt lưu mới.
- [ ] Hai khung cùng mở đổi cùng lúc. Bấm đổi nhanh ba lần: giá trị cuối thắng.
- [ ] Lệnh ghi lỗi: về giá trị cũ, có Thử lại.
- [ ] Ô độ dài: 99, 100, 50.000, 50.001, để trống, chữ.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** đổi phông, cỡ trên Windows và đọc thử một Chương dài.

## Không làm

Bộ danh sách của Thư viện và của Truyện; tô vai trò khi viết.

## Bàn giao

Điền trước khi mở PR.
