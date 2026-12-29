# P-F18 · Trang Truyện có tab Wiki, Ý tưởng, Cần xử lý, Tiến độ

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Wiki, Ý tưởng, Cần xử lý, Tiến độ.
- **Bản sửa của** Không có. Tách 29/12 từ Phần 2 của [P-E82](P-E82-sap-lai-trang-truyen.md) theo mô phỏng [#1266](https://github.com/nguyenvanhoang0/Lilikan/pull/1266): phần này không phụ thuộc kiểu danh sách mới nên không phải chờ P-T25. Nguồn: đối chiếu thiết kế 29/12 18:10; A1.2 #119. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 8.

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E60](P-E60-cong-dong-chung-cho-moi-man.md) đã gộp #1235); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F18`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/StoryPage.svelte` | dòng 375–460 | 375–460 | 156 |
| 2 | `app/src/lib/shell/LibraryGroups.svelte` | dòng 1–97 | 1–97 | 467 |
| 3 | `app/src/lib/shell/registry.ts` | dòng 1–45 | 1–45 | 243 |
| 4 | `app/src/app/router.ts` | dòng 60–125 | 60–125 | 359 |
| 5 | `app/src/app/App.svelte` | dòng 915–929 | 915–929 | 48 |
| 6 | `app/src/lib/features/wiki-browse/WikiBrowseView.svelte` | dòng 1–75 | 1–75 | 305 |
| 7 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 40–54 | 40–54 | 59 |
| 8 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 515–525 | 515–525 | 26 |
| 9 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 166–173 | 166–173 | 123 |
| 10 | `docs/thiet-ke/van-ban/A1-2-Quyet-dinh-va-lo-trinh.md` | dòng 129–129 | 129–129 | 132 |
| 11 | `docs/thiet-ke/van-ban/A21-Cau-truc-Truyen.md` | dòng 68–90 | 68–90 | 135 |

## Mục tiêu

Ở trang Truyện, bấm tab «Wiki» thấy ngay hồ sơ của Truyện này, không phải ra Thư viện rồi lọc lại. Bấm Lùi thì về «Quyển và Chương». Nay trang Truyện không có lối nào tới Wiki hay Ý tưởng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | Mở Wiki ở Truyện A, sang Truyện B | không nháy danh sách của A |
| 3 | Hai Truyện cùng dùng một hồ sơ Dùng chung | cả hai thấy, có nhãn Dùng chung; hồ sơ **riêng** thì không thấy của nhau |
| 4 | Tạo ý, tạo hồ sơ từ tab | thuộc đúng Truyện này |
| 5 | Mở hồ sơ từ tab Wiki rồi quay lại | đúng tab, đúng chỗ cuộn |
| 6 | Địa chỉ cũ của Cần xử lý, Tiến độ; liên kết từ nơi khác trong app | mở đúng tab |
| 7 | Tiến độ còn chữ hay lượt ghi chưa xong mà đổi tab bằng chuột, bằng Lùi, bằng địa chỉ | qua cổng chờ chung, không mất lượt ghi |
| 8 | Tắt Wiki cho Truyện khi đang đứng ở tab đó | tab mất, về «Quyển và Chương» |
| 9 | Tải lại trang, Lùi, Tiến | đúng tab |
| 10 | Kho chỉ đọc | mọi tab đọc được, nút ghi mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/library/StoryPage.svelte`, `app/src/app/App.svelte`, `app/src/app/router.ts`, `app/src/lib/shell/`, `register.ts` của `wiki-browse`, `ideas`, `progress`, `review-queue` và phần nhận phạm vi của hai màn đầu; `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- **Tab trong trang** (A1.2 #119; tab Wiki theo bảng B2): «Quyển và Chương», Wiki, Ý tưởng, Cần xử lý, Tiến độ. Tạo hồ sơ (ca 4) cần [P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md): chưa gộp thì ẩn nút tạo. Dùng lại dải tab của Thư viện và cách đăng ký của P-B62: trang Truyện không gọi tên mô-đun nào.
- **Một màn ở hai nơi:** `place` ở `registry.ts` nhận danh sách nơi, màn nhận phạm vi khóa qua `params`. [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) cũng sửa sổ này: bên gộp sau lấy `main`.
- Wiki, Ý tưởng là **đúng màn của Thư viện với phạm vi khóa**, không dựng màn thứ hai; bộ lọc Truyện ẩn đi, có «Xem cả Thư viện». Bộ nhớ của màn (chỗ cuộn, câu tìm) giữ riêng theo phạm vi, nay đang chung một chỗ cho cả app.
- **Cần xử lý, Tiến độ** hết là trang riêng: hiện dưới hàng tab, bỏ tiêu đề lớn và nút «Về <tên Truyện>». Công cụ tắt thì không có tab.
- Đổi tab đi qua cổng chờ chung của [P-E60](P-E60-cong-dong-chung-cho-moi-man.md).
- Tab nằm ở địa chỉ của tuyến `story`. Nhớ tab đang xem của từng Truyện trong phiên.
- **Không ghi số cạnh Wiki:** `wiki_profile_list` không trả tổng. Ý tưởng có `total` thì ghi.
- **Timeline giữ liên kết và trang riêng như nay**, chờ chủ dự án: #119 kể Timeline ở Soạn thảo, B2 vẽ ở trang Truyện. Hành trình viết, Thuật ngữ bản dịch là việc của [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md).
- Câu «Đăng và tiến độ ở tab Tiến độ» ở menu nhãn khớp với tên tab.
- [P-E82](P-E82-sap-lai-trang-truyen.md) sửa đầu trang và danh sách của cùng tệp: không đổi hai phần đó ở đây.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** trang Quyển ([P-E32](P-E32-wiki-o-trang-quyen.md)); nhiều tab cùng lúc.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 2, 4, 7 có ca đỏ khi bỏ riêng phần đó.
- [ ] Bộ thử của P-B47, P-B46, P-E10 đạt.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi hình của bốn màn ngoài đầu trang.

## Bàn giao

Điền trước khi mở PR.
