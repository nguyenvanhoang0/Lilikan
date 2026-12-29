# P-F04 · Bôi chữ có Đậm, Nghiêng, Ngoặc; chuột phải trong bài có menu của app

- **Tạo lúc** 2026-12-29 21:00 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu giao diện 20:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2010-soan-thao.md), HD-40. P-B71, P-B75 để «phiếu của chúng», chưa phiếu nào nhận.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B71](P-B71-canh-o-noi-viet-va-timeline-doc-lap.md), [P-B75](P-B75-thanh-dinh-dang-va-chen-ky-hieu.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F04`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/scene-forms/SceneLayer.svelte` | dòng 60–376 | 60–376 | 1.082 |
| 2 | `app/src/lib/editor/FormatBar.svelte` | dòng 1–165 | 1–165 | 824 |
| 3 | `app/src/lib/ui/overlay/ContextMenu.svelte` | dòng 1–80 | 1–80 | 340 |
| 4 | `docs/thiet-ke/van-ban/T2-Quy-tac-bo-cong-cu.md` | dòng 50–56 | 50–56 | 117 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 3975–3985 | 3975–3985 | 206 |

## Mục tiêu

Bôi «gió chướng»: thanh nổi có Đậm, Nghiêng, Ngoặc, rồi «Tạo cảnh từ vùng chọn…». Bấm Nghiêng, vùng bôi còn nguyên. Chuột phải lên chữ: Cắt, Chép, Dán và đúng các lệnh ấy, không phải menu của trình duyệt.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và bằng phím menu, Shift+F10 | như Mục tiêu |
| 2 | Ngoặc: tròn, vuông, kép, góc, gạch dài | bọc vùng chọn; Hoàn tác một bước |
| 3 | Vùng chọn sát mép trên | thanh lật xuống dưới, không che dòng con trỏ |
| 4 | Esc | đóng thanh hay menu, vùng chọn còn |
| 5 | Khung chỉ đọc | chỉ có Chép; không lệnh ghi |
| 6 | Dán bị hệ thống từ chối | báo, nhắc Ctrl+V |
| 7 | Chuột phải ngoài vùng chọn | con trỏ tới chỗ bấm, như ô nhập thường |
| 8 | Đang ghép Telex | không mở thanh nổi giữa lúc ghép |
| 9 | Truyện tắt Timeline | thanh vẫn có định dạng, chỉ thiếu lệnh Cảnh |

## Phạm vi sửa

`app/src/lib/editor/`, `app/src/lib/features/scene-forms/SceneLayer.svelte`, `app/src/app/DocPane.svelte`, `app/src/lib/ui/overlay/ContextMenu.svelte` nếu thiếu, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- Thanh nổi thành chỗ chung của trình soạn; lệnh Cảnh cắm vào đó, để Wiki và Ghi chú cắm sau. Tối đa 7 nút.
- Dùng lại lệnh và điều kiện của thanh định dạng, không viết bản thứ hai.
- Cắt, Chép, Dán đi đúng đường dán của P-B25 (lọc mã nhúng, giữ định dạng).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** Liên kết, gạch chân ([P-F07](P-F07-gach-chan-gach-ngang-lien-ket.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; bộ thử của P-B71, P-B75 đạt.
- [ ] **Người kiểm:** chuột phải và Dán trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Lệnh sửa chính tả.

## Bàn giao

Điền trước khi mở PR.
