# P-C34 · Bổ sung ca thử còn thiếu ở adapter và app

- **Tạo lúc** 2026-12-29 09:50 (UTC+07:00)
- **Ảnh hưởng đến** bộ thử của adapter và app; không đổi hành vi app.
- **Bản sửa của** Không có. Tách 29/12 (TL) từ [P-C33](P-C33-ca-thu-con-thieu-sau-khi-gop.md) theo mô phỏng [#1121](https://github.com/nguyenvanhoang0/Lilikan/pull/1121), báo cáo đó đã xét các dòng dưới đây. [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1530.md), mục 10: hàng 2 đã có trên `main`, bỏ.

- **Làn** C · **Bước** Đợt 3 (dọn bộ thử) · **Cỡ** S · **Hạng** Thường · **Dấu** — · **Mô phỏng** #1121 đã duyệt 29/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937) ([P-E06](P-E06-noi-dung-va-the-y-tuong.md) đã gộp #1042); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C34`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `src-tauri/src/tests/idea.rs` | dòng 1–83 | 1–83 | 180 |
| 2 | `src-tauri/src/tests/wiki.rs` | dòng 1–80 | 1–80 | 219 |
| 3 | `app/tests/overlay.spec.js` | dòng 1–60 | 1–60 | 235 |

## Mục tiêu

Mỗi dòng dưới đây là một chỗ mà mã đang đúng nhưng không bộ thử nào giữ. Xong phiếu thì sửa sai ở chỗ nào, CI đỏ ở chỗ đó.

## Bảng ca

| # | Tệp | Ca cần thêm |
|---|---|---|
| 1 | `src-tauri/src/tests/idea.rs` | P-B41: `idea_list` với `tag_id` và con trỏ, `limit` 1 |
| 3 | `app/tests/editor.spec.js` | P-B74: Thay tất cả, gõ thêm, hoàn tác hai lần |
| 4 | `app/tests/overlay.spec.js` | P-B94: đóng `ImageViewer` khi ảnh lớn chưa tải xong |
| 5 | tệp thử giao diện của P-C26 | P-C26: `readOnly()` đổi theo kho đang mở |

## Phạm vi sửa

`src-tauri/src/tests/`, `app/tests/` và tệp `*.test.js` cạnh mã của ca 5. Không sửa mã chạy thật.

## Hợp đồng

- Với mỗi ca, sửa sai tạm đúng chỗ nó canh rồi chạy cho thấy đỏ; ghi một dòng ở thân PR, không commit bản sửa sai.
- Ca nào `main` đã có thì ghi «đã có ở …», không thêm bản thứ hai.
- Thấy mã sai thật: dừng dòng đó, ghi cách tái hiện vào Câu hỏi cho TL.

## Miền hỗ trợ

- Trong miền: bốn ca ở bảng.
- **Ngoài miền:** lõi ([P-C33](P-C33-ca-thu-con-thieu-sau-khi-gop.md)).

## Tiến độ

- [ ] Adapter
- [ ] App
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mỗi ca có bộ thử hoặc lý do; có bằng chứng đỏ khi mã sai.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hành vi; sửa kỳ vọng sẵn có.

## Bàn giao

Điền trước khi mở PR.
