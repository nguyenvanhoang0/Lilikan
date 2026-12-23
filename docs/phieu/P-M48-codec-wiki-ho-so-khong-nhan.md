# P-M48 · Codec Wiki: sao lưu và phục hồi hồ sơ không có nhãn loại

- **Tạo lúc** 2026-12-22 20:20 (UTC+07:00)
- **Ảnh hưởng đến** codec `m02_wiki` của [P-M34](P-M34-codec-goi-wiki.md), bộ nạp D03 của [P-M13](P-M13-nap-ho-so-wiki-tu-goi-v2.md), mọi lượt sao lưu của kho có Wiki; giao diện Wiki (P-B47, dự kiến) chỉ mở sau phiếu này.
- **Bản sửa của** Không có. Mục 🔴 P-M34 của PR #532 (báo cáo định kì 22/12 9:30) và câu hỏi còn lại ở Bàn giao [P-B42](P-B42-lenh-tauri-wiki.md). TL tái hiện 22/12 trên main `513510b`: một hồ sơ không nhãn làm `capture_package` trả `io.unreadable` ở cả phạm vi Truyện và Thư viện. Chủ dự án đồng ý mở phiếu 22/12 20:03. Sửa 22/12 (TL) theo mô phỏng #596, chủ dự án cho duyệt 22:47: thu hẹp ca 5, thêm ca 11, chỗ kiểm bản ghi D03, ca hồi quy.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Mô phỏng** #596 đã duyệt 22/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** — ([P-M34](P-M34-codec-goi-wiki.md), [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md) đã gộp); **Mở khóa** P-B47 (dự kiến)

## Mục lục đọc

**12 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M48`; không mở cả tệp. Đọc đủ 12/12 mục trước khi sửa, ghi "Đã đọc 12/12" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 222–270 | 222–270 | 189 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 20–165 | 20–165 | 355 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 24–104 | 24–104 | 247 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 294–331 | 294–331 | 104 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/restore.rs` | dòng 18–115 | 18–115 | 322 |
| 6 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 600 |
| 7 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 121–147 | 121–147 | 92 |
| 8 | `crates/lilikan-core/src/modules/m02_wiki/profile.rs` | dòng 237–270 | 237–270 | 131 |
| 9 | `crates/lilikan-core/src/modules/m02_wiki/restore/tests.rs` | dòng 287–310 | 287–310 | 78 |
| 10 | `crates/lilikan-core/src/modules/m02_wiki/package_tests.rs` | dòng 256–306 | 256–306 | 151 |
| 11 | `src-tauri/src/tests/wiki.rs` | dòng 181–223 | 181–223 | 115 |
| 12 | `docs/phat-trien/sqlite/workspace/m02_wiki/0001_khoi_tao.sql` | dòng 38–42 | 38–42 | 21 |

## Mục tiêu

Tác giả tạo hồ sơ «Cây cầu gãy» mà chưa gắn nhãn loại nào, cạnh hồ sơ Hạnh có nhãn Nhân vật. Sao lưu Truyện rồi phục hồi vào kho trống: có đủ hai hồ sơ, «Cây cầu gãy» vẫn không nhãn. Hiện nay chỉ một hồ sơ như vậy làm hỏng cả lượt sao lưu Truyện và Thư viện.

## Nguyên nhân

Nhãn là tùy chọn (P-M18). `capture.rs` ghi `profile_type` bằng `min(type_code)`, ra `null` khi hồ sơ không nhãn. `records.rs` và `restore.rs` lại khai `profile_type: String`, còn `Details::validate` và `verify_profile` đòi `types` chứa giá trị đó.

## Điểm nối

- Bản ghi `wiki_profile` codec 1; `load_wiki_profile` ghi hàng nhãn đầu tiên, `load_profile` ghi các nhãn còn lại.
- `create_profile` với `type_codes` rỗng và `set_profile_types` với danh sách rỗng (`profile.rs`) là hai đường tạo ra hồ sơ không nhãn.

## Bất biến

1. **Không nhãn là dữ liệu hợp lệ.** `profile_type` là `null` khi và chỉ khi `types` là mảng rỗng. Ví dụ: `null` kèm `[]` thì nhận; `null` kèm `["character"]` hoặc `"character"` kèm `[]` thì `io.unreadable`.
2. **Có nhãn thì như cũ.** `profile_type` vẫn là mã nhỏ nhất theo thứ tự chữ và nằm trong `types`. Đây là quy tắc lúc **chụp**; lúc nạp vẫn chỉ kiểm «nằm trong `types`» như cũ: `"location"` kèm `["character","location"]` vẫn nhận. Gói của hồ sơ có nhãn giống từng byte với trước phiếu; `codec_version` giữ 1.
3. **Thiếu trường khác với `null`.** Bản ghi không có khóa `profile_type` vẫn là `io.unreadable`. Bản ghi D03 cũ không có mảng `types` vẫn phải có `profile_type` là chuỗi. Kiểm tại một chỗ, trong `WikiProfileRecord::from_package_record`: nhận `null` chỉ khi bản ghi có khóa `types`. `Option<String>` mặc định của serde đọc thiếu khóa thành `None`, nên phải kiểm có khóa.
4. **Không tự gắn nhãn.** Nạp, nhập và phục hồi không thêm nhãn mặc định nào.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phạm vi Truyện | phục hồi đủ hai hồ sơ; «Cây cầu gãy» có 0 hàng `wiki_profile_types` |
| 2 | Hồ sơ không nhãn của Thư viện: sao lưu Thư viện; sao lưu Truyện có tham chiếu Dùng chung hồ sơ đó | như ca 1, cả hai phạm vi |
| 3 | Hồ sơ có nhãn, đã thêm ít nhất một mục, rồi bỏ hết nhãn bằng `set_profile_types` | sao lưu và phục hồi đạt; mục còn nguyên |
| 4 | Nhập gói của ca 1 vào kho chưa có; nhập lại lần hai | có hồ sơ, không nhãn; lần hai không báo khác |
| 5 | Kho có «Cây cầu gãy» đã gắn Địa điểm, nhập gói ca 1: chưa chọn; chọn Giữ bản kho | biên nhận của hồ sơ là `conflict.state` khi chưa chọn, `keep_local` khi giữ; cả hai lượt kho vẫn giữ nhãn Địa điểm |
| 6 | Bản ghi `null` kèm `["character"]`; `"character"` kèm `[]`; thiếu khóa `profile_type` | `io.unreadable` cả ba, không ghi |
| 7 | Gói D03 cũ chỉ có `wiki_profile` | nạp như P-M13 |
| 8 | Hồ sơ có hai nhãn | gói giống từng byte với trước phiếu |
| 9 | Hồ sơ không nhãn, trống cả tóm tắt, thân, ảnh bìa, không mục, không trường | sao lưu và phục hồi đạt |
| 10 | `wiki_profile_create` không nhãn rồi `vault_backup_now` qua IPC | một thế hệ hoàn chỉnh; phục hồi đọc lại `type_codes` rỗng |
| 11 | Bản ghi D03 cũ (không có mảng `types`) mang `profile_type: null` | `io.unreadable`, không ghi |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/package/` (`records.rs`, `load.rs`, `capture.rs` nếu cần), `restore.rs`, bộ thử của mô-đun, và một ca ở `src-tauri/src/tests/wiki.rs` (ca 10; ngoại lệ làn B, ghi lý do trong PR). Sửa kèm chú thích `///` của `from_package_record` và `load_wiki_profile`. Ca 10 được phép bỏ bốn dòng gắn nhãn trong `backup_keeps_aliases` (đang né đúng lỗi này) thay cho ca mới. Không sửa N1, không migration.

## Hợp đồng

Không lệnh mới, không mã lỗi mới. Bản ghi `wiki_profile` codec 1 nhận thêm `profile_type: null`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-13; kho có hồ sơ có nhãn và không nhãn lẫn nhau.
- Ngoài miền: bản app cũ hơn đọc gói có hồ sơ không nhãn (sẽ báo `io.unreadable`; app chưa phát hành).

## Tiến độ

- [x] Kế hoạch: không nộp, theo ngoại lệ của tự động II (lam-tu-dong.md mục 4)
- [x] Ca đỏ theo Bảng ca
- [x] Bản ghi, nạp, đối chiếu
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mười một ca của Bảng ca đạt; ca 1–5, 9, 10 đỏ trước khi sửa. Ca 6, 7, 8, 11 là ca hồi quy: mã cũ đã từ chối hoặc nhận đúng, viết trước để khóa hành vi.
- [x] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh. (PR #606, duyệt Đạt vòng 1, CI 5/5 sau một lần chạy lại Windows, gộp `43a2d0a` 23/12)

## Không làm

Bắt buộc nhãn khi tạo hồ sơ; đổi cách chọn nhãn chính; codec của mô-đun khác; «Lấy bản gói» cho hồ sơ Wiki đã có ở máy (chưa codec nào cài `load_import_with_replacements` của P-A48 nên N1 trả `conflict.state` với mọi hồ sơ, có nhãn hay không; phiếu riêng, chưa viết).

## Bàn giao

- **Đã đọc** 12/12 mục phiếu, 12/12 mục bước bắt đầu, 1/1 mục Rust. Đọc thêm `package/mod.rs` của M2 (đường `LegacyWikiCodec` đi qua cùng bộ kiểm) và phần đầu `package_tests.rs` (dùng lại fixture).
- **Đã xong** Hồ sơ không nhãn đi trọn vòng sao lưu, phục hồi và nhập, ở gói Truyện và gói Thư viện, không tự có nhãn. `from_package_record` là chỗ duy nhất phân biệt `null`, thiếu khóa và bản ghi D03. Gói của hồ sơ có nhãn giữ từng byte. `capture.rs` không phải sửa.
- **Kiểm** Bảy ca đỏ trước khi sửa (1–5, 9, 10), đều dừng ở `invalid type: null, expected a string`; ca 6, 7, 8, 11 là hồi quy. Bảng ca → bộ thử và kết quả bộ kiểm ở thân PR.
- **Chọn hẹp** `null` chỉ được nhận khi `types` là mảng rỗng, chặt hơn câu «có khóa `types`» ở Bất biến 3: `from_package_record` là hàm `pub`, bên gọi thẳng không qua bước kiểm chi tiết nên `null` kèm `["character"]` sẽ mất nhãn trong im lặng.
- **Sửa fixture** Kho đích của `package_tests.rs` nhận ID kho nguồn khi gói là gói Thư viện, vì N1 đòi hai ID bằng nhau.
- **Còn mở** «Lấy bản gói» cho hồ sơ Wiki (Không làm). Mở khóa P-B47.
- **Tiêu hao** 1 phiên; môi trường không có số đo hạn mức và đỉnh ngữ cảnh.

**Câu hỏi cho chủ dự án:** Không có.
