# P-G16 · Tìm kiếm: ra theo tên Chương, và «Hòa» với «Hoà» là một (lõi)

- **Tạo lúc** 2026-12-30 05:55 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm.
- **Bản sửa của** Không có. [Đối chiếu mục đích 30/12 5:15](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-doi-chieu-muc-dich/bao-cao-doi-chieu-muc-dich/2026-12-30/0515-tim-kiem.md), MD-94, MD-95. Gộp hai việc vì cùng phải dựng lại chỉ mục một lần. TL sửa 30/12 theo [báo cáo định kỳ 6:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0630.md), mục 7, 10.

- **Làn** C · **Bước** Đợt 5 (10-8) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N3, N7) · **Trạng thái** san_sang · **Nhận** —
- **Cần có trước** — ([P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) đã gộp #1344); **Mở khóa** [P-F43](P-F43-tim-kiem-chon-truyen-va-xem-doan-ke.md)

## Mục lục đọc

**6 mục · khoảng 1.600 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G16`; không mở cả tệp. Đọc đủ 6/6 mục trước khi sửa, ghi "Đã đọc 6/6" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/doc.rs` | dòng 90–150 | 90–150 | 209 |
| 2 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 158–214 | 158–214 | 252 |
| 3 | `crates/lilikan-core/src/foundation/n2_library/drafts.rs` | dòng 242–272 | 242–272 | 107 |
| 4 | `docs/phat-trien/sqlite/bo_dau.py` | dòng 1–41 | 1–41 | 248 |
| 5 | `docs/phieu/P-A49-doi-ten-va-dat-bia-truyen-quyen-chuong.md` | dòng 30–60 | 30–60 | 442 |
| 6 | `app/src/lib/editor/find-match.ts` | dòng 1–60 | 1–60 | 337 |

## Mục tiêu

Tác giả nhớ «Cầu Bến Gió» là tên một Chương: gõ vào Tìm kiếm thì Chương đó ra đầu tiên. Rà mọi chỗ nhắc nhân vật Hòa: ra đủ cả Chương gõ «Hoà» bằng bộ gõ cũ. Nay tên Chương không bao giờ ra, còn «Hòa» chỉ ra một nửa mà vẫn ghi số như đủ.

## Bất biến

1. **Bản văn không đổi một ký tự nào;** chỉ chỉ mục và câu tìm được quy về một dạng.
2. Vùng tô trỏ đúng chữ gốc, kể cả khi hai cách đặt dấu dài khác nhau.
3. Tìm không dấu cho kết quả như nay.
4. Kho cũ tự dựng lại chỉ mục **một** lần ở nền; trong lúc đó tìm vẫn ra kết quả từ chỉ mục cũ theo luật phân tích cũ, `updating` đúng. Công bố chỉ mục mới rồi mới đổi luật.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, có dấu và không dấu | như Mục tiêu |
| 2 | Đổi tên Chương; xóa tên; bản thảo thành Chương; Chương thành bản thảo | chỉ mục theo kịp, không cần lưu lại bài |
| 3 | Chương ở Lưu trữ; khôi phục | không ra; ra lại |
| 4 | òa/oà, óe/oé, úy/uý, có phụ âm đầu và cuối, chữ hoa, NFD | hai cách cùng ra |
| 5 | «quý», «quỳ», «giòa» và chữ có âm đệm `qu` | không bị quy nhầm sang chữ khác |
| 6 | Ctrl+F trong bài; tô vùng khớp; Thay | cùng luật; Thay chỉ đổi đúng vùng khớp, không đổi cách đặt dấu ở chỗ khác |
| 7 | Khớp tên và khớp nội dung cùng lúc | dòng khớp tên đứng đầu; số đoạn không đếm dòng khớp tên |
| 6b | Ctrl+F gõ dở «Hò» | vẫn thấy «Hòa», như nay: khớp khi chữ gốc **hoặc** chữ đã quy khớp |
| 7b | Chương có bản chính và bản dịch | một dòng khớp tên, chỉ từ Doc vai trò `main` |
| 8 | Tìm ngay sau khi nâng cấp, chỉ mục mới chưa dựng xong; kho chỉ đọc | ra như trước khi nâng cấp; kho chỉ đọc dùng mãi chỉ mục cũ, không trống |
| 9 | 3.000 Chương, dựng lại chỉ mục | thời gian ghi số đo, không chặn viết |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` và bộ thử; `docs/phat-trien/sqlite/bo_dau.py`, `bo_dau_mau.json`, `mau-tim/`, tham số `phien_ban_bo_phan_tich` (phiếu cho phép); `app/src/lib/editor/find-match.ts`, `app/src/lib/text/`; `app/tests/`; tệp sinh. Không đổi DDL của kho.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Phép quy đặt cạnh phép NFC ở bộ phân tích có dấu, cùng một bảng cho lõi và giao diện, có ca chuẩn chung. Đổi bộ phân tích thì tăng phiên bản và dựng lại theo Thiết kế SQLite §12.3. Cách của [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md) không áp được, vì `search_query` bỏ qua mọi chỉ mục khác phiên bản: giữ luật phiên bản 1 để đọc chỉ mục cũ tới khi chỉ mục mới được công bố.
- Đổi tên Chương đã phát `structure.updated`; bộ chiếu của Doc nghe thêm sự kiện đó, không thêm sự kiện mới.
- Tên Chương lấy ở `chapters.title`, không ở `docs.title` (P-A49 giữ trống).
- [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md), [P-G08](P-G08-tim-kiem-dem-du-va-tai-trang-ke.md) cùng sửa `query.rs`: bên gộp sau lấy `main`. Khớp tên hồ sơ trong bài (P-K05) theo cùng bảng: ghi vào Bàn giao để phiếu đó nhận.

## Miền hỗ trợ

- Trong miền: MHT-02; Telex, VNI; kho 20 triệu từ.
- **Ngoài miền:** sửa lỗi chính tả; tìm nhiều từ rời (chờ chủ dự án).

## Tiến độ

- [ ] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Phần chính
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2, 4 đỏ trước khi sửa.
- [ ] 17 ca chuẩn bỏ dấu và 52 câu hỏi mẫu đạt, không đổi kỳ vọng.
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Màn ([P-F32](P-F32-man-tim-kiem-noi-dung-phan-da-doc.md)).

## Bàn giao

Điền trước khi mở PR.
