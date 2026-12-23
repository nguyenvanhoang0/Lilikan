# P-A54 · Gói mang đủ dòng sổ và nhóm Lưu trữ của đối tượng do codec kéo thêm

- **Tạo lúc** 2026-12-22 10:29 (UTC+07:00)
- **Ảnh hưởng đến** [P-M32](P-M32-codec-y-tuong-trong-goi.md) (#394), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md) (#546), codec Wiki của [P-M34](P-M34-codec-goi-wiki.md), sao lưu và phục hồi theo Truyện.
- **Bản sửa của** Không có. TL kiểm 22/12 10:20, chủ dự án đồng ý 10:28. Gộp hai việc đã chốt tách sang N1: Chặn B1 của #394 (20/12 16:53) và điểm 1 của #546 (22/12 09:18). Lỗi đã có trên main ở Wiki, tái hiện 22/12 ở `6ea2685`.

- **Làn** A · **Bước** Đợt 3 (3e) · **Cỡ** S · **Hạng** Cơ chế · **Dấu** Cơ chế (N1) · **Trạng thái** xong · **Nhận** Nam349256
- **Cần có trước** — ([P-A44](P-A44-doi-tuong-ngoai-goi-khi-nap.md), [P-A45](P-A45-ban-ghi-con-theo-quyet-dinh-cua-cha.md), [P-A48](P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md) đã gộp); **Mở khóa** [P-M32](P-M32-codec-y-tuong-trong-goi.md), [P-M36](P-M36-codec-goi-tien-do-dang-ky.md)

## Mục lục đọc

**4 mục · khoảng 1.300 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A54`; không mở cả tệp. Đọc đủ 4/4 mục trước khi sửa, ghi "Đã đọc 4/4" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `crates/lilikan-core/src/foundation/n1_vault/package/snapshot.rs` | dòng 120–335 | 120–335 | 767 |
| 2 | `crates/lilikan-core/src/foundation/n1_vault/import/parents.rs` | dòng 25–60 | 25–60 | 122 |
| 3 | `crates/lilikan-core/src/modules/m02_wiki/package/capture.rs` | dòng 55–130 | 55–130 | 230 |
| 4 | `docs/phieu/P-A48-nhap-goi-lay-ban-goi-cho-ban-ghi-mo-dun-doc-lap.md` | Bất biến | 24–30 | 197 |

## Mục tiêu

Truyện B dùng hồ sơ X của Thư viện, X trỏ tới hồ sơ Y cũng ở Thư viện, Y đã Lưu trữ. Sao lưu B rồi phục hồi vào kho mới: Y vẫn ở Lưu trữ, có đủ lượt Lưu trữ, và khôi phục Y bằng tay được. Hiện nay Y sống lại thành đang hoạt động, gói có 0 `archive_op`.

## Nguyên nhân

`capture` của codec trả thêm đối tượng ngoài `selection.objects`. `snapshot.rs` chỉ đưa `selection.objects` vào `collect_archive`, nên bỏ sót nhóm Lưu trữ của phần kéo thêm. Đối tượng mô-đun đang hoạt động cũng không có dòng `object` trong core, nên khi nhập, `declared_parent` báo `Missing import parent pub_target` dù cha nằm trong gói.

## Bất biến

1. **Nhóm Lưu trữ đi đủ.** Mọi đối tượng codec đã ghi vào gói mà đang ở Lưu trữ đều vào phép gom của `collect_archive`, cùng đủ gốc, thành viên và dòng sổ như đối tượng được chọn trực tiếp.
2. **Nhận diện theo (loại, ID).** ID ý tưởng và ID revision có thể trùng UUID (P-A43). Chỉ tính khi `objects.kind` khớp `kind` của bản ghi; ID trùng khác loại thì bỏ qua.
3. **Cha có dòng sổ.** Đối tượng mô-đun đang hoạt động, có dòng `objects` riêng và là cha của một bản ghi con trong gói thì có đúng một dòng `object` trong core, giữ ID, loại, phạm vi, vòng đời, giờ. Đã có qua nhóm Lưu trữ thì không ghi lần hai.
4. **Không mở rộng phạm vi.** Chỉ xét đối tượng codec đã ghi trong lượt này. Không thêm tham chiếu Dùng chung, không kéo thêm bản ghi mô-đun. Đích đăng của Truyện khác ở ngoài gói.
5. **Cùng giao dịch đọc** với lượt chụp. Đối tượng giữ chỗ và đã dọn giữ cách xử lý của P-A44.
6. **Vẫn từ chối gói thiếu cha.** Gói sửa tay bỏ dòng cha: `io.unreadable` như hiện nay. Gói cũ không có dòng sổ thêm vẫn đọc được như trước; `format_version` không đổi.

## Bảng ca

| # | Tình huống | Được |
|---|---|---|
| 1 | Ca ở Mục tiêu, bằng codec Wiki thật | Y `archived`, một `archive_op`, khôi phục Y được |
| 2 | Codec giả kéo thêm đối tượng P đã Lưu trữ cùng nhóm với Q | gói có nhóm đủ P và Q |
| 3 | ID kéo thêm trùng ID một đối tượng khác loại đang Lưu trữ | không gom nhầm |
| 4 | Codec giả: cha đang hoạt động có một con | core có đúng một dòng cha; phục hồi và nhập lần đầu đạt |
| 5 | Như ca 4, nhập lại với Giữ bản kho, Lấy bản gói, Sao chép | theo P-A45, P-A48 |
| 6 | Cha ở Truyện khác | không vào gói |
| 7 | Cha vừa là cha vừa ở nhóm Lưu trữ | một dòng, không trùng |
| 8 | Gói bỏ dòng cha; gói tạo trước phiếu này | `io.unreadable`; đọc được |
| 9 | Phạm vi `LibraryItem` | hành vi như trước phiếu |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/package/` (chụp, bộ thử), `crates/lilikan-core/src/modules/m02_wiki/package_tests.rs` (chỉ thêm ca 1). Cách N1 biết loại nào là cha khi chụp do kế hoạch chọn: `PackageCodec` hiện chưa khai cha (chỉ `RestoreCodec::import_parent` có), nên được thêm **một** phương thức mặc định cho `PackageCodec`; codec đang có không phải sửa.

## Hợp đồng

- Không lệnh, không migration, không mã lỗi mới. Dòng `object` thêm dùng đúng các trường đã có.
- Bản thử của TL (khoảng 25 dòng, gom theo `module_ids` trước `collect_archive`, không đẩy) làm xanh ca 1 và năm ca M9 đỏ của #546 trên main `6ea2685`; 417 ca của gói, nhập, dựng lại, M2, M9 đạt. Bản thử viết cứng loại `pub_target`, người làm không chép cách đó.

## Miền hỗ trợ

- Trong miền: MHT-02, MHT-05, MHT-10.
- Ngoài miền: sửa lại các gói đã sao lưu trước phiếu này (Y trong gói cũ vẫn thiếu nhóm Lưu trữ).

## Tiến độ

- [x] Kế hoạch (phiên đầu chỉ nộp kế hoạch)
- [x] Ca đỏ theo Bảng ca
- [x] Gom nhóm Lưu trữ và dòng sổ cha
- [x] Bộ kiểm đầy đủ, Bàn giao

## Nghiệm thu

- [x] Chín ca của Bảng ca đạt; ca 1–5 đỏ trước khi sửa, ca 6–9 có thể là ca hồi quy.
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh.
  - Để trống theo quy tắc tạm CI Windows (`docs/quy-trinh/duyet-pr.md` §1): CI 4/5 sau hai lần chạy lại, lượt cuối chỉ đỏ `b33_native_close_latency`. Chủ dự án cho gộp 22/12 18:19; PR #558 gộp `52b5723`.

## Không làm

Codec M1, M9 (thuộc #394, #546); so khớp trước nhập ([P-A55](P-A55-so-khop-truoc-nhap-va-id-nguon-khi-sao-chep.md)); sửa codec Wiki.

## Bàn giao

- **Đã đọc** 12/12 mục bước bắt đầu, 5/5 mục tiếp tục, 4/4 mục phiếu, 1/1 mục Rust. Đọc thêm yêu cầu và Bảng ca P-A54, mẫu PR, SO_HUU, chữ ký codec và archive, bộ thử gói, Wiki và nhập P-A44/P-A48 để dựng ca. Đọc snapshot/sql.rs để dùng lại truy vấn theo lô, import/apply/{children,modules}.rs để kiểm đường Replace và tools/{setup_env.sh,quick_check.py} để xử lý môi trường.
- **Đã xong** Cả hai điều kiện ở [PR #558](https://github.com/nguyenvanhoang0/Lilikan/pull/558#issuecomment-7941861194). (1) Đối chiếu loại và UUID đã chụp với sổ trong giao dịch đọc. Kiểm đúng gốc, nhóm, dòng sổ, Dùng chung, khôi phục Y bằng tay và các ca đối chứng. (2) PackageCodec::capture_parent mặc định không khai cha. Hai con chung cha có một dòng sổ. Kiểm phục hồi, nhập lần đầu, Giữ, Lấy và Sao chép trên kho riêng, thiếu cha với kê khai hợp lệ và đọc dạng gói cũ.
- **Kiểm** 9/9 ca, 14 phép thử đạt. Trên mã cũ 10 đỏ, 4 hồi quy xanh. Ca 8 báo đúng lỗi từ trước nhưng chưa có dòng cha để bỏ. Đạt fmt, Clippy, cargo test (1.684 đạt, 3 bỏ qua), kiểm SQLite, hợp đồng, mọi tools/check_*.py và pnpm check, lint, format:check. Bộ kiểm mục lục cảnh báo số dòng hoặc chữ cũ. Đã tự kiểm quyết định, ca đỏ, sửa tại bước chụp và hành vi đã chốt.
- **Còn mở** M9 nối khai báo cha tại #546. Không sửa gói cũ thiếu nhóm. Gói mẫu cố định trước A54 cho ca 8 để lượt bổ sung bộ thử.
- **Tiêu hao** 2 phiên. Không có số đo hạn mức 5 giờ trước → sau hoặc ngữ cảnh cao nhất.
- **Câu hỏi cho chủ dự án** Không còn.
