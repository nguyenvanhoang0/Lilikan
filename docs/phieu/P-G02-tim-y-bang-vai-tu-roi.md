# P-G02 · Tìm ý tưởng bằng vài từ rời nhau

- **Tạo lúc** 2026-12-29 23:55 (UTC+07:00)
- **Ảnh hưởng đến** Ý tưởng.
- **Bản sửa của** Không có. Tách 29/12 từ Phần 2 của [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) theo mô phỏng [#1269](https://github.com/nguyenvanhoang0/Lilikan/pull/1269): khác chủ mã, và con trỏ trang không đổi thứ tự được. Nguồn: đối chiếu mục đích 29/12 21:12, MD-25. TL sửa 30/12 theo [báo cáo định kỳ 0:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0030.md), mục 2. TL sửa 30/12 theo [đối chiếu mục đích 22:17](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/2217-y-tuong.md). TL sửa 31/12 theo [báo cáo định kỳ 23:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/2330.md). TL sửa 31/12 theo [kiểm định mã 3:48](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-chat-luong-ma-nguon/bao-cao-chat-luong-ma-nguon/2026-12-31/0348.md). TL sửa 31/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/0630.md). TL sửa 31/12 theo mô phỏng [#1659](https://github.com/nguyenvanhoang0/Lilikan/pull/1659). TL sửa 31/12 theo mô phỏng [#1674](https://github.com/nguyenvanhoang0/Lilikan/pull/1674). TL sửa 31/12 theo [báo cáo định kỳ 19:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-31/1930.md).

- **Làn** A · **Bước** Đợt 3 (7A) · **Cỡ** M · **Hạng** Thường · **Dấu** Hợp đồng, UI/UX · **Mô phỏng** #1674 đã duyệt 31/12 · **Trạng thái** dang_lam · **Nhận** Hope23232
- **Cần có trước** — ([P-A88](P-A88-loc-y-theo-dich.md) đã gộp #1237) ([P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) đã gộp #1365); **Mở khóa** [P-K19](P-K19-tim-ho-so-theo-noi-dung.md)

## Mục lục đọc

**10 mục · khoảng 3.000 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G02`; không mở cả tệp. Đọc đủ 10/10 mục trước khi sửa, ghi "Đã đọc 10/10" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/modules/m01_idea/ideas.rs` | dòng 600–790 | 600–790 | 648 |
| 2 | `crates/lilikan-core/src/modules/m01_idea/review.rs` | dòng 107–134 | 107–134 | 87 |
| 3 | `crates/lilikan-core/src/modules/m01_idea/commands.rs` | dòng 275–341 | 275–341 | 268 |
| 4 | `crates/lilikan-core/src/modules/m01_idea/search.rs` | dòng 176–340 | 176–340 | 622 |
| 5 | `crates/lilikan-core/src/foundation/n5_search/analyzer.rs` | dòng 1–136 | 1–136 | 639 |
| 6 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 39–46 | 39–46 | 40 |
| 7 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 257–304 | 257–304 | 170 |
| 8 | `crates/lilikan-core/src/foundation/n5_search/matches.rs` | dòng 40–56 | 40–56 | 51 |
| 9 | `app/src/lib/features/ideas/ideas.ts` | dòng 70–150 | 70–150 | 270 |
| 10 | `app/src/lib/features/ideas/VaultIdeas.svelte` | dòng 120–160 | 120–160 | 175 |

## Mục tiêu

Ý ghi «Hạnh giấu lá thư trong mái chèo, định đưa cho ông Sáu.» Gõ «thư ông Sáu» thì ra ý đó. Nay chỉ ra khi gõ đúng một cụm liền nhau.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | «lá thư», «thư mái chèo», «thư ông Sáu», «la thu ong sau» | ra ý ở Mục tiêu |
| 2 | Một từ ở tiêu đề, một từ ở thẻ, một từ ở thân | ra: đủ từ tính trên **cả ý** |
| 3 | «"mái chèo"» trong dấu nháy kép; dấu nháy thiếu một bên | tìm nguyên cụm; coi như chữ thường |
| 4 | «thư ong» | xét dấu theo cả ô như nay: «ong» không khớp «ông» |
| 5 | Từ trùng; 50 từ hay gặp ở kho mười Truyện | bỏ từ trùng, dừng khi không còn ý nào; dưới 1 giây |
| 6 | Trang thứ hai của kết quả; vừa sửa một ý khi đang xem | không sót, không lặp: thứ tự vẫn theo giờ sửa |
| 7 | Lọc thẻ, vòng đời, Chương cùng lúc; mọi Truyện; lượt duyệt ý | cùng một luật, cùng tập kết quả |
| 7d | Trang Ý tưởng để mặc định «mọi nơi»: tìm từ hay gặp trong kho 20 triệu từ; vừa sửa ý mà chỉ mục chưa kịp | nhanh ngang khi lọc một Truyện, đo qua `idea_list`; không ra theo chữ cũ. Nay `index_hits` tự viết SQL vào bảng chỉ mục nên không được hưởng cách của P-C35 |
| 7b | Ô «Nơi dùng», lựa chọn mới «Chưa sử dụng» đứng ngay sau «Mọi nơi dùng» | xét **trong nơi đang đứng**: ở Thư viện thì mọi nơi dùng, ở một Truyện thì chỉ nơi dùng thuộc Truyện đó, đang lọc theo một Chương hay cảnh thì ý gắn ở đó mà chưa «Đã dùng» ở đó. Ý ghi lúc viết (gắn sẵn «Tham khảo») vẫn ra. «Chưa gắn» giữ như nay (MD-197) |
| 7c | Ý Dùng chung đã dùng ở Truyện A, tìm ở Truyện B | ra; tìm ở Truyện A thì không |
| 7e | Truyện tắt Ý tưởng: tìm theo tên, theo thẻ, theo vài từ rời | vẫn ra, ở Truyện đó và ở «mọi nơi» |
| 8 | Chỉ mục đang cập nhật | màn ghi «Đang cập nhật tìm kiếm…», không ghi «Không có mục khớp» |

## Phạm vi sửa

`crates/lilikan-core/src/modules/m01_idea/` (`search`, `ideas`, `commands`, `review`), `crates/lilikan-core/src/foundation/n5_search/` (hai hàm ở Hợp đồng) và bộ thử; mô tả `idea_list` ở `docs/phat-trien/hop-dong/lenh_nen_v0.toml` (phiếu cho phép); `app/src/lib/bridge/sample-ideas.ts`, `app/src/lib/features/ideas/` (`ideas.ts`, `VaultIdeas.svelte`, câu chữ), `app/tests/`; tệp sinh.

## Hợp đồng

- N5 chưa có hàm tách từ công khai: thêm một hàm nhỏ ở `n5_search/`, cùng luật chữ và số với chỉ mục, nhận cụm trong «"…"»; [P-K19](P-K19-tim-ho-so-theo-noi-dung.md) dùng lại. Lấy giao theo **ID ý**, không dùng `AND` của FTS vì tiêu đề, thẻ và từng đoạn là các hàng riêng.
- **Giữ thứ tự theo giờ sửa.** Cụm khớp nguyên không lên đầu: con trỏ trang chỉ giữ giờ sửa và ID, và danh sách ý thường ngắn.
- `IdeaListRes` thêm trạng thái chỉ mục. Khóa bỏ dấu đúng `bo_dau.py` phiên bản 1.
- Ý Dùng chung mà Truyện đang dùng cũng tìm ra bằng nhiều từ rời, cùng luật với [P-F12](P-F12-dung-y-cua-thu-vien-trong-truyen.md) ca 8b; thêm một ca.
- Ca 7d: thêm ở N5 một phạm vi «mọi nơi» nhận danh sách thân ý, bỏ `index_hits`. Nhánh tìm khi `idea.quick` tắt cũng đang dựa vào `index_hits`, còn N5 thì bỏ nguồn của mô-đun tắt: phạm vi mới nhận cờ «đọc cả khi mô-đun tắt», chỉ M1 dùng (ca 7e). Đặt cờ ở phạm vi mới hoặc ở một hàm riêng của N5, không thêm trường vào `SearchQueryReq` vì nhiều nơi dựng thẳng kiểu này.
- Dùng kiểu lọc theo danh sách Doc của [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md).
- Ca 7b: thêm giá trị lọc `unused` cạnh `none` ở `idea_list`, tách nhánh riêng khi có `target_id` (nay sẽ ra không dòng nào) (09 dòng 645, 16 dòng 159). A26 chưa vẽ lựa chọn này: ghi Chỗ lệch.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-08; 5.475 ý; Telex, VNI.
- **Ngoài miền:** màn Tìm kiếm toàn kho (giữ «cả cụm»); xếp hạng theo độ khớp.

## Tiến độ

- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 6, 7 đỏ khi bỏ riêng phần đó; ca 5 ghi số đo.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Đổi cách lập chỉ mục.

## Bàn giao

Điền trước khi mở PR.
