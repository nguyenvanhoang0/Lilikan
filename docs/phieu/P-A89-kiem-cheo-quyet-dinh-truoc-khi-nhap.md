# P-A89 · Nhập gói: lựa chọn chéo nhau bị từ chối trước khi ghi gì

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói; [P-M86](P-M86-codec-goi-menh-de.md), [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1162](https://github.com/nguyenvanhoang0/Lilikan/pull/1162). TL thêm Phần 2 ngày 30/12 từ báo cáo duyệt [#1184](https://github.com/nguyenvanhoang0/Lilikan/pull/1184). TL sửa 31/12 theo mô phỏng [#1538](https://github.com/nguyenvanhoang0/Lilikan/pull/1538). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL sửa 31/12 theo mô phỏng [#1631](https://github.com/nguyenvanhoang0/Lilikan/pull/1631).

- **Làn** A · **Bước** Đợt 4 (8C) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1631 đã duyệt 31/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-M86](P-M86-codec-goi-menh-de.md) đã gộp #1183) ([P-K11](P-K11-sao-chep-rieng-y-co-noi-dung.md) đã gộp #1195) ([P-M99](P-M99-codec-goi-lich.md) đã gộp #1198) ([P-A84](P-A84-diem-noi-chung-cua-lenh.md) đã gộp #1226) ([P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) đã gộp #1184); **Mở khóa** —

## Mục lục đọc

**11 mục · khoảng 2.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A89`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 257–318 | 257–318 | 165 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 184–215 | 184–215 | 99 |
| 3 | `docs/phieu/P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md` | dòng 78–125 | 78–125 | 1.063 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 184–256 | 184–256 | 238 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 325–348 | 325–348 | 36 |
| 6 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile/copies.rs` | dòng 33–94 | 33–94 | 211 |
| 7 | `crates/lilikan-core/src/foundation/n1_vault/import/items.rs` | dòng 32–60 | 32–60 | 136 |
| 8 | `crates/lilikan-core/src/modules/m06_prop/package/mod.rs` | dòng 88–120 | 88–120 | 115 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/package/incoming.rs` | dòng 160–190 | 160–190 | 111 |
| 10 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 145–205 | 145–205 | 370 |
| 11 | `crates/lilikan-core/src/foundation/n1_vault/import/preview.rs` | dòng 80–125 | 80–125 | 117 |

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

`crates/lilikan-core/src/foundation/n1_vault/import/`, `n1_vault/package/codecs.rs` (một hàm mới ở codec, mặc định «không có gì để kiểm») và bộ thử. Cộng Phạm vi sửa của Phần 2.

## Hợp đồng

- Codec nhận tập quyết định theo loại và ID, bản ghi của gói, và đường đọc kho; trả ID mục chặn hoặc không.
- Phần 1 dựng hàm và kiểm bằng codec thử. Codec thật nối ngay ở phiếu này là M6 (Phần 2, hàng 5) và M3 (hệ bậc, cây kỹ năng; [TL 31/12](https://github.com/nguyenvanhoang0/Lilikan/pull/1650)): một ca thật đúng như Mục tiêu và một ca cho cây kỹ năng; M10 và phần còn lại ghi ở Bàn giao để TL viết phiếu nối.
- Codec và kết quả nhập là việc của [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md).
- **Hàng 5, hồ sơ đã gộp ở máy:** M6 không đọc bảng của M2. N1 gom các ID đích mà bản ghi đang **Lấy** trỏ tới (`reference_targets` đã khai), hỏi codec **chủ** của loại đích bằng một hàm mới, mặc định «nhận được hết»; codec Wiki trả các hồ sơ đã gộp, đọc `wiki_redirects` của chính nó, cả khi Wiki đang tắt. Ở phiếu này chỉ bật phép hỏi cho bản ghi của M6; mô-đun khác giữ hành vi nay, ghi ở Bàn giao.
- **Hàng 1:** `pulled_by` tính từ `reference_targets` và `optional_reference_targets` đã khai. Lịch, Timeline thiếu cạnh nào thì ghi Bàn giao, không sửa codec của chúng.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** tự sửa lựa chọn thay tác giả.

## Phần 2 · Nhập gói nói trước mọi điều sẽ xảy ra (thêm 29/12 21:50)

Gom từ duyệt [#1183](https://github.com/nguyenvanhoang0/Lilikan/pull/1183), [#1195](https://github.com/nguyenvanhoang0/Lilikan/pull/1195), [#1198](https://github.com/nguyenvanhoang0/Lilikan/pull/1198), [#1184](https://github.com/nguyenvanhoang0/Lilikan/pull/1184) và câu 3 của [#1226](https://github.com/nguyenvanhoang0/Lilikan/pull/1226).

| # | Nay | Sau khi sửa |
|---|---|---|
| 1 | Chỉ Sao chép «Ai đốt ghe»; mệnh đề khác đang ngụ ý nó. Xem trước ghi 0 mục, rồi nhập báo `conflict.state` | xem trước nêu mục bị kéo theo, kèm lựa chọn sẵn «Giữ bản máy» mà tác giả đổi được; cả với lịch, cảnh có sự kiện kể lại. `ImportItem` thêm `pulled_by`, ID các mục kéo nó theo; màn ở [P-E28](P-E28-noi-man-nhap-goi.md) |
| 3 | Hai ý chung một Doc, chọn Sao chép: bị từ chối ở lô mô-đun, chữ và Truyện đã chép dở | từ chối trước lô đầu, kiểm ở N1 (`check_copy_blocks`); phép kiểm sau của M1 giữ nguyên |
| 5 | Máy đã gộp Lão Lục vào Ông Sáu, gói thì chưa; Lấy mệnh đề của gói | trạng thái gộp theo máy: từ chối bằng `conflict.state` trước khi ghi, như Bất biến 6 của [P-M88](P-M88-lay-ban-goi-cho-ho-so-wiki-va-y-tuong.md) |

- Mỗi hàng một ca đỏ trước khi sửa.
- Phạm vi thêm: `n1_vault/import/` (cả `apply/`), `m03_rel/package/` (TL 31/12), `m06_prop/package/` và `m02_wiki/package/` (hàng 5, một hàm), `ImportItem` và tệp sinh; bộ thử. Hàng 2, 4, 6 và phần nhập lại gói có lượt gộp đã tách sang [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md).

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Phần 2: hàng 1, 3, 5, mỗi hàng một ca đỏ trước khi sửa.
- [ ] Mọi ca của Bảng ca đạt; ca 1, 5 đỏ trước khi sửa.
- [ ] Bộ thử nhập gói sẵn có đạt, không sửa kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Giao diện; phục hồi.

## Bàn giao

- **Trạng thái:** dừng ở mốc ngữ cảnh (phien-code.md §3) khi mới đọc xong. **Chưa có mã, chưa có ca đỏ**; nhánh chỉ có commit nhận phiếu và mục này. Đã đọc 11/11.
- **Kế hoạch viết mã** theo từng hàng, có tên hàm và số dòng: thân PR [#1650](https://github.com/nguyenvanhoang0/Lilikan/pull/1650). Đọc kế hoạch rồi viết ngay, không cần mở lại cả `reconcile.rs`.
- **Đọc ngoài mục lục:** `reconcile.rs`, `reconcile/children.rs`, `reconcile/unfinished.rs`, `items.rs`, `apply/modules.rs` (đường quyết định và ánh xạ nằm rải ở đó); báo cáo mô phỏng #1631.
- **Kiểm đã chạy:** `tools/check_*.py`. Chưa chạy `cargo`, vì chưa có mã.
- **Môi trường:** `setup_env.sh` dừng ở bước tải Chromium vì mạng chặn `cdn.playwright.dev`; phần Rust, pnpm, Python đã dựng xong. Phiếu này không cần Chromium: dùng `--no-ui`.
- **Câu hỏi cho TL:** (1) Mệnh đề **mới** của gói trỏ hồ sơ đã gộp ở máy: từ chối thì tác giả không có mục nào để đổi lựa chọn. Đề xuất chỉ từ chối mục chọn **Lấy** đúng như phiếu ghi. (2) Hàng 1: gói giống hệt, tác giả chỉ Sao chép một mệnh đề không khác gì. Mục đó không nằm trong danh sách của xem trước; đề xuất chỉ nêu mục bị kéo bởi mục **đang có trong danh sách**, để nhập lại cùng gói vẫn ra 0 mục.
- **Đề xuất:** tách phiếu thành Phần 1 cùng hàng 3, 5 và một phiếu riêng cho hàng 1. Riêng phần đọc đã gần hết ngân sách một phiên.
- **Tiêu hao:** 1 phiên, ngữ cảnh cao nhất khoảng 200k; % hạn mức không đo được.
