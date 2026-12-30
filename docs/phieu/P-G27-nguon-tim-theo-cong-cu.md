# P-G27 · Tắt một công cụ thì Tìm kiếm không trả nội dung của công cụ đó (lõi)

- **Tạo lúc** 2026-12-30 10:45 (UTC+07:00)
- **Ảnh hưởng đến** Tìm kiếm, Bộ công cụ.
- **Bản sửa của** Không có. Tách 30/12 từ [P-F55](P-F55-truyen-moi-bat-san-duyet-nhanh.md) ca 5 theo [báo cáo định kỳ 9:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/0930.md). Mô phỏng [#1362](https://github.com/nguyenvanhoang0/Lilikan/pull/1362) đã thấy: tắt «Ghi ý nhanh» thì Tìm kiếm chung vẫn trả ý.

- **Làn** B · **Bước** Đợt 3 (dọn lỗi) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N5) · **Trạng thái** xong · **Nhận** —
- **Cần có trước** [P-B87](P-B87-dang-ky-nguon-tim-y-tuong-va-wiki.md); **Mở khóa** —

## Mục lục đọc

**3 mục · khoảng 1.200 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-G27`; không mở cả tệp. Đọc đủ 3/3 mục trước khi sửa, ghi "Đã đọc 3/3" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n5_search/query.rs` | dòng 1–125 | 1–125 | 454 |
| 2 | `crates/lilikan-core/src/foundation/n6_framework/configuration/scope.rs` | dòng 1–60 | 1–60 | 236 |
| 3 | `docs/phat-trien/sqlite/danh_muc_ma.toml` | dòng 86–116 | 86–116 | 484 |

## Mục tiêu

Truyện A tắt Wiki. Tìm «Hạnh» trong Truyện A: chỉ ra các đoạn của bản thảo. Bật lại Wiki thì hồ sơ Hạnh lại có trong kết quả ngay, không phải chờ dựng chỉ mục.

## Bất biến

1. Nguồn có trả kết quả hay không theo tính năng **hiệu lực** của phạm vi đang tìm, xét lúc tìm; chỉ mục không đổi khi bật tắt.
2. Bản thảo luôn tìm được.
3. Số kết quả, trang và trạng thái «còn nữa» đếm sau khi đã lọc.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu | như Mục tiêu |
| 2 | «Ghi ý nhanh» (`idea.quick`) tắt, «Duyệt nhanh» còn bật | không trả ý |
| 3 | Tìm trong Quyển đặt khác Truyện | theo Quyển |
| 4 | Tìm trong Thư viện, mỗi Truyện một mức | hồ sơ, ý của Truyện đang tắt không ra; của Truyện đang bật vẫn ra |
| 5 | Hỏi thẳng một nguồn đang tắt | danh sách trống kèm dấu nguồn đang tắt, không phải lỗi |
| 6 | 20 Truyện, 5.000 kết quả | số câu SQL không theo số kết quả |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n5_search/` (`query.rs`, chỗ khai nguồn) và bộ thử; phần khai nguồn ở `m01_idea/`, `m02_wiki/` thêm tên tính năng. Không lệnh mới, không bảng mới.

## Hợp đồng

- **Phiên đầu chỉ nộp kế hoạch.** Mỗi nguồn khai một mã tính năng; N5 hỏi N6 mức hiệu lực, không import mô-đun.
- [P-C35](P-C35-tim-tu-hay-gap-tren-kho-lon.md) hẹn nhóm kết quả đầu trong 200 ms ở kho lớn: đo lại sau khi thêm phép lọc.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-08.
- **Ngoài miền:** xóa dữ liệu của công cụ đang tắt.

## Tiến độ

- [ ] Kế hoạch
  (TL 30/12: đóng không sửa mã, lý do ở Bàn giao)
- [ ] Ca đỏ theo Bảng ca
  (TL 30/12: đóng không sửa mã, lý do ở Bàn giao)
- [ ] Phần chính
  (TL 30/12: đóng không sửa mã, lý do ở Bàn giao)
- [ ] Bộ kiểm đầy đủ, Bàn giao
  (TL 30/12: đóng không sửa mã, lý do ở Bàn giao)

## Nghiệm thu

- [ ] Mọi ca của Bảng ca; ca 1, 2 đỏ trước khi sửa.
  (TL 30/12: đóng không sửa mã, lý do ở Bàn giao)
- [ ] Các lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  (TL 30/12: đóng không sửa mã, lý do ở Bàn giao)

## Không làm

Giao diện.

## Bàn giao

**Đóng phiếu (TL, 30/12), không sửa mã:** theo [báo cáo định kỳ 11:30](https://github.com/nguyenvanhoang0/Lilikan/blob/bao-cao-dinh-ky/bao-cao-dinh-ky/2026-12-30/1130.md), mục 11. Lõi đã bỏ kết quả của mô-đun đang tắt, có sẵn ca `registered_disabled_module_is_indexed_but_hidden`; Bộ công cụ không tắt riêng được `idea.quick`; tìm cả kho để sau. Khi cho tắt từng tính năng hoặc tìm cả kho thì viết phiếu mới.
