# P-F43 · Tìm kiếm: chọn được Truyện để tìm, đọc được đoạn trước và sau, có lối sang Ý tưởng và Wiki

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 5:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0515-tim-kiem.md), MD-96 đến MD-98; phần màn của MD-94.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX, Hợp đồng · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md), [P-G16](P-G16-tim-ra-ten-chuong-va-hai-cach-dat-dau.md); **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F43`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/bridge/tauri-search.ts` | dòng 60–170 | 60–170 | 351 |
| 2 | `app/src/app/App.svelte` | dòng 862–889 | 862–889 | 139 |
| 3 | `app/src/lib/features/search/SearchPreview.svelte` | dòng 240–300 | 240–300 | 129 |
| 4 | `app/src/lib/features/search/results.ts` | dòng 100–215 | 100–215 | 424 |
| 5 | `docs/thiet-ke/bang/B5-Tim-toan-kho.dc.html` | dòng 780–792 | 780–792 | 278 |

## Mục tiêu

Mở app, bấm Tìm kiếm từ Thư viện, gõ «ông Sáu»: ô «Trong» có đủ các Truyện, chọn sẵn Truyện viết gần nhất, nên ra 34 đoạn. Xem nhanh cho đọc cả câu trước và câu sau chỗ khớp. Nay app tự lấy Truyện đầu kệ, gọi là «Truyện đang mở», ra 0; còn Xem nhanh xếp ba đoạn cách nhau 60 đoạn thành một trang văn.

## Bảng ca

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Chỉ chọn được một Truyện | «Trong» liệt kê mọi Truyện, Truyện viết gần nhất trước; mỗi lần tìm vẫn một Truyện |
| 2 | Chưa mở Truyện nào thì lấy Truyện đầu kệ | Truyện viết gần nhất; chưa viết gì thì Truyện đầu kệ |
| 3 | Luôn ghi «Truyện đang mở» | chỉ ghi khi đúng vậy |
| 4 | Đang viết nháp độc lập: chỉ có Thư viện | có cả các Truyện |
| 5 | Các đoạn khớp không kề nhau hiện liền nhau | có dấu «⋯ Đoạn 33» ở giữa |
| 6 | Chương một chỗ khớp: chỉ một câu | có tới hai đoạn thật ở mỗi bên, chữ nhạt hơn, đúng mốc của kết quả |
| 7 | Đoạn đầu, đoạn cuối Chương; đoạn kề trống | hiện phần có; bỏ qua đoạn trống |
| 8 | Dòng khớp tên Chương ([P-G16](P-G16-tim-ra-ten-chuong-va-hai-cach-dat-dau.md)) | đứng đầu danh sách, ghi «Khớp tên Chương», không tính vào số đoạn; ở trang nào cũng thấy |
| 9 | Không có kết quả | thêm «Mới tìm trong bản thảo.» và «Tìm trong Ý tưởng», «Tìm trong Wiki», mang theo câu đang gõ; công cụ tắt thì ẩn lối đó |

## Phạm vi sửa

`app/src/lib/features/search/`, `app/src/lib/bridge/`, `app/src/app/App.svelte` (nơi tìm), màn Ý tưởng, Wiki (nhận câu tìm qua địa chỉ), `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Hàng 6 được thêm một lệnh đọc đoạn kề ở `src-tauri/src/` và `lenh_nen_v0.toml` (phiếu cho phép) nếu lệnh đang có không đọc được đúng mốc; tệp sinh.

## Hợp đồng

- Không phải «Toàn kho»: chủ dự án chốt để sau (P-B27).
- Đoạn kề đọc khi chọn kết quả, không đọc cho cả danh sách.
- [P-K19](P-K19-tim-ho-so-theo-noi-dung.md) xong thì hàng 9 bỏ câu và lối của Wiki.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 60 Truyện.
- **Ngoài miền:** tìm nhiều Truyện một lượt; tìm từ rời (chờ chủ dự án).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Chín hàng đạt, đỏ trước khi sửa; hàng 1, 2 với hai Truyện trên bộ lệnh thật giả lập.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách khớp.

## Bàn giao

Điền trước khi mở PR.
