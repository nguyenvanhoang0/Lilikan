# P-E49 · Mở Wiki, Ý tưởng, Timeline ở khung Phụ; cột công cụ nhớ thứ tự, bề rộng, bảng đang mở

- **Tạo lúc** 2026-12-28 22:40 (UTC+07:00)
- **Ảnh hưởng đến** Soạn thảo.
- **Bản sửa của** Không có. Gộp P-F52 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Viết trọn phần còn lại của đợt 3, 4, 5 một lượt theo lệnh chủ dự án 28/12 22:15. **Bản đầu**, viết khi phiếu trước chưa gộp: TL kiểm lại số dòng, điểm nối và tên hàm trước khi chuyển `san_sang`. Ô hai khung cùng một hồ sơ nhận từ P-E31, mô phỏng [#1079](https://github.com/nguyenvanhoang0/Lilikan/pull/1079). [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-29/1230.md), mục 8, 9 (TL 29/12). TL sửa 31/12 theo [đối chiếu giao diện 0:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-31/0011-kiem-tra.md). TL sửa 1/1 theo [báo cáo định kỳ 3:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/0330.md).

- **Làn** B · **Bước** Đợt 5 (10) · **Cỡ** L · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E53](P-E53-viet-bai-o-muc-ho-so.md) ([P-B95](P-B95-soan-thao-nhieu-tab-voi-doc-that.md) đã gộp #834) ([P-E19](P-E19-timeline-va-arc-that.md) đã gộp #1041) ([P-B47](P-B47-noi-danh-sach-va-trang-ho-so-wiki.md) đã gộp #937) ([P-B96](P-B96-bang-lenh-va-mo-nhanh-that.md) đã gộp #1139) ([P-F14](P-F14-cot-cong-cu-va-cot-timeline.md) đã gộp #1425) ([P-E68](P-E68-soan-thao-nho-bo-cuc.md) đã gộp #1587); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 4.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E49`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/van-ban/A24-Lenh-cua-so-phien-ban.md` | dòng 66–112 | 66–112 | 381 |
| 2 | `app/src/lib/features/studio-tabs/FrameArea.svelte` | dòng 1–113 | 1–113 | 429 |
| 3 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 1–78 | 1–78 | 390 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 366–384 | 366–384 | 498 |
| 5 | `app/src/lib/features/tool-rail/ToolRail.svelte` | dòng 1–157 | 1–157 | 685 |
| 6 | `docs/phieu/P-E68-soan-thao-nho-bo-cuc.md` | dòng 30–91 | 30–91 | 1.058 |
| 7 | `docs/phieu/P-F14-cot-cong-cu-va-cot-timeline.md` | dòng 24–75 | 24–75 | 917 |

## Mục tiêu

Đang viết Chương 12, tác giả mở hồ sơ Ông Sáu ở khung Phụ bằng Bảng lệnh, đọc, rồi mở Timeline thay vào. Con trỏ vùng viết không đổi. Đóng app mở lại, hai khung như cũ (nhờ P-E68).

## Phạm vi sửa

`app/src/lib/features/studio-tabs/`, `features/tool-rail/`, `features/command-palette/` (ba lệnh), chỗ đăng ký của ba màn, `app/tests/`. Không sửa lõi. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- `FeatureView` thêm khả năng mở ở khung; màn nào không khai thì không mở được. Khung trong `tabs.ts` nay bắt buộc có `docId`: mở rộng loại khung chứa màn đã có từ P-F15, P-E68, theo dạng lưu của [P-E68](P-E68-soan-thao-nho-bo-cuc.md).
- **Đi lại trong khung:** mỗi khung nhận hàm đi lại riêng qua `FeatureViewProps`; bấm liên kết trong khung đổi màn **trong khung đó**, không đổi địa chỉ của cả trang.
- Mỗi khung có tiêu đề, đóng, Quay lại riêng. Phím tắt, Hoàn tác, tìm đi theo khung đang có tiêu điểm.
- Vùng viết hẹp thì hỏi như đã chốt 25/12; khung xếp chồng cao ít nhất 240 px.
- Lỗi trong một khung không làm hỏng khung viết.
- Màn đã mở ở khung mà công cụ bị tắt: khung hiện câu công cụ tắt, bản văn nguyên.
- Phần mở trang hồ sơ **chỉ đọc** ở khung phụ đã tách sang [P-F15](P-F15-goi-ho-so-khi-dang-viet.md), không chờ phiếu này. Ở đây thêm Timeline, trang soạn hồ sơ và các màn khác.
- Cột Timeline có nút «Mở Timeline toàn không gian» ở cuối bảng, dùng chung cách mở của phiếu này ([HD-67](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/2210-cot-cong-cu.md)).
- Thêm màn **Kiểm tra**: «Mở thành khung phụ» và «Đưa về cột» (A1.2 #115, chủ dự án 24/12); lần mở nhanh không thay mất khung này. Bố cục hai cột từ 460 px đã dựng sẵn ở P-B98 (HD-281).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.440 × 900 và 1.100 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; tám khung.
- **Ngoài miền:** khung ở cửa sổ khác; kéo thả giữa các khung.

## Phần 2 · Cột công cụ nhớ thứ tự, bề rộng, bảng đang mở qua lần mở app (từ P-F52 cũ)

### Mục tiêu

Kéo cột công cụ rộng 340 px, đưa Ghi chú lên đầu, để bảng Timeline mở ở tab Chương 12. Đóng app, mở lại: đúng như vậy.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | Bảng đang mở của từng tab | mỗi tab nhớ riêng; thứ tự, ẩn hiện, bề rộng chung cho **kho này trên máy**, vì tệp bố cục là của từng kho |
| 3 | Công cụ đã tắt ở Truyện; công cụ lạ ở tệp cũ hơn hoặc mới hơn | bỏ qua đúng mục đó, bật lại thì về chỗ cũ |
| 4 | Công cụ mới có sau khi đã xếp thứ tự | đứng cuối, hiện sẵn |
| 5 | Cửa sổ hẹp hơn lần trước | bề rộng hiện theo luật sẵn có, không ghi đè số đã chọn |
| 6 | `ed.restore_tabs` tắt | vẫn nhớ thứ tự, bề rộng; không mở lại bảng |
| 7 | Mọi khung đều không mở lại được (Chương đã xóa) | cột công cụ vẫn như đã xếp |

### Phạm vi sửa

`app/src/lib/features/tool-rail/`, `app/src/lib/features/studio-tabs/`, `app/src/app/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không Rust.

### Hợp đồng

- Ghi vào tệp bố cục của P-E68, không tạo tệp hay lệnh thứ hai. Tệp chưa chừa chỗ: thêm một phần riêng cho cột công cụ, đọc được cả khi phần khung bị bỏ qua (ca 6, 7).

### Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** nhớ theo từng Truyện.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Phần 2
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Hai khung cùng mở một hồ sơ: một khung sửa, khung kia chỉ đọc phần viết ([P-E53](P-E53-viet-bai-o-muc-ho-so.md)).
- [ ] Đi hết Mục tiêu bằng bàn phím; focus về đúng chỗ đang viết.
- [ ] Sửa hồ sơ ở khung Phụ khi khung chính đang gõ: hai nơi lưu độc lập (trường của hồ sơ; bài viết của hồ sơ thì theo một quyền sửa chung cho cả cửa sổ).
- [ ] Bố cục có màn đã gỡ khỏi app: mở được, bỏ khung đó.
- [ ] Phần 2: Mọi ca của Bảng ca.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên Windows với kho thật.

## Không làm

Khung thứ ba trở lên cho Mệnh đề, Quan hệ.

## Bàn giao

Điền trước khi mở PR.
