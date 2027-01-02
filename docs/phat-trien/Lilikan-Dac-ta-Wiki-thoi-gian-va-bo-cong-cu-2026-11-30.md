# Lilikan · Đặc tả thay đổi 25–30/11: Soạn Wiki, lịch hư cấu, thời gian đặc biệt, quan hệ Wiki × Wiki và bộ công cụ

- **Tạo lúc** 2026-11-30 22:40 (UTC+07:00)
- **Ảnh hưởng đến**
  - [09 · Đặc tả tám mô-đun](../hien-hanh/Lilikan-09-Dac-ta-8-mo-dun.md): mục 04 Wiki (thêm WIKI-10 đến WIKI-14, cách tạo hồ sơ, quan hệ Wiki × Wiki) và mục 05 Timeline (thêm TL-10 đến TL-12, lịch hư cấu, thời gian đặc biệt, bỏ câu “có thể gác lại lịch hư cấu có quy tắc quy đổi phức tạp”).
  - [10 · Dữ liệu và trạng thái cần lưu](../hien-hanh/Lilikan-10-Du-lieu-va-trang-thai-can-luu.md): DLK-07 (mục Wiki đã chọn), DLK-08 (loại quan hệ và tính chất), DLK-10 (lịch, mốc, sự kiện lặp), DLK-11 (hệ cấp bậc, bậc theo mốc), DLK-18 (danh mục tính năng của bộ công cụ).
  - [02 · Thuộc tính và quan hệ](../hien-hanh/Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md): §7 và §9 dẫn tới mô hình lịch và 16 họ quan hệ Wiki × Wiki.
  - [Hồ sơ sáng tác](../hien-hanh/Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md): §3.3 dẫn tới danh mục tính năng và gói của A10.
  - [16 · Bản đồ trang](../hien-hanh/Lilikan-16-Ban-do-trang-va-dieu-huong.md): P06 (tạo hồ sơ, Mục Wiki, tab Quan hệ) và P07 (lịch, Timeline theo thời gian thế giới).
  - [Biên bản quyết định](../hien-hanh/Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md): thêm mục XI.
  - [Danh sách việc chưa làm](Lilikan-Danh-sach-viec-chua-lam-2026-11-23.md): thêm việc mã V-25 đến V-29, D-19 đến D-21 và Q-09, Q-10.
- **Bản sửa của** Không có. Tài liệu mới, ghi lại thiết kế trên canvas *Lilikan · Thiết kế UI/UX* (bảng A10, A15, A16, A17, A18) tại bản 1796045990-a900.

Tài liệu này giữ chi tiết thiết kế và lược đồ dữ liệu của năm bảng canvas làm trong 25–30/11. Bộ hiện hành chỉ ghi yêu cầu, mức và quyết định, rồi dẫn về đây. Tên trường trong lược đồ viết không dấu như trên canvas; đây là mô hình để thống nhất ý nghĩa, chưa phải hợp đồng lưu trữ cuối.

## Tóm tắt

| Bảng | Nội dung | Thay đổi so với tài liệu 24/11 |
|---|---|---|
| **A15 · Soạn Wiki** | Hồ sơ Wiki mở như một tài liệu trong Soạn thảo. Hồ sơ mới là trang trống; tác giả chọn mục ở **Mục Wiki**, xếp theo nhãn | Thay cách tạo hồ sơ bằng biểu mẫu và bộ trường cố định theo loại |
| **A16 · Lịch hư cấu** | Lịch dựng từ 6 khối nền; Cơ bản và Nâng cao sửa cùng một mô hình. Gắn đầu, cuối cho cảnh; Timeline theo thời gian thế giới; sự kiện lặp | Trước đây lịch hư cấu phức tạp được xếp “có thể gác lại” |
| **A17 · Thời gian đặc biệt** | Ba trường hợp: thời gian chạy khác theo nơi chốn, đơn vị đếm khác, trùng sinh | Mới |
| **A18 · Quan hệ Wiki × Wiki** | 16 họ quan hệ trong 3 tầng, nền móng / suy ra / lai; nhiều hệ cấp bậc; nơi chốn là quan hệ Wiki; hai mức Cơ bản, Nâng cao | Thay “tập quan hệ ngắn” ở 09 §04 bằng danh mục có cấu trúc |
| **A10 · Bộ công cụ** | 29 tính năng tùy chọn trong 8 mô-đun; 6 gói thể loại cập nhật theo A15–A18 | Từ 24 lên 29 tính năng; Quan hệ trực tiếp chuyển xuống Cơ bản |

<a id="a15"></a>

## 1. A15 · Soạn hồ sơ Wiki

### 1.1. Tạo hồ sơ

Không qua biểu mẫu. Tạo là có ngay một trang trống mở trong Soạn thảo ở tab mới. Tab và đầu khung mang nhãn **Wiki**. Trang chỉ có ô tên; thanh công cụ chỉ còn nút **Mục Wiki ▾**. Hồ sơ thuộc phạm vi đang đứng: Truyện, Quyển hoặc Dùng chung.

| Lối tạo | Đường đi | Ghi chú |
|---|---|---|
| Thư viện | Tab Wiki › **Tạo hồ sơ** | Phạm vi là Truyện đang chọn, hoặc Dùng chung ở phạm vi Độc lập |
| Cột Wiki khi đang viết | Cột Wiki › **+ Hồ sơ** | Mở ở tab mới, tab Chương vẫn giữ; kéo được hồ sơ sang khung phụ của tab Chương |
| Vùng chọn | Chọn chữ › thanh nổi **Wiki** › **Tạo hồ sơ “…”** | Tên lấy từ chữ chọn, căn cứ là đoạn đó |

### 1.2. Mục Wiki

Nút **Mục Wiki ▾** làm ba việc: gắn nhãn cho hồ sơ (chọn được nhiều), đi tới **Toàn hồ sơ** hoặc một mục, và thêm hoặc bỏ mục. Danh sách mục chia ba nhóm: **Dùng chung cho mọi hồ sơ**, **Theo nhãn của hồ sơ**, **Nhãn khác** (ẩn, bấm để hiện). **Thêm bộ gợi ý** tích một lần mọi mục dùng chung và mục theo nhãn. **Bỏ mục** chỉ ẩn khỏi trang; bài và giá trị trường vẫn giữ. Mục nhỏ tự tạo thêm từ cùng menu.

Bảy nhãn: Nhân vật, Sinh vật, Vật phẩm, Địa điểm, Tổ chức, Thuật ngữ, Hệ thống/quy tắc. Một hồ sơ mang được nhiều nhãn.

| Mục | Dùng cho | Trường |
|---|---|---|
| Tổng quan | Dùng chung | Tên, bí danh và cách gọi, tên theo ngôn ngữ, vai trong dàn, phạm vi |
| Quan hệ | Dùng chung | Quan hệ tới hồ sơ khác (mô hình ở [§4](#a18)) |
| Ai biết gì | Dùng chung | Điều giấu, mệnh đề |
| Hành trình và dấu vết | Dùng chung | Lần đầu, xuất hiện, lần cuối (tự tính từ liên kết đã xác nhận) |
| Nguồn và ghi chú | Dùng chung | Vấn đề mở, được trích ở |
| Tình trạng | Nhân vật, Sinh vật, Vật phẩm, Địa điểm, Tổ chức | Ngoại hình, sức khỏe, đang ở, tồn tại |
| Chỉ số và năng lực | Nhân vật, Sinh vật | Nghề, giới hạn, năng lực và kỹ năng, đồ mang theo |
| Tính cách và động cơ | Nhân vật | Tính cách, giọng nói, ham muốn, nỗi sợ |
| Tập tính và môi trường | Sinh vật | Môi trường sống, tập tính, thức ăn |
| Đặc tính và công dụng | Vật phẩm | Chất liệu và hình dạng, công dụng, điều kiện dùng |
| Chủ sở hữu | Vật phẩm | Chủ hiện tại, các đời chủ |
| Vị trí và địa lý | Địa điểm | Nằm trong, giáp, địa hình và khí hậu |
| Dân cư và cai quản | Địa điểm | Dân cư, cai quản |
| Cơ cấu và chức vụ | Tổ chức | Người đứng đầu, chức vụ, trụ sở |
| Mục tiêu và quy tắc | Tổ chức | Mục tiêu, quy tắc nội bộ |
| Định nghĩa và cách dùng | Thuật ngữ | Định nghĩa, ví dụ trong truyện, từ liên quan |
| Quy tắc và giới hạn | Hệ thống, quy tắc | Quy tắc, giới hạn và cái giá, ngoại lệ |
| Thang bậc | Hệ thống, quy tắc | Hệ bậc, các bậc (mô hình ở [§4.5](#a18-cap-bac)) |

**Lưu và gom (12/12).** 18 mục ở bảng trên là mục lưu. Tám nhóm của A9 chỉ là cách gom khi đọc hồ sơ dài, để sau Wiki đầu tiên. Mục con riêng của một hồ sơ (ví dụ «Túi đồ» của một nhân vật) có tên, mục cha và cờ ẩn của riêng hồ sơ đó, ẩn khác với thu gọn và không mất giá trị.

Bộ công cụ quyết định mục nào có trong danh sách. Ví dụ: tắt **Hệ cấp bậc, cây kỹ năng, chỉ số** thì mục Thang bậc không có trong danh sách; tắt **Nơi chốn** thì mục Vị trí và địa lý không có Đường đi, Cai quản. Bật lại là thấy, dữ liệu không mất.

### 1.3. Soạn và trình bày

| Phần | Quy tắc |
|---|---|
| Biểu diễn | Không dùng thẻ của A9. Mục là một tiêu đề nhỏ có icon; nội dung là bài viết hoặc danh sách trường hai cột. Trạng thái theo thời gian hiện thành một dải ◷ dưới mục |
| Hai cách soạn | **Bản thảo**: viết như văn xuôi; chữ đã gán trường gạch chân liền, chữ được gợi ý gạch đứt; bấm để gán, điền hoặc bỏ gán. **Điền trường**: mỗi trường một ô theo kiểu (chữ, danh sách, lựa chọn, tham chiếu, điều giấu, tự tính). Một dữ liệu, hai cách xem. Hồ sơ nhớ cách soạn lần cuối; mặc định đặt ở Cài đặt › Soạn thảo |
| Khung phụ | Mục được chuyển sang khung phụ, không nhân bản; một khung phụ chứa nhiều mục. Chuyển bằng ⋯ trên tiêu đề, kéo ⠿, hoặc bảng **Sắp xếp và chia khung**. Khung phụ mở tài liệu khác hoặc đóng thì mục về khung chính, đúng chỗ trong thứ tự |
| Thứ tự mục | ⋯ › Lên trên / Xuống dưới, kéo ⠿, hoặc Alt+↑ / Alt+↓. Thứ tự áp cho hồ sơ này hoặc mọi hồ sơ cùng loại |
| Mục viết trong hồ sơ | Trường dạng danh sách (năng lực, đồ mang theo) cho viết đủ một mục ngay trong hồ sơ. Thứ cần theo dõi riêng là hồ sơ riêng và được trích dẫn; có lệnh **Tách thành hồ sơ riêng** |
| Trích dẫn Wiki | Chèn bằng @ trong bài hoặc **↗ Trích dẫn hồ sơ…**. Trích dẫn đọc Tổng quan từ hồ sơ gốc nên tự cập nhật, không chép |
| Gán trạng thái | Ghi giá trị của một trường có hiệu lực từ một điểm trong truyện. Giá trị cũ vẫn giữ, chỉ hết hiệu lực từ điểm mới |
| Hồ sơ Dùng chung | Đầu trang báo số Truyện đang dùng; sửa ở đây đổi cho mọi Truyện đó. Muốn khác riêng thì **Sao chép để chỉnh riêng** |
| Quyền sửa | Một quyền sửa cho cả không gian, như Chương |

<a id="a16"></a>

## 2. A16 · Lịch hư cấu

### 2.1. Sáu khối nền

Một truyện có nhiều lịch, mỗi lịch một làn trên cùng trục **thời gian thế giới**. Mọi trường hợp đã bàn đều dựng được từ sáu khối dưới đây; không trường hợp nào cần mã riêng.

| Khối | Nội dung |
|---|---|
| **1 · “1”** | Người tạo tự định nghĩa đơn vị gốc: giây, ngày, cây hương, tiếng chuông. Trôi đều hoặc là dấu đếm; có thể kèm sai số |
| **2 · Bậc** | Gom đều (n lần một bậc khác; n thập phân thì phần lẻ tự sinh nhuận; quy tắc chia hết), chia bảng (đoạn dài khác nhau, ô `*` là phần còn lại), theo sự kiện (đổi niên hiệu, tù trưởng mới). Có bậc nhỏ hơn 1 |
| **3 · Tên gọi** | Danh sách hoặc ghép hai danh sách, đếm trên toàn dây hoặc trong bậc cha, có lệch: thứ, tên tháng, can chi, tên ca, tên pha |
| **4 · Bộ đếm** | Đếm ranh giới của một bậc, có điều kiện theo trạng thái của chủ lịch, đặt lại theo trạng thái hoặc theo bậc |
| **5 · Quy đổi và neo** | Mỗi 1 bằng bao nhiêu thời gian thế giới; tốc độ đổi theo khúc; neo vào gốc, vào một vị trí của lịch khác, hoặc lệch so với lịch khác |
| **6 · Sống theo khu vực** | Mỗi khu vực một lúc bắt đầu và kết thúc. Kết thúc chỉ là thôi dùng ở khu vực đó; nơi khác vẫn dùng. Mượn lịch: dùng chung mọi khối, sửa vài chỗ |

**Cơ bản** lấy một lịch bình thường rồi chỉnh con số: giờ trong ngày, ngày trong tháng, nhuận, kỷ nguyên. **Nâng cao** là sáu bước ứng với sáu khối: tự đặt “1”, tạo nhịp mới, tên gọi khác, bộ đếm có điều kiện, quy đổi và neo. Hai chế độ sửa cùng một mô hình; chuyển qua lại không mất gì. Mẫu hiển thị dùng mã `{bậc}`, `{bậc:2}`, `{bậc.g}`, `{bậc.ten}`, `{tên gọi}`, `{bộ đếm}`, `{trangthai}`. Nhãn chỉ ghi tới bậc tác giả đã nhập, lấy tên bậc hiện hành, và luôn có số năm khi lịch có năm, trừ dạng ngắn đứng liền sau một mốc cùng năm (P-G10).

### 2.2. Gắn thời gian vào cảnh

- Mỗi cảnh có **đầu** và **cuối**; mỗi mốc mang độ chính xác riêng: tuyệt đối theo các bậc của một lịch, tương đối với cảnh khác, ước lượng (kèm sai số và người ước lượng), khoảng, chỉ biết thứ tự, chữ tự do, hoặc **Chưa biết**.
- Mốc chính xác lưu trên thời gian thế giới, nên sửa hay đổi lịch không làm cảnh dời. Cảnh hiện theo lịch đang dùng ở khu vực và thời điểm của nó; đổi được sang lịch khác.
- **Cuối để trống** thì lấy đầu cảnh tiếp theo theo thứ tự kể. Nếu cảnh sau chưa gắn thời gian, sớm hơn (hồi tưởng) thì cuối vẫn để trống, **không** thành việc; dòng nhỏ của cảnh ghi lý do (chủ dự án chốt 2/1). Cách xa hơn quy ước tác giả tự đặt là **nhảy thời gian**: cuối để trống, không thành việc. Lilikan không đặt sẵn quy ước, và chỉ tự gắn nhãn nhảy khi giờ cuối cảnh trước và giờ đầu cảnh sau đều đã ghi (chốt 31/12, P-G53).
- Việc cần làm hiện ở Truyện › Cần xử lý và ở mục Timeline của cột công cụ khi đang viết chương đó. Cảnh **Chưa biết** tạm không được đặt trên Timeline theo thời gian thế giới.
- Ghi theo lịch đã thôi dùng ở khu vực đó thì trình kiểm tra hỏi lại.

### 2.3. Timeline theo thời gian thế giới

Trục ngang là thời gian trong thế giới truyện; số trong chấm là thứ tự kể (cảnh, hoặc chương khi chưa chia cảnh). Chấm lớn là mốc đầu tiên của một ngày, hoặc của bậc gần một ngày nhất của lịch đang hiện. Khi một khoảng thời gian đã kể được kể lại, các cảnh đó tạo một mạch mới ở làn trên. Wiki đọc cùng trục để tính tuổi, ngày theo từng lịch và sự kiện lặp.

Truyện giữ hai mốc gốc: **thế giới bắt đầu** và **người kể đứng ở đâu** (truyện bắt đầu).

### 2.4. Sự kiện lặp

Sự kiện lặp = một nhịp (bậc của lịch) + một vị trí trong nhịp + lịch được dùng. Sinh nhật và ngày giỗ tự có khi Wiki ghi ngày sinh, ngày mất; lễ hội gắn với khu vực. Vị trí có thể là “Chủ nhật đầu tiên của tháng”, “Thứ Năm cuối cùng của tháng 11”.

- Khi nơi gắn đổi lịch: **giữ ngày thật** (lễ rơi đúng ngày như trước, con số đổi) hoặc **giữ con số** (vẫn mùng 1 tháng Giêng theo lịch mới, ngày thật dời).
- Ngày không có (29/2 năm không nhuận, ngày 367 của một đời ngắn hơn): lùi, tiến hoặc bỏ.
- Mỗi lần xảy ra hiện trên làn Sự kiện lặp, trong Wiki của nhân vật (tuổi, sinh nhật lần thứ mấy) và trong trình kiểm tra khi một cảnh rơi đúng ngày.

### 2.5. Trình kiểm tra

Chỉ đọc mô hình: độ trôi so với độ dài thật (mùa), bảng dài hơn bậc cha, neo vòng tròn hoặc neo chỉ có ước lượng, kết thúc trước bắt đầu, chuyển lịch ở một khu vực, cảnh ghi theo lịch đã thôi dùng ở nơi đó, bộ đếm có điều kiện, ước lượng của nhân vật so với thời gian thật.

### 2.6. Lược đồ dữ liệu

```text
Lich      { id, ten, mau, chu?: nhan_vat,
            bac: [Bac], nho?: [{ id, ten, chia, ds?, nhap? }],
            goi: [TenGoi], dem: [BoDem], trang?: [[tu, den, ten_trang_thai]],
            quy: so_phut_the_gioi_moi_1 | khuc?: [[tu_luc, so_phut_moi_1]],
            dau?: [phut_the_gioi],                      // khi "1" là dấu đếm
            neo: { t } | { cal, at: ViTri, me: ViTri, uoc? } | { cal, lech },
            song: [{ kv | '*', tu?: Moc, den?: Moc, ghi }],
            muon?: lich_id, sua?: { bac_id: {...} },
            hien: { day, ngan, ngay, gio, moc } }
Bac       { id, ten, kieu: 'mot' | 'deu' | 'bang' | 'mo',
            mot: { loai: 'deu' | 'dau', sai? },
            deu: { tu: bac_id, n, nhuan?: [[moi, du, cong]], lech? },
            bang: { tu: bac_id, trong: bac_id, bang: [so | '*'], du? },
            mo: { tu: bac_id, mo: [[vi_tri, ten]], truoc? },
            cha?: bac_id, dem0: 0 | 1, thuc?: do_dai_thien_van }
TenGoi    { id, bac, kieu: 'ds' | 'ghep', ds, ds2?, lech, lech2?, theo: 'g' | 'cha' }
BoDem     { id, ten, bac, doan?, dk?: ten_trang_thai, lai: 'khong' | 'dk' | bac_id }
ViTri     { bac_id: so | ten_doan }
Moc       = ['at', lich, ViTri] | ['w', phut_the_gioi] | ['rel', n, don_vi, canh, 'dau' | 'cuoi']
          | ['est', n, don_vi, canh, 'dau' | 'cuoi', sai_so, nguoi] | ['span', Moc, Moc, chu]
          | ['order', sau, truoc] | ['free', chu] | ['unk']
Canh      { lab, ten, noi, kv, nhan_vat, dau: Moc, cuoi?: Moc }
Truyen    { moc: { theGioi: Moc, ngayKe: Moc }, kv: [[id, ten, { toc, khuc }?]] }
Mach      { kieu: 'auto' | 'main' | 'new' | 'dong' }    // 'dong': dòng thời gian mới (trùng sinh)
NhanVat   { id, ten, sinh?: Moc, mat?: Moc, kv?, duong?: [[kv, tu, den]] }
SuKienLap { id, ten, loai: 'sinh' | 'gio' | 'le' | 'khac', gan: { nv, kv },
            nhip: bac_id, moi?: k, tu?: Moc, vt?: ViTri | { '#': { bac, goi, ten, n } },
            moc?: Moc, lich?: lich_id, dung: 'goc' | 'noi',
            doi: 'that' | 'so', thieu: 'lui' | 'tien' | 'bo', keo: so_ngay }
```

<a id="a17"></a>

## 3. A17 · Thời gian đặc biệt

Phép thử: một nhân vật ở yên một chỗ thì có già nhanh hơn người ngoài không? Có là **thời gian chạy khác** (A). Không, chỉ đếm khác, là **đơn vị** (B). Sống lại một quãng đã qua là **trùng sinh** (C).

| Trường hợp | Thuộc về | Ý nghĩa | Cách ghi |
|---|---|---|---|
| **A · Thời gian ×100** | Nơi chốn (khu vực) | Ở trong 100 ngày thì bên ngoài mới qua 1 ngày. Mọi người, mọi lịch, mọi việc ở đó đều nhanh theo | Khu vực › tốc độ, có thể đổi theo khúc. Lịch dùng ở đó chọn “theo” khu vực |
| **B · 1 = 100 ngày** | Lịch (đơn vị) | Rồng gọi 100 ngày là “1”. Cùng một dòng thời gian: rồng và dân làng già như nhau, chỉ đếm khác | Lịch › Nâng cao › bước 1 và 5: “1” = 100 ngày thế giới |
| **C · Trùng sinh** | Mạch kể | Nhân vật quay về một thời điểm đã qua và sống lại từ đó; sự việc được phép khác | Timeline › mạch của cảnh › **Dòng thời gian mới**. Wiki tách dòng hiện tại và dòng cũ; nhân vật có tuổi thân xác và tuổi đã trải |

| Câu hỏi | A | B | C |
|---|---|---|---|
| Ở yên một chỗ có già nhanh hơn người ngoài? | Có | Không | Không, nhưng tuổi đã trải cộng cả dòng cũ |
| Lịch nào bị ảnh hưởng? | Mọi lịch dùng ở nơi đó | Chỉ lịch của rồng | Không lịch nào; cùng một lịch đọc hai lần |
| Đổi cách gọi thì truyện có đổi? | Có, là sự thật trong truyện | Không, chỉ là cách đếm | Có, sự việc ở dòng mới khác dòng cũ |
| Sinh nhật, ngày giỗ | Người ở trong có sinh nhật nhanh hơn theo thời gian riêng | Như cũ, ghi bằng đơn vị khác | Giỗ của người chết ở dòng cũ không còn ở dòng mới |
| Trên Timeline | Làn có nhãn ×100; cảnh bên trong dày | Làn có nhãn “1 = 100 ngày”, chấm thưa | Mạch mới bắt đầu ở điểm tách, nối về dòng cũ bằng nét đứt |

Ba trường hợp dùng chung mô hình A16. Tốc độ là thuộc tính của khu vực, đơn vị là thuộc tính của lịch, trùng sinh là thuộc tính của mạch kể. Du hành, lặp và nhánh theo 09 §05 TL-09 vẫn giữ.

<a id="a18"></a>

## 4. A18 · Quan hệ Wiki × Wiki

### 4.1. Nguyên tắc

- **Một nguồn.** Quan hệ nằm trong Wiki; sơ đồ chỉ giữ cách trình bày.
- **Lưu nền móng, tính phần suy ra.** Không lưu “chú”, “sư thúc”, “cấp trên” khi tính được. Kết quả suy ra hiện kèm chuỗi lý do; sửa ở mắt xích gốc. Phần suy ra không lưu, nên đổi một quan hệ nền móng là mọi kết quả đổi theo.
- **Lai: khai báo thắng.** Với họ lai, phần tính sẵn chỉ gợi ý hoặc báo lệch, không ghi đè.
- **Chỉ so trong cùng hệ.** Luyện đan sư 4 phẩm và đan dược 4 phẩm không ngang nhau, trừ khi có luật viết ra. Cấp tổ chức là một hệ riêng.
- **Ai biết là lớp phủ lên mọi quan hệ.** Mỗi quan hệ là một mệnh đề (A8); bí mật, niềm tin sai và việc lộ bí mật thuộc họ 14.
- **Thái độ là hai nửa cạnh.** Mỗi phía một nửa: A với B và B với A có thể khác nhau, và một phía có thể giữ nhiều thái độ cùng lúc (vừa thích vừa hận).
- **Mạng có hai cách nhìn.** Tổng thể: cỡ nút theo độ quan trọng. Theo nhân vật: P0 là người được chọn và lớn nhất; P1 nối trực tiếp bằng quan hệ quan trọng; P2 nối qua P1 hoặc chỉ có nhãn thường.
- **Màu cây kỹ năng theo cây đang xem.** Kỹ năng thuộc nhiều nhánh mang màu nhánh đang xem; chỉ khi xem tổng mới hiện màu lai.
- **Nơi chốn trước, bản đồ sau.** Cây nằm trong, giáp, đường đi, cai quản đủ để kiểm tra di chuyển và lãnh thổ; bản đồ sẽ là một cách vẽ khác của cùng dữ liệu.
- **Thời gian có cấu trúc.** Mọi quan hệ có khoảng hiệu lực theo lịch của truyện (A16); kéo năm là sơ đồ đổi.

### 4.2. Ba tầng và 16 họ

Ba tầng: **Cấu trúc** (khách quan, ít đổi), **Xã hội** (khách quan, đổi theo truyện), **Nội tâm** (chủ quan, của riêng một người; nơi nhân vật có thể sai). Mỗi họ là **nền móng** (khai báo), **suy ra** (tính từ họ khác) hoặc **lai** (vừa khai báo vừa tính).

| Họ | Tên | Tầng | Kiểu | Câu hỏi | Mức |
|---|---|---|---|---|---|
| 5 | Gia đình và tông môn | Cấu trúc | Nền móng | Nối với nhau qua sinh thành, nhận nuôi, hôn nhân, bái sư hay kết nghĩa thế nào? | Cơ bản |
| 10 | Nguồn gốc và kế thừa | Cấu trúc | Nền móng | Do ai tạo, sinh ra từ đâu, tiếp nối cái gì? | Cơ bản |
| 11 | Vị trí và cấu thành | Cấu trúc | Nền móng | Nằm ở đâu, là phần của cái gì, giáp đâu, đi bao lâu? | Cơ bản (đường đi: Nâng cao) |
| 12 | Điều kiện và phụ thuộc | Cấu trúc | Nền móng | Cần gì để học, hoạt động hoặc có hiệu lực? | Cơ bản |
| 13 | Cùng một | Cấu trúc | Nền móng | Hai hồ sơ có thực chất là một, hay cùng một gốc? | Nâng cao |
| 1 | Cấp bậc | Cấu trúc | Nền móng | Đứng ở bậc nào trong một hệ? Chỉ so trong cùng hệ | Cơ bản |
| 2 | Vai vế | Xã hội | Suy ra | A ở vị trí nào so với B theo quy ước gia đình, môn phái? | Cơ bản (gia đình); sư môn: Nâng cao |
| 3 | Vai trò và trách nhiệm | Xã hội | Nền móng | A giữ chức gì, làm việc gì cho ai? | Cơ bản |
| 4 | Quyền hạn và kiểm soát | Xã hội | Lai | A có quyền ra lệnh, cho phép, ngăn B, hay cai quản nơi nào? | Nâng cao |
| 6 | Thành viên và phe phái | Xã hội | Nền móng | Thuộc về bên nào, và thật lòng trung thành với ai? | Cơ bản (trung thành: Nâng cao) |
| 9 | Sở hữu, cầm giữ và năng lực | Xã hội | Nền móng | Vật thuộc về ai, đang ở tay ai; ai đã học được gì? | Cơ bản (đang giữ: Nâng cao) |
| 8 | Hợp tác và đối đầu | Xã hội | Lai | A và B đứng về phía nào trong một việc cụ thể? | Cơ bản |
| 15 | Cam kết và nghĩa vụ | Xã hội | Nền móng | Đã hứa, thề, mắc nợ ai, đến khi nào? | Nâng cao |
| 7 | Thái độ và tình cảm | Nội tâm | Nền móng | A cảm thấy thế nào về B? Mỗi phía một nửa cạnh | Cơ bản |
| 14 | Tri thức và nhận định | Nội tâm | Nền móng | Ai biết, tin, nghi ngờ điều gì, từ lúc nào? | Nâng cao |
| 16 | Mục tiêu và ý định | Nội tâm | Nền móng | A muốn điều gì thành sự thật? | Nâng cao |

**Họ 17 · Khác (12/12).** Họ cho loại quan hệ tác giả tự đặt: chỉ hiển thị và tra cứu, không suy luận, không có tính chất bắc cầu, không vòng, không chênh tuổi. Họ này có sẵn hai loại mẫu «bạn của» và «anh chị em của» (P-G05, 30/12); «anh chị em của» không vào cây gia đình, không suy xưng hô. Số họ hợp lệ nằm ở danh mục mã (`[m03.relation] family_no`), không ở `CHECK` của DDL.

Các họ “Nâng cao” đều cần suy luận hoặc lớp “ai biết”. Loại quan hệ chỉ có ở Nâng cao: đường đi, là một với, chỉ huy trực tiếp, cai quản, khống chế ngầm, trung thành, đang giữ, hứa / thề.

### 4.3. Loại quan hệ mẫu và tính chất

Tên ngược thuộc về loại quan hệ. Trình kiểm tra chỉ đọc các cờ tính chất, không biết ví dụ nào.

| Họ | Loại · tên ngược | Hai đầu | Tính chất |
|---|---|---|---|
| 5 | cha/mẹ của · con của | Nhân vật → Nhân vật | quan trọng, tối đa 2 (không tính nuôi, P-G05), không vòng, chênh tuổi ≥ 12; ruột / nuôi |
| 5 | vợ chồng | Nhân vật ↔ Nhân vật | quan trọng, tối đa 1 **chỉ nhắc, không chặn** (P-G06), phải cùng sống |
| 5 | sư phụ của · đệ tử của | Nhân vật → Nhân vật | quan trọng, tối đa 1 **chỉ nhắc, không chặn** (P-G06), không vòng; năm bái sư = thứ tự nhập môn |
| 5 | kết nghĩa | Nhân vật ↔ Nhân vật | quan trọng |
| 10 | chế tác, sáng lập, xuất thân từ | Nhân vật → Vật phẩm / Tổ chức / Nơi chốn | một thời điểm |
| 11 | nằm trong · bao gồm | Nơi chốn → Nơi chốn | tối đa 1, không vòng, bắc cầu |
| 11 | giáp; đường đi tới | Nơi chốn ↔ Nơi chốn | đường đi ghi số ngày theo cách đi (đi bộ, ngự kiếm) |
| 11 | đặt tại; đang ở | Tổ chức / Nhân vật → Nơi chốn | tối đa 1 |
| 12 | là điều kiện của · cần | Kỹ năng → Kỹ năng | không vòng; tất cả / một trong |
| 13 | là một với | Nhân vật ↔ Nhân vật | quan trọng; bí danh, cải trang |
| 3 | giữ chức; bảo hộ | Nhân vật → Chức vụ / Nhân vật | giữ chức: phải cùng sống |
| 4 | chỉ huy trực tiếp · dưới quyền | Nhân vật → Nhân vật | tối đa 1, không vòng, bắc cầu; thường suy ra từ chức vụ |
| 4 | cai quản · thuộc quyền | Tổ chức → Nơi chốn | tối đa 1; lan xuống nơi bên trong |
| 4 | khống chế ngầm | Nhân vật → Nhân vật | quan trọng |
| 6 | thành viên của; trung thành với | Nhân vật → Tổ chức / Nhân vật | trung thành: quan trọng |
| 9 | sở hữu; đang giữ; đã học | Nhân vật, Tổ chức → Vật phẩm / Kỹ năng | sở hữu, đang giữ: tối đa 1 (tính ở vật); «đã học» ghi ở cây kỹ năng (`rel_skill_learned`, §4.5), không là loại quan hệ (TL 21/12); người học là Nhân vật hoặc Sinh vật, không gồm Tổ chức (TL 24/12) |
| 8 | liên minh; đối đầu | ↔ | theo phạm vi việc; đối đầu: quan trọng |
| 15 | hứa / thề với | → | quan trọng; kết thúc khi một mệnh đề đúng |
| 7 | yêu, thích, kính trọng, ác cảm, hận, sợ, nghi ngờ, ganh tị | Nhân vật → Nhân vật | một nửa cạnh; yêu, hận: quan trọng; mỗi loại một màu |
| 17 | bạn của | Nhân vật, Sinh vật ↔ Nhân vật, Sinh vật | không giới hạn số |
| 17 | anh chị em của | Nhân vật, Sinh vật ↔ Nhân vật, Sinh vật | không giới hạn số; không vào cây gia đình |

Tác giả thêm được loại mới trong một họ. Ở Cơ bản, **Thêm quan hệ** chọn thẳng loại; ở Nâng cao, chọn họ rồi chọn loại, và sửa được tính chất của loại (đối xứng, bắc cầu, tối đa…).

### 4.4. Năm cách xem

| Cách xem | Cơ bản | Nâng cao thêm |
|---|---|---|
| **Mạng quan hệ** | Chỉ quan hệ trực tiếp với hồ sơ được chọn, góc nhìn tác giả; lọc nhân vật và tổ chức; thái độ hai nửa cạnh | Góc nhìn nhân vật; P1, P2; xem tổng thể; lọc theo tầng, họ, loại hồ sơ; cạnh suy ra |
| **Phả hệ** | Cây gia đình; xưng hô tính tự động, rê chuột để xem vì sao | Cây sư môn và vai vế sư môn |
| **Cấp bậc** | Mỗi hệ là một thang bậc lớn; ai đang ở bậc nào năm này | Bậc con, tên gọi theo bối cảnh, so sánh trong cùng hệ, luật nối hai hệ, cây chỉ huy suy ra |
| **Cây kỹ năng** | Cây tổng phân tầng; trạng thái học của một nhân vật | Xem từng nhánh; bố cục tỏa và thụt lề; cảnh dùng kỹ năng đối chiếu năm học |
| **Nơi chốn** | Cây nằm trong, giáp, nơi đặt tổ chức, ai ở đâu | Cai quản lan xuống; đường đi; kiểm tra di chuyển giữa các cảnh |

Chung cho mọi cách xem: trục năm và mốc có ở cả hai mức. Ở Cơ bản, bí mật hiện như quan hệ thường và niềm tin sai bị ẩn; ở Nâng cao, đổi góc nhìn sang một nhân vật thì bí mật chỉ hiện với người biết, niềm tin sai hiện như thật với người tin, thái độ của người khác bị giấu. Đổi mức không mất dữ liệu: những gì nhập ở Nâng cao chỉ ẩn khi về Cơ bản.

<a id="a18-cap-bac"></a>

### 4.5. Hệ cấp bậc và cây kỹ năng

- Mỗi **hệ** áp cho một loại hồ sơ (nhân vật, chức vụ, vật phẩm) và có các **bậc lớn**. Bậc lớn có thể có **bậc con** sinh theo số (tầng 1…9) hoặc theo danh sách (sơ kỳ, trung kỳ, hậu kỳ), giống bộ sinh tên của lịch A16.
- Một hệ có thể có **tên gọi theo bối cảnh**: cùng phẩm cấp đan, tông môn gọi “Đan dược n phẩm”, dân gian gọi “Thuốc cấp n”.
- **Bậc theo mốc**: hồ sơ ở bậc nào từ lúc nào. Chỉ so trong cùng hệ.
- **Luật nối hai hệ** (họ 12) phải viết ra, ví dụ “Luyện đan sư n phẩm chỉ chế tác được đan tới n phẩm”, “Ngự kiếm cần cảnh giới Trúc Cơ”. Hệ thống không tự suy hai hệ bằng nhau.
- **Cây kỹ năng**: một hay nhiều gốc; tầng là đường dài nhất từ gốc. Điều kiện học (tất cả / một trong) lưu ở cây, không là loại quan hệ (TL 22/12, [P-M55](../phieu/P-M55-cay-ky-nang.md)). Một kỹ năng đi tới được từ nhiều gốc; cách chia nhánh khi xem thuộc giao diện Nâng cao.

### 4.6. Suy ra và gợi ý (Nâng cao)

Ở Cơ bản, vai vế gia đình vẫn được tính và hiện trong bảng hồ sơ; các suy luận khác ẩn.

| Quy tắc | Đọc từ họ | Ra họ |
|---|---|---|
| Vai vế gia đình | 5 | 2 |
| Vai vế sư môn | 5 | 2 |
| Cấp trên từ chức vụ và sư đồ | 3, 5, 6 | 4 |
| Kế nhiệm từ chuỗi giữ chức | 3 | 10 |
| Đối đầu tiềm ẩn từ mục tiêu (hai mục tiêu tranh một chỗ “tối đa 1”) | 16 | 8 |
| Nội gián: thành viên tổ chức này nhưng trung thành với bên khác | 6 | 6 |
| Cai quản lan xuống nơi bên trong | 4, 11 | 4 |
| Có mặt tại nơi, đọc từ cảnh (không cần khai báo “đang ở” cho từng lần đi) | 11 | 11 |
| Dùng được vật phẩm: là chủ sở hữu và đủ cảnh giới | 9, 1, 12 | 9 |
| Trạng thái cam kết: giữ / xong / phá | 15 | 15 |

**Gợi ý** cần tác giả quyết: nhận thành khai báo, hoặc bỏ qua. Ví dụ: một nhân vật có mặt ở cảnh mà một bí mật lộ ra thì “có thể đã biết” (họ 14); tổ chức có nhiều người cùng bậc thì hỏi chọn cấp trên (họ 4). Gợi ý ngữ cảnh ở A10: thêm quan hệ sư phụ, đồ đệ thứ ba thì gợi ý bật Quan hệ nâng cao · sư môn.

### 4.7. Kiểm tra

Trình kiểm tra đọc tính chất của loại quan hệ, đời sống trong hồ sơ, hệ cấp bậc, luật nối hệ, đường đi và cảnh. Mỗi kết quả có nút năm đưa sơ đồ tới đúng chỗ. Điều tác giả cố ý thì đánh dấu ngoại lệ.

- **Cơ bản** chỉ báo lỗi chắc chắn sai: đời sống (quan hệ với người chưa sinh hoặc đã mất khi loại đòi phải cùng sống), vượt tối đa, vòng lặp, điều kiện học.
- **Nâng cao** thêm: chức duy nhất, nhảy bậc, cảnh × kỹ năng (dùng kỹ năng trước năm học), luật nối hệ, di chuyển (đường đi và cảnh giới để ngự kiếm), cai quản, nội gián, bí mật, gợi ý.

### 4.8. Lược đồ dữ liệu

```text
Ho          { so, ten, tang: 'cautruc' | 'xahoi' | 'noitam', kieu: 'nen' | 'suy' | 'lai', cauHoi }
LoaiQuanHe  { id, ho, ten, nguoc, tu: [loai_ho_so], den: [loai_ho_so], chieu: 'co' | 'doi',
              quanTrong, toiDa?, songCung, khongVong, bacCau, chenh? }
QuanHe      { loai, tu, den, hieuLuc: [tu_luc, den_luc?],        // thời gian theo lịch của truyện (A16)
              kieu?, nhom?, phamVi?, quanTrong?, id_menh_de?, an?, that? }
TriThuc     { ai, menh_de, trang_thai: 'biet' | 'tin' | 'nghi' | 'khong_tin' | 'quen', tu_luc }   // họ 14, nối A8
MucTieu     { ai, muon: QuanHe, tu_luc }                          // họ 16
CamKet      { tu, den, noi_dung, ket_thuc_khi?: menh_de }          // họ 15
He          { id, ten, ap_cho, bac: [{ id, ten | mau_ten, con?: { so: n, mau } | { ds } }], ten_goi?: [boi_canh, mau] }
BacTheoMoc  { he, ho_so, [[tu_luc, bac.con]] }
Luat        { ten, noi: [he_a, he_b] qua quan_he | dieu_kien }
SuyRa       { quy_tac, nguon: [QuanHe], ket_qua }                  // không lưu; hiện kèm chuỗi lý do
Cay         { goc, nhanh: [{ id, ten, goc_nhanh, mau }] }
```

`an`: quan hệ là bí mật (ai biết đọc ở TriThuc). `that = false`: quan hệ không có thật, chỉ tồn tại trong niềm tin của ai đó.

### 4.9. So với công cụ khác

| Công cụ | Cách làm | Lilikan chọn |
|---|---|---|
| Kanka | Nhãn quan hệ tự đặt; quan hệ phản chiếu tự có chiều ngược | Tên ngược thuộc loại quan hệ; thái độ không phản chiếu, mỗi phía một nửa cạnh |
| World Anvil | Cây gia đình dựng từ quan hệ cha mẹ; quan hệ bí mật vẫn hiện như công khai | Vai vế suy ra trên cả cây gia đình lẫn sư môn; bí mật chỉ hiện với người biết; kế nhiệm đọc từ chuỗi giữ chức |
| Campfire | Mạng vẽ tự do, màu và nét do người dùng chỉnh; thay đổi theo thời gian ghi bằng ghi chú | Màu, cỡ, nét tính từ dữ liệu (tầng, mức quan trọng, bí mật); thời gian là trường có cấu trúc |

<a id="a10"></a>

## 5. A10 · Bộ công cụ (cập nhật 30/11)

Bộ công cụ = một cách viết + các gói xếp lớp + phần tự chỉnh + mức kiểm tra. Danh mục nay có 8 mô-đun và 29 tính năng tùy chọn (2 tính năng lõi luôn bật). Tính năng chưa có trong bản hiện tại ghi “đợt sau”.

### 5.1. Tính năng mới hoặc đổi

| Mô-đun | Tính năng | Mức | Ứng với |
|---|---|---|---|
| Wiki | **Hồ sơ, mục chọn theo nhãn** (đổi từ “Hồ sơ và tra cứu”) | Cơ bản | A15 |
| Wiki | **Quan hệ trực tiếp, gia phả** (đổi từ “Quan hệ, cảm xúc theo mốc”, chuyển từ Nâng cao xuống Cơ bản) | Cơ bản | A18 Cơ bản |
| Wiki | **Quan hệ nâng cao** (mới): góc nhìn, ai biết, P2, toàn cảnh, sư môn, cây chỉ huy suy ra, mục tiêu, cam kết, trung thành, luật suy ra và kiểm tra | Nâng cao | A18 Nâng cao |
| Wiki | **Nơi chốn: cai quản, đường đi** (mới) | Nâng cao | A18 §4.4 |
| Wiki | **Hệ cấp bậc, cây kỹ năng, chỉ số** (đổi từ “Chỉ số, cấp bậc, vật phẩm”) | Cơ bản cho thang bậc lớn, nhiều hệ độc lập và cây kỹ năng tổng; bậc con, tên gọi theo bối cảnh, luật nối hai hệ, xem từng nhánh thuộc Quan hệ nâng cao (`wiki.relx`). Trước 23/12 ghi Nâng cao, lệch với 09 WIKI-13; chủ dự án chốt 23/12 09:47 | A18 §4.5 |
| Timeline | **Lịch hư cấu** (mới) | Cơ bản | A16 Cơ bản |
| Timeline | **Nhiều lịch, sự kiện lặp** (mới) | Nâng cao | A16 Nâng cao |
| Timeline | **Thời gian đặc biệt** (mới) | Nâng cao | A17 |

### 5.2. Cách viết và gói

| Cách viết / gói | Thêm | Lý do |
|---|---|---|
| Kết hợp | Quan hệ trực tiếp | Mạng quan hệ cơ bản là phần thường dùng của Wiki |
| Lập kế hoạch | Quan hệ trực tiếp, Quan hệ nâng cao, Lịch hư cấu | Dựng thế giới trước khi viết |
| Huyền huyễn, Fantasy, Khoa học viễn tưởng | Quan hệ trực tiếp, Nơi chốn, Lịch hư cấu | Địa danh là hồ sơ Wiki nối bằng đường đi, cai quản; lịch riêng gắn vào cảnh |
| Tiên hiệp, Tu chân, Võ hiệp | Quan hệ nâng cao, Thời gian đặc biệt | Nhiều hệ cấp bậc (cảnh giới, đan dược, tông môn) chỉ so trong cùng hệ; sư môn; bí cảnh thời gian chạy khác; trùng sinh |
| Trinh thám, Bí ẩn, Kinh dị | Quan hệ nâng cao | Quan hệ theo góc nhìn từng nhân vật |
| Ngôn tình, Tình cảm | Wiki theo mốc | Thái độ hai phía đổi theo mốc |
| LitRPG, Hệ thống, Game | (giữ) | Mô tả đổi: hệ cấp bậc, cây kỹ năng có nhánh |
| Lịch sử, Dã sử | Quan hệ trực tiếp, Lịch hư cấu, Nhiều lịch | Niên hiệu, âm lịch quy đổi theo vùng; gia phả, triều đại |

### 5.3. Nguyên tắc thêm

- **Cơ bản, Nâng cao khớp trang thiết kế.** Mỗi tính năng ứng với một mức trên trang của nó. Bật Nâng cao là mở đúng phần đó; dữ liệu dùng chung một mô hình.
- **Bộ quyết định danh sách, không bày sẵn.** Hồ sơ Wiki mới vẫn mở trang trống; bộ công cụ chỉ quyết định mục nào có trong Mục Wiki.

<a id="quyet-dinh"></a>

## 6. Quyết định của tác giả ghi nhận 26–30/11

| Ngày | Chủ đề | Quyết định |
|---|---|---|
| 26/11 | Mệnh đề trong cột công cụ | Trong cột công cụ Soạn thảo, mục Wiki trùng với Tài liệu nên bỏ; mục **Mệnh đề** thay vào, liệt kê mệnh đề đang mở và có nút thêm. Thêm mệnh đề = chọn cảnh bắt đầu (cả chương nếu chương chưa chia cảnh), mỗi cảnh là một lượt, câu hỏi, đáp án cuối (nhiều đáp án được), người tham gia |
| 26/11 | Lịch hư cấu | Có lịch hư cấu; cảnh có thời gian đầu và cuối. Cuối trống lấy đầu cảnh sau; cảnh sau cũng chưa có thì để trống và đưa vào Việc cần làm |
| 26/11 | Timeline theo thời gian thế giới | Trục theo thời gian trong thế giới, số là thứ tự kể (cảnh, hoặc chương khi chưa có cảnh). Cùng một khoảng được kể lại thì hiện nâng lên một dòng riêng phía trên |
| 27/11 | Hệ cấp bậc | Các thang bậc (cảnh giới, nghề, phẩm cấp vật phẩm, chức vụ tổ chức) độc lập; chỉ so trong cùng hệ. Cấp tổ chức là biểu đồ riêng |
| 27/11 | Mạng quan hệ | Hai cách xem: tổng thể (cỡ theo độ quan trọng) và theo nhân vật (P0 lớn nhất, P1 nối trực tiếp bằng nhãn quan trọng, P2 qua P1 hoặc nhãn thường) |
| 27/11 | Thái độ | Cạnh giữa hai nhân vật là hai nửa, mỗi nửa là thái độ của phía đó; một phía có thể giữ nhiều thái độ |
| 27/11 | Cây kỹ năng | Kỹ năng thuộc nhiều cây mang màu cây đang xem; chỉ ở xem tổng mới hiện màu lai |
| 28/11 | Bản đồ | Lilikan đọc dữ liệu để sinh bản đồ: tác giả chỉ ghi vùng giáp vùng theo hướng nào, vùng nào là trung tâm, địa hình nào ngăn cách; ứng dụng tự suy phần còn lại. Thiết kế bản đồ để sau A18 |
| 29/11 | Ảnh và tài sản bản đồ | Mục Ảnh làm kho ảnh tài sản bản đồ, người dùng tự thêm; ảnh lưu trên máy; gói tài sản không chia sẻ giữa người dùng; trang web Lilikan về sau có thể có gói mới để tải |
| 29–30/11 | Wiki × Wiki hai mức | Tách Cơ bản, Nâng cao. Cơ bản không có góc nhìn, không có P2, chỉ quan hệ trực tiếp với nhân vật đang chọn |
| 30/11 | Tạo hồ sơ Wiki | Trang soạn thảo để trống; người dùng mở thanh công cụ và chọn mục cần dùng; mục phân loại theo nhãn: dùng chung cho mọi hồ sơ, hoặc riêng cho địa điểm, vật phẩm, nhân vật |
| 12/12 | Wiki linh hoạt: ba cách nối | Quan hệ (hai hồ sơ, theo họ), mang theo thời gian (M7), trường thông tin (M2). Đặc điểm như tính cách gắn nền ở M2, diễn biến theo Chương ở M7; Wiki cơ bản chạy khi M7 tắt (P-T04, bốn tài khoản đồng thuận) |
| 12–13/12 | Từ điển trường | Định nghĩa trường M2 lưu trong cơ sở dữ liệu theo phạm vi chủ hồ sơ. Mã trường bất biến, đổi tên được, đổi kiểu chỉ khi chưa có giá trị. Ẩn thay cho xóa. Tùy chọn có ID riêng. Hồ sơ Dùng chung của Thư viện giữ định nghĩa Thư viện khi được Truyện tham chiếu. Hồ sơ riêng của Truyện dùng định nghĩa của Truyện. Kiểu `date` ở M2 v0 giữ chuỗi tác giả ghi, ví dụ «mồng 3 Trăng Lá, năm 12». Giải lịch, quy đổi và tính tuổi thuộc phần Lịch (P-M02). |
| 12/12 | Họ 17 «Khác» | Thêm họ 17 cho loại quan hệ tự đặt, chỉ hiển thị và tra cứu, không suy luận. DDL chỉ kiểm `family_no ≥ 1`, danh mục họ ở `danh_muc_ma.toml` (P-M03) |
| 12/12 | Mục Wiki lưu | 18 mục theo nhãn (§1.2) là mục lưu; 8 nhóm của A9 chỉ để gom khi đọc, để sau Wiki đầu tiên. Mục con riêng của hồ sơ lưu ở `wiki_sections` (tên, mục cha một mức, cờ ẩn) |
| 12/12 | Đích `ref` của giá trị | Khóa ngoại có kiểu tới `objects`, do chủ giá trị (M2, M7) giữ cùng giao dịch. Gộp hồ sơ chuyển đích, hoàn tác đọc nhật ký gộp. Xóa vĩnh viễn để dấu `purged_stub` (KT-03), việc vào Cần xử lý, hộp xác nhận nêu số chỗ đang dùng (P-M12) |
| 12/12 | Gói Wiki | ID mục cố định, ID nguồn phát hành và phiên bản phát hành tách khỏi phiên bản codec; lượt đầu chỉ nhận gói do dự án phát hành, gói rút mục thì giữ mục còn được dùng (17 §7.2) |

## 7. Còn mở

| Mã | Việc | Ghi chú |
|---|---|---|
| Q-09 | Thái độ hai nửa cạnh ở Cơ bản hay Nâng cao | Hiện ở Cơ bản (A18, A10). Nếu chuyển, sửa A10 theo |
| Q-10 | A15: mục đã thêm nhưng còn trống có thu gọn thành một dòng tiêu đề không | Đề xuất 30/11, chưa trả lời |
| V-25 | Ghép A15 vào A0: tạo hồ sơ trang trống, Mục Wiki, tab Wiki | A0 do phiên khác sửa |
| V-26 | Ghép A16, A17 vào A0: lịch ở Timeline, cột Timeline có Việc cần làm | |
| V-27 | Ghép A18 vào A0 và A9: tab Quan hệ trong hồ sơ, sơ đồ ở Wiki | |
| V-28 | Bản đồ sinh từ dữ liệu nơi chốn | Theo quyết định 28/11 |
| V-29 | Kho ảnh tài sản bản đồ ở mục Ảnh | Theo quyết định 29/11, cùng D-12 |
| D-19 | Hợp đồng lưu trữ cho lịch, mốc và sự kiện lặp | Mở rộng DLK-10 theo §2.6 |
| D-20 | Hợp đồng lưu trữ cho loại quan hệ, hệ cấp bậc và luật nối hệ | Mở rộng DLK-08, DLK-11 theo §4.8 |
| D-21 | Danh mục tính năng bộ công cụ trong Hồ sơ sáng tác §3 và DLK-18 | Theo §5; gộp với D-05 |
