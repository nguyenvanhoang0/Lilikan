# P-E25 · Cột Phiên bản, so sánh và khôi phục trên kho thật

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo; [P-E35](P-E35-chuan-bi-chuong-va-goi-ngu-canh.md).
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/0330.md), mục 3, 12. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. TL soát và mở 29/12 08:45: phiếu trước đã gộp, số dòng tính lại; chưa mô phỏng. TL sửa theo mô phỏng [#1117](https://github.com/nguyenvanhoang0/Lilikan/pull/1117).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX, Cơ chế (N3) · **Mô phỏng** #1117 cần vòng 2 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-B48](P-B48-noi-timeline-canh.md) (gắn ray công cụ vào Soạn thảo thật) ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-B82](P-B82-cot-phien-ban-va-so-sanh.md), [P-B56](P-B56-lenh-tauri-phien-ban.md), [P-A76](P-A76-so-sanh-hai-moc-bo-qua-id-doan.md) đã gộp); **Mở khóa** —

## Mục lục đọc

**13 mục · khoảng 3.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E25`; không mở cả tệp. Đọc đủ 13/13 mục trước khi sửa, ghi "Đã đọc 13/13" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/versions/VersionsPanel.svelte` | dòng 1–60 | 1–60 | 263 |
| 2 | `app/src/lib/features/versions/compare.ts` | dòng 178–285 | 178–285 | 552 |
| 3 | `src-tauri/src/version.rs` | dòng 1–101 | 1–101 | 319 |
| 4 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 61–65 | 61–65 | 89 |
| 5 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 28–65 | 28–65 | 286 |
| 6 | `docs/thiet-ke/van-ban/A13-Phien-ban-va-luong-mo.md` | dòng 13–24 | 13–24 | 101 |
| 7 | `crates/lilikan-core/src/foundation/n4_versions/create.rs` | dòng 46–140 | 46–140 | 303 |
| 8 | `crates/lilikan-core/src/foundation/n4_versions/main_version.rs` | dòng 46–107 | 46–107 | 224 |
| 9 | `crates/lilikan-core/src/foundation/n3_editor/mod.rs` | dòng 471–552 | 471–552 | 244 |
| 10 | `app/src/app/DocPane.svelte` | dòng 255–315 | 255–315 | 259 |
| 11 | `app/src/lib/workspace/edit-handover.ts` | dòng 1–130 | 1–130 | 665 |
| 12 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 385–400 | 385–400 | 127 |
| 13 | `app/src/lib/features/studio-tabs/tabs.ts` | dòng 539–560 | 539–560 | 111 |

## Mục tiêu

Ở Chương 12, tác giả lưu bản đang viết thành v2, viết lại ba đoạn, so v2 với v1 thấy đúng ba đoạn khác, đặt v2 làm bản chính rồi khôi phục một mốc cũ. Gõ ngay sau mỗi bước thì chữ vào đúng bản vừa chọn. Đóng app mở lại vẫn đúng.

## Phạm vi sửa

`app/src/lib/features/versions/`, chỗ gắn cột ở `features/tool-rail/`, `app/src/lib/bridge/`, `app/tests/versions.spec.js`; `app/src/app/StudioPage.svelte`, `DocPane.svelte`, `features/studio-tabs/`, `lib/workspace/` cho khung chỉ đọc và lượt mở lại; một lệnh **đọc** nội dung một mốc ở `src-tauri/src/version.rs` gọi `revision_content` có sẵn, `main.rs`, `src-tauri/src/tests/version.rs`, `lenh_nen_v0.toml`, tệp sinh (phiếu cho phép). Không sửa luật ở lõi.

## Hợp đồng

- Chuyển màn mẫu sang `register.ts` theo [P-B62](P-B62-quy-uoc-dang-ky-man-theo-mo-dun.md), giữ props đã có và bộ thử trên dữ liệu mẫu. Bản mẫu đổi `id` thành `versions-sample`, `version-compare-sample`, vì trùng `id` thì bộ thử sổ đăng ký báo lỗi. Mỗi lượt ghi một `op_id`, Thử lại dùng lại `op_id` đó; rời màn khi đang ghi thì báo đúng một lần. Có đủ: đang tải, lần đầu, lỗi đọc có Thử lại, kho chỉ đọc, công cụ tắt.
- Lệnh: `ver_list`, `ver_create`, `ver_set_main`, `ver_restore`, `ver_compare`. Lõi đã bỏ qua việc cấp ID và trả vị trí đoạn không đổi ([P-A76](P-A76-so-sanh-hai-moc-bo-qua-id-doan.md)): màn thật chỉ dùng `ver_compare` và `buildPlaces`; `compareContents` chuyển sang tệp riêng của bản mẫu.
- So sánh là một khung chỉ đọc hai cột (`VersionCompare`), khung hẹp thì mở ở tab mới; khung Chính vẫn gõ được. Khung theo [P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md). Mở phiên bản hay mốc khác là một loại khung **chỉ đọc**, khóa bằng Doc cộng mốc, không giữ quyền sửa và không tính vào Bất biến 5 của P-B95 («một Doc một khung»). Nội dung đọc bằng `ver_revision_get`.
- **Tạo, đặt bản chính, khôi phục và Hoàn tác đều theo một thứ tự:** lưu chữ đang chờ, ghi, mở lại Doc, rồi mới cho gõ. Không mở lại thì chữ gõ tiếp vào bản cũ mà không báo lỗi: lõi ghi vào phiên bản của `expected_rev`. Riêng sau khi tạo, nội dung giống hệt thì giữ trình soạn và chỉ dựng phiên mới theo revision mới. `EditHandover.request()` bỏ qua khi khung và Doc không đổi, nên cần một lối mở lại riêng. Khôi phục còn thu quyền sửa ([P-B56](P-B56-lenh-tauri-phien-ban.md) Bất biến 3); bản đang ở khung khác giữ quyền thì báo, không ép.
- **Chọn mốc:** cột hiện phiên bản lớn (09, Phiên bản và lịch sử); mỗi phiên bản có dòng «Các mốc» đóng sẵn, mở ra là mốc cuối phiên, mới trước, không kê lần tự lưu. Chọn mốc thì mở khung chỉ đọc; nút «Khôi phục…» nằm ở khung đó, để luôn xem trước (PB-03).
- **Hộp Đặt làm bản chính** ở màn thật bỏ hàng «Dò lại»: lõi chưa có lệnh đếm, số ở bản mẫu là số giả. Neo cảnh giữ theo [P-B56](P-B56-lenh-tauri-phien-ban.md).
- Hoàn tác: đặt bản chính thì gọi lại với bản chính cũ; khôi phục thì khôi phục về revision trước đó; tạo phiên bản không có Hoàn tác.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; Doc 20.000 tiếng, 200 mốc.
- **Ngoài miền:** nhánh; bản đồ phiên bản; trộn hai bản.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Tạo v2 rồi gõ ngay: chữ ở v2, v1 không đổi. Đặt v1 làm bản chính khi đang viết v2 rồi gõ ngay: chữ ở v1. Gõ rồi bấm Tạo ngay: v2 đủ chữ vừa gõ.
- [ ] Mở v1 ở khung chỉ đọc khi khung Chính đang là chính Doc đó: mở được, không nhảy tiêu điểm về khung Chính; sửa ở khung Chính thì khung kia không đổi.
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
