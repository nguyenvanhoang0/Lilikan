# P-E80 · Mở màn nào cũng hiện một nhịp, không giật từng phần

- **Tạo lúc** 2026-12-29 18:45 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện và các tab, trang Truyện, trang Quyển, Soạn thảo.
- **Bản sửa của** Không có. Chủ dự án báo 29/12 18:28: «app bị nháy ở nhiều nơi». TL đo từng khung hình trên `main` ngày 29/12, Chromium 1.440 × 900, dữ liệu mẫu, mỗi lệnh trễ 25 ms; chưa đo trên Windows.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md) ([P-E15](P-E15-sua-hinh-trang-truyen-va-ke.md) đã gộp #1167); **Mở khóa** —

## Mục lục đọc

**7 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E80`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/story-reader.svelte.ts` | dòng 40–120 | 40–120 | 322 |
| 2 | `app/src/lib/features/library/DraftSection.svelte` | dòng 1–95 | 1–95 | 340 |
| 3 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 30–80 | 30–80 | 230 |
| 4 | `app/src/lib/features/scene-forms/Timelines.svelte` | dòng 1–60 | 1–60 | 244 |
| 5 | `app/src/lib/features/wiki-browse/WikiBrowseView.svelte` | dòng 1–66 | 1–66 | 292 |
| 6 | `app/src/app/App.svelte` | dòng 328–358 | 328–358 | 146 |
| 7 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 162–174 | 162–174 | 252 |

## Mục tiêu

Từ Soạn thảo bấm về Thư viện: trang hiện ra một lần, đủ kệ, thẻ Viết tiếp và danh sách. Bấm qua lại Wiki, Timeline, Ý tưởng: tab đã xem hiện lại ngay như lúc rời. Nay về Thư viện trang đổi chiều cao bốn lần, vào Soạn thảo sáu lần.

## Số đo hôm nay

| Thao tác | Số lần đổi hình | Vì sao |
|---|---|---|
| Soạn thảo → Thư viện | 4 (cao 864 → 1.823 → 1.845 → 1.959 px) | kệ, bản thảo, thẻ Viết tiếp, tab về riêng từng lượt |
| Truyện → Soạn thảo | 6 trong 100 ms | tên hiện «Đang viết» rồi mới thành tên Chương; thanh công cụ, thanh trạng thái hiện dần |
| Vào trang Truyện | 3 | cả trang trống, rồi hiện, rồi khối Bản thảo hiện sau |
| Tab Timeline, mọi lần; Ý tưởng; Lưu trữ | 2 đến 3 | đổi tab là dựng lại màn và đọc từ đầu; chỉ Wiki có bộ nhớ trong phiên |

## Bất biến

1. **Màn đã xem trong phiên thì hiện ngay** dữ liệu lần trước, rồi đọc lại ngầm; giữ chỗ cuộn, bộ lọc, mục đang chọn.
2. **Lần đầu thì hiện một lượt:** các phần nhìn thấy ngay trong khung đầu chờ nhau. Phần nào quá 200 ms thì phần còn lại hiện trước và phần đó giữ chỗ đúng chiều cao dự kiến.
3. **Không ghi trên dữ liệu cũ.** Trong lúc đọc ngầm, lượt ghi vẫn đi với mốc đang hiện; lõi trả `conflict.stale` thì xử lý như nay.
4. Đọc ngầm ra dữ liệu khác thì thay tại chỗ: focus, ô đang gõ, menu đang mở không mất.
5. Đổi kho thì bỏ hết bộ nhớ. Kết quả của lượt cũ không đè lượt mới.
6. Không giữ chữ của tác giả hay ảnh trong bộ nhớ này.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Mỗi hàng ở Số đo, lệnh trễ 25 ms | tối đa **một** lần đổi hình sau khi màn cũ rời, không tính nhịp thay màn |
| 2 | Timeline → Wiki → Timeline | lần hai không trống khung nào, chỗ cuộn như lúc rời |
| 3 | Tạo hồ sơ ở nơi khác rồi về tab Wiki | hiện danh sách cũ, có hồ sơ mới khi đọc xong, không nhảy cuộn |
| 4 | Một lượt đọc chậm 3 giây | phần kia dùng được ngay; phần chậm có «Đang tải…» tại chỗ |
| 5 | Một lượt đọc lỗi | báo lỗi riêng phần đó, có Thử lại, không mất phần đang hiện |
| 6 | Đang gõ tên Quyển thì đọc ngầm về | chữ và focus còn nguyên |
| 7 | Đổi sang kho khác | không thoáng thấy dữ liệu kho cũ |
| 8 | Mở Chương từ trang Truyện | tên Chương đúng ngay từ khung hình đầu có đầu trang |

## Phạm vi sửa

`app/src/lib/features/library/`, `scene-forms/`, `ideas/`, `archive/`, `wiki-browse/` (chỉ phần đọc và giữ dữ liệu), `app/src/lib/shell/LibraryGroups.svelte`, `app/src/app/App.svelte`, `StudioPage.svelte` (chỉ thứ tự hiện), một tệp dùng chung cho bộ nhớ phiên ở `app/src/lib/shell/`; `app/tests/`. Không Rust, không lệnh mới.

## Hợp đồng

- Một cách giữ dữ liệu chung, rút từ `session(commands)` của Wiki; khóa theo kho và tham số màn. Không chép riêng ở từng mô-đun.
- Trang Truyện bắt đầu đọc Truyện, bản thảo và công cụ **cùng lúc**, không đợi nhau rồi mới đọc.
- Kế hoạch nộp bảng: màn nào giữ gì, đọc lại khi nào, bao nhiêu lượt lệnh trước và sau. Số lượt lệnh không được tăng.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** giữ qua lần mở app; hai cửa sổ; hiệu ứng chuyển cảnh.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 8 đỏ trước khi sửa; đếm bằng bộ ghi khung hình của [P-E79](P-E79-het-nhay-anh-bia-va-dang-tai.md).
- [ ] Bảng «trước và sau» theo bốn hàng ở Số đo.
- [ ] **Người kiểm:** trên Windows với kho thật, đi hết bốn hàng ở Số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình màn nào; tải trước màn chưa mở.

## Bàn giao

Điền trước khi mở PR.
