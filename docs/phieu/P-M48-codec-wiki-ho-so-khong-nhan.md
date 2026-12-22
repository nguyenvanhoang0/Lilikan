# P-M48 · Codec Wiki: sao lưu và phục hồi hồ sơ không có nhãn loại

- **Tạo lúc** 2026-12-22 20:20 (UTC+07:00)
- **Ảnh hưởng đến** codec `m02_wiki` của [P-M34](P-M34-codec-goi-wiki.md), bộ nạp D03 của [P-M13](P-M13-nap-ho-so-wiki-tu-goi-v2.md), mọi lượt sao lưu của kho có Wiki; giao diện Wiki (P-B47, dự kiến) chỉ mở sau phiếu này.
- **Bản sửa của** Không có. Mục 🔴 P-M34 của PR #532 (báo cáo định kì 22/12 9:30) và câu hỏi còn lại ở Bàn giao [P-B42](P-B42-lenh-tauri-wiki.md). TL tái hiện 22/12 trên main `513510b`: một hồ sơ không nhãn làm `capture_package` trả `io.unreadable` ở cả phạm vi Truyện và Thư viện. Chủ dự án đồng ý mở phiếu 22/12 20:03.

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-M34](P-M34-codec-goi-wiki.md), [P-M18](P-M18-wiki-tao-ho-so-ten-bi-danh-luu-tru.md) đã gộp); **Mở khóa** P-B47 (dự kiến)

## Mục lục đọc

**6 mục · khoảng 1.800 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-M48`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 222–270 | 222–270 | 189 |
| 2 | `crates/lilikan-core/src/modules/m02_wiki/package/records.rs` | dòng 20–165 | 20–165 | 355 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 24–104 | 24–104 | 247 |
| 4 | `crates/lilikan-core/src/modules/m02_wiki/package/load.rs` | dòng 294–331 | 294–331 | 104 |
| 5 | `crates/lilikan-core/src/modules/m02_wiki/restore.rs` | dòng 18–115 | 18–115 | 322 |
| 6 | `docs/phieu/P-M34-codec-goi-wiki.md` | Bất biến | 26–35 | 600 |

## Mục tiêu

Tác giả tạo hồ sơ «Cây cầu gãy» mà chưa gắn nhãn loại nào, cạnh hồ sơ Hạnh có nhãn Nhân vật. Sao lưu Truyện rồi phục hồi vào kho trống: có đủ hai hồ sơ, «Cây cầu gãy» vẫn không nhãn. Hiện nay chỉ một hồ sơ như vậy làm hỏng cả lượt sao lưu Truyện và Thư viện.

## Nguyên nhân

Nhãn là tùy chọn (P-M18). `capture.rs` ghi `profile_type` bằng `min(type_code)`, ra `null` khi hồ sơ không nhãn. `records.rs` và `restore.rs` lại khai `profile_type: String`, còn `Details::validate` và `verify_profile` đòi `types` chứa giá trị đó.

## Điểm nối

- Bản ghi `wiki_profile` codec 1; `load_wiki_profile` ghi hàng nhãn đầu tiên, `load_profile` ghi các nhãn còn lại.
- `create_profile` với `type_codes` rỗng và `set_profile_types` với danh sách rỗng (`profile.rs`) là hai đường tạo ra hồ sơ không nhãn.

## Bất biến

1. **Không nhãn là dữ liệu hợp lệ.** `profile_type` là `null` khi và chỉ khi `types` là mảng rỗng. Ví dụ: `null` kèm `[]` thì nhận; `null` kèm `["character"]` hoặc `"character"` kèm `[]` thì `io.unreadable`.
2. **Có nhãn thì như cũ.** `profile_type` vẫn là mã nhỏ nhất theo thứ tự chữ và nằm trong `types`. Gói của hồ sơ có nhãn giống từng byte với trước phiếu; `codec_version` giữ 1.
3. **Thiếu trường khác với `null`.** Bản ghi không có khóa `profile_type` vẫn là `io.unreadable`. Bản ghi D03 cũ không có mảng `types` vẫn phải có `profile_type` là chuỗi.
4. **Không tự gắn nhãn.** Nạp, nhập và phục hồi không thêm nhãn mặc định nào.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, phạm vi Truyện | phục hồi đủ hai hồ sơ; «Cây cầu gãy» có 0 hàng `wiki_profile_types` |
| 2 | Hồ sơ không nhãn của Thư viện, sao lưu Thư viện | như ca 1 |
| 3 | Hồ sơ có nhãn rồi bỏ hết nhãn bằng `set_profile_types` | sao lưu và phục hồi đạt |
| 4 | Nhập gói của ca 1 vào kho chưa có; nhập lại lần hai | có hồ sơ, không nhãn; lần hai không báo khác |
| 5 | Kho có «Cây cầu gãy» đã gắn Địa điểm, nhập gói ca 1, chọn Lấy bản gói | hồ sơ về không nhãn |
| 6 | Bản ghi `null` kèm `["character"]`; `"character"` kèm `[]`; thiếu khóa `profile_type` | `io.unreadable` cả ba, không ghi |
| 7 | Gói D03 cũ chỉ có `wiki_profile` | nạp như P-M13 |
| 8 | Hồ sơ có hai nhãn | gói giống từng byte với trước phiếu |
| 9 | Hồ sơ không nhãn, trống cả tóm tắt, thân, ảnh bìa, không mục, không trường | sao lưu và phục hồi đạt |
| 10 | `wiki_profile_create` không nhãn rồi `vault_backup_now` qua IPC | một thế hệ hoàn chỉnh |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/package/` (`records.rs`, `load.rs`, `capture.rs` nếu cần), `restore.rs`, bộ thử của mô-đun, và một ca ở `src-tauri/src/tests/wiki.rs` (ca 10; ngoại lệ làn B, ghi lý do trong PR). Không sửa N1, không migration.

## Hợp đồng

Không lệnh mới, không mã lỗi mới. Bản ghi `wiki_profile` codec 1 nhận thêm `profile_type: null`.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-13; kho có hồ sơ có nhãn và không nhãn lẫn nhau.
- Ngoài miền: bản app cũ hơn đọc gói có hồ sơ không nhãn (sẽ báo `io.unreadable`; app chưa phát hành).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Bản ghi, nạp, đối chiếu
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mười ca của Bảng ca đạt; ca 1–5, 9, 10 và vế `null` của ca 6 đỏ trước khi sửa, còn lại là ca hồi quy.
- [ ] Các lệnh kiểm ở mục Lệnh của `AGENTS.md` đạt và CI xanh.

## Không làm

Bắt buộc nhãn khi tạo hồ sơ; đổi cách chọn nhãn chính; codec của mô-đun khác.

## Bàn giao
