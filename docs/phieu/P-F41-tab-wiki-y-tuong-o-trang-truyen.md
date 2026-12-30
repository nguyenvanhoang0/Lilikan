# P-F41 · Trang Truyện: tab Wiki và Ý tưởng của đúng Truyện này

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Wiki, Ý tưởng.
- **Bản sửa của** Không có. Tách 30/12 từ [P-F18](P-F18-trang-truyen-co-tab.md) theo mô phỏng [#1329](https://github.com/nguyenvanhoang0/Lilikan/pull/1329). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL sửa 31/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0030.md).

- **Làn** B · **Bước** Đợt 3 (nối màn) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-E05](P-E05-tao-va-quan-ly-ho-so-wiki.md) đã gộp #1249) ([P-E29](P-E29-noi-ghi-y-nhanh-va-duyet-nhanh.md) đã gộp #1313) ([P-F18](P-F18-trang-truyen-co-tab.md) đã gộp #1387); **Mở khóa** [P-E32](P-E32-wiki-o-trang-quyen.md)

## Mục lục đọc

**6 mục · khoảng 1.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F41`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/wiki-browse/WikiBrowseView.svelte` | dòng 1–88 | 1–88 | 366 |
| 2 | `app/src/lib/features/wiki-browse/live.ts` | dòng 64–153 | 64–153 | 386 |
| 3 | `app/src/lib/features/ideas/CaptureDialog.svelte` | dòng 59–134 | 59–134 | 281 |
| 4 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 406–469 | 406–469 | 122 |
| 5 | `app/src/lib/features/ideas/leave.ts` | dòng 1–40 | 1–40 | 171 |
| 6 | `docs/thiet-ke/bang/B2-Chi-tiet-truyen.dc.html` | dòng 166–173 | 166–173 | 123 |

## Mục tiêu

Ở trang Truyện, bấm tab «Wiki» thấy ngay hồ sơ của Truyện này, không phải ra Thư viện rồi lọc lại; «Ý tưởng» cũng vậy. Nay trang Truyện không có lối nào tới Wiki hay Ý tưởng.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng chuột và chỉ bằng bàn phím | như Mục tiêu |
| 2 | Mở Wiki ở Truyện A, sang Truyện B; lượt đọc của A về trễ | không nháy, không lẫn danh sách của A |
| 3 | Hai Truyện cùng dùng một hồ sơ Dùng chung | cả hai thấy, có nhãn Dùng chung; hồ sơ riêng thì không thấy của nhau |
| 4 | Tạo ý, tạo hồ sơ từ tab, kể cả sau khi bấm «Xóa bộ lọc» | thuộc đúng Truyện này; danh sách vẫn chỉ của Truyện này |
| 5 | Mở hồ sơ, mở ý từ tab rồi quay lại | đúng tab, đúng chỗ cuộn, câu tìm còn; danh sách ở Thư viện không cuộn theo |
| 6 | Còn chữ chưa lưu ở Ý tưởng mà đổi tab | qua `leave.ts` và cổng chung, một câu hỏi |
| 7 | Tắt Wiki, tắt Ý tưởng khi đang đứng ở tab đó | tab mất, về «Quyển và Chương» |
| 8 | Truyện chưa có ý nào, chưa có hồ sơ nào | câu lần đầu, không phải «không khớp» |
| 10 | Ở cột Ý tưởng của Soạn thảo, mở một ý ra trang đầy đủ (`#/p/ideas?id=…`) | trang Ý tưởng của Thư viện, đúng ý đó: địa chỉ không có `story` thì giữ trang riêng và mọi tham số; có `story` thì mở tab của Truyện |
| 11 | «Xem cả Thư viện» rồi Lùi | về đúng tab |
| 9 | Kho chỉ đọc | đọc được, nút ghi mờ kèm lý do |

## Phạm vi sửa

`app/src/lib/features/wiki-browse/`, `app/src/lib/features/ideas/`, `app/src/lib/shell/`, `app/src/app/router.ts`, `App.svelte`, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`. Không sửa lõi.

## Hợp đồng

- **Đúng màn của Thư viện với phạm vi khóa**, không dựng màn thứ hai; bộ lọc Truyện ẩn đi, có «Xem cả Thư viện».
- Bộ nhớ của Wiki tách theo phạm vi. Ý tưởng chưa có bộ nhớ: thêm mức tối thiểu là câu tìm và bộ lọc, không nhớ ý đang mở.
- `place` ở `registry.ts` nhận danh sách nơi, màn nhận phạm vi khóa qua `params` (chuyển từ P-F18). [P-E99](P-E99-hanh-trinh-thuat-ngu-la-tab-soan-thao.md) cũng sửa sổ này: bên gộp sau lấy `main`.
- Khai cờ `wiki.prof`, `idea.quick`, chỉ xét ở trang Truyện; lệnh đọc của Wiki chạy cả khi tắt nên màn tự hỏi cờ.
- Nút tạo hồ sơ mở `wiki-new` với Truyện chọn sẵn (thêm tham số). Không ghi số cạnh tên tab.
- Phạm vi khóa nhận được cả Truyện lẫn **một Quyển** của Truyện; phiếu này chỉ dùng mức Truyện, [P-E32](P-E32-wiki-o-trang-quyen.md) dùng mức Quyển. Có một ca đơn vị cho mức Quyển.
- Luật «thiếu Truyện thì về Thư viện» của P-F18 giữ cho Cần xử lý và Tiến độ; Wiki và Ý tưởng vừa ở Thư viện vừa ở trang Truyện nên không theo luật đó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI.
- **Ngoài miền:** trang Quyển ([P-E32](P-E32-wiki-o-trang-quyen.md)).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 2, 4, 5 có ca đỏ khi bỏ riêng phần đó.
- [ ] Bộ thử của P-B47, P-E06, P-E05 đạt.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi màn Wiki, Ý tưởng ở Thư viện.

## Bàn giao

Điền trước khi mở PR.
