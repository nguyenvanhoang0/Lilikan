# P-B20 · Thư viện và trang Truyện theo canvas 09/12

- **Làn** B · **Bước** 4 · **Cỡ** S · **Hạng** Thường · **Dấu** UI/UX · **Trạng thái** dang_lam · **Nhận** claude (nguyenvanhoang0)
- **Cần có trước** [P-B10](P-B10-noi-giao-dien-luong-viet.md) · **Mở khóa** —

## Mục lục đọc

**5 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-B20`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao. Phiếu UI/UX: mở thêm bảng A0 trên canvas gốc (Kệ, trang Truyện có Quyển và chưa có Quyển, khổ hẹp).

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/thiet-ke/README.md` | 09/12 · Thư viện và trang Truyện (A0) | 20–31 | 279 |
| 2 | `docs/phieu/P-B10-noi-giao-dien-luong-viet.md` | Câu hỏi cho chủ dự án › khối B10-Q3 · Kệ hẹp. | 185–185 | 47 |
| 3 | `app/src/lib/features/library/StoryPage.svelte` | toàn tệp | 1–298 | 763 |
| 4 | `app/src/lib/features/library/LibraryPage.svelte` | toàn tệp | 1–309 | 900 |
| 5 | `app/src/lib/features/library/library-adapter.ts` | toàn tệp | 1–90 | 402 |

## Mục tiêu

Đưa Kệ và trang Truyện về đúng canvas A0 bản `1796777652-0773` (09/12). Canvas đổi sau khi P-B03, P-B10 đã gộp, nên phần này chưa có trong app:

1. **Bìa 2:3 và lưới thẻ Kệ.** App đã có bìa 2:3 (chỗ giữ chỗ). Còn đổi lưới thẻ: cột tối thiểu 156 px, khoảng cách 18 px (app hiện `calc(var(--space-8) * 3)` và `--space-4`). Dùng biến khoảng cách gần nhất trong bộ UI chung; thiếu biến thì ghi vào Bàn giao, không viết số cứng.
2. **Bộ chọn kiểu xem Quyển: Cột / Lưới.** Nhóm radio hai lựa chọn ở đầu mục Quyển, chỉ hiện khi Truyện có ít nhất một Quyển; mặc định Cột.
3. **Kiểu Cột.** Giữ danh sách hiện có; thêm bìa nhỏ rộng 46 px, tỉ lệ 2:3 bên trái dòng tiêu đề. Bấm bìa mở trang Quyển; bấm tiêu đề mở hoặc thu danh sách Chương như hiện nay.
4. **Kiểu Lưới.** Mỗi Quyển một thẻ (cột tối thiểu 150 px, khoảng cách 18 px). Bìa 2:3 ghi ba dòng: tên Truyện, "Quyển N", tên Quyển hoặc "Chưa đặt tên". Dưới bìa: tên, số Chương, nút "+ Chương cuối Quyển N" (tạo Chương mới trong Quyển đó, cùng đường `createChapter` với `volume_id`). Bấm bìa mở trang Quyển.
5. **Bìa chưa có ảnh** dùng bìa mặc định như hiện nay (B10-Q3: chưa giải được `cover_asset_id`; `Story` chưa có trường màu nên chưa dùng được màu chuyển theo Truyện như canvas).

Ví dụ: Truyện có 3 Quyển, chọn Lưới → 3 thẻ, thẻ thứ hai ghi "Quyển 2" và tên Quyển; bấm "+ Chương cuối Quyển 2" → Chương mới có `volume_id` của Quyển 2, mở trình viết. Truyện 0 Quyển → không có bộ chọn, mục Quyển hiện chữ trống như hiện nay.

## Đã chốt (09/12, TL)

- **Thanh tiến độ Quyển.** **Chốt: bỏ thanh ở v0, chỉ hiện số Chương.** Canvas có thanh và chữ tiến độ dưới mỗi thẻ Lưới. v0 không có mục tiêu chữ cho Quyển, và `Chapter` không có số chữ. Đề xuất TL: bỏ thanh ở v0, chỉ hiện số Chương; thêm khi có mục tiêu (cần lệnh hoặc trường mới).
- **Nơi nhớ kiểu xem.** **Chốt: v0 chỉ giữ trong phiên** (mở lại về Cột); thiết lập phạm vi máy qua N6 để phiếu sau khi cần. Canvas nhớ một giá trị chung trên máy. Đề xuất TL: một thiết lập phạm vi máy qua N6 (cần mã thiết lập mới trong `danh_muc_ma.toml`), không lưu theo từng Truyện. Nếu chưa muốn thêm mã, v0 chỉ giữ trong phiên (mở lại về Cột).
- **"Một mạch".** **Chốt: giữ mục "Ngoài Quyển", không thêm thẻ "Một mạch" ở v0.** Canvas hiện thẻ "Một mạch" (không bấm được) khi Truyện chưa chia Quyển; app hiện có mục riêng "Ngoài Quyển" cho Chương không thuộc Quyển. Đề xuất TL: giữ mục "Ngoài Quyển" như app, không thêm thẻ "Một mạch" ở v0.
- **Hàng tab cuộn ngang thay dropdown.** **Không thuộc phiếu này, không chặn `san_sang`;** chốt ở phiếu thêm tab. Canvas bỏ dropdown khi hẹp cho ba hàng tab Thư viện. Trái quy tắc `AGENTS.md` "nhóm lựa chọn đơn trên 3 mục dùng dropdown". App hiện chưa có hàng tab nào trong Thư viện nên phiếu này không làm; cần chủ dự án chốt ngoại lệ "tab điều hướng không đổi thành dropdown, cuộn ngang khi hẹp" trước phiếu thêm tab.

## Phạm vi sửa

`app/src/lib/features/library/`, `app/src/lib/i18n/vi.json`, `app/tests/`

## Hợp đồng

Không đổi.

## Dữ liệu

Không đổi (trừ khi chốt thêm mã thiết lập kiểu xem; khi đó ghi mã vào `danh_muc_ma.toml` trong cùng PR).

## Miền hỗ trợ

- Trong miền: Truyện có 0 đến 50 Quyển, tên Quyển rỗng hoặc dài; khổ cửa sổ từ hẹp nhất app cho phép tới toàn màn hình.
- Ngoài miền: ảnh bìa thật (B10-Q3); như P-B10.

## Tiến độ

- [ ] Lưới thẻ Kệ theo canvas
- [ ] Bộ chọn Cột / Lưới, bìa nhỏ ở Cột
- [ ] Thẻ Quyển ở Lưới, nút thêm Chương cuối Quyển
- [ ] Ảnh chụp đặt cạnh bảng A0 (Kệ rộng, Kệ hẹp, trang Truyện Cột, trang Truyện Lưới)
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] Ca: bộ chọn chỉ hiện khi có Quyển; đổi Lưới rồi Cột giữ trạng thái mở / thu của từng Quyển
- [ ] Ca: "+ Chương cuối Quyển N" tạo Chương có `volume_id` đúng và mở trình viết
- [ ] Ca: bàn phím: Tab tới bộ chọn, mũi tên đổi lựa chọn; bìa nhỏ và bìa thẻ có tên đọc được (`aria-label` theo `t()`)
- [ ] Ảnh chụp khớp canvas ở bốn khổ trên
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Hàng tab trong Thư viện; ảnh bìa thật; thanh tiến độ (trừ khi chốt khác); thẻ "Một mạch".

## Bàn giao

(Người làm điền khi xong)
