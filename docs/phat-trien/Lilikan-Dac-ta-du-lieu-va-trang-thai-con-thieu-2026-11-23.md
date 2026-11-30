# Lilikan · Đặc tả dữ liệu và trạng thái còn thiếu so với thiết kế

- **Tạo lúc** 2026-11-23 20:30 (UTC+07:00)
- **Ảnh hưởng đến** [Dữ liệu cần lưu 10](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) DLK-01, DLK-03, DLK-13, DLK-14, DLK-15, DLK-18 và §5 về tên giữ chỗ, bìa và thể loại kế thừa, đánh số Chương, bản chính tự động, lý do giữ mốc, trạng thái bản dịch, đích đăng, kiểu điểm rẽ; thêm DLK-25 cho truyện có lựa chọn · [Phân loại dữ liệu 11](../hien-hanh/Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) §4–5 về bên ghi và nơi lưu của bộ công cụ, bộ định dạng vai trò, lựa chọn và gộp, trạng thái giao diện mới · [Hồ sơ sáng tác](../hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md) §3.1 và CFG-21 về Cách viết và gói thay cho ba preset · [Thiết kế hợp nhất lưu trữ 17](../hien-hanh/Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md) §4.1 về Quyển khác Truyện, §5.1 `doc_heads` khi chưa chọn bản chính, §5.3 lý do giữ mốc, §5.5 nhiều đích đăng và số Chương lúc đăng · [Đặc tả 8 mô-đun 09](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md) 01 Thư viện về tạo tức thì, Kiểm tra › Thành phần văn bản, 07 Ngôn ngữ & đối chiếu, Nhánh và dữ liệu Dùng chung · [Bản đồ trang 16](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md) P02, P03 về trang Quyển, bìa mặc định và luồng tạo.
- **Bản sửa của** Không có. Bản này đưa vào repo ngày 24/11 kèm các quyết định của tác giả ngày 24/11 ở BS-05, BS-06, BS-19, BS-21, BS-25, TT-05, TT-17 và §10.

Báo cáo đối chiếu dữ liệu và trạng thái trong tài liệu hiện hành (10 DLK-01–24 và §5, 11, 17 §4–5, Hồ sơ sáng tác §3.1, 09) với các quyết định thiết kế từ 21/11 đến 23/11 trên canvas *Lilikan · Thiết kế UI/UX*:

- **A0**: tạo tức thì Truyện, Quyển, Chương, Bản thảo; trang Quyển; thể loại và bộ công cụ.
- **A13**: phiên bản, nơi đăng, cập nhật bản dịch, nhánh; hai dạng lựa chọn; gộp nhánh khi hồ sơ khớp.
- **A14**: bộ định dạng vai trò.

Mệnh đề, Ảnh và hồ sơ Wiki đã có trong [rà soát 22/11](Lilikan-Ra-soat-tai-lieu-loi-thoi-va-thieu-2026-11-22.md) nhưng chưa có đặc tả. Ở đây chỉ ghi phần dữ liệu tối thiểu để danh sách đủ. Toàn bộ là đề xuất; tài liệu hiện hành chỉ sửa sau khi duyệt.

**Quy ước.**

- Trường có dấu `?` được phép trống.
- **Nơi lưu**:
  - **Nghiệp vụ**: SQLite, đi theo gói dự án.
  - **Cục bộ**: trên máy, theo 11 §5.
  - **Dẫn xuất**: tính lại được, không coi là dữ kiện.
- Mã **BS-xx** là mục cần bổ sung. Mã **TT-xx** là trạng thái chưa có. Mã TT ở đây khác mã đo TT-01–03 của tài liệu 05.

## 1. Danh sách

Loại: **A** dữ liệu cũ chưa đáp ứng thiết kế · **B** trạng thái chưa có · **C** bản ghi mới.

| Mã | Mục | Loại | Đang ghi ở | Bảng |
|---|---|---|---|---|
| BS-01 | Mục vừa tạo, chưa đặt tên, chưa có mô tả | A, B | DLK-01 | A0 |
| BS-02 | Bìa mặc định và bìa Quyển kế thừa Truyện | A | DLK-01, DLK-04 | A0 |
| BS-03 | Quyển có trang riêng: mô tả, bìa, thể loại riêng | A | DLK-01, 16 P03 | A0 |
| BS-04 | Số Chương, cách đánh số và đánh số lại | A | DLK-01, 17 §5.5 | A0 |
| BS-05 | Truyện chưa chia Quyển; Quyển đầu tiên gom Chương | B | DLK-01 | A0 |
| BS-06 | Chương trống; Bản thảo chưa thành Chương | B | DLK-01, DLK-17 | A0 |
| BS-07 | Thể loại theo danh mục và gợi ý gói công cụ | A, C | DLK-01, DLK-18 | A0 |
| BS-08 | Bộ công cụ: Cách viết + gói; Quyển kế thừa hoặc khác Truyện | A | DLK-18, Hồ sơ §3.1, 17 §4.1 | A0 |
| BS-09 | Bản chính tự động khi tác giả chưa chọn | B | DLK-03, 17 §5.1 | A13 |
| BS-10 | Đánh số mốc và tập lý do giữ mốc | A | DLK-03, 17 §5.3 | A13 |
| BS-11 | Tập trạng thái đầy đủ của bản dịch | B | DLK-14, 09 · 07 | A13 |
| BS-12 | Hai cách cập nhật bản dịch | C | DLK-14 | A13 |
| BS-13 | Nhiều đích đăng, trạng thái theo từng đích | A, B | DLK-15, 17 §5.5 | A13 |
| BS-14 | Tạo nhánh: kiểu điểm rẽ, phần mang sang, đổi phạm vi, lưu trữ | A | DLK-13 | A13 |
| BS-15 | Kiểu cấu trúc Truyện: Tuyến tính / Có lựa chọn | C | chưa có | A13 |
| BS-16 | Lựa chọn Dạng 1: đổi cách kể, kết quả không đổi | C | chưa có | A13 |
| BS-17 | Lựa chọn Dạng 2, kết thúc và tuyến | C | chưa có | A13 |
| BS-18 | Cờ và điều kiện cấp cảnh | C | chưa có | A13 |
| BS-19 | Gộp nhánh Dạng 2 khi hồ sơ khớp | C, B | chưa có; A13 quy tắc cũ “Không gộp tự động” | A13 |
| BS-20 | Kiểm tra cấu trúc lựa chọn | B | DLK-22 chung | A13 |
| BS-21 | Bộ định dạng vai trò và quyết định theo chỗ | C | 09 Thành phần văn bản (gán nhãn tay) | A14 |
| BS-22 | Mệnh đề và lượt | C | 02 §8; 09 WIKI-09, 11 dòng 04 ghi trong hồ sơ | A8 |
| BS-23 | Ảnh | C | chưa có | A0 |
| BS-24 | Mẫu mục nhỏ hồ sơ Wiki, ghim | C | DLK-07 “thuộc tính tùy loại” | A8 |
| BS-25 | Trạng thái giao diện cục bộ mới | B | DLK-17, DLK-18, 11 §5 | A0, A13 |

## 2. Thư viện và tạo mới

### BS-01 · Mục vừa tạo, chưa đặt tên

**Hiện ghi.** DLK-01 có tên và mô tả nhưng không có trạng thái thiếu tên. Luồng tạo cũ ngầm cần biểu mẫu.

**Thiết kế.** Bấm tạo là ghi ngay một mục rỗng rồi mở luôn:

- **Truyện** mở trang Truyện, ô tên ở chế độ sửa.
- **Chương** mở Soạn thảo.
- **Quyển** mở trang Quyển.

| Phần | Đặc tả |
|---|---|
| Trường | `title?`, `description?`. Trống nghĩa là chưa đặt. Không lưu chuỗi giữ chỗ vào dữ liệu |
| Nhãn hiển thị (dẫn xuất) | **Truyện:** danh sách ghi “Truyện chưa đặt tên”, ô sửa ghi “Đặt tên truyện” · **Quyển:** nhãn theo thứ tự (Quyển 2), ô sửa “Đặt tên quyển” · **Chương:** “Chương N · Đặt tên chương” · **Mô tả trống:** “Thêm mô tả” |
| Sửa tại chỗ | Enter lưu, Esc hủy lần sửa (mục vẫn còn). Lưu chuỗi rỗng hoặc toàn khoảng trắng thì trở về chưa đặt |
| Tìm, sắp xếp | Nhãn giữ chỗ không vào chỉ mục. Sắp theo tên: mục chưa đặt tên xếp sau, giữa chúng theo thời điểm tạo |
| Hoàn tác | Thông báo sau khi tạo có **Hoàn tác** (xóa mềm theo 10 §6). Sau đó, xóa như mục thường |
| Xuất, đăng | Kiểm tra trước khi xuất báo “Chưa đặt tên” nhưng không chặn |
| Trạng thái | TT-01, TT-02 |

### BS-02 · Bìa mặc định và bìa kế thừa

**Hiện ghi.** DLK-01 ghi “bìa hoặc tham chiếu bìa”. DLK-04 quản lý ảnh. Không nói về mục chưa có ảnh.

| Phần | Đặc tả |
|---|---|
| Trường | `cover_asset_id?` · Quyển thêm `cover_mode: inherit \| own` |
| Bìa mặc định | Dựng từ ID (màu ổn định) và tên đang hiển thị. Không tạo tài nguyên, không vào gói. Đổi tên không đổi màu |
| Quyển | `inherit` dùng bìa hiệu lực của Truyện và ghi “Kế thừa Truyện”. Chọn ảnh thì chuyển sang `own` |
| Gỡ ảnh | Trở về bìa mặc định (Truyện) hoặc kế thừa (Quyển). Byte ảnh cũ theo quy tắc dọn ở 17 §5.4 |
| Trạng thái | TT-03 |

### BS-03 · Quyển có trang riêng

**Hiện ghi.** 16 P03 có Bản thảo, Chương, công cụ và tiến độ. DLK-01 dùng chung trường cho mọi cấp.

**Thiết kế.** Trang Quyển dùng cùng bố cục trang Truyện: bìa, tên, mô tả, thể loại, bộ công cụ, danh sách Chương, Bản thảo trong Quyển và nút thêm Chương.

| Phần | Đặc tả |
|---|---|
| Trường | `book_id`, `story_id`, `order`, `title?`, `description?`, bìa theo BS-02, `genre_mode: inherit \| own`, `genres[]`, bộ công cụ theo BS-08 |
| Thể loại | Mặc định kế thừa thể loại Truyện. Sửa thẻ ở Quyển thì chuyển sang `own` và giữ riêng. Đổi thể loại Truyện chỉ cập nhật các Quyển đang kế thừa. Có lệnh “Dùng lại thể loại của Truyện” |
| Hiển thị | Thẻ thể loại kế thừa ghi “Kế thừa Truyện”. Thể loại Quyển dùng cho lọc trong Thư viện cùng với thể loại Truyện |
| Trạng thái | TT-04 |

### BS-04 · Số Chương và đánh số lại

**Hiện ghi.** DLK-01 có vị trí và thứ tự kể theo nhánh, chưa nói tới số Chương. 17 §5.5 ghi lịch sử lệnh dời.

**Thiết kế A0.**

- Chương mới mang số cuối của Quyển + 1.
- Thêm vào một Quyển không phải Quyển cuối thì các Chương sau được đánh số lại. Thông báo nêu khoảng số đã đổi.

| Phần | Đặc tả |
|---|---|
| Số hiển thị | Dẫn xuất từ thứ tự kể trong nhánh, không lưu cứng. Tiêu đề tách khỏi số: “Chương 12 · Cầu Bến Gió” = số dẫn xuất + `title` |
| Cách đánh số (theo Truyện) | `number_mode: continuous` (liên tục cả Truyện, mặc định như A0) hoặc `per_book` (mỗi Quyển từ 1). Giữ cả hai làm tùy chọn trong thiết lập Truyện |
| Ngoài dãy | `number_exempt` cùng `label?` cho Mở đầu, Ngoại truyện, Vĩ thanh. Không chiếm số |
| Đánh số lại | Thêm, dời, xóa mềm Chương tính lại số. Lệnh ghi khoảng số trước–sau để thông báo và hoàn tác. Lịch sử theo 17 §5.5 |
| Nhánh | Chương riêng của nhánh đánh số tiếp từ điểm rẽ, có hậu tố nhánh (12C) |
| Lần đăng | Bản ghi đăng lưu `number_at_publish` và tiêu đề lúc đăng, để lịch sử đăng không đổi khi đánh số lại |

### BS-05 · Truyện chưa chia Quyển

**Hiện ghi.** DLK-01 cho phép Chương trong hoặc ngoài Quyển. Chưa có quy tắc khi tạo Quyển đầu tiên.

| Phần | Đặc tả |
|---|---|
| Trạng thái | TT-05 **Chưa chia Quyển**, dẫn xuất khi Truyện có 0 Quyển. Trang Truyện hiện danh sách Chương phẳng, không có hàng tab Quyển |
| Quyển đầu tiên | **Chốt 24/11.** Thêm Quyển luôn tạo Quyển trống, kể cả Quyển đầu tiên; các Chương đã có chuyển sang Chương ngoài Quyển và không chiếm số. Lý do: Truyện còn ngoại truyện và bản thảo nháp, gom hết là không thỏa đáng |
| Gom Chương vào Quyển | Lệnh riêng. Tác giả chọn từng Chương ngoài Quyển (ngoại truyện bỏ chọn sẵn; Bản thảo chưa thành Chương không có trong danh sách), chọn Quyển đích hoặc Quyển mới. Chương được chọn vào cuối Quyển đích theo thứ tự kể và được đánh số lại. Xem trước và hoàn tác cả lượt theo giao dịch dời nhóm (17 §5.5) |
| Quyển sau | Tạo rỗng ở cuối |

### BS-06 · Chương trống, Bản thảo chưa thành Chương

| Phần | Đặc tả |
|---|---|
| Chương trống (TT-06) | Dẫn xuất khi độ dài bản chính bằng 0. Không tính vào Đã viết, tiến độ, số chữ. Danh sách ghi “Trống”. Không tự xóa khi rời đi |
| Viết tiếp | Ưu tiên Chương có lần sửa nội dung gần nhất. Chương chỉ vừa tạo mà chưa có chữ không chiếm điểm Viết tiếp của Truyện, trừ khi đang mở |
| Bản thảo trong Truyện/Quyển (TT-07) | Tạo từ trang Truyện hoặc Quyển, mở Soạn thảo ngay. Xếp sau các Chương, không có số. Có lệnh **Tạo Chương** (giữ ID Doc theo 10 §6 bước 1) |
| Nhãn trạng thái Chương (chốt 24/11) | Một bộ 6 nhãn trên hai trục. **Đang viết** (dữ kiện viết): `plan` Dự kiến, `writing` Đang viết. **Tác giả xác nhận** (DLK-15): `done` Xong nháp, `edit` Đã biên tập, `ready` Sẵn sàng đăng (theo đích), `pub` Đã đăng (dẫn xuất từ lần đăng). Truyện lưu `chapter_labels[]` là các nhãn tác giả bật, mặc định `[plan, writing, done]`; Quyển dùng của Truyện. Nhãn hiển thị là nhãn bật cao nhất không vượt trạng thái thật trên trục xác nhận; `plan`/`writing` tắt thì không hiện nhãn. Tắt nhãn không xóa dữ kiện. Bộ lọc Trạng thái chỉ hiện nhãn đang bật và Bản thảo |

## 3. Cấu hình

### BS-07 · Thể loại và gợi ý gói

**Hiện ghi.** DLK-01 ghi “thể loại”, không có danh mục và không nối với cấu hình.

| Phần | Đặc tả |
|---|---|
| Trường | `genres[]` theo Truyện hoặc Quyển: thẻ trong danh mục có sẵn hoặc thẻ tác giả tự đặt |
| Danh mục | Mỗi thể loại có `pack?` để gợi ý. Bảng ánh xạ ở dưới, phiên bản theo app |
| Gợi ý | Thêm thể loại có gói chưa bật thì hiện gợi ý **Thêm vào bộ công cụ** hoặc **Để sau**. Thêm là áp gói qua BS-08 kèm thông báo có hoàn tác |
| Để sau | TT-08 lưu cục bộ theo (mục, gói). Không nhắc lại cho cùng cặp, trừ khi tác giả mở bảng bộ công cụ |

| Gói | Thể loại gợi ý |
|---|---|
| Fantasy | Huyền huyễn, Fantasy, Khoa học viễn tưởng |
| Tiên hiệp | Tiên hiệp, Tu chân, Võ hiệp |
| Trinh thám | Trinh thám, Bí ẩn, Kinh dị |
| Tình cảm | Ngôn tình, Tình cảm |
| LitRPG | LitRPG, Hệ thống |
| Lịch sử | Lịch sử, Dã sử |
| Đồng nhân | Đồng nhân |
| Đời thường | Đời thường, Hiện đại, Học đường |
| Truyện ngắn | Truyện ngắn, Tản văn |
| Không gợi ý | Văn học hiện thực, Gia đình, Miền Tây sông nước, Thiếu nhi |

### BS-08 · Bộ công cụ

**Hiện ghi.**

- Hồ sơ sáng tác §3.1 có ba preset: Viết tự do, Lập kế hoạch, Kết hợp.
- 17 §4.1: Quyển kế thừa theo từng khóa.
- DLK-18 giữ “bộ mặc định Truyện đã nhận”.

**Thiết kế A0.** Bộ công cụ gồm hai phần:

- **Cách viết**, chọn một trong bốn:
  - Viết tự do
  - Kết hợp
  - Lập kế hoạch
  - Tự chọn từ đầu (chỉ Thư viện và Soạn thảo)
- **Gói**, chọn nhiều trong 13 gói thuộc ba nhóm:
  - **Thể loại:** Fantasy, Tiên hiệp, Trinh thám, Tình cảm, LitRPG, Lịch sử, Đồng nhân, Đời thường.
  - **Cấu trúc, quy mô:** Đa tuyến, Series nhiều Quyển, Truyện ngắn.
  - **Phát hành, ngôn ngữ:** Đăng kỳ, Dịch và song ngữ.

Quyển ghi “Kế thừa Truyện” hoặc “Khác Truyện”.

| Phần | Đặc tả |
|---|---|
| Trường | `kit = { base, packs[], catalog_version, applied_at }` ở Truyện. Quyển thêm `kit_mode: inherit \| own` và `kit?` |
| Quan hệ với preset | Ba cách viết đầu trùng ba preset cũ. Tự chọn từ đầu là mới. Gói là lớp mặc định thêm lên các khóa thiết lập (mức mô-đun, policy, bộ định dạng vai trò). Không có preset riêng cho từng tổ hợp, đúng tinh thần Hồ sơ §3.1 |
| Quyển khác Truyện | Trên giao diện là cả bộ. Trong dữ liệu chỉ ghi đè các khóa mà bộ của Quyển quyết định. Khóa khác vẫn kế thừa theo từng khóa như 17 §4.1, nên không mâu thuẫn |
| Áp, đổi | Xem trước nguồn và thay đổi, giữ khóa tác giả cố định, hoàn tác một lượt (như CFG-21). Bỏ gói không xóa dữ liệu; mô-đun về mức Tắt theo 17 §4.1 |
| Nhãn | “Kế thừa Truyện · Kết hợp + Series nhiều Quyển, Dịch, song ngữ” · “Khác Truyện · …” |
| Trạng thái | TT-09 |

## 4. Phiên bản, bản dịch, đăng tải

### BS-09 · Bản chính tự động

**Hiện ghi.** DLK-03 và 17 §5.1 ghi “bản chính do tác giả chọn”. Không nói về lúc chưa chọn.

| Phần | Đặc tả |
|---|---|
| Trường | Ở `doc_heads` theo (ngữ cảnh/nhánh, Doc): `main_version_id?`. Trống nghĩa là tự động |
| Bản chính hiệu lực (dẫn xuất) | Tự động là phiên bản có lần lưu bền gần nhất trong nhánh, thường là bản đang viết. Thư viện, Tìm kiếm, số chữ Truyện đọc bản này |
| Nhãn | “chính · tự động” và “chính” |
| Quy tắc | Khi tự động, tạo phiên bản mới thì bản mới thành chính. Khi tác giả đã chọn, bản chính không đổi. Lệnh “Chọn làm bản chính (thôi tự động)” và “Về tự động”. Lần đăng và mốc đã gửi không đổi theo |
| Trạng thái | TT-10 |

### BS-10 · Đánh số mốc và lý do giữ

**Hiện ghi.** DLK-03 liệt kê các mốc cần giữ. 17 §5.1/§5.3 có mốc ghim và lý do. Chưa có cách đánh số và tập lý do đóng.

| Phần | Đặc tả |
|---|---|
| Đánh số | `v{số phiên bản}.{số mốc}`, số mốc là số nguyên tăng trong phiên bản, so theo số (2.10 sau 2.9). Tên hiển thị đổi được, số thì không |
| Tập lý do | Nguồn dịch · Đã đăng (kèm danh sách đích) · Đã gửi · Sẵn sàng đăng · Đã rà · Điểm rẽ nhánh · Tác giả ghim. Một mốc có thể nhiều lý do |
| Nguồn lý do | Chỉ **Tác giả ghim** là dữ kiện lưu. Các lý do khác dẫn xuất từ bản ghi tham chiếu (dịch, đăng, gửi, rà, nhánh). Hết tham chiếu thì hết lý do |
| Bỏ ghim | Còn lý do nghiệp vụ thì mốc vẫn được giữ, và hiện “Đang giữ vì …” |
| Không lý do | Ghi “Lịch sử tự động, có thể được rút gọn” theo 17 §5.3 |
| Trạng thái | TT-11 |

### BS-11 · Trạng thái bản dịch

**Hiện ghi.** 09 · 07 có Chưa rà, Đã rà, Cần rà, Thiếu bản nguồn và “gợi ý xem lại nguồn”. Chưa có thứ tự ưu tiên và số mốc.

| Ưu tiên | Trạng thái (dẫn xuất) | Điều kiện |
|---|---|---|
| 1 | **Thiếu bản nguồn** | Phiên bản nguồn đã dùng không mở được |
| 2 | **Cần rà · N mốc mới** | Phiên bản nguồn có N mốc sau mốc đã dùng |
| 3 | **Nguồn đang viết** | Mốc đã dùng thuộc bản đang viết. Báo trước “sẽ Cần rà khi có mốc mới” |
| 4 | **Lệch bản chính** | Nguồn khác bản chính hiệu lực của ngôn ngữ gốc. Chỉ gợi ý xem lại, không đổi liên kết |
| 5 | **Đã rà** / **Đang dịch** | Có lượt rà ghim cả hai phía / chưa có lượt rà |

Đề xuất đổi nhãn “Chưa rà” trên giao diện thành **Đang dịch** và giữ tên dữ liệu cũ. Trạng thái bị đè (ví dụ Lệch bản chính khi đang Cần rà) vẫn xem được trong chi tiết. Mã là TT-12.

### BS-12 · Hai cách cập nhật bản dịch

| Phần | Cách 1 · Từ bản dịch cũ | Cách 2 · Dịch lại từ bản gốc mới nhất |
|---|---|---|
| Tạo | Phiên bản dịch mới chép từ mốc dịch đã chọn | Phiên bản dịch trống hoặc bản thô mới, không chép bản cũ |
| Nguồn | Tác giả chọn: bản chính hoặc bản mới nhất | Bản mới nhất (có thể đang viết) hoặc bản chính |
| So nguồn | So mốc nguồn cũ → mốc nguồn mới theo neo đoạn. Đánh dấu từng đoạn | Không cần |
| Trường | `origin: from_translation \| fresh`, `prev_translation_revision?`, `source_revision` | `origin: fresh`, `source_revision` |
| Trạng thái đoạn (TT-13) | **Cần dịch lại** (nguồn đổi) · **Không đổi** · **Đã dịch lại** (tác giả đánh dấu xong, lưu theo neo) | Không có |

### BS-13 · Nhiều đích đăng

**Hiện ghi.**

- DLK-15 có đích và bản ghi đăng.
- 17 §5.5 để đợt đầu chỉ một đích mặc định; nhiều đích thuộc đợt mở rộng.
- A13 đã thiết kế bốn đích cho một Chương, mỗi đích một trạng thái.

| Phần | Đặc tả |
|---|---|
| Đích | `publication_targets(target_id, story_id, name, url_base?, language?)`. Tác giả đặt tên |
| Bản ghi đăng | Như DLK-15, thêm `number_at_publish` và tiêu đề lúc đăng (BS-04) |
| Theo đích (dẫn xuất, TT-14) | **Chưa đăng** · **Đã đăng · bản x** · **Có bản cập nhật chờ đăng** (bản chính mới hơn bản đã đăng ở chính đích đó) · **Sẵn sàng đăng** (xác nhận gắn đích) · **Chưa gắn bản** |
| Gắn bản | Gợi ý mốc gần nhất trước ngày đăng; tác giả xác nhận rồi mới ghi |
| Đổi bản chính | Không chuyển nhãn Đã đăng; chỉ làm hiện Có bản cập nhật chờ đăng |
| Đợt giao | Mô hình dữ liệu nhiều đích từ đầu. Giao diện đợt đầu có thể chỉ mở một đích, như 17 §5.5 |

### BS-14 · Tạo nhánh

**Hiện ghi.** DLK-13 có nhánh gốc, điểm rẽ theo mốc, phạm vi canon/giả định, phần cảnh chưa kết thúc và phần mang sang làm kế hoạch.

| Phần | Đặc tả |
|---|---|
| Kiểu điểm rẽ | `end` (cuối Chương) · `before` (trước một Chương) · `mid` (trong Chương tại một mốc). Lilikan gợi ý rẽ trước phần đầu tiên cần viết khác |
| Phần sau điểm rẽ | `plan`: thành dàn ý trong nhánh mới · `copy`: chép làm bản đầu, ID mới, giữ dấu nguồn · `none`: chỉ phần kế thừa. DLK-13 mới có `plan` |
| Kế thừa | Chương trước điểm rẽ; khi `mid` thì gồm cả phần Chương đến mốc. Wiki, Timeline, Ý tưởng đã xác nhận đến điểm rẽ |
| Riêng của nhánh | Chương sau điểm rẽ, phiên bản đánh số lại trong nhánh, Viết tiếp riêng |
| Phạm vi | Chính thống / Giả định. Đổi phạm vi chỉ đổi nhãn, dữ liệu giữ nguyên |
| Đưa nội dung giữa các nhánh | Nhánh giả định không gộp tự động; dùng Sao chép (ID mới, dấu nguồn) hoặc Trích dẫn (ghim revision). Gộp chỉ dành cho tuyến Dạng 2 (BS-19) |
| Trạng thái | TT-15 |

## 5. Truyện có lựa chọn

Đề xuất thêm **DLK-25 · Lựa chọn, tuyến và gộp**, thuộc Lõi dự án và Timeline, mức **mở rộng**.

### BS-15 · Kiểu cấu trúc

| Phần | Đặc tả |
|---|---|
| Trường | Truyện thêm `structure: linear \| choice` (mặc định `linear`) |
| Đơn vị lựa chọn | Cuối Chương (cấp Chương) hoặc trong Chương ở ranh giới cảnh (cấp cảnh, dạng visual novel) |
| Phạm vi nhánh | Thêm `route` (**Tuyến**) bên cạnh Chính thống / Giả định. Tuyến là một đường người đọc có thể đi, không phải phương án tác giả đang thử. Nhánh giả định có thể rẽ từ một tuyến |
| Bật, tắt | Gói Đa tuyến hoặc thiết lập Truyện. Tắt thì giữ dữ liệu và chỉ đọc |

### BS-16 · Lựa chọn Dạng 1

Lựa chọn chỉ đổi cách kể; kết quả của mọi phương án như nhau, và chi tiết được phép nhắc lại về sau.

| Phần | Đặc tả |
|---|---|
| Bản ghi | `choice_point { id, at, form: 1, kind: detour \| order, prompt }` |
| `detour` | `options[{ label, scenes[] }]`, mọi phương án quay về cùng `return_to` |
| `order` | `items[{ id, label, scene }]`. Mọi mục đều diễn ra; người đọc chỉ chọn thứ tự |
| Nhắc lại | Cảnh sau được tham chiếu `recall { choice_point, slot }`, ví dụ “câu hỏi đầu tiên”, và đoạn có điều kiện theo giá trị đó. Nhắc lại không làm đổi tuyến |
| Ràng buộc | Phương án không về đúng `return_to` thì là lỗi ở BS-20 |

### BS-17 · Lựa chọn Dạng 2, kết thúc, tuyến

| Phần | Đặc tả |
|---|---|
| Lựa chọn | `choice_point { form: 2, options[{ label, short_label, target }] }`. `target` là Chương hoặc cảnh trên tuyến khác, hoặc một kết thúc |
| Kết thúc | `ending { id, name, kind: chính \| thật \| xấu \| sớm \| riêng tuyến, color }` |
| Tuyến | Dẫn xuất từ đường từ đầu truyện tới một kết thúc. Tác giả đặt `short_label` để hiện trên bảng |
| Wiki, Timeline | Tuyến có trạng thái hồ sơ và sự kiện riêng sau điểm chọn, như nhánh ở DLK-13 |

### BS-18 · Cờ và điều kiện cấp cảnh

| Phần | Đặc tả |
|---|---|
| Cờ | `flag { id, name }`, được đặt bởi một phương án lựa chọn |
| Điều kiện | Ở cạnh hoặc đoạn: `flag`, `!flag`, hoặc “đã chọn X ở điểm Y” |
| Đoạn có điều kiện | Một cảnh hội tụ giữ nhiều đoạn thay thế theo điều kiện, ví dụ đã đọc thư hoặc chưa |
| Xem thử | Lượt chơi thử lưu cục bộ các cờ đã đặt. Lựa chọn thiếu điều kiện hiện khóa và ghi cờ cần có |

### BS-19 · Gộp nhánh Dạng 2

Một tuyến Dạng 2 nối lại vào tuyến khác khi toàn bộ hồ sơ hai bên khớp, ví dụ khi yếu tố khác biệt đã biến mất (nhân vật chết, vật bị mất), hoặc khi tác giả đã cho qua từng dòng khác nhau.

| Phần | Đặc tả |
|---|---|
| Bản ghi | `merge { id, from_route, at, into, status, decided_at? }` |
| Ảnh chụp so sánh | `rows[{ subject, attribute, value_from, value_into, kind: state \| prop \| history, result }]`, chụp tại lúc tác giả gộp |
| `state` | Trạng thái, vị trí, vật giữ, tài sản, quan hệ. Khớp thì qua; yếu tố đã biến mất tính là khớp. Không khớp thì tác giả quyết như mệnh đề (chốt 24/11): sửa nhánh, hoặc **Cho qua · không ảnh hưởng cốt truyện**. Ví dụ: một nhân vật có 1.000 vàng ở nhánh này và 100 vàng ở nhánh kia, nhưng bị giết ngay ở điểm gộp và nhân vật chính bỏ chạy không lấy tiền |
| `prop` | Mệnh đề (BS-22). Khớp thì qua. Không khớp thì tác giả quyết: sửa, hoặc **Cho qua · không ảnh hưởng cốt truyện** (ghi lý do vào dòng) |
| Cho qua | Dòng cho qua ghi `passed_by_author`, lý do và mốc hai bên. Nội dung dùng chung sau điểm gộp đọc tới dòng đó thì Lilikan báo ở Kiểm tra |
| `history` | “Đã từng…”. Không chặn gộp; giữ riêng theo tuyến để cảnh sau đọc được |
| Sau gộp | Chương sau điểm nối dùng chung. Đoạn đọc lịch sử theo tuyến dùng điều kiện của BS-18 |
| Mất hiệu lực | Sửa phía trước điểm gộp làm một dòng `state` hoặc `prop` chưa được cho qua lệch đi thì gộp mất hiệu lực, báo ở Kiểm tra, đường nối trở về dạng thử |
| Trạng thái | TT-17 |

### BS-20 · Kiểm tra cấu trúc lựa chọn

Kết quả dẫn xuất theo DLK-22, ghi phiên bản nguồn đã kiểm. Các lỗi:

- Cờ được dùng mà không nơi nào đặt.
- Ngõ cụt (cảnh tới được nhưng không có lựa chọn ra và không phải kết thúc).
- Kết thúc không tới được.
- Dạng 1 không về đúng điểm.
- Gộp mất hiệu lực.

Mỗi lỗi có đích mở và gợi ý sửa nếu có. Mã là TT-18.

## 6. Bản ghi mới khác

### BS-21 · Bộ định dạng vai trò

**Hiện ghi.** 09 Kiểm tra › Thành phần văn bản cho gán nhãn theo đoạn rồi tính tỷ lệ. Chưa có bộ ký hiệu.

| Phần | Đặc tả |
|---|---|
| Bộ | `role_format { id, scope: app \| story \| draft \| translation, preset?, marks{ mark → role \| off }, custom_roles[{ id, name, group }], rule_version }` |
| Nhóm | Hội thoại · Suy nghĩ · Thông tin · Khác · Ngoài phạm vi · Theo câu chứa nó |
| Phạm vi | Mặc định ở Cài đặt cho Truyện mới. Truyện đặt riêng; bản thảo ghi đè được; bản dịch có bộ riêng. Gói LitRPG bật bộ Web novel, hệ thống |
| Quyết định theo chỗ | `decisions[{ anchor, choice }]` cho ngoặc kép chưa chắc (**Ghi nhớ**: câu thoại / chữ trong câu) và nhãn gán tay, neo theo đoạn |
| Ưu tiên | Nhãn gán tay > ký hiệu bao ngoài > ký hiệu bên trong |
| Kết quả | Dẫn xuất kèm `rule_version`. Đổi bộ thì tính lại, giữ quyết định đã có. Không sửa bản văn |
| Mức | Tỷ lệ thành phần văn bản và độ phủ là chức năng **Cơ bản** của Kiểm tra (chốt 24/11). Gợi ý vai trò tự động theo ngôn ngữ thuộc Nâng cao |
| Trạng thái | TT-19 |

### BS-22 · Mệnh đề và lượt

Tóm tắt từ rà soát 22/11. Mệnh đề là bản ghi riêng thuộc Wiki Nâng cao, không phụ thuộc Timeline.

| Phần | Đặc tả |
|---|---|
| Mệnh đề | `proposition { id, text, subjects[], truth?, scope, nested_of? }` |
| Lượt | `beat { proposition, person, kind, implied?, anchor, moment? }`. `kind`: chứng kiến, nói, phản bác, lộ dấu hiệu, giả vờ, tuyên truyền, bằng chứng, lật vỏ |
| Nhận thức (dẫn xuất) | Theo người và mốc: Biết · Tin · Hiểu sai · Chưa biết. Có hai tầng Tin thật / Thể hiện |
| Dùng ở | Hồ sơ mục Ai biết gì, Duyệt Wiki sau Chương, so sánh khi gộp (BS-19) |

### BS-23 · Ảnh

| Phần | Đặc tả |
|---|---|
| Mục Ảnh | `image { id, asset_id, title?, caption?, alt?, scope: story \| độc lập, tags[], links[] }`, với `links` tới hồ sơ, cảnh, Ý tưởng |
| Byte | Theo DLK-04 và 17 §5.4. Bìa vẫn là tham chiếu riêng của Truyện/Quyển |
| Trạng thái | **Thiếu tệp** (byte bắt buộc không có) · **Dùng ở N nơi** (dẫn xuất) · **Lưu trữ** |

### BS-24 · Mẫu mục nhỏ hồ sơ Wiki

| Phần | Đặc tả |
|---|---|
| Mẫu | `section_template { type, section, name, field_kind, by_moment, order }`. `section` là một trong 8 mục lớn; `field_kind` là một trong 8 kiểu. Áp cho mọi hồ sơ cùng loại |
| Giá trị | Theo hồ sơ; theo mốc khi `by_moment` |
| Ghim | `pinned` theo hồ sơ và mục |
| Hiển thị | Mục không áp dụng thì mờ, mục trống thì ẩn (dẫn xuất theo loại và giá trị) |

### BS-25 · Trạng thái giao diện cục bộ

Bổ sung vào 11 §5 và DLK-17, DLK-18. Không lưu nghiệp vụ, không đi theo gói.

| Trạng thái | Giữ | Ghi chú |
|---|---|---|
| Đang sửa tại chỗ (TT-20) | Trong phiên | Khóa `mục\|trường` và bản nháp. Chuyển trang thì lưu nếu hợp lệ, Esc thì bỏ |
| Bảng nổi thể loại, bộ công cụ đang mở | Trong phiên | Mở một bảng thì đóng bảng kia |
| Gợi ý gói **Để sau** (TT-08) | Trên máy | Theo (mục, gói) |
| Hiện thêm Chương (Quyển quá 10 Chương), mục gập | Trên máy | Theo mục |
| Bộ lọc bảng phiên bản (hiện bản dịch, hiện nhánh) | Trên máy | Theo Truyện |
| Lượt chơi thử và cờ (BS-18) | Trên máy | Không ảnh hưởng dữ liệu tuyến |
| Khung phụ theo bản thảo (chốt 24/11) | Trên máy | Mỗi bản thảo giữ `side_panes[]` (đích, vai trò) và bố cục khung lúc rời đi. Mở lại bản thảo thì mở lại các khung phụ ấy; chưa có thì mở một khung. Thứ tự **Mở gần nhất** chỉ tính lần mở bản thảo ở khung chính và chỉ có ở danh sách bản thảo |
| Thông báo có Hoàn tác | Trong phiên | Hết hạn thì lệnh vẫn hoàn tác được qua lịch sử nếu có hỗ trợ |

## 7. Trạng thái chưa có

| Mã | Trạng thái | Đối tượng | Vào khi | Ra khi | Hiện ở | Lưu |
|---|---|---|---|---|---|---|
| TT-01 | Chưa đặt tên | Truyện, Quyển, Chương | Tạo mới; lưu tên rỗng | Đặt tên | Danh sách, trang, tab, xuất | Dẫn xuất từ `title` trống |
| TT-02 | Chưa có mô tả | Truyện, Quyển | Tạo mới; xóa mô tả | Viết mô tả | Trang (“Thêm mô tả”) | Dẫn xuất |
| TT-03 | Bìa mặc định / Kế thừa Truyện | Truyện / Quyển | Chưa chọn ảnh; gỡ ảnh | Chọn ảnh | Thẻ, trang | `cover_asset_id`, `cover_mode` |
| TT-04 | Thể loại kế thừa Truyện | Quyển | Tạo Quyển | Sửa thẻ ở Quyển | Trang Quyển | `genre_mode` |
| TT-05 | Chưa chia Quyển | Truyện | 0 Quyển | Tạo Quyển đầu (Quyển trống; Chương đã có thành Chương ngoài Quyển) | Trang Truyện | Dẫn xuất |
| TT-06 | Trống | Chương, Bản thảo | Độ dài bản chính = 0 | Có chữ được lưu | Danh sách, tiến độ | Dẫn xuất |
| TT-07 | Chưa thành Chương | Bản thảo trong Truyện/Quyển | Tạo bản thảo trong Truyện/Quyển | Tạo Chương | Trang Truyện, Quyển | Theo DLK-01 |
| TT-08 | Đang gợi ý gói / Để sau | (mục, gói) | Thêm thể loại có gói chưa bật | Thêm gói; bấm Để sau | Bảng thể loại | Cục bộ |
| TT-09 | Kế thừa Truyện / Khác Truyện | Bộ công cụ của Quyển | Tạo Quyển / đổi bộ ở Quyển | Đổi lại | Chip bộ công cụ | `kit_mode` |
| TT-10 | Bản chính tự động | Doc theo nhánh | Chưa chọn; Về tự động | Tác giả chọn | Nhãn phiên bản, Thư viện | `main_version_id` trống |
| TT-11 | Được giữ vì… / Có thể rút gọn | Mốc | Có tham chiếu hoặc ghim / hết lý do | Ngược lại | Bảng phiên bản | Ghim lưu; còn lại dẫn xuất |
| TT-12 | Thiếu bản nguồn · Cần rà N · Nguồn đang viết · Lệch bản chính · Đã rà · Đang dịch | Bản dịch | Theo BS-11 | Theo BS-11 | Nhãn bản dịch, khung đối chiếu | Dẫn xuất từ quan hệ dịch và lượt rà |
| TT-13 | Cần dịch lại · Không đổi · Đã dịch lại | Đoạn bản dịch (Cách 1) | Tạo từ bản dịch cũ | Tác giả đánh dấu | Khung đối chiếu | Dấu “Đã dịch lại” lưu theo neo |
| TT-14 | Chưa đăng · Đã đăng bản x · Có bản cập nhật chờ đăng · Sẵn sàng đăng · Chưa gắn bản | (Chương, ngôn ngữ, đích) | Theo BS-13 | Theo BS-13 | Mục Đã đăng ở đâu, trang Truyện | Dẫn xuất từ bản ghi đăng và xác nhận |
| TT-15 | Cảnh chưa kết thúc · Chương kế hoạch · Lưu trữ | Nhánh và phần trong nhánh | Rẽ giữa Chương; mang làm kế hoạch; lưu trữ nhánh | Viết xong cảnh; viết Chương; khôi phục | Bảng nhánh, Timeline | Nghiệp vụ |
| TT-16 | Lựa chọn bị khóa | Phương án lựa chọn trong lượt thử | Thiếu cờ | Có cờ | Xem thử | Cục bộ |
| TT-17 | Còn N khác biệt chờ tác giả sửa hoặc cho qua · Cho qua · Sẵn gộp · Đã gộp · Mất hiệu lực | Gộp tuyến | Theo BS-19 | Theo BS-19 | Bảng gộp, Kiểm tra | Nghiệp vụ, kèm ảnh chụp so sánh |
| TT-18 | Ngõ cụt · Cờ không đặt · Kết thúc không tới được · Không về đúng điểm | Cấu trúc lựa chọn | Theo BS-20 | Sửa | Kiểm tra | Dẫn xuất |
| TT-19 | Chưa phân loại · Chưa chắc · Ngoài phạm vi | Vùng văn bản | Cặp chưa đóng; ngoặc kép mơ hồ; ghi chú tác giả | Sửa ký hiệu; Ghi nhớ | Kiểm tra › Thành phần văn bản | Dẫn xuất; quyết định lưu theo neo |
| TT-20 | Đang sửa tại chỗ | Tên, mô tả | Bấm vào tên/mô tả | Enter, Esc, rời trang | Trang Truyện, Quyển, Soạn thảo | Trong phiên |

## 8. Chỗ sửa trong tài liệu hiện hành

| Tài liệu · vị trí | Sửa |
|---|---|
| 10 · DLK-01 | Tên và mô tả trống, bìa mặc định và kế thừa, trường Quyển, cách đánh số và ngoài dãy, Quyển đầu tiên gom Chương, Chương trống (BS-01–06) |
| 10 · DLK-03 | Bản chính tự động, đánh số mốc, tập lý do giữ (BS-09, BS-10) |
| 10 · DLK-13 | Ba kiểu điểm rẽ, ba cách mang sang, đổi phạm vi, lưu trữ, phạm vi Tuyến (BS-14, BS-15) |
| 10 · DLK-14 | Thứ tự trạng thái, hai cách cập nhật, trạng thái đoạn (BS-11, BS-12) |
| 10 · DLK-15 | Nhiều đích, trạng thái theo đích, số Chương lúc đăng (BS-13) |
| 10 · DLK-18 | Cách viết + gói, thể loại → gói, bộ định dạng vai trò (BS-07, BS-08, BS-21) |
| 10 · bảng DLK | Thêm DLK-25 Lựa chọn, tuyến và gộp (BS-15–20) |
| 10 · §5 | Thêm dòng “Nhãn giữ chỗ và dữ liệu thật” (BS-01) và “Bản chính tự động và bản đang viết” (BS-09) |
| 11 · §4, §5 | Bên ghi/đọc của bộ công cụ, bộ định dạng vai trò, gộp tuyến; trạng thái cục bộ ở BS-25 |
| Hồ sơ sáng tác · §3.1, CFG-21 | Thay ba preset bằng bốn Cách viết và 13 gói; ánh xạ thể loại → gói |
| 17 · §4.1 | Quyển khác Truyện chỉ ghi đè các khóa mà bộ của Quyển quyết định |
| 17 · §5.1 | `doc_heads.main_version_id` cho phép trống (tự động) |
| 17 · §5.3 | Tập lý do giữ đóng; chỉ ghim là dữ kiện lưu |
| 17 · §5.5 | Mô hình nhiều đích từ đầu; `number_at_publish` |
| 09 · 01 Thư viện | Tạo tức thì, không biểu mẫu; trang Quyển |
| 09 · Kiểm tra › Thành phần văn bản | Bộ định dạng vai trò thay gán nhãn tay làm cách chính; nhãn tay vẫn ưu tiên |
| 09 · 07 Ngôn ngữ & đối chiếu | Thứ tự trạng thái, hai cách cập nhật |
| 09 · Nhánh và dữ liệu Dùng chung | Quy tắc không gộp cho nhánh giả định; gộp có điều kiện cho tuyến Dạng 2 |
| 16 · P02, P03 | Luồng tạo tức thì; P03 dùng bố cục P02 cùng thể loại và bộ công cụ riêng |

## 9. Ca nghiệm thu

| Ca | Kết quả cần đạt |
|---|---|
| Tạo Truyện rồi đóng app ngay | Mở lại thấy “Truyện chưa đặt tên” với bìa mặc định cùng màu. Tìm “Đặt tên truyện” không ra kết quả |
| Thêm Chương vào Quyển 1 khi Truyện có 2 Quyển, đánh số liên tục | Chương mới là số cuối Quyển 1 + 1, Quyển 2 đánh số lại, thông báo nêu khoảng số. Lần đăng cũ giữ số lúc đăng |
| Tạo Quyển đầu cho Truyện có 5 Chương ngoài Quyển | Cả 5 Chương vào Quyển 1 theo thứ tự. Hoàn tác trả về như cũ |
| Thêm thể loại Trinh thám, bấm Để sau, mở lại app | Không nhắc lại gói Trinh thám cho Truyện này. Mở bảng bộ công cụ vẫn thấy gói để bật |
| Quyển Khác Truyện, rồi Truyện đổi Cách viết | Quyển giữ bộ của mình. Khóa không thuộc bộ Quyển vẫn theo Truyện |
| Chưa chọn bản chính, tạo v6 | v6 thành “chính · tự động”. Thư viện đọc v6. Lần đăng v2.3 vẫn là Đã đăng ở đích cũ |
| Nguồn VI thêm 2 mốc sau mốc bản dịch đã dùng | Bản dịch ghi “Cần rà · 2 mốc mới”. Nếu nguồn đó còn là bản đang viết thì trước đó ghi “Nguồn đang viết” |
| Lần đăng ở nhóm đọc thiếu mốc | Hàng đích ghi Chưa gắn bản, gợi ý mốc gần nhất trước ngày đăng, gắn sau khi tác giả xác nhận |
| Gộp 11B về Ch.15 khi còn một nhân vật sống ở 11B | Chặn gộp, nêu dòng khác biệt. Sau khi viết cảnh nhân vật mất, dòng khớp. Mệnh đề lệch được Cho qua thì gộp được |
| Sửa 11B sau khi gộp làm vật giữ lệch | Gộp Mất hiệu lực, Kiểm tra báo, đường nối về dạng thử |
| Đổi bộ định dạng vai trò | Tỷ lệ tính lại với phiên bản quy tắc mới. Các Ghi nhớ đã trả lời vẫn giữ |

## 10. Cần tác giả quyết

1. Đánh số mặc định: **liên tục cả Truyện** như A0, hay **mỗi Quyển từ 1**? Cả hai là tùy chọn; chỉ cần chọn mặc định.
2. Chương trống bị bỏ lại lâu ngày: giữ mãi, hay gợi ý dọn khi đóng Truyện?
3. Phạm vi **Tuyến** có tách khỏi Chính thống/Giả định như BS-15, hay coi mọi tuyến là Chính thống?
4. Gộp chỉ cho tuyến Dạng 2, hay cho cả nhánh giả định khi hồ sơ khớp?

Đã chốt 24/11: Quyển trống và lệnh Gom Chương (BS-05), nhãn trạng thái Chương (BS-06), cho qua dòng hồ sơ khi gộp (BS-19), tỷ lệ thành phần văn bản là chức năng Cơ bản (BS-21), Mở gần nhất và khung phụ theo bản thảo (BS-25).

## Cách đối chiếu

Đọc 10 (DLK-01–24, §5–6), 11 (§1–6), 17 (§4.1, §5.1–5.5), Hồ sơ sáng tác §3.1, 09 (01 Thư viện, Kiểm tra, 07, Nhánh) và 16 (P01–P03). So với dữ liệu và luồng trong các bảng:

- **A0**: bản ghép, gồm tạo tức thì, trang Quyển, thể loại, bộ công cụ.
- **A13**: phiên bản và nhánh, gồm mục 1–10 cùng phần Cốt truyện lựa chọn, Hai dạng, Gộp.
- **A14**: bộ định dạng vai trò.
- **A8**: mệnh đề, qua rà soát 22/11.

Mục đã có đủ trong tài liệu thì không ghi lại.
