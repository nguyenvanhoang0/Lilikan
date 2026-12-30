# P-E49 · Mở Wiki, Ý tưởng, Timeline ở khung Phụ cạnh bản văn

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Ô hai khung cùng một hồ sơ nhận từ P-E31, mô phỏng [#1079](https://github.com/nguyenvanhoang0/Lilikan/pull/1079). [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 8, 9 (TL 29/12).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E68](P-E68-soan-thao-nho-bo-cuc.md), [P-E53](P-E53-viet-bai-o-muc-ho-so.md) ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-E19](P-E19-timeline-va-arc-that.md) đã gộp #1041) ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937) ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1139); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E49`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 66–112 | 66–112 | 381 |
| 2 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 1–111 | 1–111 | 414 |
| 3 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 1–69 | 1–69 | 317 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 366–384 | 366–384 | 498 |

## Mục tiêu

Đang viết Chương 12, tác giả mở hồ sơ Ông Sáu ở khung Phụ bằng Bảng lệnh, đọc, rồi mở Timeline thay vào. Con trỏ vùng viết không đổi. Đóng app mở lại, hai khung như cũ (nhờ P-E68).

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `features/tool-rail/`, `features/command-palette/` (ba lệnh), chỗ đăng ký của ba màn, `app/tests/`. Không sửa lõi.

## Hợp đồng

- `FeatureView` thêm khả năng mở ở khung; màn nào không khai thì không mở được. Khung trong `tabs.ts` nay bắt buộc có `docId`: thêm loại khung chứa màn, theo dạng lưu của [P-E68](P-E68-soan-thao-nho-bo-cuc.md).
- **Đi lại trong khung:** mỗi khung nhận hàm đi lại riêng qua `FeatureViewProps`; bấm liên kết trong khung đổi màn **trong khung đó**, không đổi địa chỉ của cả trang.
- Mỗi khung có tiêu đề, đóng, Quay lại riêng. Phím tắt, Hoàn tác, tìm đi theo khung đang có tiêu điểm.
- Vùng viết hẹp thì hỏi như đã chốt 25/12; khung xếp chồng cao ít nhất 240 px.
- Lỗi trong một khung không làm hỏng khung viết.
- Màn đã mở ở khung mà công cụ bị tắt: khung hiện câu công cụ tắt, bản văn nguyên.
- Phần mở trang hồ sơ **chỉ đọc** ở khung phụ đã tách sang [P-F15](P-F15-goi-ho-so-khi-dang-viet.md), không chờ phiếu này. Ở đây thêm Timeline, trang soạn hồ sơ và các màn khác.
- Cột Timeline có nút «Mở Timeline toàn không gian» ở cuối bảng, dùng chung cách mở của phiếu này ([HD-67](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2210-cot-cong-cu.md)).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; tám khung.
- **Ngoài miền:** khung ở cửa sổ khác; kéo thả giữa các khung.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Hai khung cùng mở một hồ sơ: một khung sửa, khung kia chỉ đọc phần viết ([P-E53](P-E53-viet-bai-o-muc-ho-so.md)).
- [ ] Đi hết Mục tiêu bằng bàn phím; focus về đúng chỗ đang viết.
- [ ] Sửa hồ sơ ở khung Phụ khi khung chính đang gõ: hai nơi lưu độc lập (trường của hồ sơ; bài viết của hồ sơ thì theo một quyền sửa chung cho cả cửa sổ).
- [ ] Bố cục có màn đã gỡ khỏi app: mở được, bỏ khung đó.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Khung thứ ba trở lên cho Mệnh đề, Quan hệ.

## Bàn giao

Điền trước khi mở PR.
