# P-C28 · Bộ kho lớn mẫu và bộ đo: tìm kiếm, mở kho, mở Chương trên 20 triệu từ

- **Tạo lúc** 2026-12-28 21:55 (UTC+07:00)
- **Ảnh hưởng đến** nghiệm thu ứng viên beta ([P-C30](P-C30-nghiem-thu-ung-vien-beta.md)); nhóm ca biên N7; các phiếu tối ưu về sau.
- **Bản sửa của** Bản 28/12. TL sửa 29/12 theo mô phỏng [#1023](https://github.com/nguyenvanhoang0/Lilikan/pull/1023), vòng 2 [#1038](https://github.com/nguyenvanhoang0/Lilikan/pull/1038) và báo cáo định kỳ 0:30. Chủ dự án yêu cầu 28/12 21:28 mở mọi phiếu đủ điều kiện, kể cả đợt sau. Phần hiệu năng của N7, đợt 5 ([Nhóm ca biên](../phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md)). Mục tiêu đã chốt ở 12 §4 và `[hieu_nang]`, nhưng chưa có kho lớn mẫu hay cách đo nào.

- **Làn** C · **Bước** Đợt 5 (phát hành) · **Cỡ** M · **Hạng** Thường · **Mô phỏng** #1038 đã duyệt 29/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-C13](P-C13-khoi-phuc-va-dung-lai-chi-muc.md), [P-D04](P-D04-bo-truy-van-tim-mau.md) đã gộp); **Mở khóa** phiếu tối ưu theo số đo (dự kiến)

## Mục lục đọc

**10 mục · khoảng 2.500 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C28`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md` | dòng 48–62 | 48–62 | 341 |
| 2 | `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` | dòng 69–80 | 69–80 | 232 |
| 3 | `docs/phat-trien/Lilikan-Nhom-ca-bien-2026-12-08.md` | dòng 33–36 | 33–36 | 142 |
| 4 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 30–60 | 30–60 | 112 |
| 5 | `crates/lilikan-core/src/foundation/n5_search/mod.rs` | dòng 1–32 | 1–32 | 87 |
| 6 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 163–390 | 163–390 | 856 |
| 7 | `crates/lilikan-core/src/foundation/n5_search/tests/counts.rs` | dòng 1–60 | 1–60 | 131 |
| 8 | `crates/lilikan-core/src/foundation/n5_search/rebuild.rs` | dòng 1–140 | 1–140 | 383 |
| 9 | `crates/lilikan-core/src/foundation/n1_vault/storage/mod.rs` | dòng 188–224 | 188–224 | 179 |
| 10 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 238–250 | 238–250 | 40 |

## Mục tiêu

Một lệnh dựng được kho giả 20.000 bản văn, khoảng 20 triệu từ tiếng Việt, rồi in bảng: tìm một từ thường, một cụm hiếm, một từ không dấu mất bao nhiêu mili giây ở p50, p95; mở kho và mở Chương gần nhất mất bao lâu. Người khác chạy lại ra kho có cùng nội dung.

## Phạm vi sửa

`crates/lilikan-core/tests/large_vault.rs` và thư mục phụ của nó (mới, gồm bộ sinh kho), chỉ dùng hàm công khai của lõi; các ca đo để `#[ignore]`. Đặt ở đây thì đo đúng mã sản phẩm và dựng `--release` nhanh hơn nhiều so với bộ thử của cả lõi; một tệp kết quả đo mới ở `docs/phat-trien/`. Không thêm thư viện, không sửa mã sản phẩm, không thêm bước vào CI. Thấy chỗ chậm thì ghi, **không** sửa trong phiếu này.

## Hợp đồng

- **Bộ sinh kho** nhận hạt giống, số bản văn và số từ; cùng tham số thì cùng nội dung. Ba cỡ: nhỏ (200 bản, để thử bộ đo), vừa (2.000), lớn (20.000 bản, 20 triệu từ).
  - Từ lấy từ một danh sách tiếng Việt viết trong repo, tần suất không đều (ít từ rất hay gặp, nhiều từ hiếm), có dấu chồng, tên riêng, xen tiếng Anh. Không chép văn bản có bản quyền.
  - Cỡ lớn có 10 Truyện, một Truyện 3.000 Chương, một Chương 100.000 từ, còn lại quanh 1.000 từ. Cỡ vừa: 300 Chương, Chương dài 10.000 từ. Cỡ nhỏ: 30 Chương, Chương dài 5.000 từ. Số Chương là của **Truyện lớn nhất**; các bản còn lại chia cho những Truyện khác. Ở biến thể một Truyện thì cả 20.000 bản là Chương.
  - Thêm một biến thể của cỡ lớn: dồn cả 20.000 bản vào **một** Truyện, để đối chiếu mục tiêu ở 12 §4.
  - Dùng hàm sẵn có (`lib_chapter_create`, `ed_doc_save`), mỗi Chương một lượt tạo và một lượt lưu; không SQL chèn riêng. Mô phỏng dựng biến thể nặng nhất mất 10 phút. Chỉ mục dựng bằng đường dựng lại thật của N5.
- **Phép đo**, mỗi phép ghi cỡ kho, số lượt, p50, p95, lớn nhất:

  | Phép | Mục tiêu |
  |---|---|
  | Tìm: từ thường, cụm hiếm, không dấu, không có kết quả; trong Truyện lớn nhất và ở biến thể một Truyện | p95 ≤ 200 ms (`tim_p95`), 100 lượt mỗi nhóm (`mau_p95`) |
  | Gọi lần lượt mười Truyện rồi cộng thời gian | ghi số, ghi rõ là ước lượng, không so mục tiêu: lõi chưa tìm được mọi Truyện ([P-C30](P-C30-nghiem-thu-ung-vien-beta.md) chờ chủ dự án) |
  | Mở kho rồi mở Chương gần nhất, tính ở lõi | ghi số, đối chiếu `mo_nguoi` 2.000 ms; phần WebView không đo ở đây |
  | Danh sách 3.000 Chương; lưu một Chương 1.000 từ và Chương 100.000 từ | ghi số |
  | Dựng lại chỉ mục từ đầu; bắt kịp sau 100 lượt lưu | ghi số |
  | Sao lưu cả Thư viện | ghi số, dung lượng gói |

- Đo trọn lệnh `search_query` với `limit` 100, đúng số app gửi, gồm cả phần đếm hết đoạn khớp, vì đó là thời gian tác giả chờ. Mỗi nhóm có trần 5 phút: hết giờ thì dừng, ghi số lượt đã chạy; dưới 100 lượt thì không gọi là p95.
- Tìm đo hai lần: «kho vừa mở» 5 lần mở lại kho trong cùng tiến trình, ghi trung vị và lớn nhất; và sau khi làm nóng 20 lượt **hoặc** 1 phút, tùy cái nào tới trước, tính p95. Làm nóng không tính vào trần 5 phút; «kho vừa mở» có trần 5 phút riêng. Ghi riêng, không trộn. Trước mỗi lần mở phải chờ `updating` tắt rồi bỏ hết đối tượng kho cũ (cả `SearchIndex` và `Editor`), nếu không sẽ nhận lại kho đang mở. Nói rõ bộ đệm tệp của hệ điều hành không được xóa.
- In bằng `eprintln!`, chạy với `--nocapture`. Linux đọc `/proc`, Windows gọi `powershell` một lần; không lấy được thì ghi `unknown`, người chạy tự điền loại ổ.
- In bảng chữ và một dòng JSON có commit, hệ điều hành, CPU, RAM, loại ổ, chế độ biên dịch. Chạy ở `--release`; chế độ thường thì in cảnh báo.
- Vượt mục tiêu **không** làm ca thử đỏ. Chỉ đỏ khi kết quả tìm sai hoặc kho dựng hỏng.
- Kho dựng trong thư mục tạm, xong thì xóa; thiếu chỗ trống thì báo cần bao nhiêu trước khi dựng.
- **Số tham khảo** của mô phỏng, một Truyện 20.000 bản, máy ảo Linux 4 nhân, một hai lượt: từ có ở gần mọi đoạn 32–37 giây; từ ít gặp 640 ms; cụm hiếm 97 ms; từ không có 56 ms. Số lệch xa các số này thì kiểm lại bộ đo trước.
- **Tệp kết quả** ghi lệnh chạy, số của máy người làm, và chỗ trống cho máy Windows 8 GB.

## Miền hỗ trợ

- Trong miền: MHT-02; Linux và Windows; ổ cục bộ còn đủ chỗ cho kho cỡ lớn (người làm ghi số thật).
- Ngoài miền: đo trong WebView, đo thao tác gõ; kho hơn 20 triệu từ; so giữa các máy khác nhau.

## Tiến độ

- [x] Đo thử từ hay gặp nhất ở cỡ vừa, báo số trước khi viết tiếp
- [x] Bộ sinh kho và ca kiểm tính lặp lại
- [x] Các phép đo ở cỡ nhỏ
- [x] Chạy cỡ lớn, viết tệp kết quả
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Cùng hạt giống dựng hai lần: cùng số bản, số từ và cùng tổng kiểm nội dung; khác hạt giống thì khác.
- [x] Số **đoạn** khớp và số Chương của từng truy vấn mẫu khớp số đếm độc lập lúc sinh kho; bộ đếm có luật bỏ dấu và dấu câu riêng, không mượn hàm của N5.
- [x] Chạy đủ bảng phép đo ở cỡ vừa và cỡ lớn; tệp kết quả có số thật, nêu rõ phép nào vượt mục tiêu.
- [x] Bộ thử thường ngày không chậm thêm quá 5 giây; CI không chạy cỡ vừa và lớn.
- [x] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** chạy cỡ lớn trên máy Windows 8 GB, gửi dòng JSON để TL ghi vào tệp kết quả.
  Chủ dự án thử tay sau, không chặn đóng phiếu (gộp theo ngưỡng 28/12 23:39).

## Không làm

Tối ưu mã; đổi mục tiêu; đo giao diện; đưa phép đo vào CI.

## Bàn giao

- **Đã đọc 10/10 mục phiếu**, bước Bắt đầu 12/12, Rust 1/1. Đọc thêm: `resume.rs` (bản mở gần nhất), `opening.rs`, `backup/mod.rs`, `doc.rs` của N5 và `content.rs` của N4 để gọi đúng hàm công khai và hiểu số đo.
- **Đã xong** bộ sinh kho, bộ đếm độc lập và bộ đo ở `crates/lilikan-core/tests/large_vault/`; số thật cỡ vừa và cả hai biến thể cỡ lớn ở [tệp kết quả](../phat-trien/Lilikan-Do-kho-lon-2026-12-29.md). Commit đo `39ed51a`.
- **Vượt mục tiêu ở 20 triệu từ:** «và» p50 7,5 giây trong Truyện 3.000 Chương, 43,7 giây khi dồn một Truyện (mục tiêu p95 200 ms); mở kho ở lõi p50 3,5 giây (`mo_nguoi` 2 giây cho cả lượt mở). Cụm hiếm và từ không có đều đạt. Số tìm và mở kho cùng cỡ với số tham khảo của mô phỏng.
- **Sửa sau duyệt vòng 1** (`1e703c37`) Bộ thử thường ngày của tệp này: CI Linux 6,15 → 1,04 giây, CI Windows 11,27 → 2,52 giây. Dựng một kho thay vì năm, kho nhỏ hơn, không gọi `git` và `powershell`. Ca lặp lại nay so chữ sinh ra và so chữ Chương dài giữa hai hạt giống; ca dựng kho so tổng kiểm đọc từ kho với đúng chữ đó.
- **Kiểm** 6 ca thường ngày; cỡ `small`, `medium`, `large_*` để `#[ignore]`. Chèn lại 13 lỗi vào bộ đo thì ca kiểm đều đỏ. Chạy lại `medium`: tổng kiểm khớp tệp kết quả. `cargo test` 3.235 đạt, tính cả 3 ca `n5_search` `p_c13_round_*` về tệp chỉ đọc phải chạy bằng người dùng thường. Fmt, clippy, SQLite, hợp đồng, `tools/check_*.py` đạt.
- **Thấy ngoài phạm vi** Một lượt `cargo test` toàn repo đứng yên hơn 9 phút trong `import_package` rồi bị dừng; chạy riêng bốn lượt đều đạt trong khoảng 1 phút, CI cũng đạt. Chưa rõ nguyên nhân.
- **Cách làm cần biết** Cộng mười Truyện chỉ chạy 5 lượt vì là ước lượng; dựng lại chỉ mục và sao lưu tối đa 3 lượt. Tổng kiểm chỉ giống nhau khi giữ nguyên danh sách từ.
- **Chưa thử** phần đọc CPU, RAM, loại ổ trên Windows (`powershell`); lỗi thì ghi `unknown`, không làm hỏng lượt đo.
- **Còn mở** ô Người kiểm trên Windows 8 GB.
- **Câu hỏi cho TL**
  1. Mở kho đã vượt `mo_nguoi` ngay ở lõi, có vẻ do `quick_check` trên tệp chỉ mục (đọc mã, chưa đo riêng). Có mở phiếu tối ưu riêng, cạnh phiếu cho tìm từ hay gặp không?
  2. Sao lưu cả Thư viện mất 3 đến 4 phút ở 20 triệu từ, chưa có mục tiêu. Có cần đặt không?
  3. Tệp kết quả chưa có dòng ở `docs/phat-trien/README.md` vì ngoài Phạm vi sửa; nhờ TL thêm.
- **Câu hỏi cho chủ dự án** Không có.
- **Tiêu hao** 2 phiên; không có số đo hạn mức.

**Đóng phiếu (TL, 29/12):** PR #1051 đã gộp vào `main` qua PR ghép #1143. TL trả lời: viết hai phiếu tối ưu, [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) và [P-C36](P-C36-mo-kho-lon-nhanh.md); sao lưu chưa đặt mục tiêu ở bản đầu, chỉ công bố số đo.
