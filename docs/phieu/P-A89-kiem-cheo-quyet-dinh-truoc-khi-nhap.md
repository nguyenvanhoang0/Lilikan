# P-A89 · Nhập gói: lựa chọn chéo nhau bị từ chối trước khi ghi gì

- **Tạo lúc** 2026-12-29 16:00 (UTC+07:00)
- **Ảnh hưởng đến** nhập gói; [P-M86](P-M86-codec-goi-menh-de.md), [P-M96](P-M96-codec-goi-thang-bac-va-ky-nang.md).
- **Bản sửa của** Không có. Tách 29/12 (TL) theo mô phỏng [#1162](https://github.com/nguyenvanhoang0/Lilikan/pull/1162). TL thêm Phần 2 ngày 30/12 từ báo cáo duyệt [#1184](https://github.com/nguyenvanhoang0/Lilikan/pull/1184). TL sửa 31/12 theo mô phỏng [#1538](https://github.com/nguyenvanhoang0/Lilikan/pull/1538). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL sửa 31/12 theo mô phỏng [#1631](https://github.com/nguyenvanhoang0/Lilikan/pull/1631).

- **Làn** A · **Bước** Đợt 4 (8C) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #1631 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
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
| 9 | `crates/lilikan-core/src/modules/m02_wiki/package/incoming.rs` | dòng 160–190 | 160–190 | 147 |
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

`crates/lilikan-core/src/foundation/n1_vault/import/`, `n1_vault/package/codecs.rs` (một hàm mới ở codec, mặc định «không có gì để kiểm») và bộ thử. Cộng Phạm vi sửa của Phần 2, và `crates/lilikan-core/src/modules/m03_rel/package/` (TL thêm 31/12 19:36, [#1650](https://github.com/nguyenvanhoang0/Lilikan/pull/1650)).

## Hợp đồng

- Codec nhận tập quyết định theo loại và ID, bản ghi của gói, và đường đọc kho; trả ID mục chặn hoặc không.
- Phần 1 dựng hàm và kiểm bằng codec thử. Codec thật nối ngay ở phiếu này là M3 (ca ở Mục tiêu và cây kỹ năng, TL thêm 31/12 19:36) và M6 (Phần 2, hàng 5); M10 và phần còn lại ghi ở Bàn giao để TL viết phiếu nối.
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
- Phạm vi thêm: `n1_vault/import/` (cả `apply/`), `m06_prop/package/` và `m02_wiki/package/` (hàng 5, một hàm), `ImportItem` và tệp sinh; bộ thử. Hàng 2, 4, 6 và phần nhập lại gói có lượt gộp đã tách sang [P-G46](P-G46-nhap-goi-ket-qua-dung-o-codec.md).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Phần 2: hàng 1, 3, 5, mỗi hàng một ca đỏ trước khi sửa. Hàng 1 tính từ mục có trong danh sách xem trước, xem câu hỏi 2.
- [x] Mọi ca của Bảng ca đạt; ca 1, 5 đỏ trước khi sửa.
- [ ] Bộ thử nhập gói sẵn có đạt, không sửa kỳ vọng.
  Mục còn lại theo báo cáo duyệt, không chặn gộp (PR #1650 đã duyệt Đạt).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1650 đã duyệt Đạt.

## Không làm

Giao diện; phục hồi.

## Bàn giao

- **Đã đọc 11/11.** Đọc ngoài mục lục vì là chính chỗ sửa: `reconcile.rs` và thư mục con, `items.rs`, `apply/modules.rs`, `apply/children.rs`, `m03_rel/package/progress.rs`.
- **Đã xong:** N1 kiểm mọi lựa chọn với nhau ngay trước lô đầu và mỗi lần chạy tiếp (`import/apply/choices.rs`). Mục chặn trả `conflict.state`, `detail` là ID, `fields[0]` là `<loại>:<ID>` với `missing_record` như P-M96. M3 (hệ bậc, cây kỹ năng) và M6 (hồ sơ đã gộp ở máy) đã nối. Hai ý chung Doc bị từ chối trước khi chép chữ. `ImportItem` có `pulled_by` (`import/reconcile/pulls.rs`).
- **Điểm nối:** `RestoreCodec::missing_choice` (cần phần của mục khác), `refused_target` cùng `asks_target_owners` (đích đã gộp). Mặc định không kiểm gì.
- **Hàng 3 giữ mã `io.unreadable`** của P-K11, vì bộ thử sẵn có khóa mã đó và phiếu cấm sửa kỳ vọng.
- **Mục bị kéo** nằm ở danh sách riêng `pulled_items`, mỗi mục có `pulled_by`. Để chung vào `items` thì bốn ca cũ của Timeline (`items.len()` bằng 1) phải đổi kỳ vọng, và màn hiện tại sẽ hỏi cả mục giống hệt. Cạnh của Lịch và Timeline đủ ở các ca đã thử.
- **Ngoài phạm vi:** một trường ở `src-tauri/src/import_export.rs` để `pulled_items` tới được giao diện; dữ liệu mẫu khớp kiểu sinh ở `app/src/lib/bridge/sample-import.ts` và `app/tests/import-package.spec.js`.
- **Kiểm:** fmt, clippy, bộ kiểm Python, kiểm giao diện đạt; ca màn nhập 20/20. `cargo test` tại máy chỉ đỏ ba ca `p_c13_…` vì chạy bằng root, đạt khi chạy bằng người dùng thường. Chưa chạy trên Windows, chờ CI.
- **Đo ca 6** (bản debug): kiểm 5.000 bản ghi thêm 0,16 giây trên 4,1 giây.

**Còn mở**

- M6 còn một lựa chọn chéo khác, do phiên 311423-23228 nêu: Lấy «Ai đốt ghe», Giữ «Chìa khóa» khi máy thiếu đáp án được ngụ ý. Chưa nối và chưa thử ở đây; điểm nối là `missing_choice`.
- M10, và M3 khi một lần giữ bậc đã sang người khác (Lấy người này, Giữ người kia): vẫn từ chối ở lô mô-đun, vì bộ thử sẵn có khóa câu lỗi cũ.
- Màn nhập chưa đọc `pulled_items`, nên tác giả chưa thấy mục bị kéo và lượt nhập vẫn báo `conflict.state` như trước. P-E28 đã đóng nên cần phiếu mới.

**Câu hỏi cho TL**

1. Mệnh đề **mới** của gói trỏ hồ sơ đã gộp ở máy vẫn nhập được; chỉ từ chối mục chọn Lấy, đúng chữ của phiếu. Có cần chặn cả mục mới không?
2. Chỉ Sao chép một mệnh đề **giống hệt** thì xem trước vẫn 0 mục và lượt nhập vẫn báo `conflict.state`. `pulled_by` chỉ tính từ mục đang có trong danh sách, để nhập lại cùng gói vẫn ra 0 mục. Đồng ý không?

- **Tiêu hao:** 2 phiên; % hạn mức không đo được.

**Đóng phiếu (TL, 1/1):** PR #1650 đã gộp vào `main` qua PR ghép #1735. Lựa chọn nhập gói được kiểm chéo trước khi ghi. Phần Mệnh đề, Bản dịch và màn nhập: P-G76.
