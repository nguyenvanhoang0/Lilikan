# Đối chiếu mục đích · Cách viết, gói công cụ, mức Cơ bản và Nâng cao · 2026-12-30 10:16

- **Tạo lúc** 2026-12-30 10:16 (UTC+07:00)
- **Ảnh hưởng đến** Không có. TL đọc ở bước 5 của lượt điều phối.
- **Bản sửa của** Không có.
- **Main** bd4a5b4815120bd0042bfbe4fbc4d5d5c698be43 · **Lilikan-doc** 1e576cebed7ae2d1e4663225b9ae7559cada1dd5
- **Tóm tắt** Chỗ lệch nặng nhất: Bộ công cụ bật được 13 trong 27 tính năng mà app chưa có gì ở đó, nên chọn gói Tiên hiệp thấy «Nâng cao» sáng lên nhưng không có gì mới. 0 🔴, 4 🟠, 2 🟡, 2 câu hỏi. P-E04 đã duyệt Đạt, đang chờ gộp ở #1368: MD-133 và MD-134 nên sửa trước bản có người dùng thật, vì tới nay chưa ai áp được gói nào.

**Cách kiểm.** Trên `main`, Bộ công cụ mới là màn mẫu và app chưa có chỗ bật tắt. Vì vậy tôi đi thử bản nối lõi của P-E04 (#1246) ở nhánh gộp #1368 (`d8929073`), Chromium 1440x900, bộ lệnh mẫu. MD-134 và MD-135 kiểm thêm trên lõi thật (Linux) bằng ca tạm ngoài repo, đi qua `change_tools` như app.

**Chưa kiểm:** cửa sổ Tauri với kho thật; Windows; màn Lịch và màn Quan hệ trên kho thật (P-E40, P-E38 chưa làm, chỉ đọc phiếu và lõi); cửa sổ dưới 1440 px.

**Kiểu tác giả đã đi thử:** người viết theo mạch, không lập dàn ý (Viết tự do); người dựng thế giới trước, viết tiên hiệp (Kết hợp thêm gói); người viết bộ nhiều Quyển, Quyển 3 mới có dàn ý.

| Đường đi | Kết quả | Chỗ phải dừng lại nghĩ |
|---|---|---|
| Viết theo mạch: trang Truyện → Bộ công cụ → Viết tự do → Áp | 4 lần bấm; xem trước nêu đúng Wiki, Quan hệ, Timeline tắt, dữ liệu giữ; Hoàn tác được | Không |
| Cũng người đó quay về Soạn thảo | nút Timeline vẫn ở cột công cụ | Có (MD-137) |
| Tiên hiệp, Truyện vừa tạo: Bộ công cụ → chọn lại Kết hợp → Áp → Gói → Tiên hiệp → Áp | 7 lần bấm; lượt áp đầu ghi «Không có công cụ nào đổi» | Có (câu hỏi 1) |
| Áp xong gói Tiên hiệp, tìm phần mới | trang Truyện không thêm mục nào | Có (MD-133, MD-134) |
| Quyển 1 bật riêng Timeline, Truyện đang tắt | hàng ghi «Khác Truyện», nhưng không có đường mở Timeline | Có (MD-135) |

## Mong muốn và hiện trạng

Viết từ tài liệu trước khi xem thiết kế, phiếu và mã. «LD» là Lilikan-doc `nghien-cuu/`; «HS» là `docs/hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md`; «09», «16» là các tệp cùng số ở `docs/hien-hanh/`; «ĐT» là `docs/phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md`.

| # | Mong muốn | Nguồn | Kết quả | Bằng chứng |
|---|---|---|---|---|
| 1 | Tác giả mới tạo Truyện cần viết được ngay, để không bị ép quyết định khi chưa biết đủ | LD `01:26`; HS `:303` (CFG-01), `:209` | **Đạt** | Truyện mới theo Kết hợp, không hỏi gì |
| 2 | Người viết theo mạch cần chỉ thấy Ý tưởng và Tìm kiếm, và không bị nhắc thiếu Wiki, để giữ mạch | HS `:79`, `:90`, `:266` (Ca C) | **Đạt một phần** | Tắt đúng ở trang Truyện, menu Tab mới; cột công cụ thì chưa: MD-137 |
| 3 | Người dựng thế giới, hoặc viết theo một thể loại, cần mở đúng nhóm công cụ của mình trong ít bước, để không phải biết trước thứ gì nằm ở đâu | HS `:94`, `:108`; LD `01:77`; A1.2 #51 | **Đạt một phần** | Chọn gói nhanh. Thứ mở ra thì thiếu hoặc không chạy: MD-133, MD-134, MD-136 |
| 4 | Tác giả đổi cách làm giữa chừng cần xem trước, giữ mục tự chỉnh và hoàn tác được, để không sợ mất dữ liệu | HS `:83`, `:307` (CFG-05), `:323` (CFG-21) | **Đạt** | Xem trước, Hủy không ghi, Hoàn tác một lượt, câu «bật lại là thấy»; ca của P-C25 |
| 5 | Tác giả viết bộ nhiều Quyển cần mỗi Quyển một mức riêng, để Quyển dự kiến dùng Timeline dù Truyện đang tắt | HS `:217`, `:272` (Ca F); 09 `:174` | **Sai** | MD-135 |
| 6 | Tác giả cần biết mức đang dùng, từ đâu ra, và vì sao một thứ chưa dùng được | HS `:217`; 16 `:124` | **Đạt một phần** | Có «Tự chỉnh», «Khác Truyện», «Còn thiếu Wiki». Không nói mức đó gồm gì, chưa có gì: MD-133, MD-136 |
| 7 | Tác giả cần được gợi ý công cụ đúng lúc, hoãn hay bỏ được, để không phải tự đi tìm | HS `:213`, `:318` (CFG-16) | **Thiếu** | MD-138 |

## Phát hiện

### MD-133 · 🟠 · Bật «Nâng cao» hay chọn gói thể loại thì sáng lên những phần app chưa có, mà không nói là chưa có

- **Tài liệu muốn:** «Tính năng chưa có trong bản hiện tại ghi “đợt sau”» (ĐT `:338`). Màn này phải hiện «điều kiện còn thiếu» (16 `:124`).
- **Hiện đang:** 13 trong 27 tính năng ở `danh_muc_ma.toml:88-114` không có màn, lệnh hay hàm lõi nào đọc, cả trên `main` lẫn #1368: `wiki.cite`, `wiki.canon`, `wiki.relx`, `wiki.place`, `tl.multi`, `tl.series`, `search.scene`, `tl.calx`, `tl.warp`, `moc.know`, `tl.clue`, `search.state`, `jour.sched`. Tám công cụ có nút Nâng cao thì sáu công cụ bấm vào không đổi gì (Wiki, Quan hệ, Timeline, Lịch, Dữ kiện theo mốc, Tiến độ); chỉ Ý tưởng và Đối chiếu bản dịch có thật.
  - Đi thử gói Tiên hiệp: xem trước ghi «Quan hệ và thế giới: Cơ bản → Nâng cao. Lịch và thời gian thế giới · Nâng cao. Dữ kiện theo mốc · Nâng cao.», áp xong ghi «Đã áp», trang Truyện vẫn đúng các mục cũ.
  - Kế hoạch đợt 6 đã hẹn ghi «chưa có trong bản này» cho ba chỗ (`Lilikan-Ke-hoach-dot-5-va-6-2026-12-28.md:44`, `:45`, `:49`, từ MD-55, MD-65, MD-125). Không phiếu nào làm câu đó: P-E04 và #1246 không có, chữ của màn cũng không có. Mười tính năng còn lại chưa ai nhắc.
- **Tác giả gặp gì:** viết tiên hiệp, chọn gói, thấy ba công cụ lên Nâng cao rồi đi tìm sư môn, tầng của cảnh giới, thời gian bí cảnh. Không thấy ở đâu, không biết do mình chưa tìm ra hay app hỏng. Lần sau không tin nút này nữa.
- **Đề xuất nhỏ nhất:** danh mục thêm một dấu cho tính năng chưa có. Màn đọc dấu đó: công cụ mà mọi phần Nâng cao đều chưa có thì nút Nâng cao mờ, kèm «Nâng cao chưa có trong bản này»; xem trước gói thêm một dòng «Chưa có trong bản này: …». Phiếu nào làm xong tính năng thì bỏ dấu.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S sau P-E04; `danh_muc_ma.toml`; câu hẹn ở Kế hoạch đợt 6 trỏ về phiếu đó.
- **Ai quyết:** TL.

### MD-134 · 🟠 · Bốn gói bật Lịch mà không tạo được lịch; gói Trinh thám bật Quan hệ mà không thêm được quan hệ

- **Tài liệu muốn:** Tiên hiệp cần tính theo «bí cảnh thời gian chạy khác; trùng sinh» (ĐT `:360`). Trinh thám cần «Quan hệ theo góc nhìn từng nhân vật» (ĐT `:361`). «Bật NC là mở đúng phần đó, dữ liệu dùng chung một mô hình» (A10 §3), tức phần Nâng cao đứng trên phần Cơ bản.
- **Hiện đang:**
  - `tien`, `mys`, `fanf`, `pov` có `tl.world` mà không có `tl.cal` (`danh_muc_ma.toml:233`, `:234`, `:238`, `:240`). Lõi đòi `tl.cal` để tạo lịch (`m05_cal/mod.rs`, hàm `require`). Ca tạm, cả bốn gói, trên Viết tự do lẫn Kết hợp: tạo lịch trả `module.off` (`tl.cal`). P-E40 `:34` sẽ ẩn hẳn phần lịch ở các Truyện này.
  - `mys` có `wiki.relx` mà không có `wiki.rel`. Chọn Viết tự do rồi thêm Trinh thám: hàng Quan hệ bật ở Nâng cao, thêm quan hệ trả `module.off` (`wiki.rel`). Trên Kết hợp thì chạy, vì Kết hợp đã có `wiki.rel`.
  - Lối ra khó đoán. Với Lịch, về Cơ bản hay lên lại Nâng cao đều không được; phải tắt rồi bật lại. Với Quan hệ thì về Cơ bản mới dùng được, còn Nâng cao thì không.
- **Tác giả gặp gì:** hàng Lịch ghi «Ghi giờ cảnh theo lịch của Truyện.» và đang bật ở Nâng cao, nhưng tới lúc đặt lịch tu chân của mình thì không có chỗ nào. Người viết trinh thám thấy Quan hệ «Nâng cao» mà không ghi được ai là anh em của ai.
- **Đề xuất nhỏ nhất:** thêm `tl.cal` vào bốn gói và `wiki.rel` vào `mys`. Thêm một ca kiểm danh mục: gói hay cách viết nào có tính năng Nâng cao của một công cụ thì phải có phần Cơ bản mà lõi đòi để ghi. Đổi trước khi có người áp gói: lượt áp chỉ lưu tên gói, nên đổi sau thì Truyện cũ đổi theo (#409 · 30/12 09:30 mục 9 nêu cùng chuyện cho P-F55).
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ XS, hoặc gộp vào P-F55 (cùng tệp danh mục); bảng A10 mục 2.
- **Ai quyết:** TL.

### MD-135 · 🟠 · Bật riêng một công cụ cho một Quyển: app báo đã bật nhưng không dùng được

- **Tài liệu muốn:** «Quyển dự kiến dùng Timeline dù cấp Truyện đang tắt công cụ đó» (HS `:217`). «Quyển có thể bật công cụ đang Tắt ở cấp Truyện» (09 `:174`). Ca F: «Quyển 3 chỉ có Timeline» (HS `:272`).
- **Hiện đang:** đi thử Truyện theo Viết tự do, chọn phạm vi Quyển 1, bật Timeline, Áp. Hàng ghi «Khác Truyện», thông báo «Đã áp: Bật Timeline.». Sau đó:
  - trang Truyện không có mục Timeline, trang Quyển cũng không; mở thẳng địa chỉ thì hiện «Tính năng này đang tắt ở đây.». Màn chỉ hỏi cấp Truyện (`timeline/live.ts:64`, `App.svelte:1589`), dù lõi cho tạo cảnh ở Quyển đó (`m04_tl/scene.rs:478`, P-M20).
  - bốn công cụ thì cả lõi cũng chỉ hỏi cấp Truyện: Quan hệ (`m03_rel/mod.rs:79`), Lịch (`m05_cal/mod.rs:137`), Mệnh đề (`m06_prop/validation.rs:33`), Dữ kiện theo mốc (`m07_facts/mod.rs:222`). Ca tạm: Quyển bật Quan hệ và Lịch, đọc lại thấy bật, thêm quan hệ và tạo lịch vẫn trả `module.off`. Chiều ngược lại đọc từ mã: tắt bốn công cụ này ở một Quyển cũng không tắt gì.
- **Tác giả gặp gì:** Quyển 1, 2 viết theo mạch; Quyển 3 muốn lập dàn ý trước nên bật Timeline riêng cho nó. App nói đã bật. Tìm ở trang Quyển, trang Truyện đều không có Timeline, và chỗ duy nhất mở được lại nói đang tắt.
- **Đề xuất nhỏ nhất:** màn Timeline và liên kết ở trang Truyện hiện khi Truyện **hoặc** một Quyển đang bật; trang Quyển có liên kết theo mức của Quyển. Ở phạm vi Quyển, bốn công cụ chỉ chạy theo Truyện thì khóa công tắc, ghi «Chỉ đặt được cho cả Truyện». Câu hỏi 2.
- **Phiếu hoặc bảng phải đổi:** phiếu mới cỡ S sau P-E04; P-F18 (tab của trang Truyện, hàng 7) và P-E91 thêm ca «Truyện tắt, Quyển bật».
- **Ai quyết:** TL; phần khóa bốn công cụ chờ câu hỏi 2.

### MD-136 · 🟠 · Không nơi nào nói «Nâng cao» của một công cụ, hay một gói, gồm những gì trước khi chọn

- **Tài liệu muốn:** Bộ công cụ sinh ra vì bật từng mục «phải biết tính năng nằm đâu» (A1.2 #51). Mỗi gói có một dòng nói nó thêm gì, ví dụ «Trinh thám · Thêm Mệnh đề, Manh mối» (A22 `:33`). Bật Nâng cao thì được «Xem trước công cụ» (HS `:201`).
- **Hiện đang:** mười hàng chỉ có một câu mô tả cố định, không đổi theo mức: Quan hệ ở Nâng cao vẫn ghi «Theo dõi quan hệ trực tiếp.» (`ToolRow.svelte`). Bấm Nâng cao, xem trước chỉ ghi «Timeline: Cơ bản → Nâng cao.». Danh sách gói chỉ có 13 cái tên. Tên của 27 tính năng đã có sẵn trong `toolset/vi.json` của #1246, nhưng chỉ hiện khi gói thêm tính năng mà mức không đổi. Danh sách theo công cụ, không bật từng tính năng, là điều đã chốt (A1.2 #109); mục này chỉ xin cho thấy tên.
- **Tác giả gặp gì:** người dựng thế giới muốn ghi nơi nào thuộc nơi nào, ai cai quản. Phải đoán nó nằm ở Wiki, Quan hệ hay Lịch, bấm Nâng cao từng công cụ, xem trước không trả lời, áp rồi đi tìm.
- **Đề xuất nhỏ nhất:** dòng xem trước đổi mức nêu tên phần thêm hoặc bớt, dùng chữ đã có: «Timeline: Cơ bản → Nâng cao, thêm Làn góc nhìn, Tìm cảnh…». Danh sách gói có dòng phụ «Thêm …». Phần chưa có thì theo MD-133.
- **Phiếu hoặc bảng phải đổi:** làm chung phiếu của MD-133.
- **Ai quyết:** TL.

### MD-137 · 🟡 · Chọn Viết tự do rồi mà nút Timeline vẫn nằm ở cột công cụ khi viết, và ở đó không có đường tới Bộ công cụ

- **Tài liệu muốn:** Viết tự do: «Wiki và Timeline Tắt» (HS `:79`). Công cụ tắt thì cột công cụ «Ẩn nút, bảng và lệnh» (A22 `:298`; A1.2 #109). Từ vùng viết và Bảng lệnh mở được danh sách công cụ trong 2 lần bấm (A22 `:351`).
- **Hiện đang:** `StudioPage.svelte:692` đưa mọi bảng đã đăng ký lên cột, không hỏi công cụ có bật không. Đi thử: tắt Timeline, mở Chương, nút Timeline còn nguyên; theo mã, trên kho thật bấm vào chỉ có «Tính năng này đang tắt ở đây.», không chỉ chỗ bật. Bảng lệnh gõ «công cụ» ra «Không có kết quả khớp»: `studio-commands.ts:106` bỏ qua màn cần tham số.
- **Tác giả gặp gì:** đã nói rõ là không dùng Timeline mà vẫn thấy nó mỗi ngày. Muốn bật Wiki giữa lúc viết thì phải tự nhớ rằng nó nằm ở trang Truyện. Tự ẩn nút được ở «Sắp xếp và ẩn», nên mức nhẹ.
- **Đề xuất nhỏ nhất:** cột công cụ lọc theo tính năng hiệu lực của nơi đang viết, như trang Truyện đã làm. Bảng lệnh có «Mở Bộ công cụ của Truyện này». Câu «đang tắt» kèm lối «Mở Bộ công cụ», như Wiki đã có.
- **Phiếu hoặc bảng phải đổi:** P-F14 (cột công cụ), P-F05 hoặc P-E99 (lệnh mở).
- **Ai quyết:** TL.

### MD-138 · 🟡 · Gợi ý công cụ đúng lúc, mức kiểm tra và «Bộ của tôi» không có trong bảng đợt nào

- **Tài liệu muốn:** gợi ý khi tác giả đang ở đúng ngữ cảnh, có «Để sau» và «Bỏ gợi ý này» (HS `:213`, `:318`; A10 `:62`). Bộ công cụ gồm cả mức kiểm tra (09 `:568`). «Lưu thành Bộ của tôi để dùng lại» (A1.2 #51).
- **Hiện đang:** P-B84 và P-E04 để cả ba ra ngoài. Không phiếu nào nhận, Kế hoạch đợt 5 và 6 không có. Mức kiểm tra: gói có đặt mức, lõi có lưu, nhưng chưa quy tắc nào đọc, nên hiện chưa ảnh hưởng gì.
- **Tác giả gặp gì:** viết theo mạch tới Chương 60, ghi chú «chỗ này ai đã biết» nhiều lần mà không biết app có Mệnh đề, vì nó tắt từ đầu và không gì nhắc tới.
- **Đề xuất nhỏ nhất:** một dòng «N6 bước 2» trong bảng đợt 6 cho ba việc này. Bản đầu không cần.
- **Phiếu hoặc bảng phải đổi:** Kế hoạch đợt 5 và 6.
- **Ai quyết:** TL.

## Câu hỏi cho chủ dự án

1. **Truyện mới đang theo Kết hợp có cho chọn gói ngay không?** Nay ô Gói mờ tới khi tác giả chọn một cách viết (chốt 26/12, P-E04). Truyện vừa tạo ghi «Theo mặc định lúc tạo Truyện», nên phải chọn lại đúng Kết hợp, áp một lượt «Không có công cụ nào đổi», rồi mới chọn được gói: 7 lần bấm, trong khi A10 nhắm 2 đến 4. *Đề xuất:* có. Truyện nhận mặc định nào thì ghi thẳng tên cách viết đó và cho chọn gói luôn; chỉ Truyện mà mặc định không khớp cách viết nào mới cần chọn trước.
2. **Bản đầu, ở phạm vi Quyển, có khóa bốn công cụ chỉ chạy theo cả Truyện không?** Đó là Quan hệ, Lịch, Mệnh đề, Dữ kiện theo mốc. Tài liệu cho mỗi Quyển một mức riêng, nhưng dữ liệu của bốn công cụ này là của cả Truyện, và lõi không xét Quyển. *Đề xuất:* có, khóa kèm câu «Chỉ đặt được cho cả Truyện». Các công cụ còn lại, gồm Timeline và Wiki, vẫn đặt riêng cho Quyển.

## Mục cũ của việc này

Không có, đây là lượt soát đầu. Đã có nơi nhận nên không ghi lại: MD-55, MD-65, MD-125 (thời điểm làm phần Nâng cao của Quan hệ, Timeline, Tiến độ); Ý tưởng hiện «Nâng cao» ở mọi Truyện mới (P-F55, Kế hoạch mục 4 câu 12); lối vào ở ⋯ của trang Truyện, trang Quyển (P-E82, P-E91); gói LitRPG thiếu `wiki.relx` (#539); câu «đang tắt» khi tắt ghi nhật ký (P-F50).

Cập nhật ở sổ: MD-124, MD-126 đến MD-132 ghi `TL nhận` theo phiếu và Kế hoạch đang có trên `main` (#1367, #1369), vì TL chưa bình luận ở PR này về hai lượt 08:15 và 09:14.
