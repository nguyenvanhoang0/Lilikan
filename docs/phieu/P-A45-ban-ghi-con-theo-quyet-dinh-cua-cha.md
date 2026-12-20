# P-A45 · Nhập gói: bản ghi không có dòng sổ đi theo quyết định của đối tượng cha

- **Tạo lúc** 2026-12-20 08:50 (UTC+07:00)
- **Ảnh hưởng đến** [P-M38](P-M38-codec-goi-doi-chieu-ban-dich.md) (nhập lại liên kết bản dịch, chuyển từ ca 8), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md) (nhập lại đích đăng, cờ mặc định), đường nhập của [P-A25](P-A25-nhap-goi-vung-tam-hoa-giai-va-ghi.md) và [P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md).
- **Bản sửa của** Không có. Mô phỏng P-M38 ([#438](https://github.com/nguyenvanhoang0/Lilikan/pull/438) câu 1, 2) chỉ ra: quyết định nhập gắn theo ID có dòng `objects`, còn `tr_sources` (M10) và các bảng `pub_*` (M9) không có dòng `objects`; `RestoreCodec::load` không nhận quyết định nào (`codecs.rs:95-99`), hòa giải tra `object_exists` luôn sai với các bản ghi này (`reconcile.rs:81`), nên nhập lại nạp chúng như mới (vỡ chỉ mục duy nhất) và Copy giữ nguyên `id` (trùng khóa chính). Chủ dự án đồng ý 20/12 08:46.

- **Làn** A · **Bước** Đợt 3 (3a) · **Cỡ** M · **Hạng** Cơ chế · **Trạng thái** dang_lam · **Nhận** linhLan22
- **Cần có trước** — ([P-A42](P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md) đã gộp 20/12, #453); **Mở khóa** P-M36

## Mục lục đọc

**5 mục · khoảng 1.100 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A45`; không mở cả tệp. Đọc đủ 5/5 mục trước khi sửa, ghi "Đã đọc 5/5" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/phieu/P-A42-nhap-goi-nap-ca-nhom-ban-ghi-mo-dun.md` | Bất biến | 30–36 | 191 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/package/codecs.rs` | dòng 85–105 | 85–105 | 107 |
| 3 | `crates/lilikan-core/src/foundation/n1_vault/import/reconcile.rs` | dòng 75–220 | 75–220 | 488 |
| 4 | `crates/lilikan-core/src/foundation/n1_vault/import/apply.rs` | dòng 435–476 | 435–476 | 156 |
| 5 | `crates/lilikan-core/src/foundation/n1_vault/import/mod.rs` | dòng 33–62 | 33–62 | 130 |

## Mục tiêu

Truyện A có Doc EN, phiên bản EN v2 gắn nguồn B1 (một dòng `tr_sources`, không có dòng `objects`). Sao lưu Truyện A; ở máy đổi nguồn EN v2 sang B2. Nhập lại gói: chọn «Lấy bản trong gói» cho Doc EN thì nhóm dòng của EN v2 theo gói, đúng một dòng `active = 1`; chọn «Giữ bản máy» thì bỏ dòng của gói; chọn «Sao chép» thì dòng nhận ID mới, trỏ bản sao, không trùng khóa chính. Hiện cả ba ca đều nạp dòng của gói như bản ghi mới.

## Bất biến

1. **Cha của bản ghi:** `RestoreCodec` thêm phương thức có mặc định cho biết đối tượng cha (loại, ID có dòng `objects`) của một bản ghi không có dòng `objects`, ví dụ `tr_sources` → Doc dịch, `pub_target` → Truyện. Mặc định không có cha: hành vi như hiện nay. Codec hiện có không phải sửa.
2. **Áp quyết định của cha:** cha `keep_local` hoặc bị bỏ → bản ghi con không vào nhóm nạp; cha chưa quyết định → như P-A25 (chờ quyết định của cha, không hỏi riêng con); cha `take_incoming` → con vào nhóm, và `load` nhận ngữ cảnh nhập cho biết những cha nào lấy bản gói, để codec thay nhóm dòng cũ của cha (ví dụ `tr_sources` chỉ có ở máy về `active = 0`; cờ mặc định đích của P-M36); cha mới ở kho đích → nạp như hiện nay.
3. **Sao chép:** con của cha được Copy nhận ID mới ổn định theo ánh xạ của lượt nhập; trường trỏ cha (và các ID theo cha) đổi sang bản sao qua `extend_copies` (`reconcile.rs:142-217`); các trường nguồn khác giữ nguyên.
4. Không đổi kiểu công khai `ImportRequest.decisions`; xem trước nêu bản ghi con dưới cha, không cần quyết định riêng. Biên nhận ghi theo cha.
5. Thử lại cùng `job_id` (P-A26) cho cùng kết quả.

## Bảng ca

Codec giả trong bộ thử có bản ghi con không có dòng `objects`, trỏ một Doc cha.

| # | Ca | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, cha `take_incoming` | nhóm dòng của cha theo gói; codec nhận ngữ cảnh; một dòng `active = 1` |
| 2 | Cha `keep_local` | con của gói bị bỏ, dòng ở máy giữ nguyên |
| 3 | Cha chưa quyết định | như P-A25, không ghi |
| 4 | Cha `copy` | con có ID mới ổn định, trỏ bản sao; không trùng khóa chính |
| 5 | Cha mới ở kho đích | con nạp như hiện nay |
| 6 | Codec không khai cha | hành vi như trước (hồi quy) |
| 7 | Như ca 1, thử lại cùng `job_id` sau ngắt | cùng kết quả |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/import/`, `package/codecs.rs` (phương thức có mặc định, ngữ cảnh nhập) và bộ thử bằng codec giả.

## Hợp đồng

Không đổi lệnh, không migration. Phương thức mới có mặc định. Cài cho M10 thuộc P-M38 (sau phiếu này hoặc phiếu nối tiếp), cho M9 thuộc P-M36.

## Miền hỗ trợ

MHT-02, MHT-05.

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [ ] Ca đỏ theo Bảng ca
- [ ] Cha, ngữ cảnh nhập, sao chép
- [ ] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [ ] Bảy ca của Bảng ca đạt, mỗi ca đỏ trước khi sửa.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.

## Không làm

Codec M9, M10 (P-M36, P-M38); giao diện xem trước.

## Bàn giao

- **Đã đọc** 12/12 mục bước + 5/5 mục phiếu và 1/1 mục Rust. Đọc thêm các mục Mục tiêu đến Không làm của P-A45 để lập kế hoạch, khung Bàn giao và quy tắc Phiếu Cơ chế trong `phieu-viec.md`, mẫu PR và dòng sở hữu N1 để xác nhận phạm vi. Đối chiếu các dòng tra cứu trong bốn danh mục cùng các đoạn xử lý lô, ánh xạ, xem trước, biên nhận, chữ ký codec và ca tiếp tục trong N1 để xác định chỗ dự kiến ca đỏ.
- **Đã xong** Nhận phiếu ở commit `fd3c603` và [nộp kế hoạch cho bảy ca](https://github.com/nguyenvanhoang0/Lilikan/pull/469#issuecomment-7880117926).
- **Kiểm** Cổng `bat-dau` và kiểm nhận trên GitHub đạt. Đã đọc quyết định trong phiếu và kiểm PR trước khi nộp kế hoạch. Phiên tiếp tục sẽ chạy ca đỏ, sửa bất biến và đối chiếu hành vi đã chốt.
- **Còn mở** Chờ «Xác nhận kế hoạch» trên PR #469 trước khi làm các ca và triển khai.
- **Tiêu hao** 1 phiên. Hạn mức 5 giờ trước → sau và ngữ cảnh cao nhất chưa có số đo.
- **Câu hỏi cho chủ dự án** Với biên nhận theo cha, đề xuất giữ dấu từng con nội bộ để tiếp tục lô P-A26. Với bản sao có nhiều tham chiếu, đề xuất chỉ đổi ID thuộc nhánh sao chép đã khai.
