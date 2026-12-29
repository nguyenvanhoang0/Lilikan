# P-E73 · Kệ: tìm, sắp xếp Truyện và thẻ đủ thông tin

- **Tạo lúc** 2026-12-29 15:45 (UTC+07:00)
- **Ảnh hưởng đến** Thư viện.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu thiết kế 17:10](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-thiet-ke/bao-cao-doi-chieu-thiet-ke/2026-12-29/1710-thu-vien.md), HD-01, HD-02, HD-08, HD-09, HD-11, HD-12.

- **Làn** B · **Bước** Đợt 3 (sửa hình) · **Cỡ** M · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-A91](P-A91-ke-truyen-du-thong-tin.md), [P-E15](P-E15-sua-hinh-trang-truyen-va-ke.md) (cùng sửa thẻ Kệ); **Mở khóa** —

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-E73`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 1–120 | 1–120 | 705 |
| 2 | `app/src/lib/features/library/LibraryPage.svelte` | dòng 225–400 | 225–400 | 348 |
| 3 | `docs/thiet-ke/bang/B1-Thu-vien.dc.html` | dòng 150–175 | 150–175 | 280 |
| 4 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 205–216 | 205–216 | 38 |
| 5 | `docs/thiet-ke/bang/A0-Trang-tong.dc.html` | dòng 4862–4875 | 4862–4875 | 186 |
| 6 | `docs/thiet-ke/van-ban/A1-1-Nen-tang-chung.md` | dòng 160–172 | 160–172 | 273 |

## Mục tiêu

Tác giả có 25 Truyện gõ «gio» vào ô tìm ở đầu khu Truyện thì còn «Mùa gió chướng»; thẻ ghi «2 Quyển · 16 Chương» và «Sửa hôm nay · Chương 12». Đổi sang «Sửa gần nhất» thì Truyện đang viết đứng đầu. Nay thẻ chỉ có tên và phải lật từng trang để tìm.

## Phạm vi sửa

`app/src/lib/features/library/` (`LibraryPage.svelte`, `library-adapter.ts`), `app/src/app/App.svelte` (chỉ bề rộng của Thư viện), `app/src/lib/i18n/vi.json`, `app/tests/library.spec.js`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`.

## Hợp đồng

- **Tìm và sắp xếp** ở đầu khu Truyện, gửi `title_filter` và `sort` có sẵn của lõi: Thứ tự Kệ (mặc định), Sửa gần nhất, Tên A–Z, Tạo mới nhất. Tìm bằng cách so tên của lõi, không lọc ở TypeScript. Đổi điều kiện thì về trang 1; không có kết quả thì có câu riêng và «Xóa tìm». Bản thiết kế để ở trang «Danh sách có lọc»: đặt ngay ở Kệ, ghi Chỗ lệch.
- Ô tìm hiện khi có trên 12 Truyện hoặc đang có chữ tìm. Rời Thư viện rồi quay lại giữ điều kiện và trang.
- **Thẻ:** dưới bìa có tên (tối đa hai dòng, đủ tên ở `title`), số Quyển và Chương, lần sửa cuối theo lịch máy. Chưa chia Quyển thì ghi «Chưa chia Quyển · 3 Chương». Không vẽ thanh tiến độ, ghi Chỗ lệch.
- **Đổi trang:** đang đọc thì Kệ có `aria-busy` và mờ đi, nhãn trang chỉ đổi khi thẻ đã đổi; lần đầu có hàng thẻ chờ, giữ tiêu đề và thanh công cụ. Kết quả về trễ của lượt cũ bị bỏ. Nút vừa bấm bị khóa ở trang đầu hay cuối, hoặc đọc lỗi, thì focus sang nút còn lại hay «Thử lại».
- Chữ thân của trang dùng `--font-size-body`. Kệ dùng hết bề ngang vùng giữa, đệm 36 px như A0; các trang khác giữ 1.180 px.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100, 1.440, 1.920 px; sáu chủ đề; chuột, bàn phím; Telex, VNI; 500 Truyện.
- **Ngoài miền:** kiểu xem danh sách; lọc theo trạng thái, ngôn ngữ, thể loại.

## Tiến độ

- [ ] Ca đỏ theo Nghiệm thu
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Đi hết Mục tiêu bằng chuột và chỉ bằng bàn phím, có gõ Telex chưa xong tổ hợp.
- [ ] Giữ lệnh đọc trang 2: nhãn chưa đổi, Kệ có `aria-busy`. Tới trang cuối bằng Enter: focus không rơi về `body`.
- [ ] Tên rất dài không kéo cao cả hàng. Không cuộn ngang ở 1.100 px.
- [ ] **Người kiểm:** xem hình trên Windows.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đầu trang và menu ⋯ ([P-E74](P-E74-dau-trang-thu-vien-va-menu.md)).

## Bàn giao

Điền trước khi mở PR.
