# P-E25 · Cột Phiên bản, so sánh và khôi phục trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-E35](P-E35-chuan-bi-chuong-va-goi-ngu-canh.md).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 3, 12. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL soát và mở 29/12 08:45: phiếu trước đã gộp, số dòng tính lại; chưa mô phỏng.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B82](P-B82-cot-phien-ban-va-so-sanh.md), [P-B56](P-B56-lenh-tauri-phien-ban.md), [P-A76](P-A76-so-sanh-hai-moc-bo-qua-id-doan.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 2.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E25`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/versions/VersionsPanel.svelte` | dòng 1–60 | 1–60 | 263 |
| 2 | `app/src/lib/features/versions/compare.ts` | dòng 1–60 | 1–60 | 334 |
| 3 | `src-tauri/src/version.rs` | dòng 1–101 | 1–101 | 319 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 61–65 | 61–65 | 89 |
| 5 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 28–65 | 28–65 | 286 |
| 6 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | dòng 1–60 | 1–60 | 709 |

## Mục tiêu

Ở Chương 12, tác giả lưu bản đang viết thành v2, so v2 với v1 thấy đúng ba đoạn khác, đặt v2 làm bản chính rồi khôi phục một mốc cũ. Đóng app mở lại vẫn đúng.

## Phạm vi sửa

`app/src/lib/features/versions/`, chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/versions.spec.js`; một lệnh **đọc** nội dung một mốc ở `src-tauri/src/version.rs` gọi `revision_content` có sẵn, `lenh_nen_v0.toml`, tệp sinh (phiếu cho phép). Không sửa luật ở lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props và bộ thử trên dữ liệu mẫu. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh: `ver_list`, `ver_create`, `ver_set_main`, `ver_restore`, `ver_compare`. Lõi đã bỏ qua việc cấp ID và trả vị trí đoạn không đổi ([P-A76](P-A76-so-sanh-hai-moc-bo-qua-id-doan.md)): bỏ phần tự lọc, tự ghép của màn mẫu.
- So sánh mở ở khung Phụ thật của [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md). Mở phiên bản hay mốc khác là một loại khung **chỉ đọc**, khóa bằng Doc cộng mốc, không giữ quyền sửa và không tính vào Bất biến 5 của P-B95 («một Doc một khung»). Nội dung đọc bằng `ver_revision_get`.
- Khôi phục mốc: lưu chữ đang chờ trước; khôi phục xong thì mở lại Doc rồi mới cho gõ, vì quyền sửa bị thu ([P-B56](P-B56-lenh-tauri-phien-ban.md) Bất biến 3); bản đang ở khung khác giữ quyền thì báo, không ép. Neo cảnh giữ theo [P-B56](P-B56-lenh-tauri-phien-ban.md).
- Hoàn tác đặt bản chính và khôi phục theo khả năng lõi có; không có thì không hiện nút.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Doc 20.000 tiếng, 200 mốc.
- **Ngoài miền:** nhánh; bản đồ phiên bản; trộn hai bản.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu qua lệnh thật. So hai mốc giống nhau; chỉ có một phiên bản.
- [ ] Đang gõ mà bấm Khôi phục: không mất chữ chưa lưu.
- [ ] Khôi phục, gõ ngay: lưu được.
- [ ] Mốc đã bị dọn (dựng bằng cách sửa kho trong bộ thử, vì chưa có lệnh xóa): `notfound.object` thì đọc lại danh sách.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Đổi thuật toán so sánh; nhánh.

## Bàn giao

Điền trước khi mở PR.
