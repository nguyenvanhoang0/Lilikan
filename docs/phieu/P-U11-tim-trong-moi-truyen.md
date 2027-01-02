# P-U11 · Tìm trong mọi Truyện một lượt

- **Tạo lúc** 2027-01-02 10:12 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, người có nhiều Truyện.
- **Bản sửa của** Không có. Chủ dự án chốt 2/1 10:07: tìm trong mọi Truyện có trước beta. Thiết kế: B5, «Toàn kho». TL sửa 2/1 theo mô phỏng [#1987](https://github.com/nguyenvanhoang0/Lilikan/pull/1987). TL sửa 2/1 theo [báo cáo định kỳ 10:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1030.md). TL chốt nốt 2/1 theo mô phỏng vòng 2 [#1997](https://github.com/nguyenvanhoang0/Lilikan/pull/1997). TL sửa 2/1 theo [báo cáo định kỳ 12:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2027-01-02/1230.md).

- **Làn** C · **Bước** Đợt 5 (trước beta) · **Cỡ** L · **Hạng** Cơ chế · **Dấu** Cơ chế (N5), Hợp đồng, UI/UX · **Mô phỏng** #1997 đã duyệt 2/1 · **Trạng thái** cho · **Nhận** —
- **Cần có trước** [P-U04](P-U04-tim-kiem-ra-nhap-roi.md); **Mở khóa** [P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md), [P-C30](P-C30-nghiem-thu-ung-vien-beta.md)

## Mục lục đọc

**11 mục · khoảng 5.900 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-U11`; không mở cả tệp. Đọc đủ 11/11 mục trước khi sửa, ghi "Đã đọc 11/11" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 33–130 | 33–130 | 496 |
| 2 | `app/src/lib/bridge/search.ts` | dòng 30–110 | 30–110 | 263 |
| 3 | `app/src/lib/features/search/scopes.ts` | dòng 1–41 | 1–41 | 195 |
| 4 | `docs/thiet-ke/van-ban/B5-Tim-toan-kho.md` | dòng 33–90 | 33–90 | 1.106 |
| 5 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 186–572 | 186–572 | 1.447 |
| 6 | `crates/lilikan-core/src/foundation/n5_search/matches.rs` | dòng 104–366 | 104–366 | 1.115 |
| 7 | `src-tauri/src/search/wire.rs` | dòng 20–145 | 20–145 | 340 |
| 8 | `crates/lilikan-core/src/foundation/n2_library/chapter.rs` | dòng 705–744 | 705–744 | 174 |
| 9 | `crates/lilikan-core/src/foundation/n2_library/story.rs` | dòng 394–446 | 394–446 | 289 |
| 10 | `app/src/lib/bridge/tauri-search.ts` | dòng 24–47 | 24–47 | 66 |
| 11 | `app/src/lib/bridge/tauri-search.ts` | dòng 124–245 | 124–245 | 420 |

## Mục tiêu

Nhớ đã viết cảnh «đò lật» mà không nhớ ở truyện nào. Chọn «Trong: Mọi Truyện», gõ «đò lật»: «4 đoạn trong 2 Truyện và 1 nháp», xếp theo từng Truyện, kèm cả nháp rời. Bấm thì mở đúng bài, đúng đoạn. Nay phải đổi ô «Trong» và tìm lại ở từng Truyện.

## Bất biến

1. Kết quả ở «Mọi Truyện» bằng đúng hợp kết quả của từng Truyện và của Thư viện: không sót, không lặp, số đếm khớp, khi chưa chạm trần đếm và trần số kết quả.
2. Truyện, Chương, bản thảo ở Lưu trữ không ra ở đây. Nay lõi chỉ xét trạng thái của bài và Chương, không xét của **Truyện**: phải xét thêm.
3. Phạm vi cũ (Truyện, Quyển, Chương, Thư viện) cho kết quả và tốc độ như trước phiếu này.
4. Tìm kiếm chỉ đọc; mở kết quả ở Truyện khác không làm mất chữ chưa lưu ở bài đang viết.

## Bảng ca

| # | Tình huống | Ngắt | Được |
|---|---|---|---|
| 1 | Ca ở Mục tiêu | — | như Mục tiêu |
| 2 | «Mọi Truyện» trong ô «Trong» | — | đứng cuối danh sách; **không** chọn sẵn; đã chọn thì nhớ tới khi chọn khác hoặc đóng app, như [P-U04](P-U04-tim-kiem-ra-nhap-roi.md) ca 7 |
| 3 | Thứ tự | — | nhóm theo Truyện, Truyện viết gần nhất trước, nháp rời là nhóm «Bản thảo độc lập»; trong nhóm như nay. Mỗi nhóm ghi số đoạn, gập được |
| 4 | Từ hay gặp: 1.400 đoạn ở mười Truyện | — | một Truyện đông không được chiếm hết 100 kết quả đầu: mỗi Truyện có khớp đều có ít nhất một kết quả, phần còn lại chia theo thứ tự viết gần nhất; hơn 100 Truyện thì lấy 100 Truyện viết gần nhất và nói rõ. Trần đếm tính **riêng từng Truyện**: nhóm chạm trần ghi «hơn 1.000 đoạn», tổng ghi «hơn…» khi có một nhóm như vậy. Trần này là một khóa ở `[tim]`, bắt đầu bằng 1.000; đo ở ca 13 không đạt thì hạ khóa và báo số đo, chữ «hơn N đoạn» đọc theo khóa. Như [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) |
| 5 | Truyện chưa đặt tên; hai Truyện trùng tên | — | «Truyện chưa đặt tên»; vẫn hai nhóm |
| 7 | Mở kết quả ở Truyện khác khi bài đang viết còn chữ chưa lưu; lưu lỗi | — | lưu xong mới chuyển; lỗi thì ở lại, báo như khi đổi bài |
| 8 | Quay lại từ kết quả | — | đúng chữ tìm, phạm vi, nhóm đang mở, chỗ cuộn |
| 9 | Không có kết quả trong một Truyện | — | nút «Tìm trong mọi Truyện» cạnh nút đã có |
| 10 | Kho chỉ có một Truyện và không có nháp rời | — | không hiện «Mọi Truyện» |
| 11 | Cất, lấy lại, xóa Truyện; thêm Chương giữa hai lượt tìm | — | lượt tìm sau đúng ngay |
| 12 | Đang dựng lại chỉ mục | app tắt giữa chừng | báo như nay |
| 13 | Mười Truyện, mỗi Truyện 3.000 Chương | — | đạt `tim_p95` ở kho 20 triệu từ (trên Linux ghi số, nghiệm thu trên Windows ở P-C30 như P-C35); ở 30.000 Chương thì ghi số đo, TL đặt mức sau; số câu SQL không theo số Truyện ở phần đếm; ghi số đo |
| 14 | Tìm–thay | — | không có ở phạm vi này |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/`, `crates/lilikan-core/src/foundation/n2_library/` (một hàm đọc) và bộ thử; `crates/lilikan-core/tests/large_vault/` (ca 13); các nơi dựng thẳng `SearchQueryReq`; `src-tauri/src/` (lệnh Tìm kiếm); `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (`search_query`: phạm vi mới, trường mới của kết quả; phiếu cho phép), `docs/phat-trien/sqlite/tham_so_mac_dinh.toml` (`[tim]`: `tran_dem_moi_truyen`, phiếu cho phép); `app/src/lib/bridge/`, `app/src/lib/features/search/`, `app/src/app/App.svelte`, `app/src/lib/i18n/`, `app/tests/`, một tệp mới của phiếu ở `docs/phat-trien/no-hinh/`; tệp sinh. Migration của Index chỉ khi chỉ mục hiện có không đủ nhanh, và phải nêu số đo.

## Hợp đồng

- Ca thử so với hợp của từng Truyện phải chạy lại khi [P-G57](P-G57-tim-dung-hoa-thuong-va-nhieu-tu-roi.md) gộp: để nó nhận cách tìm làm tham số.
- **Kế hoạch ghi ở thân PR, không dừng chờ duyệt** (`lam-tu-dong.md` §4).
- `SearchScope` thêm `All`. `SearchScope::context()` nay trả **một** ngữ cảnh: mọi nơi dựa vào nó phải đổi sang danh sách ngữ cảnh; kể ở Bàn giao từng nơi. Danh sách ngữ cảnh do N2 cấp bằng một hàm nhận kết nối: mọi Truyện đang dùng (Truyện viết gần nhất trước) và Thư viện.
- Mỗi kết quả đã có `context_id`; trả thêm, trong cùng ảnh chụp đọc, danh sách theo từng ngữ cảnh: số đoạn, số Chương, số bản thảo có khớp, và dấu đã chạm trần. Kết quả mang `chapter_id`, `volume_id`, `position_no`, `chapter_no` và tên Chương, để màn không phải đọc danh sách Chương của từng Truyện; hai số tính bằng `WINDOW` nên chỉ tính cho ngữ cảnh **có trong kết quả**, trong một câu.
- **`All` chỉ tìm chữ bản thảo** (nguồn `n3`), cả khi `source_parts` vắng; gửi nguồn khác thì `input.invalid`. Nhờ vậy không đọc công tắc của từng Truyện: bỏ `cfg_scope_get` ở phạm vi này. Ghi ngoại lệ đó ở mô tả `search_query`.
- Trả thêm tổng số ngữ cảnh có khớp: hơn số được liệt kê (100, hoặc `limit` nếu nhỏ hơn) thì màn nói «Đang hiện 100 truyện viết gần nhất trong 130 truyện có khớp».
- Phần mới của màn đặt ở tệp `.svelte.ts` riêng: `SearchPage.svelte` đã 1.729 dòng. Nút ở ca 9 đứng trong `.empty-actions`. Nhóm đang gập và chỗ cuộn (ca 8) thêm vào `SearchPreferences`.
- [P-U05](P-U05-chon-ngon-ngu-giao-dien.md) đã gộp thì thêm cả câu Anh.
- Màn không gọi N lần lệnh cũ rồi ghép: số đếm sẽ lệch ảnh chụp.
- [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md) (đếm đủ, tải trang kế) và [P-F39](P-F39-ket-qua-tim-mo-canh-chuong.md) sửa cùng chỗ: bên gộp sau lấy `main`; P-G08 chưa gộp thì «Theo Chương» ở phạm vi này dừng ở 100 kết quả đầu, có nói rõ.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05; 1.100 và 1.440 px; sáu chủ đề; 50 Truyện, 30.000 Chương.
- **Ngoài miền:** chọn một nhóm Truyện (Nâng cao, đợt 6); tìm–thay nhiều Truyện; tìm trong Lưu trữ; Mở nhanh nhiều Truyện; ý tưởng, cảnh và **hồ sơ Wiki** của Truyện khác (màn Tìm kiếm thật chưa nối hồ sơ Wiki; làm sau [P-K19](P-K19-tim-ho-so-theo-noi-dung.md)); tự dựng tiếp chỉ mục sau khi app tắt giữa chừng.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; một bộ thử so «Mọi Truyện» với hợp từng Truyện trên kho ngẫu nhiên (Bất biến 1).
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
- [ ] **Người kiểm:** thử trên kho có từ hai Truyện thật.

## Không làm

Việc ngoài các ca trên.

## Bàn giao

Điền trước khi mở PR.
