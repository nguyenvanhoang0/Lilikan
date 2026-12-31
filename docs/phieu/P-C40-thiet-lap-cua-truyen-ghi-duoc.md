# P-C40 · Ghi được thiết lập riêng của Truyện; hoàn tác đổi công cụ không bị chặn oan (lõi và lệnh)

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Cài đặt, Soạn thảo.
- **Bản sửa của** Không có. Gộp P-C37 vào phiếu này 30/12 17:00 để làm trong một PR (chủ dự án 30/12 16:50). Các phần làm lần lượt, mỗi phần một commit, đẩy lên một lần. Tách 30/12 từ [P-G24](P-G24-doi-ngon-ngu-tai-lieu.md) theo mô phỏng [#1375](https://github.com/nguyenvanhoang0/Lilikan/pull/1375). TL đã tra: `scope_settings` chỉ được ghi ở phiên bản mặc định và lúc nạp gói, không lệnh nào của tác giả ghi được. TL sửa 30/12 theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md). TL sửa 30/12 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1230.md). TL sửa 31/12 theo mô phỏng [#1539](https://github.com/nguyenvanhoang0/Lilikan/pull/1539). TL chốt 31/12 theo mô phỏng vòng 2 [#1552](https://github.com/nguyenvanhoang0/Lilikan/pull/1552).

- **Làn** C · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N6), Hợp đồng · **Mô phỏng** #1552 đã duyệt 31/12 · **Trạng thái** xong · **Nhận** Hope23232
- **Cần có trước** —; **Mở khóa** —

## Mục lục đọc

**10 mục · khoảng 2.400 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-C40`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n6_framework/configuration/module.rs` | dòng 85–202 | 85–202 | 425 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/received.rs` | dòng 15–104 | 15–104 | 279 |
| 3 | `crates/lilikan-core/src/foundation/n6_framework/configuration/local.rs` | dòng 140–221 | 140–221 | 335 |
| 4 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 279–291 | 279–291 | 270 |
| 5 | `docs/phat-trien/hop-dong/lenh_nen_v0.toml` | dòng 221–227 | 221–227 | 197 |
| 6 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tools.rs` | dòng 173–270 | 173–270 | 352 |
| 7 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tool_history.rs` | dòng 232–286 | 232–286 | 181 |
| 8 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tool_history.rs` | dòng 20–47 | 20–47 | 110 |
| 9 | `crates/lilikan-core/src/foundation/n6_framework/configuration/tool_history.rs` | dòng 162–186 | 162–186 | 70 |
| 10 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 54–70 | 54–70 | 155 |

## Mục tiêu

Viết một Truyện tiếng Anh: đặt ngôn ngữ mặc định của Truyện là «Tiếng Anh» một lần, Chương nào tạo sau đó cũng là tiếng Anh. Nay kho có sẵn chỗ lưu và lượt đọc đã theo, nhưng không lệnh nào ghi được, nên mọi Chương mới đều là tiếng Việt.

## Bất biến

1. Bản này chỉ nhận **`lang.default`**; mọi khóa khác trả `input.invalid`. Phiếu nào làm phần đọc của khóa nào thì mở khóa đó, kèm phép kiểm riêng: năm khóa trong danh mục nay chưa mã nào đọc, ghi được mà không đổi gì là nói sai.
2. Thiếu dòng là kế thừa: bỏ giá trị riêng thì về giá trị của cấp trên. Cấp trên của Truyện là bộ mặc định Truyện đã nhận lúc tạo, không phải giá trị Thư viện hiện tại. Chỉ nhận Truyện và Quyển, chưa nhận Thư viện.
3. Đổi thiết lập không chạm Chương, bản thảo đã có.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Đặt `lang.default` = `en` cho Truyện, tạo Chương, tạo bản thảo trong Truyện | cả hai là `en`; Chương cũ giữ nguyên |
| 2 | Đặt ở Quyển khác Truyện | Chương mới của Quyển theo Quyển |
| 3 | Bỏ giá trị riêng | về kế thừa; lượt đọc nói giá trị đến từ cấp nào |
| 4 | Khóa lạ, sai kiểu, ngoài tập giá trị, khóa nội bộ; thẻ ngôn ngữ sai dạng | `input.invalid`, không ghi |
| 5 | Giá trị bằng giá trị đang có; gửi lại cùng `op_id` | không ghi thêm, không sự kiện thứ hai |
| 6 | Truyện ở Lưu trữ; kho chỉ đọc | từ chối theo luật sẵn có |
| 7 | Sao lưu, phục hồi, nhập gói, Sao chép Truyện | đi theo như nay |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` và bộ thử; `src-tauri/src/configuration.rs`, `main.rs`; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (**một** lệnh `cfg_scope_set`, phiếu cho phép); loại sự kiện mới `scope.setting_changed` ở `danh_muc_ma.toml`; `crates/lilikan-core/src/common/` (phép kiểm thẻ ngôn ngữ); tệp sinh. Không migration. Cộng Phạm vi sửa của các phần sau.

## Hợp đồng

- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4): nêu lượt tạo Chương, bản thảo đọc `lang.default` ở đâu và mọi khóa sẽ ghi được qua lệnh này.
- `cfg_scope_set`: `Req` { `op_id`, phạm vi, `key`, `value` }, `value` là `null` thì bỏ giá trị riêng (như `cfg_local_set`); `Res` { `value`, `source` } như một mục của `cfg_scope_get`. Giá trị không đổi thì không ghi, không sự kiện.
- **Không** dùng lại sự kiện `scope.level_changed`: `tool_history.rs` gặp nội dung lạ ở loại đó thì chặn mọi lượt hoàn tác công cụ trước nó.
- Lượt đọc là `cfg_scope_get`, đã trả giá trị hiệu lực và nguồn.
- Phép kiểm dạng thẻ ngôn ngữ giống [P-G24](P-G24-doi-ngon-ngu-tai-lieu.md); đặt hàm ở `common/language.rs`, chỉ chép `is_well_formed`, **đúng tên và chữ ký** của #1487 đang chờ gộp; bên gộp sau giữ đủ các hàm của #1487 (đặt ở N3 thì thành phụ thuộc vòng: N3 đang đọc thiết lập từ N6).
- Màn đặt là một ô ở hộp «Ngôn ngữ…» của [P-F05](P-F05-menu-tai-lieu-du-lenh.md).
- Ý tưởng và bài hồ sơ tạo sau cũng theo ngôn ngữ này, vì cùng đọc `lang.default`; có một ca cho mỗi loại.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-06.
- **Ngoài miền:** màn Cài đặt của Truyện (đợt 6, câu 21 của chủ dự án); thiết lập theo máy.

## Phần 2 · Hoàn tác đổi công cụ: không bị chặn oan, không đè lượt đặt mức ở giữa (từ P-C37 cũ)

### Mục tiêu

Quyển bật riêng Quan hệ, rồi bật Hành trình viết; Truyện đổi sang Viết tự do. Hoàn tác Hành trình viết ở Quyển phải được: Wiki đã thiếu từ trước và lượt này không chạm tới nó. Nay lõi trả `conflict.state`.

### Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | hoàn tác được, chỉ đổi dòng của Hành trình viết |
| 2 | Hoàn tác làm **thêm** một mô-đun thiếu gốc | vẫn `conflict.state` |
| 3 | Bộ có mục tự chỉnh `wiki.relx`; đặt lại Quan hệ; `cfg_module_set` Quan hệ về Cơ bản; hoàn tác lượt đặt lại | `conflict.state`, mức vừa đặt còn |
| 4 | Như ca 3 nhưng đặt một mô-đun khác | hoàn tác được |
| 5 | Gửi lại lượt hoàn tác đã xong | thành công, không ghi thêm |

### Phạm vi sửa

`crates/lilikan-core/src/foundation/n6_framework/configuration/` (`tools.rs`, `tool_history.rs`) và bộ thử. Không đổi hợp đồng, không migration.

### Hợp đồng

- Kiểm mô-đun gốc khi hoàn tác: xét **từng cặp** (công cụ, gốc): chấp nhận gốc đã thiếu ở `turn.open_roots` **hoặc** ở hiện trạng. Không so cả tập, vì một công cụ có thể thiếu hai gốc từ hai nguồn.
- Lượt có `turn.kit`: chủ của các khóa tự chỉnh khác nhau giữa bộ cũ và bộ mới cũng tính là đã chạm. `KitStep` chỉ giữ ID, nên nạp bộ bằng `kit_by_id`; xét cả lượt đặt mức lẫn lượt đổi công cụ sau đó.

### Miền hỗ trợ

- Trong miền: MHT-05, MHT-06.
- **Ngoài miền:** chặn Quyển thiếu mô-đun gốc (TL chốt 29/12: không chặn, chỉ nêu).

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Phần 2
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Mọi ca của Bảng ca; ca 1, 3 đỏ trước khi sửa.
- [x] Phần 2: Năm ca đạt; ca 1, 3 đỏ trước khi sửa. 22 ca của P-C25 giữ nguyên kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  Chủ dự án chốt gộp theo ngưỡng 28/12 23:39: PR #1575 đã duyệt Đạt.

## Không làm

Giao diện.

## Bàn giao

- **Đã đọc:** 10/10. Đọc thêm trọn `tool_edit.rs`, `tool_rows.rs`, `kit.rs`, `scope.rs` (phiếu sửa đúng phần này) và `lib_chapter_create` ở `n2_library/chapter.rs` (ca đỏ trỏ vào).
- **Phần chính:** lệnh `cfg_scope_set`, mã ở `configuration/setting.rs`; chỉ nhận `lang.default` của Truyện, Quyển. Sự kiện `scope.setting_changed` mang `op_id`, `key`, `value`. `common/language.rs` chỉ có `is_well_formed`, đúng tên và chữ ký của #1487.
- **Phần 2:** hoàn tác xét từng cặp (công cụ, mô-đun gốc), nhận chỗ thiếu có trước lượt cũ hoặc đang thiếu sẵn. Lượt có đổi bộ thì mô-đun của khóa tự chỉnh đã khác cũng tính là đã chạm, với cả lượt đặt mức lẫn lượt đổi công cụ sau đó.
- **Kiểm:** kết quả từng lệnh và bảng ca → bộ thử ở thân PR.
- **Tệp ngoài danh sách:** `tests/import_package/config.rs` (ca 7) và `src-tauri/src/tests/wiki.rs` (mở hai hàm dựng cho ca IPC), đều là bộ thử.
- **Còn mở:** [P-F05](P-F05-menu-tai-lieu-du-lenh.md) nối màn. Chạm #1487 ở `common/language.rs`, `common/mod.rs`, `lenh_nen_v0.toml`, `danh_muc_ma.toml`: bên gộp sau giữ đủ hàm của #1487 và sinh lại tệp TS.
- **Tiêu hao:** 1 phiên; không đọc được % hạn mức.

**Câu hỏi cho TL** (đã chọn cách hẹp nhất):

1. Truyện có Chương cuối còn trống từ trước, tác giả đặt «Tiếng Anh» rồi thêm Chương: lõi mở lại Chương trống đó, vẫn là tiếng Việt (luật có sẵn của P-A59; Bất biến 3 nói không chạm Chương đã có). Bản thảo trống cũng vậy. Có cho tài liệu còn trống theo ngôn ngữ mới không?
2. Đặt đúng giá trị đang kế thừa vẫn ghi thành lựa chọn riêng, để cấp trên đổi sau không kéo theo. «Giá trị đang có» ở ca 5 được hiểu là dòng riêng của chính phạm vi đó. Đúng ý không?

**Đóng phiếu (TL, 30/12):** PR #1575 đã gộp vào `main` qua PR ghép #1598. Hai câu ở Bàn giao đã trả lời ở PR; ca gửi lại sau khi giá trị đổi ở P-F77 hàng 8m.
