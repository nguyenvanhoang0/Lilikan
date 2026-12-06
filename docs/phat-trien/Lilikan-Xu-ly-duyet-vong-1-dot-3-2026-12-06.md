# Lilikan · Xử lý kết quả duyệt vòng 1, đợt 3

- **Tạo lúc** 2026-12-06 14:24 (UTC+07:00)
- **Ảnh hưởng đến** Duyệt vòng 1 của [PR #43](https://github.com/nguyenvanhoang0/Lilikan/pull/43) (P-B06), [#44](https://github.com/nguyenvanhoang0/Lilikan/pull/44) (P-A06), [#45](https://github.com/nguyenvanhoang0/Lilikan/pull/45) (P-A11), [#46](https://github.com/nguyenvanhoang0/Lilikan/pull/46) (P-A04), [#47](https://github.com/nguyenvanhoang0/Lilikan/pull/47) (P-B07), [#48](https://github.com/nguyenvanhoang0/Lilikan/pull/48) (P-C02), [#49](https://github.com/nguyenvanhoang0/Lilikan/pull/49) (P-A03), [#50](https://github.com/nguyenvanhoang0/Lilikan/pull/50) (P-A10), [#51](https://github.com/nguyenvanhoang0/Lilikan/pull/51) (P-C07): phân mức lại và đề xuất trả lời 29 câu hỏi. Sửa cùng PR: [duyet-pr.md](../quy-trinh/duyet-pr.md) §7 (nghĩa của "bản sửa"), [mien-ho-tro.md](../quy-trinh/mien-ho-tro.md) thêm MHT-06, [Hợp đồng giao tiếp v0](Lilikan-Hop-dong-giao-tiep-v0-2026-12-03.md) §2, [17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §4.1, §5.3, §6.6, [Tổng hợp quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) XII, `danh_muc_ma.toml` [event_kind], migration `workspace/nen/0008`, phiếu P-A11, P-B05 và README phiếu; thêm phiếu P-A12, P-B08, P-B09.
- **Bản sửa của** Không có.

Chín lượt duyệt vòng 1 báo 19 lỗi Chặn, 49 mục Nên sửa và 29 câu hỏi. P-A11 Đạt và đã gộp; P-C07 Đạt nhưng chờ câu trả lời về thiết kế. Tài liệu này phân mức lại các lỗi Chặn theo [duyet-pr.md](../quy-trinh/duyet-pr.md) §7 và đề xuất trả lời từng câu hỏi bằng các cách K1–K8 ở [Xử lý duyệt đợt 2](Lilikan-Xu-ly-duyet-vong-1-dot-2-2026-12-05.md) §2.

**Đã chốt 06/12:** chủ dự án đồng ý mọi đề xuất ở mục 2–4; câu trả lời đã đăng trên từng PR. Quyết định ghi vào tài liệu sở hữu ở cùng PR này.

## 1. Kết quả đối chiếu

| Nhóm | Số mục | Xử lý |
|---|---|---|
| Lỗi Chặn đứng vững, có căn cứ và hướng sửa | 14 | Người làm sửa (B07 ×4, B06-1, A06-1, A10-1, C02-2, C02-3, A03 C1, C2, C4, C5) và C02-4 sau khi có DDL ở mục 3 |
| Lỗi Chặn đứng vững nhưng hướng sửa thu hẹp theo câu trả lời | 2 | A03 C3, C6: sửa theo mục 3 |
| Lỗi Chặn áp sai luật | 1 | A04-1 → câu hỏi A04-Q5 (§7 nói về bản sửa sau duyệt, không về lượt làm đầu) |
| Lỗi Chặn ngoài miền sau khi chốt MHT-06 | 1 | C02-1 → Nên sửa |
| Lỗi Chặn thuộc mã đã gộp hoặc chưa có phiếu | 1 | A03 C7 → thu hẹp miền: Lưu trữ cả Quyển v0 chỉ ở nhánh chính |
| Câu hỏi | 29 | Mục 3; 9 câu chỉ cần xác nhận cách PR đã chọn |

Điểm chung của các lỗi lệch luật: lỗi phụ thuộc một câu hỏi chưa trả lời vẫn được ghi Chặn (A03 C3, C6, C7; C02-1, C02-4). Luật đã có ở §7; chỗ cần làm rõ duy nhất là nghĩa của "bản sửa", đã sửa cùng PR.

## 2. Phân mức lại lỗi Chặn

| Lỗi | Mức mới | Lý do | Việc của người làm |
|---|---|---|---|
| A04-1 · đổi feature `serde_json`, thêm `jsonschema`, `zstd`, `serde_stacker` | Câu hỏi (A04-Q5) | Prompt Bắt đầu phiếu cho thêm thư viện; §7 nói về bản sửa sau duyệt. Đổi feature của thư viện đã có là câu hỏi | Theo A04-Q5 |
| A03 C3 · thiếu `genre`, `word_count` | Chặn, thu hẹp | D01-1 đã chốt trường; DDL chưa có nguồn (A03-Q3) | Thêm hai trường nullable, v0 trả `null` |
| A03 C6 · xóa Quyển rỗng mất dữ liệu Hoàn tác | Chặn, thu hẹp | 17 §5.5 đòi ghi đủ dữ liệu trước–sau; thực thi Hoàn tác chưa thuộc phiếu nào (A03-Q2) | Ghi ảnh chụp Quyển (tên, khóa, Truyện) vào `structure_ops` của lượt xóa; không làm lệnh Hoàn tác |
| A03 C7 · thử Lưu trữ trên nhánh làm mất Chương ở nhánh chính | Nên sửa | Lưu trữ theo nhánh cần trạng thái vòng đời theo nhánh mà N1 (đã gộp) chưa có; chưa có phiếu (A03-Q2) | Lưu trữ cả Quyển ngoài nhánh chính trả `conflict.state`; thêm ca thử |
| C02-1 · gửi lại lượt cũ ghi đè lựa chọn mới | Nên sửa | Ngoài MHT-06: lượt gửi lại đến sau một mutation khác trên cùng đích | Ghi Bàn giao, dẫn MHT-06 |
| C02-4 · một cờ ghi nhật ký cho cả kho | Chặn | Đúng; hướng sửa nay đã có DDL (C02-Q1) | Dùng `local_scope_settings` theo 17 §6.6 |
| A06-1 · giao dịch kho B, byte vào kho A | Chặn, giữ | MHT-05 cho nhiều kho khác đường dẫn trong một tiến trình; PR tự ghi dữ liệu không nhất quán (§7 ngoại lệ) | Gắn giao dịch với đúng kho trước khi đổi tên tệp hash |
| A10-1 · ghi đè tệp chẩn đoán DELETE có sẵn | Chặn, giữ | Bản nền giữ nguyên tệp; PR làm mất bảo vệ đó (hồi quy) | Như người duyệt đề xuất |

## 3. Đề xuất trả lời câu hỏi

Mã câu hỏi: `<phiếu>-Q<n>` theo thứ tự trong lượt duyệt. Cột **K** là cách đã dùng.

### 3.1. Gửi lại cùng `op_id` (chung cho A04, C02, A03)

| Câu | Đề xuất | K |
|---|---|---|
| C02-Q2 · biên nhận mutation | Không thêm bảng biên nhận chung. Thêm **MHT-06**: giao diện chỉ gửi lại khi lượt đầu chưa trả kết quả, và trước mọi mutation khác lên cùng đích. Lõi chống lặp bằng bảng lịch sử sẵn có hoặc dùng `op_id` làm ID đối tượng mới; lệnh đặt giá trị áp lại là đủ. Ngoài miền: được trả `conflict.*` hoặc áp lại, miễn không trùng, không hỏng. P-B05 giữ hàng đợi theo đích | K1 |
| A04-Q3 · thử lại khi lần đầu giữ nguyên revision | Ca người duyệt dựng (lưu không đổi, lưu R1, gửi lại lượt đầu) nằm ngoài MHT-06. `conflict.stale` được chấp nhận; ghi ở Bàn giao | K1 |

### 3.2. Sự kiện khi tạo

| Câu | Đề xuất | K |
|---|---|---|
| A03-Q1 · tạo Truyện, Quyển, Chương không có sự kiện | Thêm mã `structure.created` vào `danh_muc_ma.toml` (đã thêm cùng PR). Mỗi lệnh tạo ghi một sự kiện cùng giao dịch, `object_kind` theo loại | K8 |
| A04-Q2 · tạo Doc không có sự kiện | Thêm mã `doc.created` (đã thêm). Revision trắng giữ `is_content_write = 0` (PB-02); `doc.saved` chỉ cho lần đổi nội dung | K8 |

### 3.3. Thư viện và cấu trúc (P-A03, P-A04)

| Câu | Đề xuất | K |
|---|---|---|
| A03-Q2 · nơi nối Hoàn tác, trạng thái theo nhánh | P-A03 chỉ **ghi** đủ dữ liệu trước–sau và mục lân cận vào `structure_ops` (17 §5.5). Lệnh Hoàn tác và Lưu trữ theo nhánh để phiếu sau, khi giao Hoàn tác và Nhánh. v0: Lưu trữ cả Quyển chỉ ở nhánh chính, nhánh khác trả `conflict.state` | K1, K5 |
| A03-Q3 · nguồn `genre`, `word_count` | `lib_story_get` có hai trường nullable, v0 luôn `null` (chưa có nguồn, D01-1 cho phép thiếu ≠ 0). Thể loại vào DDL khi làm hồ sơ Truyện; số chữ khi có thống kê theo bản chính | K1 |
| A03-Q4 · thứ tự Kệ khi không chọn cách xếp | Theo khóa Kệ đã lưu (thứ tự tác giả xếp), rồi thời điểm tạo, rồi ID, như PR | — |
| A03-Q5 · khóa thứ tự và tên loại Chương chính | Quy ước nội bộ N2: khóa phân số là chuỗi mờ (Hợp đồng §3: giao diện không tự sinh, bên nhập gọi lệnh dời). `chapter_kinds.main.name = ""`, giao diện hiện qua khóa dịch. Không công bố thêm | K3 |
| A04-Q1 · codec và byte chuẩn | Theo DDL v0 (tài liệu sở hữu): `zstd` mức mặc định hoặc `none`, khóa sắp theo byte, số theo `serde_json` với `float_roundtrip`, định danh `1:<sha256>`. Đã sửa 17 §5.3 bỏ đề xuất zlib | K3 |
| A04-Q4 · tạo Doc trong Chương | P-A04 cung cấp ca dùng tạo Doc **nhận giao dịch của bên gọi** (Hợp đồng §2, dòng Chủ sở hữu). Nối vào `lib_chapter_create` ở phiếu mới **P-A12**, trước P-B05 | K5, K7 |
| A04-Q5 (từ A04-1) · feature và thư viện workspace | Giữ `jsonschema` (một nguồn với `noi_dung.schema.json`), `zstd` (DDL), `float_roundtrip` (hash ổn định cho số thực). Bỏ `unbounded_depth` và `serde_stacker`: cây sâu hơn giới hạn đệ quy mặc định 128 là ngoài miền, trả `input.invalid` (17 §5.3) | K1, K2 |
| A11-Q1 · lọc sổ đối tượng | Giữ đọc theo ID. Mở phiếu khi có bên dùng cần lọc | — |

### 3.4. Việc nền, ảnh, kho theo máy (P-A06, P-A10)

| Câu | Đề xuất | K |
|---|---|---|
| A06-Q1 · hủy trong lô cuối | Giữ `done`: mọi lô đã commit thì việc đã xong; `cancelled` chỉ khi còn lô chưa commit | — |
| A06-Q2 · thực thi khi cùng `job_id` đang chạy | Giữ `conflict.state`. Bên gọi đọc tiến độ qua `vault_job_status` | — |
| A06-Q3 · mã `job_kind`, `format_code` | `job_kind` = tên lệnh khởi tạo việc trong `lenh_nen_v0.toml`; `format_code` = mã `import_source` của danh mục. Mã định dạng xuất thêm vào danh mục ở phiếu xuất | K2, K8 |
| A06-Q4 · dọn tệp sau ngắt | Tệp tạm trong thư mục ảnh: P-A09 xóa khi mở kho. Byte hash không còn tham chiếu: v0 giữ (không hỏng, chỉ tốn chỗ, lần nhập lại dùng được); dọn ở phiếu bảo trì sau, theo quy tắc giữ byte của 17 §5.4 | K1, K5 |
| A10-Q1 · thời gian chờ ở bước kiểm chỉ đọc | 0 ms như kết nối ghi: bộ ghi chẩn đoán không chờ, báo thiếu ngay | K7 |
| A10-Q2 · `user_version` mới hơn trong khi sổ khớp | Từ chối: `user_version` là phiên bản định dạng (Thiết kế SQLite §3); hai dấu mâu thuẫn thì theo dấu chặt hơn, mã `vault.format_newer`. Với tệp theo máy: bộ ghi báo thiếu, không chặn mở kho | K3 |

### 3.5. Cấu hình (P-C02)

| Câu | Đề xuất | K |
|---|---|---|
| C02-Q1 · tùy chọn ghi theo phạm vi | Bảng mới `local_scope_settings` (workspace 0008, chủ N6, đã thêm cùng PR). Kế thừa Quyển → Truyện → `local_settings` → mặc định danh mục. Sáu bất biến ở 17 §6.6. `cfg_local_set`/`cfg_local_get` nhận đích tùy chọn; giá trị `null` là trở về kế thừa; `cfg_scope_get` trả giá trị hiệu lực và cấp nguồn | K3 |
| C02-Q3 · biểu diễn bộ công cụ đã áp, "Theo Truyện" | Lưu cả phiên bản danh mục và kết quả đã áp theo khóa. Quyển chỉ ghi khóa bộ thực sự đặt. "Theo cấp trên" là giá trị `inherit` của lệnh đặt mức hiện có (17 §4.1) | K7 |
| C02-Q4 · Thư viện chưa đặt mặc định, `defaults_version` | Chỉ mức lõi, mô-đun tùy chọn tắt (bước chọn bộ khi mở lần đầu thuộc giao diện). `defaults_version` = bộ đếm lần đổi mặc định Thư viện, 0 khi chưa đặt | — |

### 3.6. Khoảng chưa đo (P-C07)

| Câu | Đề xuất | K |
|---|---|---|
| C07-Q1 · thiết kế migration, khoảng dài 0 | Chốt thiết kế của PR (hai cột qua journal 0003, khép tại `COALESCE(last_seen, start)` với cờ ước lượng). Nới bất biến 6: dài 0 hợp lệ thêm ca chỉ còn mốc đầu bền (đã sửa 17 §6.6) | K3 |
| C07-Q2 · ngắt trước lần ghi bền đầu tiên | Chỉ phục hồi dấu vết đã ghi bền (bất biến 7 mới). Ca nghiệm thu đổi thành: mốc đầu đã ghi bền, ngắt trước lần cập nhật kế → khép tại mốc đầu, có cờ. Ngắt trước khi dòng mở khoảng ghi bền: không có khoảng | K1 |
| C07-Q3 · hàng 0002 đã khép | `end_estimated = 0` ở hàng cũ nghĩa là "không có dấu ước lượng đã lưu" (bất biến 8). 0002 chưa phát hành nên không có dữ liệu thật | K1 |

### 3.7. Giao diện (P-B06, P-B07)

| Câu | Đề xuất | K |
|---|---|---|
| B06-Q1 · cô lập bộ thử catalog | Phiếu mới **P-B08** (bắt đầu ngay) sửa ca tạo tệp của P-B02 và ca đổi chủ đề. P-B06 chỉ sửa `focusRing` tìm lại phần tử ở mỗi lần thử. P-B06 gộp khi CI xanh; nếu đỏ chỉ vì ca của P-B02 thì chạy lại job, không chặn | K5 |
| B06-Q2 · câu lỗi mặc định, nơi nối hộp thoại | Câu mặc định theo khóa `loi.<code>` (Hợp đồng §4 đã chốt), nơi gọi ghi đè bằng câu theo ngữ cảnh. Ráp `ErrorState` với hộp thoại của P-B07 ở nơi dùng (P-B03, P-B05); P-B06 giữ banner tạm và đặt tên ca thử đúng hành vi | K3 |
| B06-Q3 · Enter trên ô chọn | Theo vai trò ARIA: ô chọn chỉ Space; công tắc Space và Enter; nút cả hai | K3 |
| B06-Q4 · tab đang chọn biến mất | `Tabs` tự chọn tab kề (bên phải, hết thì bên trái), cập nhật `bind:selected` và chuyển focus nếu focus đang trong `Tabs`. Hết tab: không `tabpanel`, không điểm dừng Tab | — |
| B07-Q1 · bỏ dấu trong bộ chọn | Dùng `bo_dau.py` v1 cho ô lọc và nhảy chữ đầu, qua bản TypeScript kiểm bằng `bo_dau_mau.json`: phiếu mới **P-B09** sau P-B07. P-B07 giữ so khớp có dấu, không tính là lỗi | K2, K5 |
| B07-Q2 · Tab ở dropdown | Tab đóng, giữ giá trị cũ, focus đi tiếp. Chỉ Enter hoặc nhấp mới đổi giá trị | — |

## 4. Phiếu mới

| Phiếu | Làn | Cỡ | Cần có trước | Lý do |
|---|---|---|---|---|
| [P-A12](../phieu/P-A12-chuong-co-doc-trong.md) | A | S | P-A03, P-A04 | A04-Q4; mở khóa P-B05 |
| [P-B08](../phieu/P-B08-co-lap-bo-thu-catalog.md) | B | S | — | B06-Q1; lỗi chập chờn của P-B02 từ 05/12 |
| [P-B09](../phieu/P-B09-bo-dau-o-bo-chon.md) | B | S | P-B07 | B07-Q1 |

Việc ghi lại, chưa mở phiếu: lệnh Hoàn tác cấu trúc, Lưu trữ theo nhánh (A03-Q2); dọn byte ảnh mồ côi (A06-Q4); nguồn thể loại và số chữ (A03-Q3); lọc sổ đối tượng (A11-Q1).

## 5. Thứ tự gộp đề xuất

1. PR này (chốt quyết định). Sau đó các PR đang mở rebase lên `main`; P-A10 sửa số migration workspace trong bộ thử N1 (16 → 17).
2. P-C07 (#51) khi người làm đã sửa phiếu theo C07-Q1–Q3 (không cần thêm vòng sửa mã).
3. P-A10, P-A06, P-B07, P-B06 khi vòng 2 Đạt; P-B08 càng sớm càng tốt.
4. P-A04 rồi P-A03 (hoặc ngược lại), rồi P-A12; P-C02 sau khi dùng bảng 0008.

## 6. Bổ sung sau duyệt vòng 2 (06/12)

Duyệt vòng 2 [PR #48](https://github.com/nguyenvanhoang0/Lilikan/pull/48) nêu C02-5 (nâng mức mô-đun gián tiếp bật thêm tính năng) và hai câu hỏi cho thấy câu trả lời C02-Q3, C02-Q4 ở mục 3.5 đòi lưu dữ liệu mà DDL chưa có chỗ. C02-2, C02-3, C02-5 cùng một nhóm bất biến, nên chốt nhóm đó trước vòng 3 theo luật "câu trả lời đòi thêm cơ chế" ([duyet-pr.md](../quy-trinh/duyet-pr.md) §7). Đã sửa [17 §4.1](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi):

| Mục | Quyết định | K |
|---|---|---|
| C02-Q3 (sửa) | v0 không lưu phiên bản danh mục hay kết quả đã áp; đọc lại từ `base/packs/man/pol`. Thêm cột phiên bản khi danh mục bộ công cụ có bản 2 | K1 |
| C02-Q4 (sửa) | Bộ đếm ở `scope_settings` tại Thư viện, khóa `cfg.defaults_version` (đã thêm vào danh mục) | K7, K8 |
| C02-5 | Sáu bất biến tính năng và mức mô-đun ở 17 §4.1 | K3 |
| B08-Q2 (PR #53) | Giữ: bản sao trong thư mục tạm hệ điều hành sau SIGINT nằm ngoài miền; nghiệm thu chỉ đòi `app/src/` sạch | K1 |

## 7. Chọn hướng sau Dừng vá vòng 3 (06/12)

Duyệt vòng 3 của [PR #48](https://github.com/nguyenvanhoang0/Lilikan/pull/48) và [PR #47](https://github.com/nguyenvanhoang0/Lilikan/pull/47) ghi Dừng vá. Cả hai lỗi còn lại nằm ở một cơ chế chưa có bất biến đủ, không ở từng ca.

| PR | Nguyên nhân | Hướng đã chọn |
|---|---|---|
| #48 · P-C02 (C02-6) | Mặc định và ghim của tác giả cùng một loại lựa chọn; sáu bất biến ở #54 chưa nói nghĩa của dòng `pinned = 0` (thiếu sót của chủ dự án) | Bất biến 7 ở 17 §4.1. Viết lại phần giải cấu hình thành một hàm theo bất biến 1–7, kèm bảng ca bắt buộc (mô-đun đặt bởi `pinned = 0` / ghim Tắt / `inherit` × tính năng ghim / không ghim × Truyện / Quyển, gồm hai ca C02-5 và C02-6). Vòng 4 còn Chặn thì tách phần bộ công cụ sang phiếu riêng, gộp phần cờ ghi theo phạm vi |
| #47 · P-B07 (B07-5) | Mỗi lần đo lại tháo giới hạn chiều cao của chính phần tử đang cuộn | Ba bất biến đo và đặt lớp nổi (Tổng hợp quyết định XII, dòng 06/12): không tháo giới hạn khi đang mở, đọc `scrollHeight`; mục đang trỏ luôn trong vùng nhìn thấy sau mọi lần đặt lại; `scrollTop` chỉ đổi do người dùng hoặc bước đó. Ca hồi quy: đổi cỡ 600 → 601, cuộn khung cha 24 px |

Câu hỏi kèm theo:

| Câu | Quyết định |
|---|---|
| C02 · điểm nối N2 khi tạo Truyện | Thêm vào [P-A12](../phieu/P-A12-chuong-co-doc-trong.md): `lib_story_create` gọi `receive_story_defaults` trong cùng giao dịch; P-A12 cần thêm P-C02 |
| C02 · bộ đếm tăng khi đảo thứ tự gói | Sửa cùng vòng: so gói theo tập hợp |
| B07 · nút neo cuộn hẳn ra ngoài | Giữ: lớp nổi bám mép, vẫn mở |
| B06-Q9 · ai thêm câu lỗi cho 22 mã | [P-B03](../phieu/P-B03-vo-app-thu-vien.md): khối khóa `loi.*` trong `vi.json` cho đủ mã của `loi.toml`, kèm bộ thử đối chiếu với `codes.ts`; P-B03 là phiếu đầu tiên ráp màn hình |
