# Lilikan · Số đo trên kho lớn mẫu

- **Tạo lúc** 2026-12-29 05:45 (UTC+07:00)
- **Ảnh hưởng đến** [P-C28](../phieu/P-C28-bo-do-kho-lon.md) (tệp kết quả của phiếu); [P-C30](../phieu/P-C30-nghiem-thu-ung-vien-beta.md) (đối chiếu `[hieu_nang]`); [12](../hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) §4 (mục tiêu tìm kiếm và mở nguội, không đổi).
- **Bản sửa của** Không có.

## Kết quả chính

Đo ở lõi Rust, bản `--release`, trên máy ảo Linux. Đây chưa phải laptop Windows 8 GB dùng làm máy chuẩn.

- **Tìm từ hay gặp vượt mục tiêu 200 ms rất xa** (đã sửa ở P-C35, xem [Tìm kiếm sau P-C35](#tìm-kiếm-sau-p-c35)). Ở 20 triệu từ, «và» mất khoảng 7,5 giây trong Truyện 3.000 Chương và khoảng 44 giây khi cả 20.000 Chương nằm trong một Truyện. Ở 2 triệu từ đã mất khoảng 0,5 giây.
- **Cụm hiếm và từ không có kết quả đạt mục tiêu**, p95 dưới 75 ms ở mọi cỡ.
- **Riêng phần mở kho ở lõi đã mất khoảng 3,5 giây ở 20 triệu từ**, trong khi mục tiêu cả lượt mở nguội là 2 giây. Mở Chương gần nhất chỉ thêm vài mili giây.
- **Sao lưu cả Thư viện mất khoảng 3 đến 4 phút** ở 20 triệu từ, và 19 giây ở 2 triệu từ. Chưa có mục tiêu cho phép này.
- Lưu Chương, danh sách Chương và bắt kịp chỉ mục đều dưới 0,4 giây.

Nhận định sau chỉ rút từ đọc mã, chưa đo riêng:

- `search_query` duyệt và đối chiếu mọi đoạn khớp để đếm trước khi trả kết quả, nên thời gian tăng theo số đoạn khớp. (P-C35 đã đo và bỏ cách này.)

Nguyên nhân mở kho chậm đã đo ở [P-C36](../phieu/P-C36-mo-kho-lon-nhanh.md): gần trọn thời gian là `PRAGMA quick_check` trên tệp chỉ mục, và khoảng 93% của phép đó là FTS5 tự kiểm chỉ mục từ, không phải đọc tệp. Hai hàng «Mở kho» trong bảng dưới đo **trước** khi sửa.

## Bảng số đo

Mỗi ô ghi p50 / p95 / lớn nhất, rồi số lượt. Dưới 100 lượt thì không gọi là p95, ghi «—».

| Phép, p50 / p95 / lớn nhất (số lượt) | Vừa | Lớn, mười Truyện | Lớn, một Truyện | Mục tiêu |
|---|---|---|---|---|
| Tìm «và», kho vừa mở | 466 ms / — / 476 ms (5) | 7,0 s / — / 8,3 s (5) | 42,0 s / — / 44,1 s (5) | — |
| Tìm «và», đã làm nóng | 488 ms / 517 ms / 609 ms (100) | 7,5 s / — / 9,5 s (39) | 43,7 s / — / 48,8 s (7) | p95 ≤ 200 ms |
| Tìm «va» không dấu, kho vừa mở | 520 ms / — / 528 ms (5) | 8,0 s / — / 9,1 s (5) | 48,1 s / — / 56,3 s (5) | — |
| Tìm «va» không dấu, đã làm nóng | 486 ms / 514 ms / 691 ms (100) | 7,1 s / — / 10,6 s (41) | 43,8 s / — / 52,2 s (7) | p95 ≤ 200 ms |
| Tìm cụm hiếm, kho vừa mở | 7,0 ms / — / 7,2 ms (5) | 16,8 ms / — / 17,3 ms (5) | 71,5 ms / — / 71,8 ms (5) | — |
| Tìm cụm hiếm, đã làm nóng | 6,7 ms / 7,0 ms / 7,2 ms (100) | 15,8 ms / 16,6 ms / 18,1 ms (100) | 72,3 ms / 74,2 ms / 77,9 ms (100) | p95 ≤ 200 ms |
| Tìm từ không có, kho vừa mở | 5,2 ms / — / 5,3 ms (5) | 8,6 ms / — / 9,9 ms (5) | 36,0 ms / — / 37,2 ms (5) | — |
| Tìm từ không có, đã làm nóng | 4,8 ms / 4,9 ms / 5,0 ms (100) | 7,6 ms / 7,8 ms / 8,0 ms (100) | 35,5 ms / 41,8 ms / 45,2 ms (100) | p95 ≤ 200 ms |
| Cộng mười Truyện: «và» (ước lượng) | 2,8 s / — / 2,9 s (5) | 41,8 s / — / 43,1 s (5) | — | — |
| Cộng mười Truyện: «va» (ước lượng) | 3,2 s / — / 3,3 s (5) | 38,1 s / — / 40,8 s (5) | — | — |
| Cộng mười Truyện: cụm hiếm (ước lượng) | 61,4 ms / — / 62,7 ms (5) | 112 ms / — / 116 ms (5) | — | — |
| Cộng mười Truyện: từ không có (ước lượng) | 52,5 ms / — / 53,9 ms (5) | 68,5 ms / — / 70,3 ms (5) | — | — |
| Mở kho | 353 ms / 359 ms / 371 ms (100) | 3,5 s / — / 4,4 s (87) | 3,4 s / — / 3,7 s (88) | — |
| Mở kho rồi mở Chương gần nhất | 356 ms / 363 ms / 374 ms (100) | 3,5 s / — / 4,4 s (87) | 3,4 s / — / 3,7 s (88) | ≤ 2.000 ms |
| Danh sách Chương của Truyện lớn nhất | 3,6 ms / 3,7 ms / 3,8 ms (100) | 20,6 ms / 21,6 ms / 22,3 ms (100) | 341 ms / 352 ms / 375 ms (100) | — |
| Lưu Chương 1.000 từ | 1,0 ms / 1,2 ms / 4,2 ms (100) | 1,0 ms / 1,2 ms / 6,0 ms (100) | 1,0 ms / 1,2 ms / 6,1 ms (100) | — |
| Lưu Chương dài nhất | 1,5 ms / 1,7 ms / 4,9 ms (100) | 7,5 ms / 12,1 ms / 12,8 ms (100) | 7,6 ms / 12,7 ms / 13,6 ms (100) | — |
| Dựng lại chỉ mục | 6,6 s / — / 6,6 s (3) | 68,9 s / — / 69,1 s (3) | 66,4 s / — / 66,7 s (3) | — |
| Bắt kịp sau 100 lượt lưu | 243 ms / — / 243 ms (1) | 268 ms / — / 268 ms (1) | 270 ms / — / 270 ms (1) | — |
| Sao lưu cả Thư viện | 18,6 s / — / 18,6 s (3) | 186,5 s / — / 234,2 s (2) | 177,2 s / — / 179,3 s (2) | — |

Số đoạn khớp trong Truyện được tìm:

| Truy vấn | Vừa | Lớn, mười Truyện | Lớn, một Truyện |
|---|---|---|---|
| «và» | 4.406 | 43.635 | 283.097 |
| «va» | 4.483 | 44.436 | 288.208 |
| «trăng khuyết bến cũ» | 2 | 13 | 84 |
| «quỳnh» | 0 | 0 | 0 |

- **Kho vừa mở:** đóng hẳn rồi mở lại kho trong cùng tiến trình trước mỗi lượt. Bộ đệm tệp của hệ điều hành **không** được xóa, nên đây không phải số mở nguội sau khi khởi động máy.
- **Đã làm nóng:** đo sau 20 lượt hoặc 1 phút làm nóng.
- **Trần:** mỗi nhóm dừng khi đã đo đủ 5 phút, nên nhóm chậm có ít lượt hơn.
- **Tìm** là trọn lệnh `search_query` với 100 kết quả, gồm cả phần đếm hết đoạn khớp.
- **Cộng mười Truyện** là ước lượng: lõi chưa có lệnh tìm mọi Truyện cùng lúc, nên không so với mục tiêu.
- **Chương dài nhất** là 10.000 từ ở cỡ vừa, 100.000 từ ở cỡ lớn.

## Mở kho sau P-C36

Đo ngày 30/12 ở lõi, bản `--release`, máy ảo Linux 4 nhân, Intel Xeon 2.10GHz, bộ đệm tệp đã nóng. Hai luật đo trên cùng máy và cùng kho; mỗi ô là trung vị / lớn nhất của 7 lượt. Máy này chậm hơn máy của bảng trên.

| Riêng lệnh mở kho | Vừa, chỉ mục 46 MB | Lớn, mười Truyện, chỉ mục 449 MB |
|---|---|---|
| Luật cũ: kiểm cả tệp chỉ mục lúc mở | 0,39 s / 0,44 s | 4,08 s / 4,38 s |
| Luật mới: chỉ kiểm cấu trúc từng bảng | 0,05 s / 0,05 s | **0,39 s / 0,47 s** |

- Phép kiểm đủ nay chạy ở nền ngay sau khi mở. Ở cỡ lớn nó mất khoảng 4 đến 6 giây; trong lúc đó tìm được ngay, kèm trạng thái đang cập nhật.
- Đóng kho giữa phép kiểm ở cỡ lớn: dừng sau nhiều nhất 15 ms ở năm thời điểm thử (0; 20; 200; 1.000; 2.500 ms), hạn là 500 ms.
- Chưa đo cỡ «một Truyện», chưa đo trên Windows và chưa đo khi bộ đệm tệp nguội.

## Tìm kiếm sau P-C35

Đo cho [P-C35](../phieu/P-C35-tim-tu-hay-gap-tren-kho-lon.md) ngày 30/12, trước và sau khi sửa trên cùng một máy ảo Linux 4 nhân, Intel Xeon 2.10GHz, 16.087 MB RAM. Kho là kho mẫu ở dưới, thêm vào Truyện lớn nhất một Quyển 10 Chương và 200 ý. Mỗi ô ghi p50 / p95 tính bằng ms; dưới 100 lượt trong nửa phút thì không gọi là p95, ghi «—». Mục tiêu p95 ≤ 200 ms, riêng một Truyện 20.000 Chương là dưới 1 giây.

| Tìm, đã làm nóng | Vừa, trước | Vừa, sau | Mười Truyện, trước | Mười Truyện, sau | Một Truyện, sau |
|---|---|---|---|---|---|
| «và» cả Truyện | 639 / — | 53 / 55 | 8.110 / — | 159 / 164 | 566 / — |
| «và» lọc Chương và Nháp | 589 / — | 54 / 57 | 8.076 / — | 162 / 174 | 425 / — |
| «và» lọc Chương | 606 / — | 53 / 54 | 8.057 / — | 161 / 167 | 418 / — |
| «và» lọc Nháp, không đoạn nào khớp | 81 / 93 | 15 / 19 | 984 / — | 76 / 92 | 147 / 157 |
| «và» trong Quyển 10 Chương | 88 / 100 | 25 / 28 | 819 / — | 96 / 101 | 224 / 328 |
| «và» ở ô tìm Ý tưởng | 581 / — | 41 / 44 | 5.032 / — | 132 / 138 | 247 / 399 |
| «va» cả Truyện | 619 / — | 57 / 64 | 12.031 / — | 174 / 181 | 450 / — |
| «va» lọc Chương và Nháp | 609 / — | 59 / 63 | 8.842 / — | 177 / 186 | 433 / — |
| «va» lọc Chương | 613 / — | 56 / 59 | 8.791 / — | 176 / **210** | 463 / — |
| «va» lọc Nháp, không đoạn nào khớp | 76 / 95 | 15 / 15 | 992 / — | 78 / 85 | 150 / 159 |
| «va» trong Quyển 10 Chương | 84 / 146 | 26 / 27 | 775 / — | 108 / 110 | 212 / 221 |
| «va» ở ô tìm Ý tưởng | 585 / — | 43 / 67 | 5.099 / — | 142 / 145 | 250 / 257 |
| Cụm hiếm cả Truyện | 8,9 / 10,5 | 9,1 / 9,4 | 26 / 42 | 21 / 22 | 88 / 91 |
| Từ không có cả Truyện | 7,3 / 9,1 | 7,2 / 11,3 | 10,5 / 12,8 | 9,4 / 10,4 | 44 / 46 |

- **Máy đo dao động.** Cột «Mười Truyện, sau» là lượt đo thứ hai. Ở lượt đầu, ba nhóm «và» đạt 175 đến 187 ms, nhưng ba nhóm «va» lên p50 201 đến 346 ms, lớn nhất 359 ms; ngay trong một nhóm, p50 là 201 còn p95 là 327 ms. «va» ở ô tìm Ý tưởng lượt đầu là 155 / 229 ms.
- **Biên còn mỏng** ở kho lớn mười Truyện. Khoảng hai phần ba thời gian là FTS5 dò và chấm điểm mọi đoạn khớp của cả kho rồi mới bỏ đoạn của Truyện khác. Muốn nhanh hơn nữa phải đổi dạng chỉ mục.
- Dòng một Truyện, trước khi sửa: lấy số của P-C28 ở bảng trên, khoảng 44 giây; chưa đo lại trên máy này.

## Gói Toàn Thư viện tự động

Đo cho [P-A92](../phieu/P-A92-tu-sao-luu-ca-thu-vien.md) ngày 29/12, chỉ ở cỡ vừa (2 triệu từ), máy ảo Linux 4 nhân, Intel Xeon 2.10GHz.

| Phép | Kết quả | Ngưỡng của phiếu |
|---|---|---|
| Tạo một gói (1 lượt) | 21,3 s, gói 22,7 MB | — |
| Lưu Chương 1.000 từ khi đang chụp (100 lượt, 97 lượt nằm trong lúc chụp) | p50 2,2 ms, p95 3,2 ms, lớn nhất 10,6 ms | p95 ≤ 100 ms |
| Từ lúc bật cờ hủy tới lúc lượt chụp dừng, bật ở giây 0,1; 1; 3; 6; 9; 12; 15 | 0,26; 1,04; 0,61; 1,01; 0,39; 0,80; 1,34 s | ≤ 2 s |

Nơi lưu giữ tối đa hai gói tự động, tức khoảng 45 MB ở cỡ này. Chưa đo cỡ lớn và chưa đo trên Windows.

## Kho mẫu

Ba lượt đo trên có nội dung sau. Chạy lại với cùng mã phải ra đúng tổng kiểm này.

| Cỡ | Chương | Từ | SHA-256 nội dung |
|---|---|---|---|
| Vừa, `medium` | 2.000 | 2.000.000 | `c27d1aed9328f379bde635470f9c1940946da976b065495590c575b8c6c8e6cb` |
| Lớn, `large_ten_stories` | 20.000 | 20.000.000 | `10ff5688e596dc332598137f957b4d75ced75a930ad42462e06dbbc1a3fdb52b` |
| Lớn, `large_single_story` | 20.000 | 20.000.000 | `cb54a876b72d8a2969d78e60259bda5525220d4afcac642c039a02e91aaf3215` |

- Chữ là từ tiếng Việt lấy ngẫu nhiên theo tần suất không đều, không phải văn thật. «và» chiếm khoảng 2,6% số từ.
- Máy đo: Intel(R) Xeon(R) Processor @ 2.30GHz, 4 nhân, 16.087 MB RAM, ổ ext4 ảo, Linux. Commit đo: `39ed51a04909609b00acd9341173e50d66882894`.
- Chỗ tạm cần trên ổ: khoảng 1,2 GB ở cỡ lớn. Bộ đo đòi trống 2 GB trước khi dựng.

## Chạy lại

```sh
cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture --exact medium
cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture --exact large_ten_stories
cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture --exact large_single_story
cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture --exact automatic_library_two_million_words
cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture --exact search_two_million_words
cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture --exact search_twenty_million_words_ten_stories
cargo test --release -p lilikan-core --test large_vault -- --ignored --nocapture --exact search_twenty_million_words_single_story
```

Trên máy đo ở trên, cỡ vừa mất 5 phút, mười Truyện 42 phút, một Truyện 50 phút; phép đo gói tự động mất 2 phút. Có thêm cỡ `small` để thử nhanh bộ đo. Kho nằm trong thư mục tạm và tự xóa khi xong; đổi ổ bằng biến `TMPDIR`, trên Windows là `TEMP`. Nếu bấm Ctrl+C giữa chừng thì phải tự xóa thư mục `lilikan-large-…`.

Mỗi số hiện ngay khi đo xong. Dòng cuối là một dòng JSON có đủ số và thông tin máy; mục nào ghi `unknown` thì người chạy tự điền, nhất là loại ổ. Trên Windows, loại ổ là của ổ vật lý đầu tiên; `TEMP` nằm ở ổ khác thì sửa lại cho đúng.

## Máy Windows 8 GB

Chưa đo. Người kiểm chạy hai lệnh cỡ lớn rồi gửi dòng JSON; TL điền vào đây.

- Máy, RAM, loại ổ, bản Windows:
- Commit:

| Phép, p50 / p95 / lớn nhất (số lượt) | Lớn, mười Truyện | Lớn, một Truyện |
|---|---|---|
| Tìm «và», kho vừa mở | | |
| Tìm «và», đã làm nóng | | |
| Tìm «va» không dấu, kho vừa mở | | |
| Tìm «va» không dấu, đã làm nóng | | |
| Tìm cụm hiếm, kho vừa mở | | |
| Tìm cụm hiếm, đã làm nóng | | |
| Tìm từ không có, kho vừa mở | | |
| Tìm từ không có, đã làm nóng | | |
| Cộng mười Truyện: «và» (ước lượng) | | |
| Cộng mười Truyện: «va» (ước lượng) | | |
| Cộng mười Truyện: cụm hiếm (ước lượng) | | |
| Cộng mười Truyện: từ không có (ước lượng) | | |
| Mở kho | | |
| Mở kho rồi mở Chương gần nhất | | |
| Danh sách Chương của Truyện lớn nhất | | |
| Lưu Chương 1.000 từ | | |
| Lưu Chương dài nhất | | |
| Dựng lại chỉ mục | | |
| Bắt kịp sau 100 lượt lưu | | |
| Sao lưu cả Thư viện | | |
