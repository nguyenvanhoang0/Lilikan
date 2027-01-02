# P-K19 · Tìm hồ sơ bằng điều đã ghi trong hồ sơ, không chỉ bằng tên

- **Tạo lúc** 2026-12-29 22:50 (UTC+07:00)
- **Ảnh hưởng đến** Wiki, Tìm kiếm.
- **Bản sửa của** Không có. TL viết 29/12 theo [đối chiếu mục đích 22:12](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-29/2212-ho-so-wiki.md), MD-34. Đặc tả 09 xếp Cơ bản. TL sửa 30/12 theo [báo cáo định kỳ 15:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1530.md). TL sửa 31/12 theo [đối chiếu mục đích 6:11](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-31/0611-tim-kiem.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md). TL sửa 1/1 theo [báo cáo định kỳ 13:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-01/1330.md).

- **Làn** D · **Bước** Đợt 3 (7B) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng · **Trạng thái** cho_duyet · **Nhận** Hope23232
- **Cần có trước** — ([P-K08](P-K08-sao-luu-gop-lenh-bai-viet-cua-muc.md) đã gộp #1314) ([P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) đã gộp #1344) ([P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) đã gộp #1365) ([P-G02](P-G02-tim-y-bang-vai-tu-roi.md) đã gộp #1688); **Mở khóa** —

## Mục lục đọc

**4 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-K19`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m02_wiki/search.rs` | dòng 1–144 | 1–144 | 543 |
| 2 | `app/src/lib/features/wiki-browse/browse.ts` | dòng 1–60 | 1–60 | 265 |
| 3 | `docs/phieu/P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md` | dòng 40–70 | 40–70 | 643 |
| 4 | `docs/hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md` | dòng 474–478 | 474–478 | 119 |

## Mục tiêu

Nhớ có một nhân vật phụ «bị sẹo ở cổ tay» mà quên tên. Gõ «sẹo cổ tay» ở danh sách Wiki: ra đúng hồ sơ, kèm mẩu chữ khớp.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, cả không dấu | như Mục tiêu |
| 1b | «sẹo» ở tóm tắt, «cổ tay» ở bài của mục Ngoại hình | ra hồ sơ đó một lần |
| 1c | Hồ sơ Dùng chung mà Truyện đang dùng | ra khi tìm trong Truyện |
| 2 | Khớp tên và khớp nội dung cùng lúc | hai nhóm «Khớp tên» rồi «Khớp nội dung»; **trong mỗi nhóm** theo ô «Sắp xếp» của [P-F54](P-F54-danh-sach-wiki-tim-lai-duoc.md); «‹ 3 / 12 ›» đi đúng thứ tự đang hiện. Bên gộp sau nối |
| 3 | Chữ nằm trong tóm tắt, trường kiểu chữ, bài của mục, mục đang ẩn | bốn nơi đầu ra; mục ẩn thì ra kèm chữ «mục ẩn» |
| 2b | Ở danh sách Wiki gõ «Hạ» | ra Hạnh ngay từ phím thứ hai, như nay |
| 4 | Vừa sửa hồ sơ | ra theo bản mới khi chỉ mục bắt kịp; đang cập nhật thì nói |
| 5 | Hồ sơ ở Lưu trữ, đã gộp | không ra |
| 4b | Vừa tạo «Ông Bảy», chỉ mục đang cập nhật, gõ «Bảy» ở danh sách Wiki; Truyện tắt Wiki | vẫn ra theo tên; như danh sách nay |
| 6 | Chỉ mục dựng bằng bản trước, không sửa hồ sơ nào | tự dựng lại đúng một lần ở nền, rồi «sẹo cổ tay» ra |
| 7 | 5.000 hồ sơ, 18 mục | dưới 200 ms trên máy đo |
| 8 | Trang Tìm kiếm chung, gõ «ông Sáu» | có nhóm «Hồ sơ Wiki» trên dữ liệu thật; chọn hồ sơ có «Tìm chỗ nhắc tên và bí danh», ra cả đoạn chỉ gọi «chú Sáu» (MD-240) |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m02_wiki/search.rs`, `crates/lilikan-core/src/foundation/n5_search/projectors.rs` (số phiên bản nội dung, phiếu cho phép) và bộ thử; `src-tauri/src/wiki.rs`; `app/src/lib/bridge/`, `app/src/lib/features/wiki-browse/`, `app/src/lib/features/search/`, `app/src/lib/i18n/vi.json`, `app/tests/`; mô tả lệnh; tệp sinh.

## Hợp đồng

- Bộ chiếu thêm tóm tắt, giá trị trường kiểu chữ và bài của mục. Bài của mục cũng đang nằm ở nguồn `n3`: đọc cách P-B87 xử lý trước, không chiếu hai lần.
- Tách từ và luật «khớp đủ mọi từ» dùng chung hàm của [P-G02](P-G02-tim-y-bang-vai-tu-roi.md); «đủ từ» tính trên **cả hồ sơ**: lấy giao theo ID hồ sơ qua mọi nguồn. Nhãn ô tìm đổi thành «Tìm theo tên hoặc nội dung».
- Màn Tìm kiếm chung có nhóm «Hồ sơ Wiki» trên dữ liệu thật, cùng nguồn này.
- Hồ sơ Dùng chung đã nhận vào Truyện thì tìm trong Truyện phải ra (câu hỏi của #1365: nay lập chỉ mục ở Thư viện nên không ra). Ý Dùng chung là việc của [P-G02](P-G02-tim-y-bang-vai-tu-roi.md).
- **Một lệnh tìm hồ sơ** trả ID hồ sơ, nơi khớp, mẩu chữ khớp, dấu «mục ẩn» và trạng thái chỉ mục; danh sách Wiki và màn Tìm kiếm cùng dùng. Ở danh sách Wiki, tên và bí danh **vẫn lọc ngay tại màn** bằng `filterRows` như nay (khớp một phần của từ); lệnh chỉ **thêm** hồ sơ khớp nội dung vào sau. Tên lệnh nêu ở PR.
- **Ca 6:** app chỉ dựng lại chỉ mục khi tên nguồn hoặc phiên bản bộ phân tích đổi, nên chiếu thêm chữ mà giữ tên nguồn thì kho cũ không tự dựng lại. Mỗi bộ chiếu khai thêm số phiên bản nội dung; `source_set` ghi số này khi lớn hơn 1; Wiki lên 2.
- Ca 8 cần `aliases` của [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md): chưa gộp thì ẩn nút, không ghi «theo tên và bí danh»; bên gộp sau nối.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-08.
- **Ngoài miền:** tìm theo quan hệ, theo mốc; ảnh.

## Tiến độ

- [x] Ca đỏ theo Bảng ca
- [x] Phần chính
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 7 có số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách tìm bản văn.

## Bàn giao

- **Đã đọc** 4/4 mục phiếu, 1/1 mục Rust, 1/1 mục TypeScript. Ngoài mục lục: `n5_search/objects.rs`, `index.rs`, `query.rs` (phiếu dùng lại hàm của P-G02); `read_model.rs`, `section.rs` (cờ ẩn); `SearchPage.svelte`, `tauri-search.ts`.
- **Đã xong** Gõ «sẹo cổ tay» ở danh sách Wiki ra hồ sơ kèm câu khớp. Bộ chiếu Wiki thêm tóm tắt và trường kiểu chữ; bài của mục lấy từ nguồn `n3`. Kho cũ tự dựng lại chỉ mục một lần. Màn Tìm kiếm có nhóm «Hồ sơ Wiki» thật, mở được hồ sơ.
- **Điểm nối** Lệnh `wiki_profile_search { scope_id?, text, types?, limit? }` trả `items`, `total`, `index_updating`; mỗi mục có `place`, `hidden`, `excerpt`, `match_utf16`. N5: `SearchProjector::content_version`, `locate_objects`. Màn: `groupMatches` ở `browse.ts` giữ hai nhóm, P-F54 xếp trong từng nhóm. P-G08 gộp xong thì đặt `searchesAliases: true` ở `tauri-search.ts` để hiện «Tìm chỗ nhắc tên và bí danh».
- **Kiểm** Bảng ca và bộ thử ở thân PR #1887. Cầu mẫu và lõi chạy chung `app/tests/fixtures/p-k19/profile-search.json`. Ca màn mới 10/10.
- **Số đo** Bản release trên Linux, 5.000 hồ sơ, mỗi hồ sơ 18 mục có bài: «sẹo cổ tay» 9 ms, câu có một từ hay gặp và một từ hiếm 15 ms. Từ có ở mọi hồ sơ: «và» 1,0 giây, «chèo đò» 1,1 giây. Chưa đo trên Windows.
- **Ngoài phạm vi** `n5_search/objects.rs`, `positions.rs`, `mod.rs`: cần biết hàng nào khớp, và cách cũ đọc mọi hàng của 90.000 bài trước khi tìm. `sample-wiki.ts` nhận `wikiIndexLag` cho bộ thử.
- **Chưa có** Ca 8 phần «ông Sáu» ra cả đoạn gọi «chú Sáu»: chờ P-G08, nút đang ẩn. Nút «‹ 3 / 12 ›»: chờ P-F54.
- **Sửa vòng 1** (phiên 020023-10645) Chặn: `pnpm run lint` đỏ ở `WikiBrowseView.svelte`, thêm kiểu cho tham số. Ba mục Nên sửa: khóa nhóm cố định nên hàng giữ focus khi nội dung tới sau; tìm lỗi thì không nói «Không có hồ sơ khớp.»; kho chỉ đọc không báo đang cập nhật. Mỗi mục có một ca, đỏ trên mã cũ: `a focused row keeps its focus…`, `a failed search does not claim…`, `a_read_only_vault_never_says_it_is_catching_up`. Đã lấy `main`; luật RG-06 mới cấm hai thư mục tính năng gọi nhau nên dời `placeText` sang `lib/text/match-place.ts`, `Highlight` sang `lib/ui/basic/`.
- **Câu hỏi cho TL** 1) Từ có ở mọi hồ sơ («và») mất khoảng 1 giây; tên vẫn lọc ngay, nhóm nội dung tới sau. Có cần phiếu tối ưu không? 2) Trường đã ẩn khỏi từ điển cũng ghi «mục ẩn». Giữ không? 3) Truyện tắt Wiki thì màn Tìm kiếm không kể hồ sơ, trang Wiki vẫn tìm được. Đúng ý không?
- **Tiêu hao** Một phiên; không có số đo hạn mức.

### Chỗ lệch bản sao

- B1, B5 không có hai nhóm «Khớp tên», «Khớp nội dung», dòng chỗ khớp, nhãn «mục ẩn». [Nợ hình](../phat-trien/no-hinh/P-K19.md).
