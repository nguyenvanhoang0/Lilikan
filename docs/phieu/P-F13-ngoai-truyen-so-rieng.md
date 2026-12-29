# P-F13 · Ngoại truyện có số riêng, không làm nhảy số Chương chính

- **Tạo lúc** 2026-12-29 22:10 (UTC+07:00)
- **Ảnh hưởng đến** trang Truyện, Quyển, Soạn thảo, Lưu trữ và mọi chỗ hiện số Chương.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 20:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2012-cau-truc.md), MD-21; chủ dự án chốt 29/12 22:00. Quyết định đánh số có từ 02/12 (đặc tả luồng dữ liệu §3.3), lõi đã đọc được ba cách đánh số, chưa có lệnh hay màn nào đặt.

- **Làn** B · **Bước** Đợt 3 (3g) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N2), UI/UX, Hợp đồng · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** —; **Mở khóa** [P-F05](P-F05-menu-tai-lieu-du-lenh.md)

## Mục lục đọc

**9 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-F13`; không mở cả tệp. Đọc đủ 9/9 mục trước khi sửa, ghi "Đã đọc 9/9" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 150–168 | 150–168 | 58 |
| 2 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 484–537 | 484–537 | 262 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/chapter_stages.rs` | dòng 28–60 | 28–60 | 152 |
| 4 | `crates/lilikan-core/src/foundation/n2_library/archive_list.rs` | dòng 88–125 | 88–125 | 276 |
| 5 | `app/src/lib/features/structure/labels.ts` | dòng 15–85 | 15–85 | 278 |
| 6 | `app/src/app/StudioPage.svelte` | dòng 450–530 | 450–530 | 336 |
| 7 | `app/src/lib/features/archive/vault-rows.ts` | dòng 28–50 | 28–50 | 85 |
| 8 | `docs/phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md` | dòng 75–78 | 75–78 | 154 |
| 9 | `docs/thiet-ke/van-ban/F8-Ca-du-lieu-con-lai.md` | dòng 10–24 | 10–24 | 174 |

## Mục tiêu

Truyện đã đăng tới Chương 80. Thêm «Đêm hội đèn» sau Chương 20, bấm ⋯ › «Đánh dấu là ngoại truyện»: nó thành «Ngoại truyện 1», Chương 21 đến 80 giữ số cũ, khớp với nơi đăng. Nay Chương 21 thành 22 và mọi số phía sau lệch.

## Bất biến

1. Đánh dấu không đổi thứ tự kể, Quyển, ID hay nội dung của Chương nào; chỉ đổi số hiển thị.
2. Dãy chính liền từ 1 theo cả Truyện, không tính ngoại truyện; ngoại truyện có dãy riêng liền từ 1.
3. Ngoại truyện vẫn tính vào thứ tự kể: Timeline, mốc, «trước, sau» như Chương thường.
4. Một nơi đã hiện số Chương thì không bao giờ gọi ngoại truyện là «Chương 1».

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu; thêm ngoại truyện thứ hai ở **trước** cái đầu | như Mục tiêu; số riêng tính lại theo thứ tự kể |
| 2 | «Đổi lại thành Chương thường»; Hoàn tác từ thông báo | số cũ trở lại; hộp nhỏ nêu «Chương 21–80 thành 22–81» trước khi đổi |
| 3 | Truyện cũ, chỉ có loại `main` | loại «Ngoại truyện» được thêm ở lần đánh dấu đầu, không migration, không tự thêm khi mở kho |
| 4 | Dời, gom, Lưu trữ, khôi phục ngoại truyện | số tính đúng; hộp Gom bỏ chọn sẵn như quyết định cũ |
| 5 | Mọi nơi hiện số: Kệ, trang Truyện, trang Quyển, tab và đầu trang Soạn thảo, Mở nhanh, Tìm kiếm, Timeline, Ý tưởng, Tiến độ, Hành trình viết, Lưu trữ, Dữ kiện theo mốc | «Ngoại truyện 1 · Đêm hội đèn» |
| 6 | Tạo Chương mới khi Chương cuối là ngoại truyện | Chương thường, số kế tiếp của dãy chính |
| 7 | Chia Quyển, đếm Chương ở Kệ | đếm mọi Chương, như nay |
| 8 | Xuất Markdown | tên tệp và tiêu đề theo nhãn mới, giữ thứ tự kể |
| 9 | Sao lưu, phục hồi, nhập gói vào máy chưa có loại này; hai bên khác loại của cùng Chương | giữ loại; chọn Giữ hay Lấy như các trường khác của Chương |
| 10 | Mất phản hồi, gửi lại cùng `op_id`; Chương ở Lưu trữ; kho chỉ đọc | không ghi lần hai; `notfound.archived`; mục mờ kèm lý do |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n2_library/` và bộ thử; các kiểu đọc ở `crates/lilikan-core/src/modules/` đang trả `chapter_no` mà không kèm loại (chỉ thêm trường); `src-tauri/src/library.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (một lệnh mới, phiếu cho phép); `app/src/lib/bridge/`, mọi thư mục `app/src/lib/features/` và `app/src/app/` có chỗ ghép số Chương, `app/src/lib/i18n/vi.json`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh.

## Hợp đồng

- Lệnh `lib_chapter_kind_set` nhận Chương và `main` hoặc `side`, trả danh sách Chương có số mới. Hoàn tác là gọi lại với loại cũ. Ghi lịch sử cấu trúc bằng `renumber` sẵn có.
- Loại dựng sẵn: `side`, tên «Ngoại truyện», `counts_in_order = 1`, `numbering = own_seq`. Mã này đã dùng ở cầu mẫu và bộ thử gói. Tên hiện qua khóa dịch, không lấy tên lưu trong kho.
- **Một hàm nhãn dùng chung** cho cả app, dựng từ `chapterLabel` của `features/structure/`. Tìm hết chỗ ghép `library.chapter.number` và các khóa số Chương khác (khoảng 15 tệp), đổi sang hàm này; danh sách tệp ghi ở Bàn giao. Thêm một phép kiểm để chỗ ghép mới không lọt vào.
- Kiểu đọc nào chỉ có `chapter_no` thì thêm loại. Hợp đồng đọc `*.v1` không đổi: số ở đó vẫn là thứ tự kể.
- Menu ⋯ của Chương ở trang Truyện, trang Quyển. Kiểu danh sách sắp đổi ([P-T25](P-T25-danh-sach-va-trang-doc.md)): chỉ thêm mục vào menu, không sửa hình dòng. Menu của Soạn thảo do [P-F05](P-F05-menu-tai-lieu-du-lenh.md) thêm.
- [P-A96](P-A96-chuong-moi-dung-cuoi-quyen.md), [P-F06](P-F06-xep-thu-tu-chuong-ngoai-quyen.md) cùng sửa: bên gộp sau lấy `main`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; chuột, bàn phím; Telex, VNI. 3.000 Chương; MHT-06.
- **Ngoài miền:** trang chọn cách đánh số cho nhiều loại (F8 mục 1); loại Bách khoa, Ảnh minh họa; đánh dấu nhiều Chương một lượt; số đã ghi trong lần đăng.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao
## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 5, 9 đỏ trước khi sửa.
- [ ] Bộ thử đánh số và gói sẵn có đạt, không sửa kỳ vọng.
- [ ] **Người kiểm:** đánh dấu một Chương giữa Truyện 80 Chương trên Windows, đi qua các màn ở ca 5.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi số của lần đăng đã ghi.

## Bàn giao

Điền trước khi mở PR.
