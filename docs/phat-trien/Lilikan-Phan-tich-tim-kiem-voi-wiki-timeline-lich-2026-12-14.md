# Lilikan · Phân tích tìm kiếm với Wiki linh hoạt, Timeline, Lịch và Mệnh đề

- **Tạo lúc** 2026-12-14 10:41 (UTC+07:00)
- **Ảnh hưởng đến** Phân tích, chưa chốt. Khi được duyệt: bảng `B5-Tim-toan-kho` và trang Tìm kiếm của A0 trên canvas gốc (sửa bốn chỗ sai ở §3, thêm mức Chuyên sâu); [09 · N5](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-06) (câu «tìm không dấu là lựa chọn riêng» lệch với [Thiết kế SQLite §12.3](Lilikan-Thiet-ke-SQLite-2026-12-02.md)); hợp đồng đọc [`wiki.v1`, `timeline.v1`, `lich.v1`](hop-dong/doc/) và hợp đồng mới của M3, M6, M7 cho tìm kiếm; [P-T06](../phieu/P-T06-thiet-ke-canvas-tim-toan-kho.md) (Bàn giao); phiếu dựng tìm kiếm P-B27, P-B29 (dự kiến).
- **Bản sửa của** Không có.

Phân tích ngày 14/12 theo yêu cầu của chủ dự án: các tài liệu Wiki linh hoạt và cấu trúc Timeline ảnh hưởng tới tìm kiếm thế nào, thiết kế B5 hiện tại (canvas bản `1797218864-414a`) đáp ứng bao nhiêu, khai thác được bao nhiêu tiềm năng, và các mục bỏ sót như Mệnh đề, Lịch. **Chỉ phân tích, không thiết kế.** Đối chiếu trên `main` tại `daf2e75`.

Nguồn đã đọc: [09 · N5, M2–M7](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md); [Phân tích Wiki linh hoạt 10/12](Lilikan-Phan-tich-Wiki-linh-hoat-va-goi-2026-12-10.md); [P-T04](../phieu/P-T04-thao-luan-du-lieu-wiki-linh-hoat.md) và bài G4, duyệt TL ở issue #162; [Thiết kế SQLite §12.3](Lilikan-Thiet-ke-SQLite-2026-12-02.md); DDL `sqlite/workspace/m01`–`m07`, [`sqlite/index/0001_n5_tim_kiem.sql`](sqlite/index/0001_n5_tim_kiem.sql); [hợp đồng đọc](hop-dong/doc/); bản sao [A8 Mệnh đề](../thiet-ke/van-ban/A8-Menh-de.md); `crates/lilikan-core/src/foundation/n5_search/query.rs`.

## Tóm tắt

- B5 đáp ứng khoảng **21%** nhu cầu tìm kiếm rút ra từ tài liệu (8,5/41 điểm, §3). Phần mạnh là tìm chữ trong bản thảo và xử lý kết quả nhiều. Phần dữ liệu có cấu trúc (trường Wiki, quan hệ, cảnh, sự kiện, trạng thái theo mốc, mệnh đề, tiết lộ) gần như chưa được dùng.
- Đặc tả [09 · N5](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-06) đã định TK-01 đến TK-08 theo ba mức **Cơ bản**, **Nâng cao**, **Chuyên sâu**. B5 mới vẽ hai mức; phần Chuyên sâu (Arc, góc nhìn, mốc) đang bị ép thành bộ lọc theo Chương.
- Tìm kiếm cần **hai cơ chế**: tìm chữ qua chỉ mục, và truy vấn dữ liệu có cấu trúc qua hợp đồng đọc của mô-đun. B5 gộp cả hai thành «bộ lọc».
- B5 có bốn chỗ **sai**, không chỉ thiếu (§3.2), cần sửa trước khi mở rộng.

## 1. Hai cơ chế tìm

| Cơ chế | Nguồn | Hiện trạng |
|---|---|---|
| **Tìm chữ qua chỉ mục** (FTS5, `search_sources`, `search_postings`) | Bản thảo; trường Wiki; tên, bí danh; tiêu đề và tóm tắt cảnh; câu hỏi, đáp án, ngụ ý của mệnh đề; ý tưởng; tên sự kiện | Lõi mới có bộ chiếu Doc (`source_part = n3`). Thêm nguồn = mỗi mô-đun đăng ký một bộ chiếu (N5 «nguồn theo mô-đun») |
| **Truy vấn có cấu trúc** | Quan hệ (M3), có mặt và được nhắc (M4), giờ cảnh và sự kiện (M5), lượt mệnh đề (M6), trạng thái tại mốc, ai biết, tiết lộ (M7), giá trị trường và giá trị trỏ hồ sơ (M2) | Không tìm bằng chỉ mục được. Hợp đồng đọc hiện chỉ có: `wiki.v1` (`profile_get`, `find_by_name`, `profiles_list`, `resolve`), `timeline.v1` (`narrative_units`, `scene_get`, `presence`), `lich.v1` (`lines`, `scene_times`, `events_in_range`, `format`). M3, M6, M7 chưa có hợp đồng đọc |

Kết quả của một lần tìm là phần giao của hai cơ chế: chữ khớp ∩ điều kiện có cấu trúc. Thiết kế cần ghi rõ mỗi bộ lọc thuộc cơ chế nào, vì chúng khác nhau về dữ liệu, tốc độ và mô-đun chủ.

## 2. Ảnh hưởng của từng nguồn

### 2.1. Wiki linh hoạt (M2)

| Đặc điểm (10/12, P-T04) | Ảnh hưởng tới tìm kiếm |
|---|---|
| Định nghĩa trường lưu riêng (`wiki_attribute_defs`: mã bất biến, kiểu, đơn vị, khóa chức năng, cờ theo mốc, cờ ẩn) | Tìm theo **trường và giá trị** («Giới tính = nữ», «Chủ = Ông Sáu»), không chỉ chữ. Đổi tên trường hoặc tùy chọn thì bộ chiếu cập nhật lại các hồ sơ đang dùng (ca «Lam» → «Chàm» của G4) |
| Tùy chọn có ID (`wiki_attribute_options`) | Lọc theo tùy chọn bằng ID, không vỡ khi đổi nhãn |
| Ba cách nối: quan hệ (M3), mang theo thời gian (M7), trường thông tin (M2); giá trị trỏ hồ sơ (`wiki_attribute_refs`) | **Tra ngược**: «những hồ sơ mang đặc điểm Thù hận», «vật phẩm có Chủ là Ông Sáu». Đây là kiểu tìm mới, cần chỉ mục ngược theo đích |
| 18 mục theo nhãn, mục con riêng, cờ ẩn | Tìm **trong một mục**. Mục hoặc trường đang ẩn không ra kết quả. Tách đoạn theo trường để cụm từ không vắt qua hai trường (G4) |
| Nhãn tự tạo theo phạm vi (`wiki_type_catalog`) | Bộ lọc loại hồ sơ là danh sách động, không cố định |
| Bí danh có `language_tag`, `review_code` | Lọc theo ngôn ngữ; quyết định bí danh đang chờ có được khớp không |
| Gộp (`wiki_redirects`), xóa vĩnh viễn (`purged_stub`) | Tìm tên cũ ra hồ sơ đích sau gộp; hồ sơ đã dọn ra 0 (P-T04) |
| Gói thư viện, Dùng chung, bản riêng (`scope_shared_refs`) | Hồ sơ chung hiện **một lần kèm các phạm vi khớp** (N5 Nâng cao). Truyện đã sửa thành A′ ra A′. Còn mở: mục gói chưa dùng có được tìm không (G4, «Chưa biết») |
| Tuổi tính theo ngày sinh, cách đếm, lịch, góc nhìn | «Nhân vật dưới 18 tuổi tại Chương 40» phải tính, không lập chỉ mục được |

### 2.2. Timeline (M4)

- Cấu trúc **Truyện → Quyển → Chương → Cảnh → phần cảnh** có neo văn bản. Arc là lớp phủ; một cảnh thuộc được hai Arc. Cảnh dự kiến chưa có văn bản nằm ở Chưa phân bổ. Kết quả chữ nên gom được **theo cảnh**, không chỉ theo Chương; một đoạn thuộc hai cảnh vẫn là một kết quả (N5 §2).
- `tl_mentions`: **Có mặt**, **Được nhắc**, **Góc nhìn**; mỗi liên kết ở **cấp Chương hoặc cấp cảnh**, có trạng thái xác nhận. TK-06 yêu cầu nhóm «Có liên kết ở cấp chương» khi chỉ khớp ở cấp Chương.
- **Hai trục tách biệt**: thứ tự kể và thời gian thế giới. Hồi tưởng làm hai trục lệch nhau. Mọi bộ lọc khoảng phải nói rõ trục.
- Tìm đọc **mốc đã chốt**, không đọc mốc đang thử. Neo lệch thì kết quả mang dấu Cần gắn lại.
- Làn góc nhìn (`tl_lanes`) và góc nhìn của lần kể (`cal_tellings.pov_id`).

### 2.3. Lịch và thời gian thế giới (M5)

- Một **sự kiện** được kể qua nhiều cảnh (`cal_events`, `cal_tellings`). Tìm sự kiện ra một kết quả kèm danh sách cảnh; tìm cảnh ra từng lần kể (N5 §2).
- Tìm theo thời gian thế giới cần quy đổi nhãn lịch («rằm tháng Mười năm Thìn») về phút thế giới. Chiều này `lich.v1` chưa có; hiện chỉ có `format` theo chiều ngược lại. Phải tính cả nhiều lịch, khu vực và vùng thời gian chạy khác (A17).
- Phải chọn **dòng thời gian, nhánh, lượt lặp, tầng thực tại** (`cal_world_lines`).
- Sự kiện lặp (`cal_recurring`: sinh nhật, ngày giỗ, lễ hội); cảnh Chưa định thời gian.

### 2.4. Mệnh đề (M6) và Dữ kiện theo mốc (M7)

- **Mệnh đề**: câu hỏi (`prop_propositions.question`), đáp án (`prop_answers`), ngụ ý của lượt (`prop_turns.implication`) là chữ tìm được. Lọc theo người tham gia, trạng thái mở hay đóng, cảnh, lượt mất cảnh (`orphan_code`). Mệnh đề còn làm bộ lọc chéo: «Chương có lượt của mệnh đề X». A8 đã có bộ lọc nội bộ (người, vai trò, Chương hoặc cảnh, nhóm, dạng, xếp); tìm toàn kho ít nhất phải tìm được mệnh đề và mở đúng trang Mệnh đề.
- **Trạng thái tại mốc** (`moc_fact_states`, `moc_relation_states`): TK-07 với bốn cách hỏi **Tại một mốc**, **Có lúc trong khoảng**, **Suốt khoảng**, **Thay đổi trong khoảng**; mỗi kết quả ghi hồ sơ, thuộc tính và giá trị, phần khoảng khớp, dòng thời gian, căn cứ.
- **Ai biết, ai tin sai** (`moc_claims`, `moc_knowledge`): «Hạnh tin sai điều gì tại Chương 40».
- **Giới hạn tiết lộ** (`moc_reveals`): áp **trước** khi tạo đoạn trích, gợi ý và **số kết quả** ([09 M7 §3](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#moc-va-tiet-lo)). Điều này ảnh hưởng trực tiếp tới số đếm và dải mật độ của B5.

### 2.5. Các nguồn khác

| Nguồn | Nhu cầu tìm |
|---|---|
| Ý tưởng (M1: `ideas`, `idea_uses`) | Chữ, thẻ, nơi đã dùng (TK-05 lấy ví dụ «ý tưởng đã được dùng ở đâu») |
| Quan hệ (M3: `rel_relations`) | Tìm theo loại và hướng («Được giữ bởi → Ren», TK-05); nơi chốn nằm trong nơi khác; quan hệ bí mật, phần suy ra kèm lý do |
| Bản dịch (M10) | Tìm chéo ngôn ngữ qua thuật ngữ đã duyệt; gói ngữ cảnh giới hạn tiết lộ |
| Phiên bản và nhánh (N4) | Bản chính hoặc mọi bản; chọn nhánh. Mọi bảng mô-đun có `context_id` |
| Soạn thảo (N3) | Ghi chú gắn đoạn; bản đang sửa chưa lưu có kết quả riêng, ghi rõ (N5 §4) |
| Đăng kỳ (M9) | Đã đăng hay chưa, đăng ở đích nào |

## 3. Đánh giá B5

### 3.1. Mức đáp ứng

Chấm 1 là đủ, 0,5 là một phần, 0 là chưa có. Điểm là ước lượng.

| Nhóm | Điểm | Tỉ lệ | Có gì / thiếu gì |
|---|---|---|---|
| Đặc tả N5 (9 mục) | 3,5 | 39% | **Đủ**: đoạn trích và mở đúng (TK-03); trạng thái chỉ mục và đích mở (TK-08). **Một phần**: TK-01, TK-02, TK-04 (chưa chọn nhiều Truyện, chưa lọc thẻ, chưa có phạm vi bản thảo độc lập). **Chưa**: TK-05, TK-06, TK-07, giới hạn tiết lộ, lọc hồ sơ ẩn, lưu bộ lọc |
| Wiki linh hoạt (8) | 1 | 13% | Chỉ có lọc nhãn (danh sách cố định và sai) và bí danh. Chưa tìm theo trường, tùy chọn, tra ngược, trong mục, gộp, gói |
| Timeline (7) | 2 | 29% | Có lọc Arc và góc nhìn nhưng tính theo Chương; đích «đoạn đã đổi». Chưa có cảnh làm đơn vị kết quả, chưa phân biệt Có mặt, Được nhắc, cấp Chương hay cảnh, chưa tách hai trục |
| Lịch (5) | 0,5 | 10% | Sự kiện lặp chỉ là một dòng kết quả mẫu |
| Mệnh đề và M7 (6) | 0 | 0% | Bỏ sót |
| Nguồn khác (6) | 1,5 | 25% | Một phần: ngôn ngữ, «Mọi bản», trạng thái «Đã đăng». Bỏ sót: Ý tưởng, ghi chú gắn đoạn, nhánh, nơi chốn lồng nhau |
| **Tổng** | **8,5/41** | **≈21%** | |

### 3.2. Chỗ sai, cần sửa trước khi mở rộng

1. **«Từ mốc, Đến mốc» trộn hai trục.** Mốc là thời gian thế giới, nhưng B5 lọc theo số Chương (thứ tự kể). Có hồi tưởng là ra sai.
2. **Loại mục Wiki trộn ba thứ.** Nhãn (Nhân vật…), dữ liệu của mô-đun khác (Quan hệ thuộc M3, Trạng thái thuộc M7) và thẻ của A0 (Sự kiện, Bí mật) đứng chung một danh sách. Danh sách còn lệch với nhãn trong [09 M2](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-04): Sinh vật, Hệ thống hoặc quy tắc.
3. **«Timeline: Cảnh, Mốc, Arc, Lịch» gán sai chủ.** Sự kiện, mốc thế giới và lịch thuộc M5; trạng thái tại mốc thuộc M7.
4. **«Có mặt cùng» chỉ là cùng xuất hiện ở cấp Chương.** Đặc tả cần Có mặt khác Được nhắc, cấp Chương khác cấp cảnh.

Thêm một rủi ro: số đếm và dải mật độ của B5 chưa tính giới hạn tiết lộ và nhánh. Đếm mọi kết quả không giới hạn cũng có rủi ro với `tim_p95` = 200 ms trên khoảng 20 triệu từ (`tham_so_mac_dinh.toml`).

### 3.3. Lệch giữa tài liệu

[09 · N5](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md#mo-dun-06) ghi «tìm có dấu là chế độ mặc định, tìm không dấu là lựa chọn riêng». [Thiết kế SQLite §12.3](Lilikan-Thiet-ke-SQLite-2026-12-02.md) (03/12) và `query.rs` chọn theo truy vấn: có dấu thì khớp đúng dấu, không dấu thì khớp cả hai dạng. B5 theo lõi (nhãn cách khớp và đường đổi một chạm). TL sửa câu ở 09 cho khớp §12.3.

`search_meta.built_utc_ms` có sẵn trong DDL chỉ mục, nhưng `search_status` chưa trả. Dòng Cần chốt «giờ cập nhật chỉ mục» của B5 chỉ cần trả trường này.

## 4. Mức khai thác tiềm năng theo nguồn

Ước lượng thô, theo phần dữ liệu tìm được của mỗi nguồn mà B5 đã dùng:

| Nguồn | Đã dùng | Chưa khai thác |
|---|---|---|
| Văn bản bản thảo | ~70% | Gom theo cảnh, ghi chú gắn đoạn, bản đang sửa |
| Tên và bí danh Wiki | ~40% | Ngôn ngữ, bí danh đang chờ, chuyển hướng sau gộp |
| Trường, tùy chọn, giá trị trỏ hồ sơ | 0% | Toàn bộ, gồm tra ngược đặc điểm |
| Quan hệ (M3) | 0% | Theo loại và hướng, nơi chốn lồng nhau, phần suy ra |
| Cảnh và Arc (M4) | ~20% | Cảnh làm kết quả, Có mặt hay Được nhắc theo cấp, cảnh dự kiến |
| Lịch (M5) | ~10% | Sự kiện và các lần kể, khoảng thời gian thế giới, dòng thời gian |
| Mệnh đề (M6) | 0% | Chữ, người tham gia, trạng thái, lượt |
| Dữ kiện theo mốc (M7) | 0% | Trạng thái tại mốc, ai biết gì, tiết lộ |
| Ý tưởng, Bản dịch | 0% và ~10% | Nơi đã dùng, tìm chéo ngôn ngữ |

Phần B5 **vượt đặc tả**: số lần mỗi Chương, bước qua từng lần, dải mật độ, phân trang, tìm theo hồ sơ qua bí danh và liên kết trong văn bản. Phần cuối dùng được dữ liệu sẵn có (`wiki_text_links`, `tl_mentions`) và gần với TK-05 «nhân vật được nhắc ở chương nào».

## 5. Thứ tự đề xuất

1. Sửa bốn chỗ sai ở §3.2 trên canvas.
2. Thêm mức **Chuyên sâu** đúng như N5: tìm cảnh (TK-06), trạng thái theo mốc với bốn cách hỏi (TK-07).
3. Thêm nguồn chữ vào chỉ mục: trường Wiki (mỗi trường một đoạn), tiêu đề và tóm tắt cảnh, mệnh đề, ý tưởng. Mỗi mô-đun đăng ký một bộ chiếu.
4. Quy tắc xuyên suốt: giới hạn tiết lộ áp trước khi đếm; chọn nhánh hoặc dòng thời gian; hồ sơ chung hiện một lần.
5. Mở rộng hợp đồng đọc: `wiki.v1` (truy vấn trường, tra ngược đích), `timeline.v1` (cảnh theo điều kiện có mặt, góc nhìn, Arc), `lich.v1` (nhãn lịch → phút thế giới); hợp đồng mới cho M3, M6, M7. Đây là việc của TL và các phiếu dựng, không chỉ là việc vẽ.

## 6. Việc chờ chủ dự án chốt

1. Nhận ba mức Cơ bản, Nâng cao, Chuyên sâu cho trang Tìm kiếm như N5, thay cho hai mức của B5.
2. Thứ tự ở §5, và phần nào vào đợt nào (Cơ bản trước, theo P-T06).
3. Mục gói thư viện chưa dùng có được tìm thấy không (câu G4 còn mở ở P-T04).
## 7. Quyết định của chủ dự án (14/12)

Chủ dự án đồng ý đề xuất của TL cho ba việc ở §6:

1. **Ba mức Cơ bản, Nâng cao, Chuyên sâu** cho trang Tìm kiếm như N5. Trong đợt hiện tại chỉ dựng hai mức đầu.
2. **Thứ tự:** sửa bốn chỗ sai ở §3.2 và thêm trường giờ cập nhật chỉ mục vào bảng đối chiếu, trong [P-T06](../phieu/P-T06-thiet-ke-canvas-tim-toan-kho.md) (hai mức Cơ bản, Nâng cao); mức Chuyên sâu (TK-06, TK-07) ở phiếu riêng [P-T07](../phieu/P-T07-thiet-ke-canvas-tim-chuyen-sau.md), làm sau khi M3, M5, M7 có hợp đồng đọc. Mức Chuyên sâu vẽ trước hợp đồng thì phiếu dựng nối vào màn không có dữ liệu thật.
3. **Mục gói thư viện chưa dùng:** v0 không cho tìm thấy. Mặc định dễ đổi lại, hợp với quyết định [P-T04](../phieu/P-T04-thao-luan-du-lieu-wiki-linh-hoat.md) (gói lượt đầu chỉ nhận gói dự án phát hành).

Điều chỉnh của TL với báo cáo:

- **Điểm 21% (8,5/41)** là ước lượng tự chấm, mẫu số gồm cả phần chưa có mô-đun nguồn. Trên phạm vi N5 báo cáo chấm 39%; phần còn lại là tính năng kết hợp ([09 §Tính năng kết hợp](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md)), chỉ hiện khi đủ mô-đun gốc.
- **Rủi ro số đếm** (giới hạn tiết lộ, `tim_p95` 200 ms) ghi thành dòng Cần chốt cho P-C15 và P-B27, không là việc vẽ.
- **§3.3:** TL đã sửa câu ở `09` cho khớp Thiết kế SQLite §12.3.
