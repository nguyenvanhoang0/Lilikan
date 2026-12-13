# P-A17 · Dựng lại SQLite trống và thư mục kho

- **Làn** A · **Bước** Đợt 2 (2b) · **Cỡ** M · **Hạng** Cơ chế · **Dấu** Cơ chế (N1, N8) · **Trạng thái** dang_lam · **Nhận** Codex (@nguyenvanhoang0)
- **Cần có trước** [P-A15](P-A15-chup-bo-tep-va-hop-dong-bo-tep.md) (bộ đọc gói), [P-D03](P-D03-mau-vong-sqlite-bo-tep.md) (gói mẫu và đáp án độc lập), [P-A21](P-A21-he-tep-gia-lap-loi-cho-bo-thu-rust.md), [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md); **Mở khóa** P-A18, P-C13, P-B22 (nút Chỉ chỗ mới), P-B24

## Mục lục đọc

**7 mục · khoảng 6.700 chữ.** In đúng các phần này bằng `python3 tools/check_phieu_doc.py --print P-A17`; không mở cả tệp. Đọc đủ 7/7 mục trước khi sửa, ghi "Đã đọc 7/7" vào Bàn giao.

| # | Tệp | Mục | Dòng | Chữ |
|---|---|---|---|---|
| 1 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | 7.4. Nhập, sao chép và tương thích | 602–619 | 725 |
| 2 | `docs/hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md` | N1 · Nhiều bản sao dữ liệu | 624–667 | 2.398 |
| 3 | `docs/phieu/P-A15-chup-bo-tep-va-hop-dong-bo-tep.md` | Bất biến | 26–39 | 563 |
| 4 | `docs/phieu/P-D03-mau-vong-sqlite-bo-tep.md` | Nội dung cần làm | 32–39 | 262 |
| 5 | `docs/phieu/P-T01-pr-tep-dung-chung-cho-chuoi-sao-luu-tim-xuat.md` | Bàn giao › khối Quyết định 11/12 (TL, chủ dự án đồng ý) | 87–94 | 180 |
| 6 | `docs/phieu/P-B22-man-chua-mo-kho-theo-a19.md` | Đã chốt (11/12 chiều, sửa 12/12 theo duyệt vòng 1 của #154, TL) | 33–41 | 392 |
| 7 | `src-tauri/src/vault.rs` | toàn tệp | 1–539 | 2.214 |

Ngoài bảng: sau khi P-A15, P-D03, P-A21 gộp, đọc Bàn giao của ba phiếu đó; `docs/phat-trien/hop-dong/lenh_nen_v0.toml` dòng `vault_rebuild_folder`, `vault_folder_relink`, `vault_backup_restore`; mã lỗi `vault.id_mismatch`, `vault.format_newer`, `io.unreadable`.

## Mục tiêu

Từ một bộ tệp đã chụp, lõi dựng lại `workspace.sqlite3` **trống** thành kho đầy đủ ở vùng tạm, xác thực, rồi mới đăng ký kho; và khi thư mục kho bị dời ngoài app, nối lại hoặc dựng lại thư mục từ bản làm việc. Vòng SQLite → bộ tệp → SQLite trống giữ nguyên nội dung, ID, revision, mốc, quan hệ và byte ảnh. Kiểm bằng: dựng từ gói mẫu của P-D03 ra đúng các ID, `content_key` và hash trong ví dụ round-trip.

## Bất biến

1. **Dựng ở vùng tạm, xác thực, rồi đăng ký.** Kho chỉ vào sổ đăng ký kho (MHT-05) sau khi bản dựng qua kiểm ID, đối soát hash, cấu hình, đầu và mốc, quyền đọc. Ví dụ: lỗi ở bước kiểm → không có mục mới trong sổ, vùng tạm được dọn.
2. **Đủ hoặc không.** Thiếu căn cứ hay byte bắt buộc trong phạm vi thì cả lượt thất bại (`io.unreadable`, `detail` ghi hash thiếu), không dựng nửa kho. Ví dụ: gói thiếu 1 ảnh → không kho mới.
3. **Giữ ID và mốc theo manifest.** Dùng đúng ID và mốc của gói; mỗi ID và mỗi byte theo hash vào một lần. Gói Truyện v2 không có `vault_id` được cấp ID kho cho đúng lượt phục hồi. Ví dụ: gói có 4 revision, 3 khóa nội dung, mốc 3 → SQLite có đúng 4 revision, 3 blob, đọc mốc 3.
4. **Phiên bản chưa hiểu thì dừng, không ghi.** Gói hoặc kho có dữ liệu bắt buộc ở phiên bản chưa hiểu → `vault.format_newer`, không ghi gì. Ví dụ: `format_version` 3 → từ chối.
5. **Chỗ kho: kiểm mã kho trước khi nối.** Thư mục được chọn có mã kho trong kê khai khác kho đang mở → `vault.id_mismatch`, không nối, không ghi. Ví dụ: chọn thư mục của kho B cho kho A → từ chối.
6. **Nối lại rồi lập lại chỉ mục.** Chỉ chỗ mới đúng kho: nối, ghi đích mới, lập lại chỉ mục qua con trỏ N5; thư mục cũ không bị xóa. Ví dụ: kho dời từ `D:\Viết` sang `E:\Viết` → sau khi chỉ chỗ mới, mở kho đọc mốc cũ và Index bắt kịp.
7. **Dựng lại thư mục kho từ bản làm việc không mất dữ liệu.** Từ SQLite tạo lại bộ tệp kho ở thư mục mới; thư mục mới đã có nội dung thì từ chối. Ví dụ: thư mục `E:\Viết` còn rỗng → dựng đủ; đã có tệp lạ → `conflict.state`, không ghi.
8. **Gửi lại cùng `job_id` không nhân đôi.** Ví dụ: ngắt sau khi đăng ký kho → chạy lại nhận ra kho đã đăng ký, không tạo kho thứ hai.

## Bảng ca

| # | Thao tác | Biên / sự kiện | Kết quả bắt buộc |
|---|---|---|---|
| 1 | Dựng từ gói mẫu P-D03 `goi-truyen` | không ngắt | Kho mới có đúng các ID, `content_key`, hash của ví dụ round-trip |
| 2 | Như 1 | Ngắt giữa lúc nạp nội dung | Không mục sổ mới; vùng tạm dọn; chạy lại ra kho đúng |
| 3 | Như 1 | Ngắt sau xác thực, trước đăng ký | Chạy lại đăng ký đúng một lần |
| 4 | Như 1 | Ngắt sau đăng ký, trước báo kết quả | Chạy lại cùng `job_id` nhận kho đã có, không kho thứ hai |
| 5 | Gói thiếu 1 ảnh (`hong/thieu-1-anh`) | không ngắt | `io.unreadable`; không kho |
| 6 | Gói `format_version` 3 (`hong/format-version-3`); ca kề phiên bản 1 | không ngắt | V3: `vault.format_newer`; v1: `io.unreadable`. Cả hai không ghi đích, vùng tạm hay sổ |
| 7 | Gói có codec lạ `xyz` | không ngắt | Dựng phần hiểu được; giữ nguồn codec lạ nguyên vẹn; báo `xyz` chưa hỗ trợ |
| 8 | Chỉ chỗ mới đúng kho | không ngắt | Nối, ghi đích mới, Index bắt kịp; thư mục cũ nguyên |
| 9 | Chỉ chỗ mới sai kho | không ngắt | `vault.id_mismatch`; không ghi |
| 10 | Dựng lại thư mục kho vào thư mục rỗng | không ngắt | Bộ tệp đủ; đối soát hash khớp |
| 11 | Dựng lại thư mục vào thư mục có tệp lạ | không ngắt | `conflict.state`; không ghi |
| 12 | Đích đầy hoặc khóa (**P-A21**) | giữa lúc ghi | Đầy: `io.disk_full`; khóa hết ngân sách: `op.timeout` (`share_violation`) theo P-A23; không mục sổ; kho nguồn nguyên |
| 13 | Tiến trình B cố dựng vào cùng thư mục khi A đang dựng | lúc bắt đầu | B nhận `vault.locked` |
| 14 | Toàn Thư viện: gói 2 Truyện + 1 bản thảo, hai Truyện tạo qua đường thật | không ngắt | Kho có đủ ba; liên kết nội bộ hợp lệ hai đầu; đọc lại đủ 42 bản ghi mặc định của hai Truyện với đúng giá trị, phiên bản và thời điểm nguồn |

## Phạm vi sửa

`crates/lilikan-core/src/foundation/n1_vault/rebuild/` (dựng SQLite từ gói, nối lại, dựng lại thư mục, giao diện đăng ký) và bộ thử. Mở thêm một khai báo trong `n1_vault/mod.rs`. Trong `n1_vault/package/reader.rs`, `package/codecs.rs` và các dòng xuất hàm tương ứng trong `package/mod.rs`, chỉ thêm đường phân loại lỗi phiên bản và điểm cấp trình kiểm codec cho đường dựng. Trình kiểm dành cho dựng kho không buộc M2 thêm chức năng chụp. Trong N1 (`opening.rs`, `storage/`, chủ dữ liệu N1) và các thư mục `n2_library/`, `n3_editor/`, `n4_versions/`, chỉ thêm hàm nạp giữ ID và thời điểm nguồn cho bản ghi gói do phần đó sở hữu, các khai báo và bộ thử tương ứng. Các hàm nạp nhận cùng giao dịch của bên gọi. Nếu còn bản ghi bắt buộc thuộc chủ khác, dẫn đúng loại bản ghi và bảng trước khi mở thêm phạm vi.

Nối hàm nạp hồ sơ Wiki của [P-M13](P-M13-nap-ho-so-wiki-tu-goi-v2.md) qua điểm gọi codec do bên hợp thành cung cấp. Bộ thử tích hợp ca 1 được đặt ngoài `foundation/` để gọi hai phần thật. `src-tauri/`, `app/`, migration và ghi trực tiếp bảng mô-đun thuộc các phiếu tương ứng.

Ngoại lệ ở N6 chỉ gồm hàm nạp và đọc kiểm trong `n6_framework/configuration/`, dòng khai báo và bộ thử. N6 chọn bảng và nhận cùng giao dịch dựng đang dùng ở A17. Phần này dùng chung đường đối chiếu của các chủ bảng để xác nhận cấu hình trước đăng ký. Phần đọc ảnh giới hạn ở đường dựng của A17 thuộc N1/N2. Phần chụp bổ sung trường do [P-A24](P-A24-sieu-du-lieu-phien-ban-anh.md) thực hiện.

## Đã chốt (13/12, TL sau duyệt kế hoạch #195)

- **Phiên bản gói.** Tại biên dựng kho, tiêu đề kê khai đọc được có định dạng vượt phiên bản hỗ trợ hoặc yêu cầu bộ đọc mới hơn hợp lệ → `vault.format_newer`. Gói v1, tiêu đề sai hoặc gói v2 thiếu hash bắt buộc → `io.unreadable`. Lấy phiên bản hỗ trợ từ danh mục P-A15, phân loại có cấu trúc từ cùng lần đọc kê khai, rồi giữ bước xác thực hiện có. `open_package` của P-A15 giữ hợp đồng cũ. Ví dụ: v3 cần bộ đọc v2 vẫn trả `vault.format_newer` trước mọi ghi. Hai phiên bản không hỗ trợ đều ngoài miền phục hồi thành công.
- **Danh tính và công bố (MHT-02/05).** A17 điều phối dựng, đọc lại và đăng ký qua giao diện lõi. B24 dùng sổ `vaults.json` duy nhất dưới khóa P-B11. Với một `job_id`, sổ lưu dấu kê khai (SHA-256 byte của manifest đã kiểm) và đích chuẩn hóa. Giữ `vault_id` đã cấp trong ý định trước đổi tên. Chỉ ý định đã đọc kiểm đủ mới được hoàn tất khi phục hồi; bản dở bị dọn. Chốt mục và kết quả theo `job_id` trong cùng lần thay sổ. Ví dụ: J1 từ gói Truyện không có ID → cấp V1. Ngắt sau chốt rồi gửi lại J1 cùng gói và đích → vẫn V1, đúng một mục, không dựng lần hai. J1 với gói hoặc đích khác, hoặc đích thuộc kho khác → `conflict.state` trước ghi. Gói Toàn Thư viện giữ ID đã kê khai; ID đã thuộc một bản làm việc khác cũng trả `conflict.state`. Chốt mục phục hồi chưa tính là mở kho.
- **Giao dịch nạp.** Chủ bảng ghi qua hàm nhận giao dịch của A17, theo thứ tự cấu trúc và nội dung rồi quan hệ; kiểm khóa ngoại và đọc lại trước đăng ký. Dùng đường khởi tạo hẹp cho Workspace tạm mới, giữ nguyên API ghi kho đang mở. Ví dụ: mốc nguồn 3 → mở lại vẫn đọc 3, lần ghi dữ liệu thật đầu tiên sau đăng ký mới lên 4. Gói mẫu D03 phải đọc lại được hồ sơ Hạnh đúng ID và loại `character` qua hàm nạp của M2; `xyz` ở ca 7 vẫn được báo chưa hỗ trợ và giữ nguyên byte nguồn.
- **Ca ngắt.** A17 kiểm ca 2–4 qua đường dựng thật, với bộ đăng ký thử có trạng thái trên đĩa và được mở lại ở lượt sau. Ca 2 ngắt sau blob đầu, trước commit. Ca 3 ngắt sau đọc kiểm, trước công bố. Ca 4 ngắt sau công bố, trước trả kết quả. B24 lặp ca 3–4 với sổ thật và xác nhận đăng ký lỗi không khởi động C13.

## Đã chốt (13/12, TL bổ sung N6 và ảnh)

- **Cấu hình N6.** Chỉ nạp bảy loại bộ chụp v2 đã phát: `story_received_default → story_received_defaults`, `scope_setting → scope_settings`, `module_preference → module_preferences`, `feature_override → feature_overrides`, `policy_rule → policy_rules`, `policy_exception → policy_exceptions`, `kit_apply → kit_applies`. Giữ giá trị JSON, ID, phiên bản, thời điểm và tham chiếu từ gói. Ví dụ: ca 14 có 21 mặc định mỗi Truyện → đọc lại đúng 42 dòng, kể cả giá trị đã khác mặc định hiện tại. Hàm nạp dùng giao dịch A17 và không phát sự kiện đổi cấu hình. Bản ghi cấu hình sai kiểu hoặc hỏng tham chiếu → `io.unreadable`, không công bố mục kho.
- **Ảnh đã thay phiên bản.** Đọc các trường P-A24 bổ sung cho hai dạng bản ghi ảnh v2. Ví dụ: mục tạo ở 10, ảnh PNG phiên bản 1 được thay bằng JPEG ở 30 → vẫn một ID ảnh, `current_ver=2`, đúng hai SHA-256 và MIME. Giờ tạo mục là 10, giờ tạo phiên bản 2 là 30. Gói v2 cũ với phiên bản hiện hành 1 và thiếu giờ riêng vẫn dùng giờ tạo mục như D03. Khi phiên bản hiện hành lớn hơn 1 mà thiếu giờ riêng, hoặc một SHA-256 thiếu MIME ở mọi bản ghi, trả `io.unreadable` kèm ID/phiên bản hoặc hash và giữ nguyên nguồn. Với gói v2 cũ chỉ thiếu `first_seen_utc_ms`, sổ byte N1 dùng giờ tạo thấp nhất của các phiên bản tham chiếu cùng hash, kể cả giờ tạo mục nếu đó là phiên bản 1 thiếu giờ riêng. Các giờ tạo mục và phiên bản giữ theo nguồn.

## Hợp đồng

Lệnh `vault_rebuild_folder`, `vault_folder_relink`, `vault_backup_restore` giữ kiểu công khai. Đường dựng dùng mã hiện có `vault.format_newer` cho gói mới hơn. Giao diện đăng ký mới giữa A17 và B24 nhận danh tính yêu cầu và bản dựng đã kiểm; mô tả chữ ký và cách gửi lại trong Bàn giao.

## Dữ liệu

Không migration; dùng migration có sẵn để dựng SQLite trống rồi nạp. Phục hồi khi lỗi: bất biến 1, 8.

## Miền hỗ trợ

- Trong miền: gói định dạng phiên bản 2 do P-A15 tạo; N8: dựng lại SQLite trống cùng phiên bản schema; thư mục kho bị dời trên ổ cục bộ.
- **Ngoài miền:** gói phiên bản cũ hơn hoặc mới hơn (báo không đọc được, không ghi gì); đích dời trong lúc mở (MHT-05); ổ mạng; OneDrive, Dropbox (MHT-09); nhập vào kho đã có (P-A18).
- **Đã chốt (12/12, TL, chủ dự án xác nhận):** P-A17 sở hữu hàm lõi dựng kho (một hàm cho cả khôi phục Toàn Thư viện và dựng từ gói); P-B24 nối adapter `vault_backup_restore`; P-C13 chỉ gọi hàm lập lại chỉ mục sau khi kho được đăng ký (đã sửa chú thích ở `lenh_nen_v0.toml`). Ánh xạ lỗi tệp và thử lại khóa dùng hàm của [P-A23](P-A23-anh-xa-loi-tep-va-thu-lai-khoa-chia-se.md).

## Tiến độ

- [x] Kế hoạch (phiếu Cơ chế, [đã xác nhận kèm điều kiện](https://github.com/nguyenvanhoang0/Lilikan/pull/195#issuecomment-7664829282))
- [ ] Dựng SQLite từ gói ở vùng tạm, xác thực, đăng ký (ca 1–7, 14)
- [ ] Chỉ chỗ mới và id_mismatch (ca 8, 9)
- [ ] Dựng lại thư mục kho (ca 10, 11)
- [ ] Lỗi hệ tệp, khóa, gửi lại (ca 12, 13, 4)
- [ ] Ghi Bàn giao

## Nghiệm thu

- [ ] 14 ca có bộ thử; ca 1 dùng hàm nạp M2 của P-M13 và so với đáp án của P-D03, gồm hồ sơ Hạnh, không dùng mã Rust tự tạo đáp án
- [ ] Ca 14 so đủ bộ khóa và dữ liệu của 42 dòng mặc định nguồn, kiểm bản ghi N6 có tham chiếu sai không để lại kho. Ca kề ảnh thay phiên bản dùng gói do bộ chụp sau P-A24 tạo, mở lại từ đĩa và đối chiếu hai hash, MIME và giờ tạo. Kiểm lại gói D03 v2 cũ và các ca lỗi thiếu giờ hoặc MIME
- [ ] Vòng SQLite → bộ tệp (P-A15) → SQLite trống (phiếu này) giữ nội dung, ID, revision, mốc, quan hệ, ảnh
- [ ] Bốn lệnh kiểm ở `AGENTS.md` đạt và CI xanh

## Không làm

Lệnh Tauri (P-B24); nhập vào kho đang có và xem trước (P-A18); sao lưu (P-A16); chỉ mục (P-C13); giao diện nút Chỉ chỗ mới (phiếu UI sau).

## Bàn giao

- Đã đọc 12/12 mục bước bắt đầu, 5/5 mục bước tiếp tục, 7/7 mục phiếu và 1/1 mục Rust. Đọc thêm phần duyệt, đáp án và manifest D03 để kiểm ca. Tra sổ chủ sở hữu, danh mục và mã N1–N6 liên quan để xác định điểm ghi và giới hạn API.
- Đã xong · Kế hoạch đã xác nhận kèm bốn điều kiện. Mã cũ đỏ ở ca đối chứng 1, 6–11, 13, 14. Ca 5 xanh hồi quy. Hai biến thể ca 12 chạm đổi tên ảnh tạm một lần, đều trả `io.unreadable`. Ca 13 chạy hai tiến trình, B vẫn dựng.
- Kiểm · Cổng `tiep-tuc`, SQLite, hợp đồng, các bộ `check_*.py`, `quick_check.py` và ba lệnh pnpm đạt. Rust fmt và clippy lõi đạt. Lõi 459 đạt, 1 bỏ qua sẵn. Clippy toàn workspace vướng HTTP 403 tải crate.
- Còn mở · Điều kiện 1–2 cần ca 2–4 chạy trên luồng nạp và đăng ký thật. Điều kiện 3 cần tiêm tại đích dựng. Điều kiện 4 cần chứng minh B bị khóa trước ghi trên mã mới. Chờ chốt phạm vi triển khai.
- Tiêu hao · 2 phiên. Chưa có số đo phần trăm hạn mức 5 giờ hay ngữ cảnh cao nhất.

**Câu hỏi cho chủ dự án**

- Ca 6 yêu cầu `vault.format_newer` cho gói mới hơn. Mục Miền hỗ trợ và bộ đọc P-A15 dẫn tới `io.unreadable`. Đề xuất giữ mã của ca 6 cho gói mới hơn, dùng `io.unreadable` cho gói cũ.
- Gói Truyện D03 thiếu `vault_id`. Đề xuất cấp ID một lần. Thành phần nào ghi bền kết quả theo `job_id` cùng lúc công bố mục sổ?
- Phạm vi hiện chỉ có `rebuild/` và bộ thử. Cần chốt dòng khai báo ở `n1_vault/mod.rs` và các hàm nạp cùng giao dịch ở phần sở hữu bảng. Thí dụ `lib_story_create` tự cấp ID ngữ cảnh mới, `create_doc` tự khởi tạo revision, còn `PackageCodec` chỉ có chụp và kiểm.
