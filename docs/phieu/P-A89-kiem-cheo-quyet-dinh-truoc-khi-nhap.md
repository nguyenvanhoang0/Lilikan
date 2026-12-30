# P-A89 · Nhập gói: lựa chọn chéo nhau bị từ chối trước khi ghi gì

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói; [P-M86](P-M86-codec-goi-menh-de.md), [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1162](https://github.com/nguyenvanhoang0/Lilikan/pull/1162). TL thêm Phần 2 ngày 30/12 từ báo cáo duyệt [#1184](https://github.com/nguyenvanhoang0/Lilikan/pull/1184).

- **Làn** A · **Bước** Đợt 4 (8C) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M86](P-M86-codec-goi-menh-de.md) đã gộp #1183) ([P-K11](P-K11-sao-chep-rieng-y-co-noi-dung.md) đã gộp #1195) ([P-M99](P-M99-codec-goi-lich.md) đã gộp #1198) ([P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp #1226) ([P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) đã gộp #1184); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A89`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 255–308 | 255–308 | 142 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 184–215 | 184–215 | 108 |
| 3 | `docs/phieu/P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md` | dòng 78–125 | 78–125 | 1.063 |

## Mục tiêu

Tác giả Lấy bản gói của Hạnh nhưng Giữ hệ bậc ở máy, trong khi bậc Hạnh đang giữ ở gói không có ở máy. Lượt nhập báo ngay, nêu hệ bậc đó, và **kho chưa đổi gì**. Nay lô phần nền đã ghi xong mới tới codec, nên codec từ chối thì chữ và Chương của gói đã nằm trong kho.

## Bất biến

1. **Từ chối vì hai lựa chọn không đi cùng nhau thì không có byte nào của gói trong kho,** kể cả phần nền và mô-đun chạy trước.
2. Phép kiểm thấy **quyết định của mọi mục**, không chỉ của mục đang xét: phép của P-M88 xét từng mục nên chưa đủ.
3. Kiểm lại y hệt khi chạy tiếp sau khi ngắt: kho đã đổi thì từ chối trước lô kế tiếp.
4. Lượt không có xung đột chéo chạy như nay, không chậm thấy rõ.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Codec thử khai «bản ghi A đang Lấy cần B ở bản gói», B đang Giữ và ở máy thiếu phần đó | `conflict.state`, `detail` là ID của B; kho không đổi một byte |
| 2 | Như ca 1 nhưng B ở máy đã có đủ | nhập được |
| 3 | Cả A và B cùng Lấy; cùng Giữ | nhập được |
| 4 | Sao chép cả Truyện | không kiểm chéo, vì mọi thứ đi theo gói |
| 5 | Ngắt sau lô phần nền, kho đổi, chạy tiếp | từ chối trước lô kế; phần đã ghi còn, đúng luật Hủy hôm nay |
| 6 | 5.000 mục | ghi thời gian thêm |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `n1_vault/package/codecs.rs` (một hàm mới ở codec, mặc định «không có gì để kiểm») và bộ thử. Không sửa codec của mô-đun nào.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Codec nhận tập quyết định theo loại và ID, bản ghi của gói, và đường đọc kho; trả ID mục chặn hoặc không.
- [P-M86](P-M86-codec-goi-menh-de.md) (ca 13) và P-M96 (ca 8, 9) tự nối vào: phiếu nào gộp sau thì nối. Chưa có phiếu này thì hai phiếu đó chỉ bảo đảm không ghi hàng nào **của mô-đun mình**.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** tự sửa lựa chọn thay tác giả; nêu trước ở bước xem trước.

## Phần 2 · Nhập gói nói trước mọi điều sẽ xảy ra (thêm 29/12 21:50)

Gom từ duyệt [#1183](https://github.com/nguyenvanhoang0/Lilikan/pull/1183), [#1195](https://github.com/nguyenvanhoang0/Lilikan/pull/1195), [#1198](https://github.com/nguyenvanhoang0/Lilikan/pull/1198), [#1184](https://github.com/nguyenvanhoang0/Lilikan/pull/1184) và câu 3 của [#1226](https://github.com/nguyenvanhoang0/Lilikan/pull/1226).

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Chỉ Sao chép «Ai đốt ghe»; mệnh đề khác đang ngụ ý nó. Xem trước ghi 0 mục, rồi nhập báo `conflict.state` | xem trước nêu mục bị kéo theo, chọn sẵn «Giữ bản máy»; cả với lịch, cảnh có sự kiện kể lại |
| 2 | Gói đã gỡ giờ của cảnh, máy còn giờ; Lấy cảnh đó thì giờ vẫn còn | codec biết cha được Lấy mà gói không có con: bỏ con ở máy; xem trước báo là có khác |
| 3 | Hai ý chung một Doc, chọn Sao chép: bị từ chối ở lô mô-đun, chữ và Truyện đã chép dở | từ chối trước lô đầu |
| 4 | Máy kia gộp Ông Sáu vào Hạnh; máy này Giữ Hạnh: Ông Sáu vào kho thành hồ sơ rời, nhật ký gộp ghi đang hiệu lực mà không có chuyển hướng | dựng chuyển hướng về Hạnh ở máy |
| 5 | Máy đã gộp Lão Lục vào Ông Sáu, gói thì chưa; Lấy mệnh đề của gói | trạng thái gộp theo máy: từ chối bằng `conflict.state` trước khi ghi, như Bất biến 6 của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) |
| 6 | `ImportResult` không có ID Truyện đích | có, kể cả khi chạy tiếp; bỏ phép so Kệ trước và sau của P-A84 |

- Mỗi hàng một ca đỏ trước khi sửa. Hàng 2, 5 có ca ở từng codec liên quan (M5, M6).
- Phạm vi thêm: `n1_vault/import/`, `n1_vault/package/codecs.rs`, `m05_cal/package/`, `m06_prop/package/`, `m02_wiki/package/`; `src-tauri/src/import_export.rs`, `module_hooks.rs`; bộ thử.

## Phần 2 · Nhập lại gói có lượt gộp hồ sơ mà máy đã có

Người duyệt [#1184](https://github.com/nguyenvanhoang0/Lilikan/pull/1184) chạy lại trên `main` và thấy lỗi có sẵn: gói có một lượt gộp hồ sơ mà máy đã có; nhập lại đúng gói đó, hoặc chọn Giữ cho mọi mục khác nhau, thì lượt nhập báo `db.integrity` «Invalid import commit evidence» (`import/resume.rs`), dù dữ liệu không sai.

| # | Tình huống | Được |
|---|---|---|
| 7 | Nhập gói có lượt gộp, rồi nhập lại đúng gói đó | xong, không thêm gì |
| 8 | Như trên, chọn Giữ cho mọi mục khác nhau | xong, máy giữ nguyên |
| 9 | Lượt nhập thật sự không ghi được gì mà biên nhận nói có | vẫn `db.integrity` |

Biên nhận chỉ ghi `take_incoming` khi thật sự có đổi; không nới phép kiểm ở `resume.rs`. Phạm vi thêm `n1_vault/import/apply/` và bộ thử `tests/import_package/`.

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Phần 2: ca 7, 8 đỏ trước khi sửa.
- [ ] Mọi ca của Bảng ca đạt; ca 1, 5 đỏ trước khi sửa.
- [ ] Bộ thử nhập gói sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; phục hồi.

## Bàn giao

Điền trước khi mở PR.
