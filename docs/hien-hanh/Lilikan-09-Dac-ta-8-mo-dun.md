# Lilikan · 09 · Đặc tả mô-đun

**Đặc tả sản phẩm · Bản hợp nhất ngày 20/11/2026 · chia lại mô-đun ngày 02/12/2026**

Tài liệu quy định phần nền, các mô-đun, dữ liệu mỗi bên sở hữu, cách chúng chạy độc lập và trao đổi với nhau, cùng các ca RS-01–17. Từ 02/12, tám mô-đun cũ được chia lại thành **6 phần nền** và **10 mô-đun**. Quy tắc lưu, sao lưu và định danh nằm ở [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md). Bên ghi và bên đọc dữ liệu tra ở [11 · Phân loại dữ liệu và trạng thái](Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md).

> **Tên tệp đã lỗi thời.** Tên `Lilikan-09-Dac-ta-8-mo-dun.md` còn ghi “8 mô-đun” từ trước ngày 02/12. Nội dung hiện hành là **6 phần nền (N1–N6) và 10 mô-đun (M1–M10)** theo [danh mục mô-đun](#danh-muc-mo-dun). Tên tệp giữ nguyên để hơn 80 liên kết trong repo và các bảng thiết kế không gãy; khi trích dẫn, gọi là **09 · Đặc tả mô-đun**, không gọi “8 mô-đun”.

**Phạm vi phát hành chưa chia.** Các phần chia V1, beta và đợt giao đã gỡ ngày 02/12; phạm vi sẽ chia lại trên danh mục mô-đun dưới đây. Cơ bản và Nâng cao trong tài liệu này là mức của tính năng, không phải đợt phát hành.

Các quy tắc về Quyển, nháp, cấu hình, neo, rà nội dung, tiến độ và phục hồi áp theo bản hợp nhất này. [Biên bản quyết định](Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md) · [Đặc tả 02/12](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md)

## Mục lục

[Danh mục mô-đun và nguyên tắc độc lập](#danh-muc-mo-dun) · [Hợp đồng dùng chung](#hop-dong-chung)

**Phần nền** (luôn bật)

1. [N1 · Kho và dữ liệu](#nen-kho)
2. [N2 · Thư viện và cấu trúc](#mo-dun-01)
3. [N3 · Soạn thảo](#mo-dun-02)
4. [N4 · Phiên bản và nhánh](#nen-phien-ban)
5. [N5 · Tìm kiếm](#mo-dun-06)
6. [N6 · Khung và cấu hình](#nen-khung)

**Mô-đun** (bật, tắt theo Truyện hoặc Quyển qua bộ công cụ)

1. [M1 · Ý tưởng](#mo-dun-03)
2. [M2 · Wiki](#mo-dun-04)
3. [M3 · Quan hệ và thế giới](#mo-dun-quan-he)
4. [M4 · Timeline](#mo-dun-05)
5. [M5 · Lịch và thời gian thế giới](#mo-dun-thoi-gian)
6. [M6 · Mệnh đề](#mo-dun-menh-de)
7. [M7 · Dữ kiện theo mốc](#mo-dun-theo-moc)
8. [M8 · Hành trình viết](#mo-dun-08)
9. [M9 · Tiến độ và đăng kỳ](#mo-dun-tien-do)
10. [M10 · Đối chiếu bản dịch](#mo-dun-07)

[Phát triển độc lập, hạ tầng và bộ đo](#lo-trinh-ha-tang-bo-do) · [Đối chiếu 17 mục RS](#doi-chieu-rs) · [Tài liệu nguồn](#tai-lieu-nguon)

---

<a id="danh-muc-mo-dun"></a>

## Danh mục mô-đun và nguyên tắc độc lập

### Nguyên tắc

1. **Một chủ sở hữu ghi.** Mỗi bản ghi do đúng một phần nền hoặc một mô-đun ghi. Bên khác đọc qua hợp đồng đọc hoặc gửi lệnh tới chủ sở hữu ([15 §3](Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md)).
2. **Chạy một mình.** Mỗi mô-đun chỉ cần phần nền và các mô-đun ở cột **Cần** để làm đủ chức năng Cơ bản của nó. Phần ở cột **Dùng thêm khi có** chỉ hiện khi mô-đun kia bật; thiếu nó không làm mô-đun lỗi hay thiếu dữ liệu.
3. **Phụ thuộc một chiều, khai báo trước.** Không có vòng phụ thuộc. Phần nền không phụ thuộc mô-đun nào.
4. **Tắt là ẩn.** Tắt mô-đun dừng hoạt động mới, giữ dữ liệu; liên kết đã ghi vẫn mở đọc được theo quyền (mục *Ẩn và tắt* ở hợp đồng dùng chung). Tắt một mô-đun gốc thì các mô-đun và tính năng cần nó tắt theo; hộp xác nhận liệt kê trước. Bật lại thì hiện như cũ.
5. **Tính năng kết hợp thuộc một chủ.** Phần cần hai mô-đun nằm trong một mô-đun sở hữu, tự hiện khi đủ mô-đun gốc và tắt riêng được trong phần Tinh chỉnh của bộ công cụ.
6. **Sự kiện nền thay cho sửa chéo.** Phần nền phát sự kiện: Doc đã lưu, cấu trúc đổi, đích bị lưu trữ, xóa hoặc khôi phục, phạm vi đổi mức. Mỗi mô-đun tự cập nhật dữ liệu của mình và đưa việc không tự quyết được vào Cần xử lý. Không mô-đun nào sửa dữ liệu của bên khác.
7. **Dữ liệu riêng, tham chiếu yếu.** Mỗi mô-đun có nhóm bảng, migration, dữ liệu mẫu và bộ đọc, ghi gói riêng. Khóa ngoại chỉ trỏ tới bảng nền; tới mô-đun khác dùng tham chiếu ID không ràng buộc, để mô-đun kia tắt hoặc chưa có thì vẫn mở được. Gói Truyện mang dữ liệu của mọi mô-đun đang có dữ liệu, kể cả khi mô-đun đang tắt.
8. **Lối vào riêng.** Mỗi mô-đun đăng ký lối vào của mình (trang, mục Thư viện, ＋ tab, ô cột công cụ, lệnh Bảng lệnh) vào khung N6. Không mô-đun nào là màn hình bắt buộc của mô-đun khác.

### Phần nền

| Mã | Phần | Sở hữu dữ liệu | Gồm | Mã yêu cầu |
|---|---|---|---|---|
| **N1** | [Kho và dữ liệu](#nen-kho) | Vòng ghi bản làm việc, bộ tệp kho, Lưu trữ, tác vụ nhập xuất | Lưu, phục hồi, sao lưu cuối phiên, chuyển kho, mất thư mục, mở kho khác, Lưu trữ và khôi phục, xóa vĩnh viễn, nhập tệp, xuất | KHO-01–07 · 10 DLK-20/21 · 17 §5, §7 |
| **N2** | [Thư viện và cấu trúc](#mo-dun-01) | Truyện, Quyển, Chương, vị trí Doc, đánh số, nhãn trạng thái Chương, mục Ảnh, hàng đợi Cần xử lý | Kệ, trang Truyện, trang Quyển, tạo tức thì, dời và sao, xóa và lưu trữ Quyển, Ảnh, Cần xử lý, bảng chỉ số | LIB-01–10 |
| **N3** | [Soạn thảo](#mo-dun-02) | Nội dung Doc khi viết, ghi chú gắn đoạn, quyền sửa, điểm Viết tiếp, tín hiệu đếm | Một khung có tab, chế độ viết, định dạng, tìm–thay, ghi chú, ngôn ngữ Doc và quy tắc đếm, kiểm tra trong lúc viết; khung phụ ở Nâng cao | ED-01–14 · ST-01–04 · NDO-01 |
| **N4** | [Phiên bản và nhánh](#nen-phien-ban) | Phiên bản, revision, bản chính, nhánh, tuyến | v1, v2, bản chính tự động hoặc tự đặt, so sánh, khôi phục; nhánh, tuyến ở Nâng cao | PB-01–05 · NDO-02 |
| **N5** | [Tìm kiếm](#mo-dun-06) | Chỉ mục và trang kết quả | Tìm văn bản đã lưu, có dấu và không dấu, mở đúng đoạn; nguồn khác do mô-đun đăng ký | TK-01, 03, 04, 08 |
| **N6** | [Khung và cấu hình](#nen-khung) | Cấu hình nghiệp vụ theo phạm vi, bộ công cụ, thiết lập máy, phím tắt, chẩn đoán, thống kê dùng chức năng, bộ đếm phiên | Thanh điều hướng, Cài đặt, Bảng lệnh, Mở nhanh, bộ công cụ bật tắt mô-đun, Thư viện chức năng, ngôn ngữ giao diện, trạng thái khó | KHUNG-01–08 |

### Mô-đun

| Mã | Mô-đun | Sở hữu dữ liệu | Chạy một mình | Cần | Dùng thêm khi có | Khi mô-đun ở cột Cần tắt |
|---|---|---|---|---|---|---|
| **M1** | [Ý tưởng](#mo-dun-03) | Ý tưởng, thẻ, lượt dùng theo đích | Ghi nhanh, tìm, thẻ, vòng đời, gắn vào Doc, duyệt nhanh | — | Wiki (đưa vào Wiki), Timeline (gieo, thu hoạch theo cảnh) | — |
| **M2** | [Wiki](#mo-dun-04) | Hồ sơ, nhãn, mục, bí danh, thuộc tính nền, nguồn, liên kết trong bản văn, nhật ký gộp | Tạo, soạn, tra, liên kết từ khóa, gợi ý từ bản văn, Duyệt Wiki sau Chương, gộp, Dùng chung | — | Ý tưởng | — |
| **M3** | [Quan hệ và thế giới](#mo-dun-quan-he) | Quan hệ, loại quan hệ, hệ cấp bậc, cây kỹ năng, nơi chốn, giáp ranh | Quan hệ trực tiếp, gia phả, thang bậc, nơi chốn, năm sơ đồ, phần suy ra | Wiki | Lịch (khoảng hiệu lực), Dữ kiện theo mốc (lớp quan hệ theo mốc) | Tắt theo Wiki |
| **M4** | [Timeline](#mo-dun-05) | Cảnh, phần cảnh, neo, Arc, có mặt và được nhắc | Cảnh dự kiến, thứ tự kể, Arc, neo, Cần gắn lại, làn góc nhìn | — | Wiki (có mặt, được nhắc), Ý tưởng | — |
| **M5** | [Lịch và thời gian thế giới](#mo-dun-thoi-gian) | Lịch, khối, neo, quy đổi, sự kiện, giờ của cảnh, khu vực dùng lịch, sự kiện lặp, dòng thời gian | Lịch từ mẫu, giờ đầu và cuối cảnh, trục thế giới; nhiều lịch, thời gian đặc biệt, du hành ở Nâng cao | Timeline | Wiki (sự kiện lặp từ hồ sơ), Quan hệ (khu vực là nơi chốn) | Tắt theo Timeline |
| **M6** | [Mệnh đề](#mo-dun-menh-de) | Mệnh đề, lượt, đáp án, người tham gia, điểm kết thúc | Thêm mệnh đề, lượt theo cảnh hoặc theo Chương, danh sách, lọc, làm nổi lượt mất cảnh | Wiki | Timeline (lượt theo cảnh) | Tắt theo Wiki. Timeline tắt: lượt hiện theo Chương chứa cảnh |
| **M7** | [Dữ kiện theo mốc](#mo-dun-theo-moc) | Bản ghi trạng thái theo mốc, quan hệ có hiệu lực, người biết, người tin, mốc tiết lộ, mốc đang thử | Hồ sơ tại Chương N, trang Wiki × Timeline, ai biết gì, tiết lộ | Wiki, Timeline | Lịch (mốc thế giới), Quan hệ, Mệnh đề (lớp quan hệ, lớp người biết) | Tắt theo Wiki hoặc Timeline |
| **M8** | [Hành trình viết](#mo-dun-08) | Mục tiêu, kỳ, cột mốc, ghim, ghi chú phiên, việc ghi tay, tùy chọn nhật ký | Xem phiên, ghi chú, cột mốc, mục tiêu, xu hướng, chuỗi ngày | — | Tiến độ và đăng kỳ | — |
| **M9** | [Tiến độ và đăng kỳ](#mo-dun-tien-do) | Lần đăng, đích đăng, kho Chương chờ đăng, lịch đăng | Ghi lần đăng, đích, kho chờ đăng, lịch đăng | — | Hành trình viết | — |
| **M10** | [Đối chiếu bản dịch](#mo-dun-07) | Quan hệ nguồn–dịch, lượt rà, gói ngữ cảnh, thuật ngữ đa ngôn ngữ | Mở hai bản, liên kết bản dịch, rà theo mốc, gói ngữ cảnh | — | Wiki (tên, thuật ngữ), Dữ kiện theo mốc (giới hạn tiết lộ) | — |

```mermaid
flowchart LR
    NEN[Phần nền N1–N6]
    M1[M1 Ý tưởng]
    M2[M2 Wiki]
    M3[M3 Quan hệ và thế giới]
    M4[M4 Timeline]
    M5[M5 Lịch và thời gian]
    M6[M6 Mệnh đề]
    M7[M7 Dữ kiện theo mốc]
    M8[M8 Hành trình viết]
    M9[M9 Tiến độ và đăng kỳ]
    M10[M10 Đối chiếu bản dịch]
    NEN --> M1 & M2 & M4 & M8 & M9 & M10
    M2 --> M3
    M2 --> M6
    M4 --> M5
    M2 --> M7
    M4 --> M7
```

Mũi tên đọc là “cần”. Mọi mô-đun cần phần nền.

Mã **N1–N6** và **M1–M10** (không có số 0 đứng đầu) là mã phần nền và mô-đun từ 02/12. Chúng khác các mã M01–M04 (mâu thuẫn trong biên bản quyết định), M01–M08 (bảng mẫu trên canvas) và cách ghi “M01 §4” ở tài liệu 10, vốn trỏ tới mục của 8 mô-đun cũ.

### Tính năng kết hợp

| Tính năng | Thuộc | Cần | Ghi chú |
|---|---|---|---|
| Đưa ý tưởng vào Wiki (WIKI-05) | Wiki | Ý tưởng, Wiki | Wiki ghi hồ sơ; Ý tưởng hiện kết quả qua hợp đồng đọc |
| Có mặt, được nhắc theo Chương và cảnh (TL-04) | Timeline | Timeline, Wiki | Wiki tắt: cảnh vẫn sắp xếp, liên kết đã ghi giữ |
| Gieo, thu hoạch theo cảnh (IDEA-10) | Ý tưởng | Ý tưởng, Timeline | Timeline tắt: gắn theo Doc, đoạn |
| Lượt mệnh đề theo cảnh | Mệnh đề | Mệnh đề, Timeline | Timeline tắt: lượt theo Chương |
| Sự kiện lặp từ hồ sơ (một phần TL-11) | Lịch và thời gian thế giới | Lịch, Wiki | Sinh nhật, ngày giỗ lấy từ trường của hồ sơ |
| Khoảng hiệu lực quan hệ theo lịch | Quan hệ và thế giới | Quan hệ, Lịch | Lịch tắt: khoảng theo Chương, cảnh |
| Lớp quan hệ, lớp người biết trên trang theo mốc | Dữ kiện theo mốc | M7 cùng M3 hoặc M6 | Mỗi lớp hiện khi mô-đun nguồn bật |
| Dòng theo nhân vật, địa điểm (TL-08) | Dữ kiện theo mốc | Wiki, Timeline | |
| Tìm hồ sơ (TK-02), theo quan hệ (TK-05), cảnh (TK-06), trạng thái (TK-07) | Wiki, Quan hệ, Timeline, Dữ kiện theo mốc | Tìm kiếm cùng mô-đun nguồn | Hiện trong trang Tìm kiếm, nguồn do mô-đun đăng ký |
| Tên và thuật ngữ đa ngôn ngữ (NDO-06) | Đối chiếu bản dịch | Đối chiếu, Wiki | |
| Gói ngữ cảnh giới hạn tiết lộ (NDO-07) | Đối chiếu bản dịch | Đối chiếu, Dữ kiện theo mốc | Không có M7: gói chọn dữ kiện bằng tay |

### Phát triển độc lập

| Phần | Quy tắc |
|---|---|
| **Mã** | Mỗi mô-đun một vùng giao diện và một miền lõi riêng ([15 §2](Lilikan-15-Ke-hoach-phat-trien-theo-mo-dun.md)). Chỉ gọi API công khai của bên khác. Tính năng kết hợp nằm trong mô-đun sở hữu, đăng ký qua điểm lắp của N6 và gọi API đọc của mô-đun kia. |
| **Dữ liệu** | Nhóm bảng và migration riêng theo mô-đun. Khóa ngoại chỉ tới bảng nền. Bộ đọc, ghi gói riêng; nhập gói có dữ liệu của mô-đun chưa bật thì giữ nguyên và hiện khi bật. |
| **Giao diện** | Lối vào, màn hình và trạng thái riêng, dựng bằng bộ UI chung. Khi mô-đun tắt, lối vào ẩn; liên kết tới dữ liệu của nó mở bản đọc. |
| **Thử** | Mỗi mô-đun có ba bộ thử: **chạy một mình** (phần nền và dữ liệu mẫu), **phụ thuộc tắt** (tắt mô-đun ở cột Cần rồi bật lại, dữ liệu giữ đúng), **kết hợp** (chạy khi đủ hai bên). Bộ thử của phần nền không cần mô-đun nào. |
| **Hợp đồng đọc** | Mô-đun có bên phụ thuộc công bố hợp đồng đọc có phiên bản (Wiki: hồ sơ, bí danh; Timeline: cảnh, thứ tự kể; Lịch: mốc thế giới). Bên phụ thuộc có thể phát triển trên bản giả của hợp đồng đó. |

### Ánh xạ từ tám mô-đun cũ

| Mục cũ | Nay ở |
|---|---|
| 01 Thư viện | N2. LIB-09 đọc bộ đếm nền; phần chi tiết ở M8 |
| 02 Soạn thảo | N3. Phiên bản, lịch sử chi tiết ở N4 |
| 03 Ý tưởng | M1 |
| 04 Wiki · WIKI-01–06, 10, 15 | M2 |
| 04 Wiki · WIKI-07, 08 | M7 |
| 04 Wiki · WIKI-09 | M6 (mệnh đề) và M7 (người biết, tiết lộ) |
| 04 Wiki · WIKI-11–14 | M3 |
| 05 Timeline · TL-01–06 | M4 |
| 05 Timeline · TL-07, 09–12 | M5 |
| 05 Timeline · TL-08 | M7 |
| 06 Tìm kiếm | N5; TK-02, 05–07 là kết hợp |
| 07 Ngôn ngữ & đối chiếu · NDO-01 | N3 |
| 07 Ngôn ngữ & đối chiếu · NDO-02 | N4 |
| 07 Ngôn ngữ & đối chiếu · NDO-03–07 | M10 |
| 08 Hành trình viết · HTV-01–07 | M8 |
| 08 Hành trình viết · HTV-08, tiến độ và lần đăng | M9 (sáu nhãn Chương ở N2) |
| Bộ công cụ, cấu hình, ngôn ngữ giao diện | N6 |
| Lưu, sao lưu, kho, nhập xuất | N1 |

---

<a id="hop-dong-chung"></a>

## Hợp đồng dùng chung

| Đơn vị | Quy tắc |
|---|---|
| **Lưu và phục hồi** | SQLite nghiệp vụ giữ revision, quan hệ và cấu hình theo phạm vi. Lõi tạo gói từ mốc đã ghi bền cuối phiên hoặc tạo bù. Gói theo Truyện hoặc mục Thư viện. Gói Toàn Thư viện cùng định dạng, dùng sau khi thử phục hồi nhiều Truyện. Viết tiếp, hiển thị, lịch sử mở và hoạt động cá nhân theo máy. |
| **Chương và Doc** | Doc được tổ chức theo một vị trí chính trong ngữ cảnh. Có thể đặt trực tiếp ở Thư viện, Truyện hoặc Quyển, hoặc là nội dung của Chapter. Tạo Chapter là lệnh riêng. Bản gốc và bản dịch là Doc riêng. Cảnh và Event có ID riêng. |
| **Phiên bản và mốc nội dung** | Phiên bản lớn có tên như v1, v2 hoặc tên tác giả đặt. Mốc cuối phiên cho từng Doc trong phiên bản lớn có thể hiện là v1.1, v1.2. Lần lưu kỹ thuật giữ trạng thái nội dung chính xác. Mốc được rà, dịch, ghim, dùng để tách nhánh, gửi góp ý, xuất hoặc đăng được giữ khi rút gọn lịch sử. |
| **Nhánh và dữ liệu Dùng chung** | Chuyển bản thảo giữ ID. Tham chiếu mục Dùng chung giữ ID đích. Sao chép để chỉnh riêng tạo ID mới và có liên kết nguồn. Nhánh mới có ID riêng và kế thừa trạng thái đã xác nhận ở điểm rẽ. Phiên bản và trạng thái theo nhánh được ghi riêng. Có thể chọn mang dữ liệu chưa dùng sang dưới dạng kế hoạch. |
| **Nơi ghi và nơi đọc** | Wiki giữ dữ kiện và hiệu lực. Timeline giữ diễn biến, cảnh và mốc. Lõi dự án ghi vị trí, lịch sử cấu trúc, tiến độ Chapter/Version và lần đăng. Soạn thảo ghi bản văn. Tìm kiếm đọc kho nghiệp vụ. Hành trình viết giữ dữ liệu theo dõi cá nhân trên máy và đọc tiến độ. |
| **Một quyền sửa** | Một không gian sáng tác có tối đa một khung được sửa, kể cả qua nhiều cửa sổ cùng mở không gian đó. Quyền sửa, vai trò khung và khả năng hiển thị được lưu riêng. |
| **Ẩn và tắt** | Ẩn đổi khả năng hiển thị và tìm thấy. Tắt tính năng dừng hoạt động mới của tính năng. Nội dung, lịch sử, các mốc và liên kết đã tạo được giữ. |

**Công cụ theo phạm vi.** P02/P03 hiện nguồn thiết lập và lý do thiếu khả dụng. Quyển có thể bật công cụ đang Tắt ở cấp Truyện. Liên kết hợp lệ mở được dữ kiện đã lưu theo quyền. Dời Doc dùng thiết lập ở đích và xét lại căn cứ còn hiệu lực. Cách tính, ngoại lệ, điều kiện giữ và đóng gói theo [17 §4.1](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#thiet-lap-theo-pham-vi). Cách chọn và đổi preset theo [18 §3 và §7](Lilikan-Ho-so-sang-tac-va-cau-hinh-chuc-nang-theo-giai-doan.md).

**Rà chọn lọc.** Tác giả có thể xem lý do và mở về đúng căn cứ từ Cần xử lý. Khi bật Nâng cao, cho xem trước và chọn rà dần, rà phạm vi đã chọn hoặc chỉ rà thay đổi mới. Giữ trạng thái thiếu nguồn và chưa rà. Chỉ áp yêu cầu xác nhận khi quy tắc có đủ căn cứ. Quyền, ghi bền, toàn vẹn và việc thực sự sửa bản công bố đi qua bảo vệ bắt buộc của lõi. [17 · Quy tắc và độ phủ](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md#ra-noi-dung-va-do-phu)

---

<a id="nen-kho"></a>

## N1. Kho và dữ liệu

Kho giữ bản làm việc SQLite đi kèm ứng dụng và bộ tệp kho ở chỗ người dùng chọn. Mọi phần khác ghi qua vòng ghi của kho và nhận sự kiện sau khi ghi bền. Chi tiết lưu trữ ở [10](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) và [17 §5, §7](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md).

| Mã | Chức năng | Ghi chú |
|---|---|---|
| KHO-01 | Lưu ngoại tuyến, báo đang lưu, đã lưu, lỗi; phục hồi sau ngắt về mốc đã xác nhận | 10 §1, 17 §5.2 |
| KHO-02 | Sao lưu cuối phiên hoặc tạo bù đầu phiên sau; gói theo Truyện, mục Thư viện, Toàn Thư viện; nhật ký cá nhân là tệp riêng trong bản sao lưu | 10 §1.3, 17 §7, [đặc tả 02/12 §9](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#nhat-ky) |
| KHO-03 | Chuyển kho trong ứng dụng: chép, kiểm theo hash rồi đổi đích | [đặc tả 02/12 §5](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#kho) |
| KHO-04 | Thư mục kho bị dời bên ngoài: chỉ chỗ mới và lập lại chỉ mục, hoặc dựng lại thư mục từ bản làm việc | như trên |
| KHO-05 | Mở kho khác chỉ đọc hoặc thêm thành Thư viện mới; không trộn ID | như trên |
| KHO-06 | Lưu trữ và khôi phục mọi loại mục; xóa vĩnh viễn chỉ từ trang Lưu trữ, kèm danh sách dữ liệu mất. Phát sự kiện để mô-đun tự xử lý dữ liệu của mình | 17 §3, F7, F8 |
| KHO-07 | Nhập .docx, .md, .txt (tách Chương, xem trước, chọn đích); xuất Markdown; định dạng khác theo 17 §7.1 | [đặc tả 02/12 §6](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#ca-du-lieu) |

**Chạy độc lập.** Kho không đọc dữ liệu nghiệp vụ của mô-đun. Gói mang dữ liệu theo bộ ghi gói của từng mô-đun; mô-đun đang tắt vẫn được đóng gói nếu có dữ liệu.

---

<a id="mo-dun-01"></a>

## N2. Thư viện và cấu trúc

Thư viện là nơi mở tác phẩm, tìm lại bản thảo, quản lý nội dung còn ở ngoài truyện và xem quá trình viết của mình. Mức cơ bản tập trung vào câu hỏi “Mình muốn mở gì hoặc viết tiếp ở đâu?”. Mức nâng cao trả lời thêm “Mình đã viết thế nào trong thời gian qua?” và “Văn bản hiện có cấu trúc ra sao?”.

### 1. Phạm vi và vị trí trên giao diện

| Mã | Chức năng | Mức | Vị trí |
|---|---|---|---|
| LIB-01 | Xem và mở truyện, có bìa hoặc bìa mặc định | Cơ bản | Trang Thư viện |
| LIB-02 | Xem Quyển, Bản thảo trong Truyện và Chương ngoài Quyển. Mở công cụ theo Truyện hoặc nhánh | Cơ bản cho tổ chức | Chi tiết Truyện |
| LIB-03 | Xem Bản thảo và Chương của Quyển. Mở Ý tưởng, Wiki, Timeline và Tiến độ theo Quyển khi mô-đun đang bật | Cơ bản cho tổ chức | Chi tiết Quyển |
| LIB-04 | Xem và mở bản thảo độc lập | Cơ bản | Bản thảo độc lập |
| LIB-05 | Mở lại hoặc viết tiếp bản thảo gần đây | Cơ bản | Trang Thư viện, chi tiết truyện |
| LIB-06 | Xem và mở ý tưởng, hồ sơ Wiki, dòng thời gian ngoài truyện | Cơ bản | Thư viện › Độc lập. Wiki có bộ lọc Nguồn: Riêng / Dùng chung |
| LIB-07 | Dời hoặc sao Doc, tham chiếu hoặc trích dẫn theo khả năng, tạo Chapter bằng lệnh riêng | Cơ bản cho dời, sao, tạo chương | Lệnh theo ngữ cảnh |
| LIB-08 | Xem lịch sử mở và lịch sử chỉnh sửa đã lưu | Cơ bản | Danh sách bản thảo xếp **Mở gần nhất** theo lần mở thành công ở khung chính. Lịch sử sửa có thể xem tại chi tiết tài liệu |
| LIB-09 | Xem tổng quan sản lượng, phiên viết, tốc độ và thói quen | Nâng cao | Bảng tổng quan Thư viện và chi tiết truyện |
| LIB-10 | Xem thành phần văn bản và phạm vi đã phân tích | Nâng cao | Chi tiết truyện, quyển hoặc tài liệu |

Trang Thư viện ưu tiên **Viết tiếp**, **Truyện** và **Bản thảo độc lập** ở đầu trang. Thêm Quyển tạo Quyển trống; nếu Truyện đã có Quyển trống thì mở lại Quyển đó, không tạo thêm. Truyện, Bản thảo và Chương theo cùng quy tắc «tạo-hoặc-mở lại», mục trống được giữ khi thoát (xem [17 §6.10](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md)). Gom Chương ngoài Quyển vào Quyển có sẵn hoặc Quyển mới dùng lệnh riêng ở P02 của tài liệu 16. Bố cục Kệ đặt Truyện ở đầu và các lối Bản thảo độc lập, Wiki, Timeline, Ý tưởng, Ảnh (Tư liệu) và Tất cả bên dưới theo mô-đun đang bật. Danh sách có hai phạm vi **Theo truyện / Độc lập** theo loại mục. **Mở gần nhất** chỉ có ở danh sách bản thảo và đọc lần mở thành công ở khung chính. Wiki dùng bộ lọc **Nguồn: Riêng / Dùng chung**. Timeline dùng chung xuất hiện ở **Độc lập**, giữ ID nguồn và quyền của tham chiếu. Quy tắc danh sách, chọn Truyện và quay lại xem tại [16 · Thư viện](Lilikan-16-Ban-do-trang-va-dieu-huong.md#thu-vien). Chi tiết Truyện/Quyển hiển thị Bản thảo, chương ở phạm vi đó và các lối công cụ đã giao. Quyển là đơn vị sáng tác tương đương Truyện về năng lực công cụ và thuộc quản lý của Truyện cha. Quyển có thể là truyện chính, ngoại truyện, truyện ngắn hoặc phần kết một tuyến nhân vật. Tiến độ của Quyển có phạm vi riêng.

### 2. Tổ chức bản thảo và tư liệu

| Đối tượng | Vị trí và tác vụ |
|---|---|
| Bản thảo độc lập | Doc thuộc Thư viện. Có thể viết, mở, dời và sao chép |
| Bản thảo trong Truyện hoặc Quyển | Doc đặt trực tiếp. Sắp xếp tự do, mở cùng ID và có lệnh **Tạo chương từ bản thảo** |
| Chương ngoài Quyển | Chapter có ID, đặt ở Truyện. Mở Doc cấu thành theo vai trò và bản đã chọn |
| Chương trong Quyển | Chapter đặt ở Quyển thuộc Truyện. Đổi thứ tự và Quyển đi qua lệnh cấu trúc |
| Dàn ý, bách khoa, tư liệu nghiên cứu, ghi chú và ảnh | Mở qua Bản thảo/Dàn ý, Tư liệu hoặc Timeline theo loại. Dữ kiện thực thể thuộc Wiki. Danh mục ảnh dùng ID tài nguyên. Doc nhúng ảnh ở vị trí và revision của nó. Ảnh có thư mục riêng **Tài nguyên bản đồ**; gói có sẵn và gói tải không sao lưu; nhập ảnh xóa GPS, EXIF ([đặc tả 02/12 §8](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#anh)) |

Một Doc có một vị trí chính trong mỗi nhánh, và có thể xuất hiện ở nhiều danh sách hay tham chiếu. Truyện xây dựng thế giới có thể bắt đầu bằng Wiki/Timeline khi có 0 Chapter. Nếu nhiều Truyện cần cùng hồ sơ hoặc sự kiện, tham chiếu bản gốc trong Dùng chung theo quyền. Sửa riêng dùng Sao chép khi phù hợp.

| Lệnh | Mặc định và hệ quả |
|---|---|
| **Dời/Cắt** | Tay nắm sắp xếp dùng cho vị trí trong cùng danh sách. Thả sang phạm vi khác mở lựa chọn. Cắt mục tổ chức chỉ thực hiện dời khi dán thành công. Giữ ID, mốc và lịch sử. Kiểm nơi đi, đích và quyền của liên kết |
| **Sao chép** | Chọn revision và đích. Tạo Doc mới với ID và dấu nguồn. Mục Dùng chung dùng lệnh **Chỉnh riêng trong truyện** để tạo bản sao |
| **Liên kết trích dẫn** | Tham chiếu toàn Doc mặc định mở bản chính hiện tại. Tác giả có thể ghim một mốc. Trích nguyên văn ghim revision và vùng. Cảnh mở theo ID, trích nguyên văn từ phần có neo. Kiểm lại mốc và quyền trước khi hiện. Nguồn thiếu hoặc mơ hồ có lối gắn lại |
| **Tạo chương từ bản thảo** | Chọn Truyện hoặc Quyển, tạo Chapter và liên hệ với cùng Doc. Cập nhật vị trí chính, giữ lịch sử và đích Viết tiếp hợp lệ. Thử lại theo mã lệnh dùng kết quả đã ghi |

Nhóm Dời/Cắt, Sao chép và Trích dẫn dùng chung lệnh từ các trang. Hoàn tác dời áp vị trí trước. Hoàn tác sao bỏ hẳn bản mới khi nó còn y như lúc tạo; đã sửa, đổi tên, dời hoặc được tham chiếu thì từ chối kèm lý do, bản mới còn nguyên. Hoàn tác trích dẫn gỡ liên kết và lý do giữ mốc tương ứng. Dời chương trong nền theo từng mục. Dời nhóm liền hoặc rời trong cùng Truyện/nhánh theo §05.3 khi tính năng được giao.

**Xóa, lưu trữ Quyển và đánh số (02/12).** Xóa Quyển chỉ bỏ nhóm: Quyển trống xóa ngay; Quyển có nội dung đưa mọi thứ về cấp Truyện, giữ ID, dữ liệu, liên kết, Chương hiện đúng chỗ cũ thành Chương ngoài Quyển, mốc gọi theo biên Quyển đổi thành biên Chương. Bỏ hẳn một Quyển dùng **Lưu trữ cả Quyển**: rời mạch truyện, giữ khóa thứ tự để khôi phục đúng chỗ, dữ kiện phía sau dựa vào Quyển vào Cần đối chiếu. Số Chương đánh theo cấp Truyện, theo thứ tự kể; mỗi loại Chương (Ngoại truyện, Bách khoa, Ảnh minh họa…) chọn tính hay không tính vào thứ tự kể và số theo dãy chính, dãy riêng hoặc không số. Chương đã đăng giữ số đã đăng. Chi tiết ở [đặc tả 02/12 §3](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quyen-va-danh-so).

### 3. Dữ liệu và trạng thái chia sẻ

| Bên ghi | Dữ liệu hoặc sự kiện | Bên đọc và cách dùng |
|---|---|---|
| Thư viện, qua dịch vụ dự án | Truyện, quyển, vị trí và thứ tự của tài liệu | Soạn thảo hiển thị đường dẫn tới chương. Wiki và Timeline tra vị trí hiện tại của tài liệu đã liên kết |
| Kho tài liệu | Định danh tài liệu, tiêu đề, phiên bản đã lưu | Thư viện hiển thị danh sách và thời điểm sửa thật. Tìm kiếm cập nhật chỉ mục theo phiên bản |
| Vỏ và Soạn thảo | Yêu cầu mở tài liệu, trạng thái tài liệu đã mở thành công, vị trí viết tiếp | Thư viện đọc lần mở thành công ở khung chính cho Mở gần nhất và dùng điểm Viết tiếp riêng |
| Soạn thảo | Nội dung bản thảo và tín hiệu đếm phát sinh khi viết | Kho hoạt động ghi lịch sử. Bộ đếm phiên viết nhận dữ kiện để tổng hợp |
| Wiki, Timeline, Ý tưởng | Định danh, nhãn hiển thị, phạm vi sở hữu và tham chiếu | Thư viện liệt kê mục dùng chung và điều hướng đến màn hình tương ứng |
| Bộ đếm phiên viết | Phiên, quãng viết thực, lượng chữ và sản lượng tổng hợp | Hành trình viết đọc chi tiết. Thư viện nâng cao đọc số tổng hợp |
| Bộ phân tích văn bản | Kết quả phân loại gắn với phiên bản tài liệu và phiên bản bộ phân tích | Thư viện nâng cao hiển thị tỷ lệ và độ phủ. Soạn thảo có thể mở đúng đoạn để xem |

<a id="dich-mo-tai-lieu"></a>

#### Mở tài liệu và Viết tiếp

Trạng thái đang xem giữ truyện, nhánh, Doc và vị trí. Điểm Viết tiếp lưu riêng nhánh, Doc, phiên bản và vị trí viết.

| Lối mở | Đích |
|---|---|
| **Mở thông thường** | Bản chính do tác giả chỉ định. Nếu chưa chỉ định, dùng bản mới nhất trong nhánh. |
| **Viết tiếp trong một Doc** | Dùng điểm Viết tiếp cục bộ còn hợp lệ cho đúng Doc và nhánh. Nếu thiếu điểm hoặc đích nội dung đã mất hiệu lực, dùng đích Mở thông thường của Doc. |
| **Viết tiếp ở cấp không gian** | Dùng đích cục bộ của lần sửa đã ghi bền gần nhất, kể cả ở khung phụ. Khi thiếu đích hợp lệ, ưu tiên Doc ở khung chính và áp quy tắc Viết tiếp trong Doc. Nếu chưa có Doc hợp lệ để chọn, mở Thư viện. |
| **Quay lại trong một khung** | Doc, phiên bản và vị trí đọc trong lịch sử của khung đó. |
| **Bản đã đăng hoặc gói đã xuất** | Đúng mốc nội dung đã ghim. |

Kiểm đích nội dung trước khi phục hồi vị trí. Nếu vị trí cũ hết hiệu lực nhưng đích còn đúng, giữ revision đó, thử neo hợp lệ gần nhất rồi dùng đầu Doc nếu chưa có vị trí phù hợp. Nếu phải dùng đích Mở thông thường, áp vị trí mặc định của đích. Trên máy mới, gói vẫn giữ mốc làm việc và có thể mở từ danh sách phiên bản. Điểm Viết tiếp theo Doc/không gian và tọa độ cục bộ được tạo trên máy đang dùng.

**P-A61 · Chọn đích trước khi dò neo.** Quyết định 06/12 và quy tắc 07/12 luôn mở tip bản chính được thay bởi P-A61. Khi có `workspace_key`, Mở thông thường (`continue_writing = false`) mở tip bản chính. Viết tiếp (`true`, bắt buộc có khóa) dùng tip còn hoạt động của phiên bản tại điểm. Khi không có khóa, lời gọi mặc định vẫn đọc đầu làm việc.

**Điểm hợp lệ (07/12, thay bởi P-A61).** Lấy điểm và mở Viết tiếp cùng ưu tiên điểm không gian nếu khớp cả Doc và nhánh, nếu không dùng điểm Doc. Chỉ kiểm điểm đã chọn. Khởi động từ điểm gửi `true`, mở từ mục lục hoặc tìm kiếm gửi `false`. Doc hay nhánh bị xóa hoặc Lưu trữ thì giữ lý do và thử Doc của khung chính từ `local_panes` theo cùng quy tắc. Thiếu điểm thì mở bản chính ở đầu Doc, không báo lỗi. Khi phiên bản bị Lưu trữ hoặc mất, mở đầu bản chính, báo `main_version` và ID bản cũ, kể cả khi còn đoạn cùng ID. Lấy điểm phân biệt `notfound.archived` và `notfound.object`, ưu tiên lý do mất Doc cũ nếu có.

**Vị trí trên tip.** Cả hai lối mở giữ đoạn cùng ID và kẹp offset theo biên UTF-16 khi dò lại. Nếu mất đoạn, theo thứ tự ở revision cũ, tìm đoạn trước gần nhất còn lại rồi mới tìm phía sau, đặt offset 0 (`nearest_paragraph`). Nếu không còn hàng xóm hoặc không còn revision cũ để dò, về đầu Doc (`document_start`). Dọn lịch sử không làm mất phiên bản hay neo cùng ID. Ví dụ điểm ở v2/r6, tip v2/r8, bản chính chọn tay v1. Dù r6 đã dọn, Viết tiếp mở r8 và giữ đoạn 4 nếu còn. Nếu r6 còn mà đoạn 4 mất thì thử đoạn 3 trước đoạn 5.

**Ghi tiếp.** Nội dung, ID và neo thuộc cùng tip. Mở chỉ ghi lịch sử mở và khung chính, giữ nguyên điểm, bản chính và đầu làm việc. Lưu phải khớp tip còn dùng của đúng Doc và nhánh, nếu đã có lần ghi mới hơn thì trả `conflict.stale`. Chốt phiên không đổi chữ giữ nguyên đầu và bản chính. Ghi chữ mới áp quy tắc bản chính tự động của N4.

Đổi bản chính **không** dời chỗ viết (chủ dự án chốt 31/12 08:03, P-F46): điểm Viết tiếp của Doc và của không gian ở yên bản đang viết. Tác giả dời chỗ viết bằng «Viết bản này». Lần sửa đã lưu tiếp theo có thể cập nhật điểm này.

#### Hợp đồng lịch sử Thư viện ↔ Soạn thảo

1. Thư viện yêu cầu mở tài liệu bằng định danh. Vỏ điều hướng sang Soạn thảo.
2. Soạn thảo báo mở thành công khi tài liệu đã sẵn sàng. Kho hoạt động ghi một lần mở cho yêu cầu đó. Khi chỉ tải trước hoặc mở thất bại, lịch sử mở giữ dữ liệu cũ.
3. Soạn thảo cập nhật điểm viết tiếp theo nhịp phù hợp và khi rời tài liệu. Hai nơi đọc cùng trạng thái phục hồi.
4. Khi nội dung thay đổi và bản ghi mới được lưu thành công, kho hoạt động cập nhật thời điểm sửa nội dung. Tự lưu phiên bản giống hệt, mở bản chỉ đọc hay đổi vị trí chương được xử lý theo nghiệp vụ riêng.
5. Đổi tên hoặc xếp lại tài liệu giữ lịch sử theo định danh. Khi tài liệu hoặc kho cục bộ tạm thời không mở được, Thư viện giữ lịch sử mở và cho thử lại.

Tập sự kiện tối thiểu gồm `document_opened`, `document_content_saved` và `document_location_changed`. Mỗi sự kiện tham chiếu tài liệu, có thời điểm và khóa chống ghi trùng. Sự kiện lưu có thêm nhánh, phiên bản và mốc nội dung. Lịch sử hoạt động của người viết được lưu cục bộ, tách khỏi lịch sử khôi phục phiên bản và nhật ký đo hiệu năng. Dữ liệu truyện và quan hệ đi theo dự án. Chỉ mục và số tổng hợp có thể dựng lại từ các bản ghi gốc tương ứng.

Khi dùng nhiều khung, Soạn thảo nhớ bố cục và các khung phụ đi cùng bản thảo ở khung chính theo Doc và ngữ cảnh trên máy. Mở lại kiểm đích, phiên bản, quyền và khả dụng của từng khung. Giữ quy tắc cấp quyền sửa và các đích **Viết tiếp**, **Mở thông thường**, **Mở mốc đã ghim** ở trên. Việc cung cấp cách xếp **Mở gần nhất** trong danh sách Chương còn cần xác nhận theo [biên bản 19 · quyết định 24/11](Lilikan-Tong-hop-quyet-dinh-da-chot-2026-11-20.md#quyet-dinh-2026-11-24).

### 4. Bộ đếm và bảng chỉ số nâng cao

Bộ đếm thuộc phần nền: Soạn thảo phát tín hiệu, bộ đếm ghi theo [17 §6.6](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md). Bảng chỉ số đọc kết quả đó, nên hiện được cả khi [Hành trình viết](#mo-dun-08) tắt.

Làm trước các chỉ số thu được trực tiếp từ thao tác viết. Phân tích thành phần văn bản là bước riêng vì cần bộ phân loại, xử lý theo ngôn ngữ và kiểm tra chất lượng.

| Chỉ số | Định nghĩa đề xuất | Bên tính |
|---|---|---|
| **Tốc độ gõ trung bình** | Số ký tự người dùng nhập đã được chốt vào văn bản chia cho tổng phút gõ thực. Loại các khoảng nghỉ, đọc, thao tác dán, nhập tệp và nội dung sinh tự động. Tính trên tổng thời lượng gõ của kỳ đo | Bộ đếm thao tác Soạn thảo |
| **Tổng lượng chữ đã viết** | Tổng lượng chữ người dùng nhập trong kỳ, kể cả phần về sau bị xóa. Dừng đếm lặp khi hoàn tác hoặc làm lại. Hiển thị riêng độ dài hiện tại của bản thảo | Bộ đếm Soạn thảo và chỉ mục tài liệu |
| **Số phiên viết** | Đếm một lần mỗi phiên có thao tác viết hợp lệ. Một phiên có thể đi qua nhiều bản thảo hoặc nhánh. Ngày tính theo ngày bắt đầu phiên | Bộ đếm phiên theo [Hành trình viết](#mo-dun-08) |
| **Thời gian trung bình mỗi phiên** | Tổng thời gian viết tích cực chia cho số phiên đã kết thúc. Dùng một quy tắc loại thời gian chờ cho toàn bộ tập số liệu | Bộ đếm phiên |
| **Thói quen viết** | Phân bố theo ngày, khung giờ và thời lượng phiên. Hiển thị theo múi giờ dùng để tổng hợp. Dữ liệu ít thì hiển thị số phiên quan sát được | Hành trình viết |
| **Tỷ lệ hội thoại, suy nghĩ, thông tin, khác** | Phân loại theo đoạn hoặc đoạn con. Tính bằng lượng văn bản theo nhãn trên tổng lượng văn bản đã phân loại, dùng cùng một đơn vị đếm trong kỳ so sánh | Bộ phân tích văn bản |

Quy tắc đo cần nhất quán ngay từ đầu:

- Gõ tiếng Việt và các bộ gõ theo cơ chế tổ hợp chỉ được tính sau khi chữ đã được chốt. Tốc độ nên hiển thị bằng **ký tự/phút**. Với lượng chữ, ghi rõ đơn vị và quy tắc tách từ áp dụng theo ngôn ngữ.
- Chỉ thời gian viết tích cực đóng góp vào thời lượng viết. Xem điều kiện kết thúc phiên và ngưỡng thử nghiệm tại [Hành trình viết](#mo-dun-08).
- Khi bản thảo độc lập được đưa vào truyện, độ dài hiện tại và lịch sử của bản thảo được bàn giao theo cùng định danh. Chi tiết phiên giữ phạm vi tại lúc viết. Tổng Thư viện tính mỗi hoạt động một lần. Độ dài hiện tại của truyện lấy bản chính của từng chương trong đúng nhánh.
- Phân tích thành phần hiển thị **phiên bản đã phân tích** và **độ phủ**. Đoạn còn mơ hồ có thể để ở trạng thái **chưa phân loại**. Nhãn **khác** dành cho đoạn đã xét và thuộc loại khác. Tỷ lệ toàn truyện tính trên tổng lượng văn bản theo nhãn, vì vậy một chương hai trang có trọng số khác một chương hai mươi trang.
- Phân tích chạy nền theo tài liệu được chọn hoặc theo tài liệu vừa thay đổi. Bảng Thư viện mở ngay bằng dữ liệu sẵn có và ghi rõ khi kết quả đang cập nhật. Hiển thị “chưa có dữ liệu” khi chưa đo được, và hiển thị 0 khi phép đo thực sự trả về 0.

### 5. Triển khai và nghiệm thu

| Bước | Việc làm | Điều kiện đạt |
|---|---|---|
| 1 | Định danh và vị trí chính. Dựng các Doc ở Thư viện/Truyện/Quyển, Chương trong và ngoài Quyển | Đúng nơi tổ chức, ID và revision sau lưu và mở lại |
| 2 | Dựng Thư viện, chi tiết truyện, chi tiết quyển và nối Soạn thảo. Đặt điểm ghi mở, lưu và phục hồi | Bản thảo mở được từ hai phía. Mở thất bại hoặc lưu lặp không tạo lịch sử sai. Viết tiếp trở về đúng tài liệu và vị trí hợp lệ |
| 3 | Nối luồng mở và tham chiếu mục dùng chung của Ý tưởng, Wiki và Timeline khi mỗi mô-đun có thao tác tạo bản ghi tối thiểu | Tạo mục ngoài truyện, mở từ Thư viện, tham chiếu cùng một mục từ hai truyện, rồi tạo bản sao riêng cho một truyện. Bản sao có dấu nguồn và lịch sử riêng. Lịch sử và tham chiếu của mục gốc vẫn mở đúng |
| 4 | Gắn bộ đếm vào Soạn thảo và đưa số liệu phiên, chữ, thời lượng lên bảng nâng cao | Tập thử bao gồm gõ tiếng Việt, dán văn bản, hoàn tác, chuyển chương, để máy chờ và chuyển bản thảo vào truyện. Số liệu khớp định nghĩa |
| 5 | Thử tỷ lệ thành phần văn bản với đoạn thuần và đoạn trộn, rồi đưa kết quả vào bảng nâng cao | Bảng thể hiện đúng phạm vi đã phân loại, phiên bản đang đọc và trạng thái cần cập nhật sau lần sửa mới |

Ba việc có thể tiến hành đồng thời sau khi chốt định danh và phạm vi: dựng các màn hình duyệt, nối sự kiện mở/lưu vào Soạn thảo và chuẩn bị dữ liệu kiểm thử. Bảng nâng cao có thể dựng bằng dữ liệu mẫu trong lúc làm bộ đếm.

**Mốc nền.** Tạo bản thảo độc lập, viết, lưu và mở lại từ Viết tiếp. Dời vào Truyện hoặc Quyển dưới dạng Bản thảo trực tiếp. Sau đó dùng **Tạo chương từ bản thảo**. Mở lại cùng Doc, lịch sử và vị trí viết hợp lệ. Khi nền mở rộng, thử cùng lệnh với tư liệu và liên kết tham chiếu.

---

<a id="mo-dun-02"></a>

## N3. Soạn thảo

Soạn thảo mở Doc từ Thư viện, Truyện, Quyển hoặc Chương. Mặc định dùng một khung chính có tab để viết, tự rà và Viết tiếp; khung phụ là tính năng Nâng cao. Studio mở nội dung Wiki và Ý tưởng theo quyền khi các mô-đun đó đang bật, với [Duyệt nhanh theo danh sách nguồn](Lilikan-16-Ban-do-trang-va-dieu-huong.md#duyet-nhanh-trong-soan-thao). Khi bật [Đối chiếu bản dịch](#mo-dun-07), Đối chiếu mở hai khung rồi có thể thêm khung thứ ba. Khi Doc thuộc Chapter, lối **Phiên bản và tiến độ** gọi lệnh nghiệp vụ ở đúng revision đã lưu. Các lệnh cắt/dán trong editor dùng hợp đồng văn bản. Dời một vùng đã neo qua Doc dùng lệnh có xem trước theo Timeline.

### 1. Mức cơ bản

| Mã nguồn | Phạm vi đề xuất |
|---|---|
| ED-01, ED-03 · Nhập và sửa | Gõ, chọn, xóa, cắt, sao chép, dán thuần hoặc giữ định dạng được hỗ trợ, hoàn tác và làm lại. Bàn phím và thanh định dạng tác động đúng vùng chọn. |
| ED-02 · Định dạng | Đậm, nghiêng, gạch chân, gạch ngang, xóa định dạng, tiêu đề, danh sách, trích dẫn, dấu phân cảnh, liên kết. Giữ ranh giới đoạn, xuống dòng chủ ý và cấu trúc lời thoại, thư, thơ khi đổi chiều rộng khung. |
| ED-02 · Bảng và ảnh | Bảng hàng/cột đơn giản với thao tác thêm, xóa hàng hoặc cột. Chèn ảnh từ tệp cục bộ, giữ tài nguyên trong dự án, có mô tả thay thế và kích thước hiển thị. |
| ED-04 · Tìm và thay | Tìm, chuyển giữa kết quả, thay một hoặc tất cả trong Doc đang thao tác. Hiện tên đích và số kết quả, hoàn tác cả lượt. Dùng được khi tắt Tìm kiếm toàn kho. |
| ED-05, ED-08 · Lưu và viết tiếp | Tự lưu ngoại tuyến, báo đang lưu, đã lưu hoặc lỗi. Lưu máy và đồng bộ có trạng thái riêng. Khôi phục bản hoàn chỉnh gần nhất theo hợp đồng lưu, mở lại tại vị trí hợp lệ. |
| ED-06, ED-14 · Không gian viết | Một khung chính, chỉnh cỡ chữ, giãn dòng, chiều rộng, chế độ tập trung và điều hướng theo tiêu đề hoặc cảnh. Chèn ký hiệu Unicode thường dùng. |
| ED-07 · Trao đổi bản thảo | Sao chép toàn chương và xuất Markdown UTF-8. Đặc tả cách xuất bảng, ảnh, liên kết, dấu phân cảnh và định dạng như gạch chân. Nếu công cụ đích cần dạng biểu diễn thay thế, báo trước khi xuất. |
| ED-10, NN-01–06, NN-09 · Đa ngôn ngữ | Tách ngôn ngữ giao diện, tài liệu và thiết lập vùng. Mỗi khung đọc đúng ngôn ngữ của tài liệu đang mở. Ưu tiên luồng Việt–Anh, dùng bộ mẫu 10 ngôn ngữ để kiểm tra toàn vẹn trong phạm vi hỗ trợ. Thử Telex/VNI và IME thật, dấu tổ hợp, emoji ghép, ký tự trộn hướng và đoạn xen ngôn ngữ. |

#### Bảng kiểm tra trong lúc viết

| Nhóm | Mức cơ bản | Mở rộng khi cần |
|---|---|---|
| **Lượng chữ, câu, đoạn** | Đếm tài liệu hiện tại. Ghi rõ đơn vị **tiếng**, **từ** hoặc **ký tự** theo tài liệu. Đoạn theo cấu trúc tác giả tạo. Số câu là ước tính nếu dùng bộ tách tự động. | Xem theo cảnh, vùng chọn hoặc phiên bản. |
| **Độ dài câu và đoạn** | Hiện độ dài, trung bình và các câu/đoạn dài để tác giả bấm xem. Có thể ẩn gợi ý trong lúc viết. | Ngưỡng riêng theo tác phẩm hoặc kiểu đoạn. Kiểm thử chữ viết tắt như **TS.** và **Dr.** trước khi dùng kết quả để cảnh báo. |
| **Từ lặp** | Phát hiện từ hoặc cụm lặp gần nhau trong tài liệu, theo ngôn ngữ hỗ trợ. Cho bỏ qua trường hợp chủ ý hoặc từ riêng của truyện. | Nhận diện biến thể từ và các kiểu lặp phụ thuộc ngôn ngữ. |
| **Từ khóa Wiki** | Hiện ứng viên theo tên và bí danh đã duyệt trong phạm vi truyện, gồm mục dùng chung mà truyện đã tham chiếu. Bấm để xem; tác giả xác nhận trước khi lưu liên kết. Với bản thảo độc lập, tra trong mục dùng chung phù hợp. | Neo theo đoạn, tìm gần đúng, đọc tên theo ngôn ngữ và cảnh báo **Cần gắn lại** khi có nhiều đích hợp lý. |
| **Thành phần văn bản** | Hiện **hội thoại, suy nghĩ, thông tin, khác** và phần **chưa phân loại**. Bản đầu có thể cho tác giả gán nhãn theo đoạn hoặc đoạn con và tính tỷ lệ từ phần đã gán. | Gợi ý tự động theo ngôn ngữ sau khi đo sai số trên chương thật. Tác giả có thể xác nhận hoặc sửa gợi ý. |

Tỷ lệ thành phần văn bản và độ phủ từ nhãn đã gán thuộc Kiểm tra Cơ bản. Gợi ý tự động thuộc Nâng cao, dùng đúng phiên bản tài liệu và có trạng thái đang cập nhật. Phần phân loại có hai mẫu số riêng. **Tỷ lệ từng nhãn** tính trên lượng văn bản đã phân loại. **Độ phủ** tính phần đã phân loại trên văn bản thuộc phạm vi phân tích. Một đoạn có lời thoại xen suy nghĩ có thể tách thành hai vùng. Bản thảo chưa có nhãn hiển thị **Chưa có kết quả**. Soạn thảo đọc chi tiết của tài liệu, Thư viện đọc số tổng hợp trên bản đã lưu từ cùng một bộ phân tích. Chỉ cộng gộp kết quả dùng đơn vị tương thích.

### 2. Khung phụ, bố cục và quyền sửa

**ST-01 · Bố cục.** Lần đầu mở Soạn thảo dùng một khung. Đối chiếu mở hai khung sau khi chọn bản đối chiếu. Khung thứ ba mở theo nhu cầu. Mỗi tab có tối đa một khung chính và hai khung phụ; khung thừa khi đổi bố cục thu vào tab con, không đóng (A1-2 quyết định 28, TL 21/12). Có thể chỉnh tỷ lệ hoặc dùng tab và thu gọn trên màn hình hẹp. Bố cục hai trang giấy nằm trong một khung và giữ nguyên cấu trúc đoạn.

Hai khung phụ có cùng khả năng và giữ lịch sử mở, vị trí đọc cùng lệnh **Quay lại** riêng. Tối đa một khung phụ giữ vai trò linh hoạt để nhận lần mở nhanh tiếp theo. Đổi vai trò giữ nội dung, lịch sử và quyền sửa hiện tại.

| Nội dung khung phụ | Sửa trực tiếp khi mở khóa | Nơi sở hữu và ghi dữ liệu |
|---|---|---|
| **Bản thảo khác**, kể cả bản dịch | Gõ, định dạng, tìm–thay và lưu trong chính bản thảo đó | Kho tài liệu qua Soạn thảo |
| **Wiki** | Sửa hồ sơ hoặc trường được mô-đun Wiki cho phép chỉnh trong khung | Wiki |
| **Timeline** | Sửa sự kiện hoặc trường được Timeline hỗ trợ. Thao tác có nhiều phụ thuộc đi qua bước xem tác động của Timeline | Timeline |
| **Ý tưởng** | Sửa nội dung và trạng thái ý tưởng | Ý tưởng |
| **Ghi chú** | Sửa nội dung. Ghi chú dựa trên Document cho phép dùng luồng lưu chung | Kho tài liệu hoặc mô-đun sở hữu ghi chú |

Khung phụ mở đúng định danh, phạm vi và phiên bản. Trước khi sửa mục dùng chung, hiện phạm vi ghi và các nơi tham chiếu có thể bị ảnh hưởng. Chọn tạo bản sao để chỉnh riêng trong truyện. Mở nhanh tên hoặc bí danh Wiki vào khung có vai trò linh hoạt, cho chọn nếu khớp nhiều hồ sơ. Nếu khung nhận đang sửa, lưu thành công trước khi thay nội dung. Tham chiếu mới mở ở trạng thái khóa.

**ST-02 · Khóa sửa theo khung.** Khung phụ mở ở trạng thái khóa. Có thể dùng nút **Mở khóa để sửa** hoặc phím tắt cấu hình được. Tác giả cũng có thể khóa khung chính khi đọc rà. Khung khóa hỗ trợ đọc, cuộn, chọn để sao chép, tìm và mở liên kết. Các lệnh nhập, dán, xóa, kéo thả ghi dữ liệu và thay thế chỉ hoạt động ở khung được sửa. Khi dùng ô tìm hoặc điều khiển của khung khóa, phím được xử lý tại chỗ hoặc chặn.

Trạng thái khóa được lưu theo khung hoặc bố cục trên máy. Quyền ghi của Doc do nơi sở hữu dữ liệu quyết định. Khung chỉ nhận quyền sửa khi Doc cho ghi.
Khi khóa hoặc đóng khung đang sửa, chốt hoặc hủy rõ phần nhập đang tổ hợp, rồi lưu. Nếu lưu lỗi, giữ khung và phần đang sửa để tác giả thử lại hoặc chọn cách xử lý.
**ST-03 · Quyền sửa và đích thao tác.** Mỗi không gian sáng tác có tối đa một khung được sửa, qua mọi tab, kể cả khi hai cửa sổ mở các phiên bản khác nhau. Quyền sửa áp cho mọi khung, kể cả khung Wiki, Timeline và Ý tưởng: mở khóa khung khác thì khung đang sửa chốt IME, lưu thành công rồi khóa; lưu lỗi thì giữ quyền và báo lỗi (A15 «Một quyền sửa», TL 21/12). Cả ba khung có thể cùng khóa. Lưu, tự lưu, tìm–thay và hoàn tác trỏ đúng nhánh, Doc và phiên bản. Khi chuyển quyền, hoàn tất lượt nhập và lưu thành công trước. Nếu nguồn đổi trong lúc có sửa chưa lưu, giữ phần đang sửa và hiện xung đột để đối chiếu.

**Ẩn, khóa và tắt.** Hiện lại khung khôi phục Doc, phiên bản và vị trí đọc. Khung đã khóa giữ trạng thái khóa. Khi ẩn khung đang sửa, lưu rồi trả quyền cho khung đã sửa ngay trước đó nếu khung này còn hiển thị và Doc cho ghi. Nếu thiếu khung phù hợp, khóa toàn bộ. Tắt tính năng dừng hoạt động mới của tính năng. Nếu việc tắt đóng khung đang sửa, lưu trước theo ST-03. Nội dung, lịch sử và liên kết đã tạo được giữ.

**ST-04 · Đối chiếu bản dịch.** Một bản dịch có định danh, ngôn ngữ, phiên bản và bộ đếm riêng. Mở cạnh bản gốc là khả năng chung của khung phụ. Mô-đun Ngôn ngữ & đối chiếu bổ sung liên kết chương/cảnh, lần rà theo phiên bản nguồn, trạng thái **Cần rà** và gói bối cảnh. Khi nguồn đổi, mở vùng thay đổi để người dùng kiểm tra. Ánh xạ cho phép tách/gộp đoạn giữa hai bản. Phạm vi xuất bối cảnh và tiết lộ do tác giả chọn.

### 3. Dữ liệu, trạng thái và chỉ số dùng chung

| Bên ghi | Dữ liệu hoặc trạng thái | Bên đọc |
|---|---|---|
| Thư viện qua dịch vụ dự án | Phạm vi truyện, vị trí chương và thứ tự | Soạn thảo dựng đường dẫn và lối chuyển chương |
| Vỏ và Soạn thảo | Tài liệu chính, khung đang thao tác, neo viết tiếp, bố cục và khóa | Vỏ điều phối phím và điều hướng. Thư viện dùng quy tắc Viết tiếp của bản thảo hoặc không gian sáng tác |
| Kho hoạt động | `document_opened` sau mở thành công, `document_content_saved` sau lưu nội dung thay đổi | Thư viện đọc sự kiện mở thành công ở khung chính cho Mở gần nhất và sự kiện ghi bền cho lịch sử sửa. Mở ở khung phụ hoặc đọc tham chiếu cập nhật lịch sử đọc |
| Kho tài liệu | ID, nội dung có phiên bản, ngôn ngữ, cấu trúc đoạn và tài nguyên | Soạn thảo, Tìm kiếm, bộ phân tích và các mô-đun cần tra ngữ cảnh |
| Wiki, Timeline, Ý tưởng, Ngôn ngữ & đối chiếu | Bản ghi gốc, trạng thái nghiệp vụ, liên kết và phạm vi truy cập | Soạn thảo đọc và gửi lệnh chỉnh sửa qua mô-đun sở hữu |
| Soạn thảo, bộ đếm và bộ phân tích | Số chữ hiện tại, tín hiệu viết, phiên, nhãn phân tích và độ phủ | Soạn thảo hiện kết quả theo tài liệu. Thư viện và Hành trình viết đọc tổng hợp |

Mở hoặc cuộn khung tham chiếu ghi lịch sử đọc theo vai trò, giữ điểm Viết tiếp và không tạo phiên viết. Hoạt động soạn thảo được ghi ở Doc nhận đầu vào, kể cả khung phụ. Quy tắc đếm thao tác và thời gian nằm ở [Phiên làm việc và cách đo](#phien-lam-viec). Đo riêng tác động của lập chỉ mục, quét Wiki và phân tích nền theo [Bộ đo dùng chung](#bo-do-chung).

**Phiên bản và lịch sử.** Các lần sửa đã lưu trong cùng phiên tạo một mốc cuối phiên cho từng Doc và phiên bản lớn đã đổi, như v1.1. Lịch sử phiên gần đây nhóm các bước sửa nhỏ theo lượt gõ hoặc thao tác có nghĩa. Khi rút gọn lịch sử, giữ mốc đầu–cuối, tóm tắt và mọi mốc được tham chiếu. Chế độ cơ bản hiện phiên bản lớn. Chế độ nâng cao mở mốc theo phiên và các bước còn lưu. Khôi phục sau xem trước được ghi thành thay đổi mới.

**Phiên bản và tiến độ.** Chọn bản/mốc đã lưu để xác nhận tiến độ hoặc ghi lần đăng khi mô-đun Tiến độ và đăng kỳ đang bật. P04 nhận quyền theo Doc, nhánh và Chapter. Sau lệnh, quay lại đúng bản và vị trí viết. Từ cảnh/neo có vấn đề, mở Cần xử lý ở phạm vi chính và quay lại nguồn. Trạng thái Chưa rà hoặc Thiếu nguồn hiển thị theo mốc đã kiểm.

### 4. Phạm vi mở rộng

- **Định dạng và dàn trang** · Bảng gộp ô, dàn trang A4 chính xác, bộ mẫu bố cục phức tạp, font hoặc bảng ký tự tự tạo. DOCX, HTML, EPUB và PDF đi theo nhu cầu trao đổi với đích cụ thể.
- **Biên tập tự động** · Nhận diện thể loại đoạn bằng mô hình phức tạp, sửa văn phong, tìm–thay hàng loạt toàn truyện theo khớp gần đúng, OCR cho PDF và nhập bảng mã cũ.
- **Theo từng ngôn ngữ** · Ruby, viết dọc, tra theo cách đọc, chuyển đổi giản–phồn, gợi ý hình thái, kiểu đánh số bản địa và đọc thành tiếng.
- **Phạm vi sản phẩm khác** · Đồng biên tập thời gian thực, nhiều con trỏ, phân quyền từng đoạn. Phục hồi toàn dự án thuộc luồng kho dữ liệu, còn Soạn thảo chịu nghiệm thu phục hồi nháp.

<a id="tien-ich-ai"></a>

#### Tiện ích AI · mở rộng

- **Chat trong khung phụ.** Tác giả mở AI cạnh bản thảo để trao đổi về đoạn đang viết, hỏi về dữ kiện đã chọn hoặc yêu cầu gợi ý biên tập. Lilikan hiển thị đoạn văn và mục tham chiếu sắp gửi, gồm Wiki hoặc Timeline nếu tác giả chọn. Quyền truy cập theo truyện, nhánh và phạm vi tiết lộ đang dùng.
- **Thao tác qua lệnh của Lilikan.** Giai đoạn đầu hỗ trợ đọc ngữ cảnh được cấp và trả đề xuất. Giai đoạn sau, AI ngoài có thể gọi công cụ được cấp quyền theo từng thao tác, chẳng hạn tìm trong truyện hoặc đề xuất cập nhật hồ sơ. Đề xuất ghi cần cho xem trước phần thay đổi và đúng đích. Chỉ áp dụng khi tác giả xác nhận và tài liệu có quyền ghi. Bản thảo áp dụng qua luồng lưu, lịch sử và hoàn tác hiện có.
- **Mô hình và chi phí.** Có thể dùng Lilikan làm giao diện cho mô hình cục bộ hoặc dịch vụ ngoài do tác giả chọn. Nhà cung cấp, cách kết nối và bên chịu phí được xác định theo từng tích hợp. Khả năng dùng một tài khoản chat miễn phí qua Lilikan là hạng mục khảo sát riêng, phụ thuộc phương thức truy cập mà nhà cung cấp hỗ trợ. Các công cụ viết cục bộ vẫn dùng được khi tắt tiện ích.

### 5. Triển khai và nghiệm thu

| Bước | Làm trước | Điều kiện đạt |
|---|---|---|
| 1 · Luồng viết | Chốt mô hình tài liệu, thao tác bàn phím, định dạng, clipboard, lưu/phục hồi, find–replace và xuất. Dựng giao diện song song với hợp đồng lưu | Chương thật có Telex/VNI, dấu tổ hợp, bảng, ảnh, liên kết, thơ và dấu cảnh đi qua gõ, dán, tìm–thay, hoàn tác, lưu, ngắt lúc ghi và mở bản xuất. Áp dụng KT-ED-01–03, 05 và KT-NN-01, 04, 05. |
| 2 · Kiểm tra cơ bản | Đếm chữ/câu/đoạn, từ lặp, độ dài, từ khóa Wiki và tỷ lệ với nhãn tác giả. Gắn điểm đo từ đầu | Thử tên **Hope** dùng theo hai nghĩa, **Cây Thông Thiên**, chữ viết tắt và đoạn xen ngôn ngữ. Kiểm đếm không đổi khi thu hẹp khung. Tỷ lệ có mẫu số và độ phủ rõ. |
| 3 · Khung phụ | Làm một khung phụ cho bản thảo, khóa/sửa/lưu, sau đó mở rộng tối đa hai khung phụ và gắn Wiki, Timeline, Ý tưởng, Ghi chú | Hai khung phụ gồm một bản thảo và một Wiki dùng chung. Thử phím tắt khi khóa, tìm và cuộn, đổi bố cục, đổi đích hoàn tác, lỗi lưu khi đóng, hai khung cùng tài liệu và sửa từ mô-đun nguồn. Mọi thao tác đến đúng đích. |
| 4 · Đối chiếu chuyên sâu | Nối neo Wiki, đối chiếu bản dịch và phân tích tự động theo nhu cầu | Dời hoặc nhân đôi cảnh giữ đúng neo hoặc yêu cầu gắn lại. Sửa nguồn đưa đúng cảnh dịch vào **Cần rà**. Mở tối đa ba khung trên dữ liệu dài, đo cùng cấu hình một khung. Áp dụng KT-ED-04, 07 và KT-NN-02, 03, 06. |

**Cách dùng cùng hồ sơ trước** · Các mã ED, NN, KT-ED và KT-NN tiếp tục dẫn về hai tài liệu nguồn. ST-01–04 là yêu cầu bổ sung của đặc tả mô-đun. Các điểm làm rõ so với hồ sơ trước gồm bảng và ảnh cơ bản, kiểm tra văn bản trong editor, số khung tối đa và hành vi khóa. Bảng trên là kế hoạch nghiệm thu. Các luồng mới còn cần chạy trên Writing Studio.

### Tham chiếu

- [Lilikan-03-Yeu-cau-soan-thao-va-nghiem-thu.md](https://chatgpt.com/library?file_id=libfile_ce2e40e962748191a5c7e688a27ffe10&account_id=personal)
- [Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md](https://chatgpt.com/library?file_id=libfile_6acae17debb48191bb9f3e7bba4c2c5d&account_id=personal)
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)

---

<a id="nen-phien-ban"></a>

## N4. Phiên bản và nhánh

Phiên bản và nhánh áp cho Doc và, khi mô-đun bật, cho dữ liệu của Wiki, Timeline, Ý tưởng theo nhánh. Giao diện ở cột công cụ Phiên bản và bảng A13.

| Mã | Chức năng | Mức |
|---|---|---|
| PB-01 | Phiên bản lớn có tên (v1, v2 hoặc tên tác giả đặt); mốc cuối phiên hiện như v1.1, v1.2; lần lưu kỹ thuật giữ trạng thái chính xác | Cơ bản |
| PB-02 | Bản chính: tự động là bản có lần ghi nội dung gần nhất trong cùng nhánh, bỏ qua bản trắng mới tạo; tác giả tự đặt thì tắt tự động cho Doc đó ([quyết định 02/12, Q-06](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo)) | Cơ bản |
| PB-03 | So sánh hai bản, xem trước rồi khôi phục, viết bản mới từ một mốc | Cơ bản |
| PB-04 | Nhánh: rẽ từ một mốc, kế thừa trạng thái đã xác nhận, phạm vi chính thống hoặc giả định là thuộc tính diễn giải (Q-03) | Nâng cao |
| PB-05 | Tuyến: đường đọc có nhãn lựa chọn và kết thúc. Gộp tuyến Dạng 2 theo BS-19; nhánh giả định không gộp, đưa kết quả về bằng đặt làm chính hoặc dời, sao chép có xem trước (Q-04) | Nâng cao |

NDO-02 (quản lý v1, v2, v3 và bản chính) thuộc phần này. Bản dịch là Doc riêng có phiên bản riêng; quan hệ nguồn–dịch thuộc [M10](#mo-dun-07).

**Chạy độc lập.** Phiên bản chạy với Doc của phần nền. Mô-đun có dữ liệu theo nhánh tự ghi bản ghi của mình theo ID nhánh do N4 cấp.

---

<a id="mo-dun-06"></a>

## N5. Tìm kiếm

Tìm kiếm giúp tác giả mở lại đúng đoạn đã viết, tra hồ sơ đang cần và tìm các chi tiết đã được ghi nhận trong Wiki hoặc Timeline. Mô-đun dùng chỉ mục cục bộ và mở kết quả ở nơi sở hữu dữ liệu.

**Nguồn theo mô-đun.** Tìm kiếm sở hữu chỉ mục và trang kết quả. TK-01, TK-03, TK-04, TK-08 chạy với phần nền. TK-02 (hồ sơ) do [Wiki](#mo-dun-04) cung cấp nguồn, TK-05 (theo quan hệ) do [Quan hệ và thế giới](#mo-dun-quan-he), TK-06 (cảnh) do [Timeline](#mo-dun-05), TK-07 (trạng thái theo mốc) do [Dữ kiện theo mốc](#mo-dun-theo-moc). Mỗi nguồn tự đăng ký khi mô-đun bật; mô-đun tắt thì bộ lọc tương ứng ẩn, chỉ mục của nó giữ để bật lại không phải dựng từ đầu.

### 1. Mức sử dụng và yêu cầu xuyên suốt

| Mã | Mức | Yêu cầu |
|---|---|---|
| TK-01 | Cơ bản | Tìm tiêu đề và nội dung đã lưu trong phạm vi đang dùng, gồm nháp Thư viện, nháp Truyện/Quyển và Chương |
| TK-02 | Cơ bản khi có Wiki | Tìm hồ sơ theo tên, bí danh và nội dung trong phạm vi truyện, gồm hồ sơ Dùng chung mà truyện đã tham chiếu |
| TK-03 | Cơ bản | Xem đoạn trích, vị trí, loại kết quả và mở đúng bản thảo hoặc hồ sơ |
| TK-04 | Nâng cao | Lọc theo loại dữ liệu, truyện, quyển hoặc tag khi nguồn có tag. Có thể chọn nhiều truyện, mục Dùng chung hoặc bản thảo độc lập |
| TK-05 | Nâng cao | Tìm theo quan hệ đã ghi, chẳng hạn nhân vật được nhắc ở chương nào, vật phẩm thuộc về ai, ý tưởng đã được dùng ở đâu |
| TK-06 | Chuyên sâu | Tìm cảnh theo tiêu đề, tóm tắt, nội dung đã neo, Arc, POV, nhân vật, vật phẩm, địa điểm hoặc sự kiện liên quan |
| TK-07 | Chuyên sâu | Tìm trạng thái Wiki theo thuộc tính, giá trị, mốc hoặc khoảng thời gian, trong dòng thời gian đã chọn |
| TK-08 | Xuyên suốt | Giữ chỉ mục khớp theo phiên bản nguồn, hiển thị phạm vi thật của kết quả và xử lý khi kết quả đã thay đổi |

**Mức cơ bản.** Ô tìm kiếm mặc định ở truyện đang mở. Nhập tên nhân vật, một câu thoại hoặc một cụm từ và nhận nhóm **Bản thảo** và nhóm **Wiki** khi nguồn Wiki khả dụng. Kết quả bản thảo có tiêu đề, đường dẫn quyển/chương và đoạn trích khớp. Kết quả Wiki hiện tên hồ sơ, loại và bí danh nếu khớp qua bí danh. Ưu tiên tên hoặc tiêu đề khớp chính xác. Tìm–thay trong tài liệu đang mở vẫn thuộc Soạn thảo.

Khi mở tìm kiếm từ bản thảo độc lập, dùng phạm vi bản thảo hiện tại và tra Wiki Dùng chung phù hợp khi nguồn khả dụng. Khi chưa mở truyện, cho chọn phạm vi trước khi chạy. Chế độ khớp chọn theo truy vấn ([Thiết kế SQLite §12.3](../phat-trien/Lilikan-Thiet-ke-SQLite-2026-12-02.md)): truy vấn có dấu thì khớp đúng dấu, truy vấn không dấu thì khớp cả hai dạng; người dùng đổi được bằng một thao tác trên màn kết quả. Kết quả tô đúng đoạn nguồn kể cả khi chuỗi dùng để so khớp khác cách mã hóa của văn bản gốc. Để mở đúng đoạn, lưu định danh tài liệu, vị trí hoặc neo và phiên bản tại lúc lập chỉ mục.

**Mức nâng cao.** Hiện bộ lọc trước khi cần một cú pháp truy vấn riêng. Tác giả có thể chọn **Truyện A + Truyện B**, loại **Vật phẩm**, rồi tìm theo quan hệ **Được giữ bởi → Ren**. Hồ sơ dùng chung có thể khớp ở nhiều truyện. Hiện một hồ sơ cùng các phạm vi khớp và các quan hệ tương ứng. Hai hồ sơ khác ID vẫn hiện riêng dù trùng tên.

Quan hệ có hướng và loại rõ ràng, ví dụ **Có mặt** khác **Được nhắc**, **Sở hữu** khác **Giữ hộ**. Ở mức này, tìm kiếm trả về các quan hệ đã ghi trong dữ liệu, kèm nguồn xác nhận. Truy vấn về quan hệ đang có hiệu lực tại một mốc thuộc mức chuyên sâu. Có thể đưa **Ý tưởng**, **Cảnh** hoặc **Sự kiện** vào bộ lọc khi mô-đun tương ứng cung cấp dữ liệu phù hợp. Tìm theo nhiều chặng quan hệ hoặc tự suy diễn quan hệ có thể triển khai sau.

Tắt **Tìm kiếm toàn kho** dừng P08 và công việc FTS ở phạm vi áp dụng. Tìm–thay trong Soạn thảo và tìm/lọc nội bộ trong Ý tưởng, Wiki, Timeline tiếp tục dùng bộ nguồn và quyền của các mô-đun đó.

### 2. Mức chuyên sâu · Tìm cảnh

Một kết quả cảnh mở đúng cảnh và neo theo phiên bản. Tiêu đề hoặc tóm tắt có thể khớp cảnh dự kiến. Tìm theo người và vật đọc quan hệ đã xác nhận ở từng cấp. Liên kết ở sự kiện có nhãn nguồn sự kiện. Điều kiện có mặt ở cảnh dùng quan hệ ở cảnh. Một đoạn thuộc hai cảnh vẫn giữ một kết quả khớp văn bản và hiển thị các cảnh liên quan.

Ví dụ, truy vấn **cảnh Hope có mặt, có POV của Ren, trong Arc Cây Thông Thiên** kết hợp ba điều kiện. Nếu Hope chỉ được gắn vào cả chương, kết quả có thể ghi **Có liên kết ở cấp chương** trong phần cần đối chiếu. Chỉ những cảnh đủ dữ kiện mới xuất hiện trong nhóm khớp. Bộ lọc có thể đổi sang **Được nhắc** nếu tác giả đang tìm đoạn người khác nói về Hope.

Một sự kiện có thể được kể qua nhiều cảnh. Khi tìm cảnh, có thể trả nhiều lần kể, mỗi kết quả mở đúng chương và POV. Khi tìm sự kiện, hiện một sự kiện và danh sách cảnh thuật lại. Cảnh có nhiều mốc hoặc chưa gắn mốc vẫn có thể tìm theo văn bản và các liên kết đã ghi. Tìm theo chương dựa trên thứ tự kể. Tìm theo thời gian thế giới dựa trên mốc Timeline.

**Trạng thái cuối cảnh.** Kết quả mặc định lấy trạng thái Wiki ở cuối cảnh theo nhánh và mốc đã chốt. Cảnh qua nhiều chương dùng cuối phần cuối. Khi thiếu mốc, hiện **Chưa xác định trạng thái cuối cảnh** và vẫn cho mở văn bản khả dụng.

- **Xem cả sự kiện** mở sự kiện và các cảnh liên quan.
- **Xem mạch kể** mở cảnh trước, cảnh khớp và cảnh sau theo thứ tự kể.
- Nếu giới hạn dừng giữa một cảnh, chỉ hiển thị phần văn bản khả dụng trong phạm vi và dùng [trạng thái tiết lộ](#moc-va-tiet-lo) đã có hiệu lực đến mốc đó.

### 3. Mức chuyên sâu · Tìm trạng thái Wiki theo mốc hoặc khoảng

Tác giả chọn **hồ sơ hoặc loại hồ sơ**, **thuộc tính**, **giá trị** và **mốc/khoảng**. Truy vấn dùng dòng thế giới hiện hành, với lựa chọn nhánh, lượt hoặc tầng khi truyện có dữ liệu tương ứng. Ví dụ, tìm **vật phẩm do Ren giữ trong khoảng từ khi mượn kiếm đến khi rời thành**.

| Cách hỏi | Cách khớp |
|---|---|
| **Tại một mốc** | Trạng thái có hiệu lực tại mốc đã chọn. Nếu sự kiện tạo biến chuyển, cho chọn trước hoặc sau sự kiện khi có dữ liệu |
| **Có lúc trong khoảng** | Trạng thái có ít nhất một phần thời gian hiệu lực giao với khoảng tìm |
| **Suốt khoảng** | Giá trị được xác lập xuyên suốt khoảng tìm. Nếu có đoạn thiếu dữ liệu, hiển thị chưa đủ căn cứ |
| **Thay đổi trong khoảng** | Có biến chuyển được ghi nhận trong khoảng, kèm giá trị trước/sau và sự kiện nếu có. Có thể bổ sung sau ba phép tra đầu |

Ví dụ, Ren giữ kiếm từ ngày 12 đến lúc trả vào ngày 15. Truy vấn **Có lúc trong khoảng ngày 10–20** trả về kiếm và khoảng giữ. Truy vấn **Suốt khoảng ngày 10–20** không khớp. Khi tra đúng mốc trả kiếm, kết quả tùy vào phía **trước** hay **sau** mốc. Dùng quy ước chung của Wiki cho đầu và cuối hiệu lực. Bộ chọn khoảng theo ngày hiển thị rõ các ngày được tính.

Khi dữ liệu chỉ ghi **sau trận chiến**, dùng quan hệ tương đối nếu đủ căn cứ. Khi thiếu dữ kiện hoặc xung đột, hiện nhãn riêng và căn cứ nếu có. Khoảng hiệu lực tính đầu và loại cuối. Chọn bằng ngày tính cả ngày cuối đến trước đầu ngày tiếp theo. Truy vấn dùng đúng nhánh và mốc đã chốt. Với giới hạn tiết lộ, áp dụng bộ lọc trước khi tạo nhãn, đoạn trích, bí danh, gợi ý và số kết quả. Hồ sơ Wiki ẩn được lọc ở kết quả thông thường; lịch sử giữ đích và dẫn về hồ sơ nếu truy cập từ mục quản lý phù hợp.

Mỗi kết quả cho biết **hồ sơ**, **thuộc tính và giá trị**, **phần khoảng khớp**, **dòng thời gian** và **căn cứ nếu có**. Từ đây, tác giả có thể mở Wiki tại đúng mốc hoặc mở sự kiện trong Timeline.

### 4. Dữ liệu chia sẻ và cách giữ kết quả đúng

| Nguồn | Dữ liệu Tìm kiếm đọc | Đích mở kết quả |
|---|---|---|
| **Thư viện / lõi dự án** | Phạm vi, quyền tham chiếu, vị trí và thứ tự chương | Truyện, quyển hoặc bản thảo |
| **Soạn thảo / kho tài liệu** | Văn bản đã lưu, ID tài liệu, phiên bản và vị trí đoạn. Bản đang sửa có thể có kết quả riêng được ghi rõ | Đúng đoạn trong tài liệu |
| **Ý tưởng** | Tiêu đề, nội dung, tag, phạm vi và liên kết sử dụng | Ý tưởng hoặc bản thảo sử dụng |
| **Wiki** | Hồ sơ, tên và bí danh, quan hệ, lịch sử trạng thái, căn cứ và giới hạn tiết lộ | Hồ sơ hoặc trạng thái tại mốc |
| **Timeline** | Cảnh, neo văn bản, POV, Arc, sự kiện, thứ tự kể, mốc và dòng thế giới | Cảnh hoặc sự kiện tương ứng |

Chỉ mục là dữ liệu dựng lại từ nguồn. Khi nội dung đổi, lõi commit dấu nguồn và yêu cầu bắt kịp với bản làm việc. Tác vụ cập nhật theo ID, revision và thế hệ trong kho chỉ mục riêng. Khi bản thảo được chuyển truyện hoặc hồ sơ đổi phạm vi, áp dụng phạm vi mới trước khi hiện đoạn trích. Khi chỉ mục đang cập nhật, hiển thị trạng thái kiểm tra. Nếu tài liệu đã đổi khi người dùng mở kết quả, thử đối chiếu lại neo với phiên bản hiện tại và báo khi không xác định được đúng đoạn.

Tìm kiếm cơ bản dùng được với dữ liệu đang có. Tìm cảnh cần cảnh hoặc liên kết đã ghi. Tìm trạng thái theo khoảng cần Wiki theo thời gian và các dữ kiện Timeline đủ để xác định hiệu lực. Khi chưa đủ, giao diện chỉ ra điều kiện thông tin còn thiếu. Chỉ mục và bộ lọc có thể lưu cục bộ. Truy vấn chỉ đọc dữ liệu sáng tác.

### 5. Triển khai và nghiệm thu

| Bước | Việc làm | Ca đạt |
|---|---|---|
| **1 · Từ khóa trong truyện** | Lập chỉ mục văn bản và Wiki, nhóm kết quả, tô đoạn và mở đúng vị trí | Cụm từ có dấu tìm được trong chương ngoài quyển. Bí danh mở đúng hồ sơ. Sau khi sửa đoạn, kết quả mở đúng neo mới hoặc báo cần tìm lại |
| **2 · Nhiều loại và nhiều truyện** | Bộ lọc, quan hệ có kiểu, nhóm hồ sơ dùng chung | Hai hồ sơ trùng tên ở hai truyện hiện riêng. Một hồ sơ chung tham chiếu từ hai truyện chỉ có một bản ghi trong danh sách |
| **3 · Tìm cảnh** | Chỉ mục cảnh, truy vấn nhiều điều kiện, đích mở Soạn thảo | Một trận chiến được kể hai lần cho hai kết quả cảnh và một kết quả sự kiện. Liên kết chỉ có ở cấp chương được ghi đúng mức |
| **4 · Trạng thái theo thời gian** | Tra tại mốc, giao khoảng, suốt khoảng và trạng thái thiếu dữ kiện | Ca mượn kiếm trả đúng phạm vi hiệu lực. Mốc thiếu, nhánh khác và dữ kiện chưa tiết lộ không bị trộn vào kết quả xác nhận |

Đo thời gian đến kết quả đầu tiên, tỷ lệ mở đúng vị trí, thời gian cập nhật sau khi lưu và thời gian trả truy vấn cảnh hoặc trạng thái. Chạy trên truyện ngắn và truyện nhiều chương. Gác tìm theo ngữ nghĩa, hỏi đáp tự do và tự suy luận từ các đoạn chưa có liên kết cho tới khi luồng tra theo dữ liệu đã ghi hoạt động ổn định.

### Tham chiếu

- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](#mo-dun-03)
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](#mo-dun-04)
- [Lilikan-05-Dac-ta-mo-dun-Timeline.md](#mo-dun-05)

---

<a id="nen-khung"></a>

## N6. Khung và cấu hình

| Mã | Chức năng | Ghi chú |
|---|---|---|
| KHUNG-01 | Thanh điều hướng bốn mục (Thư viện, Tìm kiếm, Trở lại vùng viết, Cài đặt), thanh trạng thái, thanh tab | 16 |
| KHUNG-02 | Cài đặt và danh mục thiết lập theo phạm vi (máy, Thư viện, Truyện, Quyển) | 17 §4.1, P10 |
| KHUNG-03 | Bảng lệnh (Ctrl+Shift+P, gồm Công cụ nâng cao), Mở nhanh (Ctrl+P), phím tắt | [quyết định 02/12](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#cau-hoi-mo) |
| KHUNG-04 | Bộ công cụ: chọn cách viết, gói, tính năng và mức kiểm tra theo Truyện, Quyển; bật, tắt mô-đun; hiện cột Cần và các phần tắt theo | Hồ sơ sáng tác §2–3, A10 |
| KHUNG-05 | Điểm lắp mô-đun: mỗi mô-đun đăng ký lối vào, lệnh, ô cột công cụ, nguồn tìm kiếm, bộ đọc, ghi gói | Nguyên tắc 8 ở danh mục |
| KHUNG-06 | Thư viện chức năng; thống kê dùng chức năng trên máy; gửi về trang quản lý chỉ khi người dùng đồng ý | [đặc tả 02/12 §10](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#thong-ke) |
| KHUNG-07 | Ngôn ngữ giao diện Việt–Anh, vùng, múi giờ hiển thị | 03 ED-10, 04 |
| KHUNG-08 | Trạng thái khó: lỗi lưu, chỉ đọc, đầy ổ, mất thư mục kho, xung đột | Trang-thai, 17 §5 |

Bộ đếm phiên và bộ đếm chữ là dịch vụ nền: Soạn thảo phát tín hiệu, N6 ghi nhật ký cá nhân theo [17 §6.6](Lilikan-Thiet-ke-hop-nhat-mo-dun-luu-tru-va-sao-luu.md). Thư viện đọc số tổng hợp; [Hành trình viết](#mo-dun-08) đọc chi tiết.

---

<a id="mo-dun-03"></a>

## M1. Ý tưởng

Ý tưởng cho phép tác giả ghi nhanh một mẩu hội thoại, nhân vật, cảnh hoặc chi tiết thế giới mà chưa cần biết sẽ dùng ở đâu. Về sau, tác giả có thể sao chép ý chung vào truyện để phát triển riêng, gắn ý hoặc bản sao vào nhiều bản thảo và đặt dành cho một cảnh.

### 1. Phạm vi và mức sử dụng

| Mã | Chức năng | Mức đề xuất |
|---|---|---|
| IDEA-01 | Ghi nhanh, mở và sửa ý tưởng. Nội dung có thể là một dòng hoặc nhiều đoạn. Tiêu đề tùy chọn, danh sách có thể dùng dòng đầu để hiển thị | Cơ bản |
| IDEA-02 | Danh sách toàn thư viện, ý tưởng độc lập, ý tưởng thuộc truyện và ý tưởng gắn với bản thảo hiện tại | Cơ bản |
| IDEA-03 | Tìm theo tiêu đề, nội dung hoặc tag. Lọc theo truyện, bản thảo, trạng thái và tag | Cơ bản |
| IDEA-04 | Tạo tag riêng, gắn nhiều tag vào một ý tưởng, đổi tên và gỡ tag | Cơ bản |
| IDEA-05 | Sao chép ý tưởng chung để dùng riêng, tham chiếu và gắn hoặc gỡ ở một hay nhiều bản thảo | Cơ bản |
| IDEA-06 | Đánh dấu vòng đời của ý tưởng và trạng thái sử dụng ở từng đích | Cơ bản |
| IDEA-07 | Dùng lại bản gốc qua liên kết hoặc tạo bản sao độc lập để phát triển biến thể | Cơ bản |
| IDEA-08 | Duyệt nhanh ngay trên danh sách ý (chủ dự án chốt 30/12 17:09, thay màn từng thẻ). Đánh dấu Giữ, Để sau hoặc Lưu trữ bằng G, S, A hay nút, và hoàn tác lượt vừa chấm | Cơ bản, làm sau luồng danh sách |
| IDEA-09 | Chấm mức ưu tiên, lưu bộ lọc hoặc hàng đợi duyệt, xử lý nhiều ý cùng lúc | Nâng cao |
| IDEA-10 | Gắn vào cảnh/đoạn, theo dõi đã gieo và đã thu hoạch trong truyện, xem lịch sử tái sử dụng | Nâng cao theo khả năng của các mô-đun liên quan |

Một ý tưởng mới chỉ cần nội dung. Khi tạo từ Soạn thảo, có thể đề xuất gắn vào bản thảo hiện tại và cho tác giả chọn lưu tự do. Trên desktop, ghi nhanh có thể mở từ thanh lệnh của vỏ. Quy trình tương tự phù hợp cho ứng dụng đồng hành trên điện thoại khi có.

**Chưa cần làm sớm** · Xếp hạng tự động, gom ý gần giống bằng mô hình ngữ nghĩa, sơ đồ phát triển ý phức tạp và đồng biên tập. Có thể kiểm chứng chế độ thẻ bằng các thao tác thủ công trước khi mở rộng.

### 2. Phạm vi sở hữu và các nơi sử dụng

Mỗi ý tưởng có một định danh và một phạm vi sở hữu, là **toàn thư viện** hoặc **một truyện**. Quan hệ với bản thảo được lưu riêng và có thể có nhiều đích. Bản thảo rời vẫn giữ định danh khi được xếp vào truyện hoặc quyển.

| Tình huống | Cách ghi và cách hiện |
|---|---|
| Chợt nghĩ ra một câu thoại | Lưu ở toàn thư viện. Xuất hiện trong **Độc lập** và **Chưa sử dụng** |
| Gắn câu thoại vào hai bản thảo rời để thử | Một ý tưởng, hai liên kết. Xuất hiện trong danh sách của cả hai bản thảo và vẫn thuộc phạm vi toàn thư viện |
| Dùng ý tưởng chung trong một truyện | Mặc định tạo bản sao có nguồn gốc khi cần chỉnh riêng. Liên kết cũ giữ đúng đích |
| Dùng một ý tưởng chung trong hai truyện | Giữ ý tưởng ở toàn thư viện, tạo tham chiếu trong từng truyện. Nhãn **Dùng chung** xuất hiện ở nơi có thể sửa bản gốc |
| Bản thảo rời được chuyển vào truyện | Liên kết theo định danh vẫn trỏ tới cùng bản thảo. Danh sách Ý tưởng của truyện có thể hiện ý gắn qua bản thảo, với nguồn **Dùng chung** nếu phù hợp |
| Bản thảo bị lưu trữ, xóa hoặc khôi phục | Giữ ý tưởng gốc. Liên kết có thể hiện bản thảo đang lưu trữ hoặc không còn khả dụng. Nếu khôi phục đúng định danh, liên kết hoạt động lại |

**Độc lập** là một bộ lọc về nơi ý tưởng thuộc về. **Chưa sử dụng** là bộ lọc về tiến độ. Một ý tưởng thuộc truyện có thể chưa sử dụng. Một ý tưởng độc lập có thể đã dùng trong một bản thảo rời và được để dành cho bản thảo khác. Khi đề xuất gắn mục thuộc truyện A sang truyện B, ưu tiên cho tác giả chọn **Sao chép** hoặc chủ động chuyển mục về **Dùng chung** sau khi xem ảnh hưởng.

Quyển có thể tự tạo hoặc quản lý Ý tưởng trong phạm vi của nó. Lõi dùng Truyện cha làm chủ sở hữu và lưu nơi tổ chức hoặc đích thuộc Quyển. Từ Quyển có thể đọc Ý tưởng Truyện hoặc Dùng chung theo quyền. Đọc một ý qua nhiều liên kết dùng cùng ID. Nhập nội dung mới hoặc sửa riêng dùng thao tác có đích và căn cứ.

### 3. Vòng đời và trạng thái sử dụng

| Loại trạng thái | Giá trị đề xuất | Phạm vi thay đổi |
|---|---|---|
| **Vòng đời ý tưởng** | **Mới** → **Giữ** hoặc **Để sau**. Có thể **Lưu trữ** rồi khôi phục | Toàn ý tưởng |
| **Trạng thái sử dụng** | **Tham khảo** → **Dự định dùng** → **Đã dùng**. Có thể đổi lại khi sửa hoặc cắt cảnh | Từng liên kết với bản thảo, truyện hoặc cảnh |
| **Tình trạng đích** | Có thể mở, đang lưu trữ, thiếu đích hoặc cần gắn lại | Từng liên kết, xác định theo dữ liệu đích |

Gắn ý tưởng mặc định tạo liên kết **Tham khảo**. **Đã dùng** được đánh dấu theo xác nhận của tác giả hoặc qua một thao tác có xác nhận như **Chèn và đánh dấu đã dùng** nếu sau này bổ sung. Nếu một bản thảo đã dùng và bản kia còn dự định, giao diện có thể hiện **Đã dùng ở 1 nơi · Dự định dùng ở 1 nơi**. Chưa thêm trạng thái **Hoàn tất** ở v0 (14/12): bốn trạng thái vòng đời hiện có đủ, chỉ bổ sung nếu thử với tác giả cho thấy cần phân biệt thêm; không hỏi lý do lưu trữ sau mỗi lần chuyển. Trạng thái tổng được tính từ liên kết thay vì ghi thêm một công tắc chung. Nhãn và bộ lọc tổng hợp dùng cả lần dùng trực tiếp và việc Wiki nhận nội dung đã được tham chiếu. Bộ lọc **Chưa gắn** lấy những ý chưa có đích hiện hành.

**Lưu trữ** đưa ý ra khỏi hàng đợi duyệt mặc định. Ý tưởng, liên kết và trạng thái sử dụng vẫn tra được. Nếu đã dùng ở một cảnh rồi cảnh bị cắt, tác giả có thể đổi lượt đó về **Dự định dùng**, gỡ liên kết hoặc giữ lại thông tin sử dụng trong lịch sử. Khi một đích biến mất, giao diện vẫn cho thấy lần sử dụng đã ghi nhận cùng tình trạng của đích. Các lệnh đổi vòng đời, gỡ liên kết và cập nhật sử dụng nên có hoàn tác phù hợp.

#### Trạng thái sử dụng theo nhánh

| Nhãn | Điều kiện |
|---|---|
| **Chưa sử dụng** | Chưa dùng trực tiếp và chưa đưa vào Wiki. |
| **Đã đưa vào Wiki · Chưa sử dụng** | Wiki đã tiếp nhận ý, nhưng hồ sơ đích chưa được sử dụng hoặc tham chiếu. |
| **Đã đưa vào Wiki · Wiki đã được sử dụng/tham chiếu** | Có ít nhất một hồ sơ đích đã được sử dụng hoặc tham chiếu. |
| **Đã sử dụng** | Có nơi dùng trực tiếp đã xác nhận. Chi tiết vẫn giữ các đường dẫn qua Wiki nếu có. |

Nếu chỉ đưa một phần ý vào Wiki, ghi phần đã đưa. Chi tiết phân biệt **Đã từng dùng** và **Đang được tham chiếu**. Ẩn hoặc gỡ liên kết khỏi chế độ xem giữ lần dùng trong lịch sử. Khi rẽ nhánh, kế thừa các lượt dùng đã xác nhận đến điểm rẽ và cho chọn các ý chưa dùng cần mang sang.

### 4. Danh sách, tìm kiếm và duyệt nhanh

**Danh sách.** Các lối vào chính gồm **Tất cả**, **Độc lập**, **Trong truyện** và **Gắn với bản thảo này**. Bổ sung bộ lọc **Chưa gắn**, **Chưa sử dụng**, vòng đời, trạng thái sử dụng và tag. Tìm kiếm chạy trong phạm vi đang chọn. Cùng một ý tưởng xuất hiện một lần trong danh sách kết quả dù khớp qua nhiều liên kết. Hiện số nơi gắn và mở được từng đích.

**Tag tự tạo.** Một ý tưởng có thể mang nhiều tag như **Hội thoại**, **Nhân vật**, **Thế giới**, **Cảnh**. Tác giả tự đặt tên theo cách mình làm việc. Đề xuất dùng chung danh mục tag trong thư viện để lọc xuyên truyện. Đổi tên tag cập nhật theo định danh. Gỡ tag khỏi một ý khác với bỏ tag khỏi danh mục. Đề xuất phát hiện tên trùng khi chỉ khác hoa/thường hoặc có khoảng trắng thừa. Giữ cách viết có dấu do tác giả chọn.

**Duyệt nhanh trên danh sách** (chủ dự án chốt 30/12 17:09: không còn màn từng thẻ). Danh sách ý ở bên trái, trọn ý đang chọn ở trang đọc bên phải, theo A1.2 #121. Nhóm **Mới ghi** đứng đầu và ghi số còn lại. Phím chỉ nhận khi focus ở danh sách, không nhận khi đang gõ chữ. [Duyệt nhanh trong Studio](Lilikan-16-Ban-do-trang-va-dieu-huong.md#duyet-nhanh-trong-soan-thao) dùng để chuyển mục trước/sau và giữ trạng thái đang có. Trang đọc hiện nội dung, tag, phạm vi và các nơi sử dụng. Có thể đọc hết nội dung trước khi chọn. Mỗi phím đều có nút ở trang đọc.

| Hành động | Thay đổi |
|---|---|
| **Giữ** (G) | Đổi vòng đời sang Giữ, chọn ý kế trong nhóm **Mới ghi** |
| **Để sau** (S) | Đổi vòng đời sang Để sau, chọn ý kế trong nhóm **Mới ghi** |
| **Đọc ý khác** (↑ ↓) | Chuyển mục, không đổi trạng thái; thay cho Bỏ qua |
| **Lưu trữ** (A) | Đưa ý ra khỏi danh sách, lấy lại được từ mục Lưu trữ |
| **Hoàn tác** (Ctrl+Z) | Khôi phục trạng thái vừa đổi và chọn lại đúng ý đó |

Chấm xong ý cuối của nhóm **Mới ghi** thì dừng và báo «Đã duyệt hết ý mới», không tự nhảy sang ý đã quyết. Muốn đổi một ý đã quyết thì tự chọn ý đó. Ý kế tính theo thứ tự đang hiện, bỏ qua ý đã mất hoặc đã ra khỏi phạm vi do chỉnh sửa ở nơi khác. Đóng app rồi mở lại thì về đúng ý đang xem. Khi hoàn tác một ý đã được chỉnh ở nơi khác sau lần duyệt, hiện thay đổi để tác giả quyết định trước khi ghi. Duyệt nhanh cập nhật vòng đời, còn lệnh **Đã dùng** nằm ở nơi có đích cụ thể. Chấm điểm hoặc mức ưu tiên là lựa chọn nâng cao nếu người dùng cần phân hạng bên trong nhóm **Giữ**.

### 5. Tái sử dụng và sao chép

| Lệnh | Kết quả |
|---|---|
| **Gắn / Dùng lại** | Tạo liên kết đến bản gốc, giữ một nội dung. Mỗi nơi tự có trạng thái sử dụng. Gắn lại cùng một đích ở cùng vị trí mở liên kết hiện có |
| **Sao chép thành ý tưởng mới** | Tạo ID mới, sao chép nội dung và các tag còn dùng được, lưu dấu nguồn để tra lại. Bản mới có vòng đời **Mới**, các liên kết sử dụng được tạo theo lựa chọn của tác giả |
| **Tạo bản sao cho truyện** | Giữ mục gốc, tạo Doc có ID mới và dấu nguồn. Chọn liên kết cần gắn vào bản sao |
| **Đánh dấu đã dùng** | Xác nhận một lượt sử dụng tại đích cụ thể. Có thể bổ sung đoạn/cảnh làm bằng chứng khi chức năng neo đã có |

Ví dụ, một câu thoại được thử cho hai bản thảo. Ở bản A, tác giả giữ nguyên và đánh dấu đã dùng. Ở bản B, tác giả muốn đổi giọng nhân vật nên sao chép thành biến thể và gắn bản sao vào B. Bản A vẫn trỏ đến ý tưởng gốc và giữ lịch sử sử dụng của nó.

### 6. Dữ liệu và trạng thái chia sẻ giữa các mô-đun

| Bên ghi | Dữ liệu hoặc thao tác | Bên đọc và sử dụng |
|---|---|---|
| Ý tưởng | ID, tiêu đề, nội dung, phạm vi, vòng đời, tag và dấu nguồn khi sao chép | Thư viện hiển thị mục Dùng chung và chi tiết truyện. Soạn thảo đọc bản ghi để mở khung tham chiếu |
| Ý tưởng qua dịch vụ liên kết | Quan hệ ý tưởng ↔ truyện, bản thảo, đoạn hoặc cảnh, cùng trạng thái sử dụng | Soạn thảo hiển thị ý đã gắn. Timeline tra ý dự định, đã gieo hoặc đã thu hoạch khi có dữ liệu tương ứng |
| Thư viện qua dịch vụ dự án | Vị trí hiện tại và tình trạng của truyện, quyển và bản thảo | Ý tưởng dựng đúng danh sách theo phạm vi và đường dẫn đến đích |
| Soạn thảo và vỏ | ID của bản thảo/cảnh đang mở, khung đang thao tác, trạng thái khóa khung | Ý tưởng đề xuất đúng đích khi ghi nhanh. Mở khóa khung rồi sửa sẽ ghi về bản ghi Ý tưởng qua mô-đun sở hữu |
| Wiki và Timeline | Định danh hồ sơ hoặc sự kiện khi liên kết nâng cao | Ý tưởng liên kết đến nhân vật hoặc sự kiện. Tác giả xác nhận riêng nếu muốn đưa ý nháp thành dữ kiện trong Wiki hoặc Timeline |
| Tìm kiếm và chỉ mục | Kết quả tra cứu theo nội dung, tag và phạm vi | Danh sách và khung chọn. Kết quả có thể dựng lại từ kho dữ liệu gốc |

Tập bản ghi tối thiểu gồm **Ý tưởng**, **Tag** và **Liên kết sử dụng**. Liên kết dùng ID đích, có thể thêm neo hoặc ID cảnh, ghi thời điểm và trạng thái sử dụng. Lệnh gắn cần kiểm tra liên kết đã tồn tại để việc bấm lại hoặc thử lưu lại vẫn cho một liên kết. Tiến độ duyệt, bộ lọc và bố cục có thể lưu cục bộ. Nội dung, tag và các quan hệ đã xác nhận đi cùng dữ liệu sáng tác theo hợp đồng lưu chung.

Ở giai đoạn nâng cao, một ý tưởng đã dùng có thể có **cảnh gieo** và **cảnh thu hoạch** riêng. Thứ tự và vị trí cảnh được lấy theo mô-đun sở hữu. Khi cảnh bị dời, thông báo dựa trên các đích liên kết. Khi vị trí mơ hồ, lưu ý tưởng và hiện **Cần gắn lại** để tác giả chọn lại mốc.

### 7. Triển khai và nghiệm thu

| Bước | Công việc | Điều kiện đạt |
|---|---|---|
| 1 · Ghi và tìm lại | Ghi nhanh, lưu cục bộ, danh sách, tag và tìm kiếm | Ghi một ý từ một dòng, mở lại sau khi đóng app, tìm bằng nội dung và tag |
| 2 · Nối dự án và bản thảo | Phạm vi sở hữu, nhiều liên kết, vòng đời, trạng thái sử dụng, sao chép và khung phụ Soạn thảo | Gắn cùng ý vào hai bản thảo rời, đánh dấu đã dùng ở A, để dự định ở B. Bản sao sửa độc lập. Chuyển A vào truyện vẫn giữ ID và lịch sử sử dụng |
| 3 · Duyệt thẻ | Hàng đợi, phím tắt, lưu vị trí và hoàn tác | Duyệt qua Giữ, Để sau, Bỏ qua và Lưu trữ, hoàn tác một lượt rồi đóng và mở lại đúng vị trí. Lịch sử sử dụng vẫn khớp theo từng đích. Kho 5.475 ý tưởng không tag (3 ý mỗi ngày trong 5 năm): mở danh sách, tìm theo chữ, duyệt thẻ Mới vẫn dùng được; đo và ghi số vào Bàn giao, chưa đặt ngưỡng mới (14/12) |
| 4 · Nối theo cảnh | Neo đoạn/cảnh, chứng cứ sử dụng, gieo–thu hoạch, bộ lọc hoặc xử lý hàng loạt | Dời hoặc xóa cảnh trả đúng vị trí mới hoặc trạng thái cần gắn lại. Trang Ý tưởng vẫn mở khi Wiki hoặc Timeline bị ẩn |

**Đo từ bản thử** · Thời gian từ mở lệnh ghi nhanh đến lưu thành công, thời gian tìm đến kết quả đầu tiên và tỷ lệ lượt gắn lưu thành công. Với chế độ thẻ, thử một hàng đợi thực tế rồi quan sát thời gian duyệt, tần suất Bỏ qua và Hoàn tác để chỉnh thao tác. Nhật ký kỹ thuật ghi kết quả và thời lượng, dùng dữ liệu riêng cho nội dung sáng tác.

### Tham chiếu

- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)

---

<a id="mo-dun-04"></a>

## M2. Wiki

Wiki lưu những gì tác giả đã ghi nhận về nhân vật, vật phẩm, thuật ngữ, địa điểm và các quy tắc của thế giới. Mức cơ bản hoạt động ngay cả khi chưa có Timeline hoặc chương nào. Trạng thái theo mốc, mệnh đề và quan hệ giữa hồ sơ thuộc các mô-đun riêng; Wiki cung cấp hồ sơ cho chúng và chạy đủ khi các mô-đun đó tắt.

### 1. Mức cơ bản · Hồ sơ, tra cứu và nguồn

| Mã | Chức năng | Mức |
|---|---|---|
| WIKI-01 | Tạo, sửa, lưu trữ và khôi phục hồ sơ | Cơ bản |
| WIKI-02 | Tìm và lọc theo tên, bí danh, loại hồ sơ, tag và phạm vi | Cơ bản |
| WIKI-03 | Quản lý Wiki thuộc truyện và Wiki dùng chung ngoài truyện | Cơ bản |
| WIKI-04 | Gắn liên kết giữa hồ sơ và đính kèm nguồn từ ý tưởng, chương hoặc đoạn | Cơ bản |
| WIKI-05 | Duyệt toàn bộ hoặc một phần ý tưởng để tạo hồ sơ chính thức hoặc bổ sung hồ sơ đã có | Cơ bản · kết hợp, hiện khi Ý tưởng bật |
| WIKI-06 | Tra hồ sơ và gắn từ khóa Wiki trong Soạn thảo, mở hồ sơ ở khung phụ | Tra và xác nhận liên kết ở mức cơ bản. Mở nhanh theo vai trò linh hoạt của khung phụ |
| WIKI-10 | Tạo hồ sơ thành trang trống trong Soạn thảo, gắn nhãn và chọn mục ở **Mục Wiki**, soạn bằng Bản thảo hoặc Điền trường | Cơ bản |
| WIKI-15 | Gộp hai hồ sơ trùng theo độ khớp: đích giữ ID, hồ sơ bị gộp thành chuyển hướng và bí danh, trường mâu thuẫn để tác giả chọn, liệt kê mọi nơi đang dùng trước khi gộp, Hoàn tác trả lại cả hai ([đặc tả 02/12 §4](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#gop-ho-so)) | Cơ bản |

#### Loại hồ sơ ban đầu

| Loại | Trường gợi ý |
|---|---|
| **Nhân vật / sinh vật** | Danh tính, ngoại hình, xuất thân, năng lực, giới hạn, giọng nói và quan hệ |
| **Vật phẩm** | Hình dạng, công dụng, điều kiện kích hoạt, người tạo, người sở hữu, người giữ và người dùng |
| **Thuật ngữ** | Định nghĩa, cách viết, biến thể, cách đọc, bản dịch đã duyệt và ví dụ |
| **Địa điểm** | Mô tả, vị trí tương đối, nơi chứa hoặc thuộc về, khả năng tiếp cận |
| **Tổ chức / cộng đồng / giống loài** | Mô tả, vai trò, thành viên, phạm vi, đặc điểm hoặc mục đích |
| **Luật / quy tắc / hệ thống** | Điều kiện, phạm vi áp dụng, hệ quả, ngoại lệ và hệ thống liên quan |

**Tạo hồ sơ (cập nhật 30/11).** Không qua biểu mẫu. Tạo là có ngay một trang trống mở trong Soạn thảo ở tab mới mang nhãn Wiki, chỉ có ô tên và nút **Mục Wiki**. Tác giả gắn một hoặc nhiều nhãn (Nhân vật, Sinh vật, Vật phẩm, Địa điểm, Tổ chức, Thuật ngữ, Hệ thống/quy tắc) rồi tích các mục cần dùng. Mục chia ba nhóm: **Dùng chung cho mọi hồ sơ**, **Theo nhãn của hồ sơ**, **Nhãn khác**. Mục chưa tích không hiện; bỏ mục chỉ ẩn khỏi trang, giá trị vẫn giữ. Bảng loại ở trên là bộ trường gợi ý của các mục theo nhãn. Một thanh kiếm có ý thức có thể mang cả nhãn **Vật phẩm** và **Nhân vật** dưới cùng một định danh. Bộ công cụ quyết định mục nào có trong danh sách. Danh mục 18 mục, hai cách soạn, khung phụ và trích dẫn theo [đặc tả 30/11 §1](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a15).

Hồ sơ có thể thuộc một truyện hoặc thuộc nguồn **Dùng chung** trong Thư viện. Một truyện có thể tham chiếu hồ sơ chung. Tên và bí danh là dữ liệu tra cứu, còn liên kết dùng ID ổn định. Đổi tên hồ sơ giữ các liên kết đang có. Tên trùng trả về các ứng viên để tác giả chọn. Khi sửa hồ sơ dùng chung, hiển thị phạm vi và các truyện đang tham chiếu trước những thay đổi có ảnh hưởng. Hồ sơ riêng có thể dùng khi một truyện cần phát triển dị bản riêng.

**Dấu vết sử dụng và khả dụng.** Hồ sơ Wiki ghi **Đã sử dụng** hoặc **Chưa sử dụng** từ các nơi dùng hoặc tham chiếu đã được tác giả xác nhận. Mức nâng cao liệt kê chương, cảnh và đoạn theo nhánh nếu đã gắn. Việc khớp tên hay mở nhanh chỉ giúp tra cứu. Với hồ sơ đã từng dùng, lệnh **Ẩn** thay cho xóa. Hiện nơi đã dùng và ảnh hưởng trước khi ẩn. Hồ sơ ẩn được lọc khỏi quét bản thảo, Timeline và quan hệ Wiki thông thường, đồng thời giữ liên kết và lịch sử để tra trong danh sách mục ẩn. Nếu một hồ sơ chung được dùng để phát triển trạng thái riêng, tạo bản sao cho truyện theo [Thư viện](#mo-dun-01).

### 2. Duyệt ý tưởng thành hồ sơ Wiki chính thức

1. Từ ý tưởng hoặc thẻ duyệt, chọn **Đưa vào Wiki**. Tác giả có thể lấy toàn bộ ý hoặc chỉ phần được chọn.
2. Chọn **Dùng chung**, một Truyện hoặc một Quyển, rồi chọn **Tạo hồ sơ mới** hay **Bổ sung hồ sơ có sẵn**. Bản đầu: Dùng chung hoặc Truyện; đặt vào Quyển bằng «Đổi Quyển…» ở trang hồ sơ (P-F41). Gợi ý hồ sơ trùng tên hoặc bí danh để đối chiếu. Tác giả chọn đích.
3. Xem trước tên, loại hồ sơ và thông tin sẽ bổ sung. Khi trường đã có giá trị khác, hiện cả hai để tác giả chọn giữ, thay hoặc bổ sung tùy loại trường. Nếu còn chi tiết bỏ ngỏ, có thể ghi là **Chưa xác định**.
4. Khi xác nhận và lưu thành công, Wiki lưu dữ kiện đã duyệt và một liên kết về ý tưởng nguồn. Ý tưởng giữ nội dung và vòng đời. Giao diện Ý tưởng hiển thị phần nào đã đưa vào Wiki và mở được hồ sơ đích. Phần đã đưa được ghi bằng một neo (`text_anchors`) trên Doc nội dung của ý, không bằng offset, để đi theo khi ý được sửa; neo trống là toàn bộ ý (cột `source_anchor_id` của `wiki_adoptions`, migration của phiếu duyệt Ý tưởng vào Wiki). Ý tưởng đọc kết quả qua hợp đồng `wiki.v1` (phương thức đọc theo ý tưởng, trả hồ sơ đích và cờ đã dùng, đi theo chuyển hướng gộp; phiếu đó thêm). Wiki tắt thì Ý tưởng hiện «Đã đưa vào Wiki» không kèm tên hồ sơ (TL 21/12).

**Chính thức** nghĩa là tác giả duyệt nội dung vào hồ sơ ở phạm vi đã chọn. Việc đó có thể xác lập thông tin nền từ trước khi viết chương. Ý tưởng đã đưa vào Wiki có thể vẫn **Chưa sử dụng** trong bản thảo. Trạng thái sử dụng theo bản thảo hoặc cảnh chỉ đổi khi có thao tác xác nhận ở đích tương ứng. Dữ kiện đã đưa vào Wiki có thể được biên tập độc lập. Sửa ý tưởng nguồn về sau giữ đường dẫn nguồn và cho tác giả chủ động mở một lượt duyệt mới. Sau khi lưu thành công chỉ có thông báo kết quả và các thao tác phù hợp (mở hồ sơ, tiếp tục duyệt); không hộp thoại bắt buộc chọn Giữ, Để sau hay Lưu trữ (14/12). v0 không hoàn tác việc đưa vào Wiki từ hàng đợi duyệt, vì hoàn tác sẽ buộc Ý tưởng ra lệnh xóa ở Wiki, trái một chủ ghi; muốn gỡ thì xóa hồ sơ hoặc liên kết nguồn qua chính Wiki. Hoàn tác lượt chấm Giữ, Để sau, Lưu trữ (IDEA-08) không đổi.

Ghi hồ sơ và liên kết nguồn thành một thao tác có thể khôi phục. Nếu lưu bị ngắt, khôi phục về trạng thái nhất quán. Thử lại cùng lượt duyệt dùng cùng mã thao tác để tránh nhân đôi hồ sơ hoặc dữ kiện.

Hồ sơ theo Quyển được tổ chức trong Truyện cha. Wiki của Quyển có thể dùng hồ sơ Truyện hoặc Dùng chung qua quan hệ hợp lệ. Khi Wiki ở Quyển tắt, còn đường mở dữ kiện đã lưu qua liên kết theo quyền. Lệnh ghi và tra theo hiệu lực cần mức và nguồn tại ngữ cảnh thực thi. Phép tra tại mốc thế giới cần Timeline khả dụng và mốc đã chốt.

### 3. Dữ liệu và trạng thái dùng chung

| Bên ghi | Dữ liệu hoặc thao tác | Bên đọc và sử dụng |
|---|---|---|
| **Wiki** | Hồ sơ, loại, nhãn và mục, tên/bí danh, thuộc tính nền, liên kết trong bản văn, nguồn và nhật ký gộp. Quan hệ, mệnh đề và bản ghi theo mốc do M3, M6, M7 ghi | Thư viện liệt kê đúng phạm vi. Soạn thảo tra tên, mở hồ sơ và gắn ID. Timeline hiển thị các biến chuyển đã nối |
| **Thư viện / lõi dự án** | Phạm vi truyện, mục dùng chung và quan hệ tham chiếu | Wiki giới hạn danh sách, tìm đúng truyện và cho biết bản ghi đang được dùng ở đâu |
| **Timeline** | Sự kiện, mốc, thứ tự thế giới, dòng thời gian và tình trạng mốc | Wiki tính giá trị tại mốc đang xem. Nếu Timeline bị ẩn, hồ sơ cơ bản vẫn mở và các liên kết đã ghi vẫn còn |
| **Soạn thảo / lõi tài liệu** | ID bản thảo, đoạn/cảnh, phiên bản và ngữ cảnh đang mở | Wiki đối chiếu nguồn và mở đúng đoạn. Soạn thảo gửi yêu cầu sửa hồ sơ qua Wiki và áp dụng khóa của khung |
| **Ý tưởng** | ID và nội dung được tác giả chọn để duyệt | Wiki lưu bản đã duyệt và liên kết nguồn. Ý tưởng hiển thị kết quả duyệt sau khi lưu thành công |
| **Ngôn ngữ & đối chiếu / Tìm kiếm** | Quy tắc tra tên, cấu hình ngôn ngữ và chỉ mục | Wiki giữ tên và thuật ngữ đã duyệt. Tìm kiếm nhận dữ liệu cho chỉ mục theo phạm vi và giới hạn tiết lộ khi có |

**Trạng thái xem** gồm hồ sơ đang mở, mốc đang chọn, góc nhìn và phạm vi hiển thị. Có thể lưu cục bộ. **Trạng thái trong truyện** gồm nội dung hồ sơ, mốc hiệu lực đã ghi, nguồn và liên kết. Dữ liệu này đi cùng dự án. Chỉ mục và kết quả tra theo mốc có thể dựng lại. Khi Wiki mở bên cạnh chương, đổi mốc chỉ thay ngữ cảnh hiển thị. Thay đổi dữ kiện cần một thao tác sửa rõ ràng.

### 4. Triển khai và nghiệm thu

| Bước | Làm gì | Kiểm tra đạt |
|---|---|---|
| **1 · Wiki độc lập** | Kho hồ sơ, danh sách loại, phạm vi, quan hệ cơ bản và tìm kiếm | Tạo hồ sơ ngay khi chưa có chương và Timeline. Mở lại, tìm qua bí danh, đổi tên và kiểm tra liên kết giữ đúng ID |
| **2 · Nối Ý tưởng và Soạn thảo** | Duyệt một phần ý tưởng, bổ sung hồ sơ, tra và xác nhận từ khóa Wiki | Chọn một đoạn của ý tưởng, duyệt vào hồ sơ có sẵn, thử lưu lỗi và thử lại. Kiểm tra ý tưởng gốc còn nguyên, hồ sơ ghi đúng một lượt và trạng thái dùng trong bản thảo giữ theo đích |

A15 (soạn hồ sơ) ghép theo V-25. Quan hệ, mệnh đề và dữ kiện theo mốc nay là mô-đun riêng: [Quan hệ và thế giới](#mo-dun-quan-he), [Mệnh đề](#mo-dun-menh-de), [Dữ kiện theo mốc](#mo-dun-theo-moc).

### Tham chiếu

- [Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal) · trọng tâm các nhóm 2, 5–9, 12 và ba trục của một chi tiết
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](#mo-dun-03)

---

<a id="mo-dun-quan-he"></a>

## M3. Quan hệ và thế giới

Quan hệ giữa các hồ sơ Wiki: gia đình, vai vế, cấp bậc, cây kỹ năng, nơi chốn và đường đi. Cần [Wiki](#mo-dun-04); không cần Timeline. Khoảng hiệu lực theo lịch hiện khi [Lịch và thời gian thế giới](#mo-dun-thoi-gian) bật; lớp quan hệ theo mốc và lớp ai biết thuộc [Dữ kiện theo mốc](#mo-dun-theo-moc). Lối vào: tab Quan hệ trong hồ sơ, ＋ tab › Quan hệ, mục Sơ đồ quan hệ ở trang Wiki.

### 1. Chức năng

| Mã | Chức năng | Mức |
|---|---|---|
| WIKI-11 | Quan hệ trực tiếp giữa hồ sơ, thái độ hai nửa cạnh, cây gia đình và xưng hô tự tính, cây nằm trong của nơi chốn (thang bậc ở WIKI-13, theo công tắc `wiki.stat`) | Cơ bản |
| WIKI-12 | Quan hệ theo góc nhìn và lớp “ai biết”, vòng P2, xem tổng thể, sư môn, quyền hạn và cây chỉ huy suy ra, cam kết, mục tiêu, phần suy ra kèm lý do, gợi ý | Nâng cao |
| WIKI-13 | Nhiều hệ cấp bậc độc lập, bậc con, tên gọi theo bối cảnh, luật nối hai hệ; cây kỹ năng có nhánh và điều kiện học | Cơ bản cho thang bậc lớn, nhiều hệ độc lập, so trong cùng hệ và cây tổng; Nâng cao cho bậc con, tên gọi theo bối cảnh, luật nối hai hệ và xem từng nhánh (sửa 23/12, theo A10) |
| WIKI-14 | Nơi chốn là hồ sơ Wiki: nằm trong, giáp, đặt tại, đang ở; cai quản lan xuống, đường đi và kiểm tra di chuyển giữa các cảnh | Cơ bản cho cây nằm trong, Nâng cao cho cai quản và đường đi. Bản đồ để sau |
| QH-01 | Gỡ một quan hệ: hiện cả hai chiều trước khi gỡ; xóa loại quan hệ chuyển hoặc gỡ các cặp, khôi phục được ([đặc tả 02/12 §6](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#ca-du-lieu)) | Cơ bản |
| QH-02 | Bảng giáp ranh trên hồ sơ nơi chốn (vùng, hướng, ngăn cách, trung tâm) làm dữ liệu cho bản đồ; trình vẽ bản đồ là phần mở rộng | Nâng cao |

<a id="quan-he-wiki"></a>

### 2. Mô hình quan hệ

Quan hệ Wiki × Wiki chia **16 họ** trong ba tầng: **Cấu trúc** (gia đình và tông môn, nguồn gốc, vị trí, điều kiện, cùng một, cấp bậc), **Xã hội** (vai vế, vai trò, quyền hạn, thành viên, sở hữu và năng lực, hợp tác và đối đầu, cam kết) và **Nội tâm** (thái độ, tri thức, mục tiêu). Mỗi họ là nền móng, suy ra hoặc lai. Lilikan lưu quan hệ nền móng và tính phần suy ra (vai vế, cấp trên, kế nhiệm, cai quản lan xuống); kết quả suy ra hiện kèm lý do, sửa ở mắt xích gốc. Với họ lai, khai báo thắng. Tên ngược và tính chất (đối xứng, tối đa, không vòng, bắc cầu, phải cùng sống) thuộc về loại quan hệ; trình kiểm tra chỉ đọc các tính chất đó.

- **Cơ bản** trả lời ai liên quan tới ai, ai là gì của ai, ai đang ở đâu và ở bậc nào: quan hệ trực tiếp với hồ sơ đang chọn, góc nhìn tác giả, thái độ hai nửa cạnh, cây gia đình với xưng hô tự tính, thang bậc lớn, cây kỹ năng tổng, cây nằm trong của nơi chốn. Thêm quan hệ chọn thẳng loại. Kiểm tra chỉ báo lỗi chắc chắn sai.
- **Nâng cao** thêm góc nhìn nhân vật (bí mật chỉ hiện với người biết, niềm tin sai hiện như thật với người tin), vòng P2 và xem tổng thể, sư môn, bậc con và luật nối hệ, cây chỉ huy suy ra, đường đi và cai quản, cam kết, mục tiêu, phần suy ra và gợi ý.
- Thái độ là hai nửa cạnh: A với B và B với A có thể khác nhau. Mỗi thái độ (yêu, thích, kính trọng, hận…) là một loại riêng của họ 7, nên một phía giữ được nhiều thái độ cùng lúc (đặc tả 30/11 §4.1). Tối đa của loại đếm ở một đầu (`max_side`: nguồn hoặc đích) và chỉ tính giữa các quan hệ có khoảng tồn tại chắc chắn chồng nhau; biên cuối theo Chương là hết Chương đó (TL 21/12). Cấp bậc chỉ so trong cùng hệ; hai hệ liên quan nhau qua luật viết ra. Mỗi quan hệ có **khoảng tồn tại** (`rel_spans`: theo Chương, cảnh hoặc thời gian thế giới, chế độ `world`) và có thể là một mệnh đề cho lớp ai biết. Giá trị đổi theo mốc trong khoảng đó (thái độ, cầm giữ) chỉ ghi ở [Dữ kiện theo mốc](#mo-dun-theo-moc) và chỉ đọc trong khoảng tồn tại (chủ dự án chốt 20/12, Kế hoạch đợt 4 Q2). Bậc trong hệ cấp bậc và kỹ năng đã học là chuỗi mốc riêng của M3, không theo câu trên: bậc tại một mốc là lần giữ có mốc bắt đầu muộn nhất không sau mốc đó, trong cùng hệ; lần giữ không có bậc nghĩa là rời hệ (TL 21/12, Kế hoạch đợt 4 8A-4). Mốc «chưa biết từ khi nào» có hiệu lực từ trước đơn vị đầu tiên, nên mốc có vị trí luôn thắng nó; mốc mất vị trí (Chương đã Lưu trữ, cảnh dự kiến) giữ trong lịch sử nhưng không có hiệu lực; cùng vị trí thì cảnh thắng Chương ([P-M54](../phieu/P-M54-thang-cap-bac.md)).

Đổi mức không mất dữ liệu. Danh mục họ, loại mẫu, quy tắc suy ra và kiểm tra theo [đặc tả 30/11 §4](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a18). Danh mục chung ở [02 §9](Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md#9-quan-hệ-và-mức-độ-liên-đới) vẫn là tham khảo cho quan hệ ngoài Wiki × Wiki (tự sự, bằng chứng, ngôn ngữ).

### 3. Chạy độc lập

Dữ liệu quan hệ trỏ tới hồ sơ bằng ID. Wiki tắt thì mô-đun tắt theo, dữ liệu giữ. Lưu trữ hồ sơ: quan hệ của hồ sơ đó ẩn theo và vào Cần đối chiếu nếu có phần suy ra phụ thuộc. Gộp hồ sơ (WIKI-15) gọi lệnh của M3 để chuyển quan hệ. Lưu trữ quan hệ và hệ cấp bậc theo D-20; ca thử WIKI-11–14 theo [đặc tả 30/11 §4](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a18).

---

<a id="mo-dun-05"></a>

## M4. Timeline

Timeline cơ bản cho tác giả xem truyện **theo thứ tự chương và cảnh**. Khi nối Wiki cơ bản, tác giả biết chương nào có nhân vật hoặc vật phẩm nào. Mức nâng cao thêm **các tuyến góc nhìn song song** và cách xem theo đối tượng. Thời gian trong thế giới, lịch và du hành thuộc [Lịch và thời gian thế giới](#mo-dun-thoi-gian); trạng thái Wiki tại mốc thuộc [Dữ kiện theo mốc](#mo-dun-theo-moc).

### 1. Mức cơ bản · Tuyến tính theo chương

| Mã | Yêu cầu | Phạm vi |
|---|---|---|
| TL-01 | Xem Timeline theo Truyện, Quyển, Chương, cảnh và nhóm Chưa phân bổ | Cơ bản |
| TL-02 | Gắn Arc theo phạm vi chương hoặc cảnh, xem và lọc theo Arc | Cơ bản |
| TL-03 | Ghi cảnh dự kiến khi chưa có Doc/Chapter, phân bổ từng phần và mở đúng neo khi có văn bản | Cơ bản cho lập cảnh, phân bổ ở Nâng cao |
| TL-04 | Xem nhân vật, vật phẩm có mặt hoặc được nhắc trong chương/cảnh qua Wiki | Cơ bản khi có Wiki |
| TL-05 | Dời mục còn ít phụ thuộc, xem tác động trước khi dời mục đã có ràng buộc | Cơ bản cho thứ tự kể, mở rộng theo thời gian |
| TL-06 | Xem các tuyến góc nhìn song song, căn theo chương/cảnh hoặc thời gian thế giới | Nâng cao |

#### Cách tổ chức màn hình

| Cấp xem | Nội dung chính |
|---|---|
| **Truyện** | Các quyển và chương theo thứ tự kể, gồm cả chương ngoài quyển. Có thể thu gọn từng quyển |
| **Quyển** | Các chương, cảnh đã gắn, nhóm Chưa phân bổ và các Arc có phần thuộc Quyển |
| **Arc** | Tên chặng, mốc mở/khép nếu có, danh sách chương hoặc cảnh thuộc chặng |
| **Chương** | Thứ tự cảnh, tóm tắt ngắn và các mục Wiki đã gắn |
| **Cảnh** | Tiêu đề/tóm tắt, phạm vi trong bản thảo nếu đã có, lối mở Soạn thảo và mục Wiki liên quan |

Cấu trúc chính là **Truyện → Quyển nếu có → Chương → Cảnh**. Timeline hiển thị **Arc như một lớp phủ** lên cấu trúc này. Tác giả vẫn có thể bấm vào Arc để xem các chương/cảnh của chặng. Một chương có thể đứng ngoài mọi Arc, và một cảnh có thể góp vào hai Arc. Arc được phép trải qua nhiều quyển. Đổi bộ lọc Arc giữ thứ tự kể của các mục còn hiển thị.

Tác giả có thể tạo cảnh dự kiến trong **Chưa phân bổ** khi Truyện/Quyển chưa có Doc hoặc Chapter. Dàn ý ngắn lưu cùng cảnh. Dàn ý dài có thể dùng Doc và chỉ ra phần nguồn. Cảnh có ID riêng và nhiều phần có thứ tự kế hoạch. Mỗi phần có thể chứa neo dàn ý, neo văn bản đã viết hoặc chỉ có mô tả. Chapter nơi phần được kể đọc từ quan hệ hiện hành của Doc. Neo dùng ngữ cảnh, Doc, Version/Revision và ID đoạn với offset Unicode scalar đầu bao gồm, cuối loại trừ. Một đoạn có thể nằm trong hai cảnh. Tham gia Event, Có mặt và Được nhắc có quan hệ riêng.

**Phân bổ và tách chương.** Xem trước đoạn đã chọn, Doc/Chapter đích và dàn ý còn lại. Chỉ phần được chọn đi theo lệnh. Khi điểm tách xuyên một cảnh, mặc định chia phần và giữ Scene ID. Chọn tách thành hai cảnh nếu cần. Lõi kiểm đầu nguồn và ghi nội dung, vị trí, ánh xạ và neo trong cùng giao dịch khi có chuyển văn bản. Giữ mốc lịch sử đã dùng để rà, chia sẻ hoặc công bố.

<a id="neo-canh-can-xu-ly"></a>

#### Sửa văn bản đã gắn cảnh

1. Kiểm bản đồ thay đổi của editor và ID đoạn. Nếu cần, so dấu vùng hoặc câu biên trong đúng Doc và ngữ cảnh.
2. Khi đủ căn cứ, cập nhật neo vào mốc mới. Khi mất đích hoặc có nhiều vị trí hợp lý, giữ mốc cũ và tạo **Cần gắn lại**.
3. Nếu Timeline đang tắt, lõi giữ dấu nguồn để bắt kịp khi bật lại. Tác giả có thể mở mốc đã ghim và xử lý neo ở phần cảnh.

**Hàng đợi Cần xử lý.** Timeline sở hữu hàng đợi neo cảnh. Soạn thảo dẫn tới việc cần gắn lại khi không xác định được neo, giữ bản đang sửa và vị trí quay về. Thư viện có thể dẫn tới hàng đợi theo truyện hoặc bản thảo độc lập. Mỗi việc dùng khóa nhánh, Doc, phiên bản, ID cảnh và phần cảnh để thử lại mà không nhân đôi. Việc trỏ tới vị trí và neo cũ khi còn xem được. Gán lại, chia hoặc gộp thành công đưa việc về lịch sử đã xử lý. Phiên bản lịch sử giữ nguyên dấu vết và đích đã ghim.

#### Wiki cơ bản · Chương nào có ai và có gì

- Tác giả gắn nhân vật hoặc vật phẩm trực tiếp ở cấp chương, hoặc gắn ở một cảnh cụ thể. Chương tổng hợp các mục từ cảnh bên trong cùng những mục đã gắn ở cấp chương.
- Hai nhãn đề xuất là **Có mặt** và **Được nhắc**. Cùng một nhân vật có thể có mặt ở cảnh A và chỉ được nhắc ở cảnh B. Tổng hợp chương hiển thị một hồ sơ kèm các cảnh liên quan. Liên kết cấp chương chỉ xác định thông tin ở cấp chương.
- Soạn thảo có thể gợi ý tên và bí danh khớp từ Wiki. Tác giả xác nhận đúng hồ sơ và loại liên kết. Ví dụ, một tên xuất hiện trong lời kể có thể chỉ là lời nhắc đến. Nếu Wiki đang ẩn, Timeline cơ bản vẫn sắp xếp chương và cảnh.

Phần này chỉ hiển thị **sự xuất hiện hoặc được nhắc**. Khi bật kết hợp nâng cao với Wiki, tác giả có thể tra thêm sức khỏe, kỹ năng, quyền sở hữu hoặc các trạng thái khác tại một mốc xác định.

### 2. Mức nâng cao · Các cách xem song song

| Cách xem | Trục sắp xếp | Điều tác giả có thể làm |
|---|---|---|
| **Theo thứ tự kể** | Quyển, chương và cảnh | Kiểm tra người đọc gặp chi tiết lúc nào, tìm hồi tưởng hoặc lần thuật lại |
| **Các làn góc nhìn (POV)** | Chương/cảnh hoặc cùng một trục thời gian thế giới | Đặt các cảnh của nhiều người kể cạnh nhau, theo dõi đổi góc nhìn và các cảnh đồng thời |
| **Theo thời gian thế giới** · khi bật [Lịch và thời gian thế giới](#mo-dun-thoi-gian) | Mốc, khoảng và thứ tự tương đối | Ghi lịch sử trước truyện, điểm bắt đầu câu chuyện trong thế giới, sự kiện trong truyện và hệ quả về sau |
| **Theo đối tượng hoặc tuyến** | Dùng chung trục đang xem | Lọc theo nhân vật, vật phẩm, địa điểm, Arc hoặc tuyến truyện, ví dụ theo dõi một vật phẩm qua nhiều người giữ |

Các cách xem nghiệp vụ trên chọn trục, góc nhìn hoặc đối tượng. A0 trình bày bằng **Danh sách mục**, **Cây**, **Chữ T**, **Lưới**, **Ngang** và **Làn** theo dữ liệu và khả năng đã giao. Danh sách mục dùng ở Thư viện. Ngang và Làn hiện lý do khi mức Nâng cao chưa khả dụng. [Đặc tả P07](../phat-trien/Lilikan-Dac-ta-man-da-chot-va-ma-tran-muc-lon-2026-11-23.md#33-p07--timeline)

### 3. Chỉnh sửa, phụ thuộc và quyền quyết định

- **Đổi thứ tự kể** dùng lệnh của nơi sở hữu cấu trúc chương hoặc cảnh. **Dời mốc thế giới** dùng lệnh riêng của Timeline. Giao diện ghi rõ trục đang chỉnh. Dời một cảnh hồi tưởng sang chương khác có thể đổi mốc tiết lộ cho độc giả. Mốc của sự kiện mà cảnh thuật lại vẫn theo dữ liệu thế giới đã xác lập.
- Dời mốc sự kiện tạo **Mốc đang thử** và có thể lưu lại để chỉnh tiếp. Tra cứu bình thường đọc **Mốc đã chốt**. **Xem ảnh hưởng** so hai mốc, liệt kê các trạng thái Wiki, cảnh, mốc độc lập và quan hệ thời gian có liên quan. Nếu dữ liệu nguồn thay đổi, cập nhật bản xem trước để tác giả xác nhận phần mới. **Chốt vị trí** áp dụng mốc và các neo đã được xác nhận đi theo trong một lần. Các đoạn văn hoặc mốc độc lập cần xem lại vào danh sách rà. Cho hoàn tác nhóm thay đổi, kiểm tra phần đã sửa sau khi chốt trước khi áp dụng hoàn tác.
- Tác giả có thể ẩn cảnh báo trong lúc viết và mở lại khi rà soát. Khi neo cảnh hoặc sự kiện mất đích, giữ dữ liệu và hiện **Cần gắn lại**. Cảnh báo dựa theo phạm vi thay đổi, có đường mở về mục liên quan.

**Tách nhánh khi dời sự kiện.** Nếu thay đổi tác động tới diễn biến, gợi ý rẽ trước phần đầu tiên cần viết khác. Tác giả chọn và xác nhận. Rẽ cuối Chương 20 khi một cảnh kéo đến Chương 21 thì kế thừa phần đã có, đánh dấu cảnh chưa kết thúc tại điểm rẽ, xem các đích vượt mốc trước khi mang sang dưới dạng kế hoạch. Phần đã tiết lộ lấy theo mốc có căn cứ đến điểm rẽ, kể cả khi cảnh còn tiếp tục ở nhánh gốc.

**Dời nhóm.** Chọn Chương liền nhau hoặc rời rạc, cùng Truyện và nhánh. Đích chọn là một Quyển hoặc vị trí ngoài Quyển. Giữ thứ tự tương đối và xem vùng ảnh hưởng thực của Arc, cảnh và mốc tiết lộ. Cảnh dự kiến dời theo danh sách kế hoạch. Chuyển phần đã neo cùng văn bản dùng lệnh có xem trước. Hồi tưởng, giấc mơ, ngoại truyện và Chương ngoài Timeline dùng những quan hệ thực đã ghi. Đổi thứ tự kể và dời mốc thế giới là các lệnh riêng. Lõi kiểm lại nguồn/đích rồi áp nguyên nhóm trong một giao dịch. Lịch sử giữ mã lệnh, vị trí trước–sau và mốc cần thiết. Hoàn tác/làm lại một lần cho nhóm. Dời Chapter qua Truyện khác đi theo đợt xử lý dự án.

### 4. Hợp đồng giữa các mô-đun

| Bên sở hữu | Dữ liệu chia sẻ | Cách dùng |
|---|---|---|
| **Thư viện / lõi dự án** | Truyện, quyển, tài liệu và thứ tự chương | Timeline dựng trục kể. Lệnh đổi thứ tự đi qua cùng dịch vụ dự án |
| **Soạn thảo / lõi tài liệu** | ID tài liệu, nội dung, phiên bản và vị trí đoạn được neo | Timeline mở cảnh đúng chỗ. Trạng thái khung phụ và khóa sửa do Soạn thảo điều phối |
| **Timeline** | Cảnh đã đăng ký, Arc và quan hệ thành viên, sự kiện, mốc, POV và quan hệ giữa lần kể với sự kiện | Soạn thảo mở cảnh. Wiki dùng mốc để tra hiệu lực. Thư viện có thể mở Timeline trong truyện hoặc phạm vi dùng chung |
| **Wiki** | Hồ sơ, định danh, bí danh, thuộc tính và quan hệ theo mốc | Timeline gắn ID của mục có mặt/được nhắc vào cảnh, chương hoặc sự kiện. Khi tác giả yêu cầu, mở Wiki tại mốc tương ứng |
| **Ý tưởng** | ID ý tưởng và quan hệ sử dụng đã xác nhận | Timeline tham chiếu ý tưởng dự kiến hoặc hiển thị nơi gieo/thu hoạch. Khi phát triển thành cảnh, giữ liên kết về ý tưởng nguồn |

Quan hệ **có mặt/được nhắc** ghi theo đích chương hoặc cảnh và ID hồ sơ. Kết quả tổng hợp có thể dựng lại. Trạng thái hiệu lực thuộc Wiki, còn diễn biến thuộc Timeline. Dữ liệu về điều được tiết lộ theo từng chương có thể liên kết cảnh với dữ kiện Wiki. Trạng thái xem như mốc đang chọn, làn đang mở và bộ lọc có thể lưu ở máy.

**Xác nhận quan hệ.** Soạn thảo gửi thao tác xác nhận tới mô-đun sở hữu. Timeline quản lý tham gia sự kiện, xuất hiện hoặc được nhắc ở cảnh. Wiki quản lý quan hệ hồ sơ và trạng thái. Cùng nhánh, loại quan hệ, nguồn và đích dùng chung một liên kết. Nhiều căn cứ có thể gắn vào cùng liên kết. Khớp từ khóa ở đoạn chồng lấn chỉ tạo kết quả tra cứu, trạng thái sử dụng cần xác nhận riêng.

### 5. Triển khai và nghiệm thu

| Bước | Việc làm | Ca đạt |
|---|---|---|
| **1 · Tuyến kể** | Truyện, quyển, chương ngoài quyển, cảnh dự kiến và Arc | Hai Arc chồng lấn và một chương ngoài quyển đều hiển thị đúng thứ tự. Có thể mở cảnh từ Timeline khi đã gắn bản thảo |
| **2 · Wiki cơ bản** | Gắn và tổng hợp nhân vật/vật phẩm theo chương và cảnh | Một nhân vật có mặt ở một cảnh và được nhắc ở cảnh khác. Chương hiện một hồ sơ, truy được cả hai cảnh. Một vật phẩm chỉ gắn ở cấp chương giữ đúng phạm vi |
| **3 · Làn góc nhìn** | Các làn POV căn theo Chương, cảnh | Hai người kể cùng một chuỗi cảnh hiện cạnh nhau, đổi góc nhìn giữ đúng thứ tự kể |

### Tham chiếu

- [Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md](https://chatgpt.com/library?file_id=libfile_87074ef58844819197ee82fb6cf7a599&account_id=personal) · trọng tâm các nhóm 2–4, 7–9 và ba trục của một chi tiết
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](#mo-dun-04)
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-03-Dac-ta-mo-dun-Y-tuong.md](#mo-dun-03)

---

<a id="mo-dun-thoi-gian"></a>

## M5. Lịch và thời gian thế giới

Thời gian trong thế giới truyện: lịch hư cấu, giờ của cảnh, sự kiện, trục thế giới, thời gian đặc biệt và du hành. Cần [Timeline](#mo-dun-05) vì giờ gắn vào cảnh và trục thế giới là một cách xem của Timeline. Sự kiện lặp từ hồ sơ hiện khi Wiki bật; khu vực dùng lịch là nơi chốn khi [Quan hệ và thế giới](#mo-dun-quan-he) bật, không thì là nhãn khu vực của truyện. Lối vào: Timeline › Lịch, Bộ công cụ, Cài đặt của Truyện.

### 1. Chức năng

| Mã | Yêu cầu | Mức |
|---|---|---|
| TL-07 | Ghi sự kiện, lịch sử trước truyện, mốc bắt đầu và thứ tự/thời lượng trong thế giới | Nâng cao |
| TL-09 | Ghi nhánh, lượt lặp, tầng thực tại và điểm đi/đến khi du hành | Nâng cao |
| TL-10 | Lịch hư cấu: lấy một lịch quen rồi chỉnh con số; gắn đầu, cuối cho cảnh theo lịch; cảnh thiếu thời gian vào Việc cần làm | Cơ bản |
| TL-11 | Nhiều lịch trên cùng trục thời gian thế giới: tự đặt “1”, bậc, tên gọi, bộ đếm, quy đổi và neo, sống theo khu vực; sự kiện lặp lấy từ Wiki | Nâng cao |
| TL-12 | Thời gian đặc biệt: tốc độ theo khu vực, đơn vị đếm khác, trùng sinh (dòng thời gian mới) | Nâng cao |
| TG-01 | Bỏ một lịch đang dùng: kiểm ảnh hưởng, nhắc tách lịch mượn, ẩn liên kết giữ giá trị gốc hoặc quy đổi rồi ẩn; khôi phục được ([đặc tả 02/12 §6](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#ca-du-lieu)) | Cơ bản |

### 2. Sự kiện và mốc thế giới

Một sự kiện có thể được kể qua nhiều cảnh. Ví dụ, một trận chiến xảy ra một lần trong thế giới, hiện qua góc nhìn A ở chương 3 và góc nhìn B ở chương 15. Hai cảnh có hai vị trí kể và cùng tham chiếu một sự kiện. Khi mở trên trục thế giới, hai cảnh có thể căn theo cùng mốc. Nếu chưa có mốc, giữ cảnh trong nhóm **Chưa định thời gian**. Trong một cảnh có nhiều góc nhìn, có thể hiện cảnh ở nhiều làn và truy về cùng định danh cảnh.

**Mốc bắt đầu câu chuyện trong thế giới** do tác giả đặt và có thể dùng làm mốc 0. Chương đầu vẫn có thể kể một biến cố xảy ra trước hoặc sau mốc đó. Lịch sử có thể ghi bằng ngày, khoảng, niên đại hư cấu hoặc quan hệ **trước**, **sau**, **đồng thời**. Tác giả có thể ghi hai sự kiện cùng xảy ra ở hai nơi, sự kiện kéo dài hoặc bước nhảy thời gian. Khi chỉ biết A xảy ra trước B, giao diện giữ thứ tự tương đối và thể hiện phần khoảng cách chưa biết. Mốc dự kiến và mốc đã xác lập được đánh dấu riêng khi cần.

<a id="lich-hu-cau"></a>

### 3. Lịch hư cấu và gắn thời gian vào cảnh

Một truyện có nhiều lịch, mỗi lịch một làn trên cùng trục thời gian thế giới. Lịch dựng từ sáu khối: **“1”** (đơn vị gốc do tác giả định nghĩa, trôi đều hoặc là dấu đếm), **bậc** (gom đều với nhuận tự sinh, chia bảng, theo sự kiện), **tên gọi** (thứ, tên tháng, can chi), **bộ đếm** (có điều kiện theo trạng thái), **quy đổi và neo** (tốc độ theo khúc, neo vào lịch khác) và **sống theo khu vực** (thôi dùng ở nơi này, nơi khác vẫn dùng; mượn lịch rồi sửa vài chỗ). **Cơ bản** lấy một lịch quen rồi chỉnh con số; **Nâng cao** là sáu bước ứng với sáu khối. Hai chế độ sửa cùng một mô hình.

- Mỗi cảnh có **đầu** và **cuối**. Mốc có thể tuyệt đối theo một lịch, tương đối với cảnh khác, ước lượng, khoảng, chỉ biết thứ tự, chữ tự do hoặc **Chưa biết**. Mốc lưu trên thời gian thế giới, nên sửa hay đổi lịch không làm cảnh dời: phút thế giới (`start_world_min`, `end_world_min`) là nguồn của mốc tuyệt đối, còn tọa độ theo lịch (`['at', …]`) chỉ giữ cách tác giả đã nhập để hiện lại; sửa hay đổi lịch không tính lại phút thế giới. Chỉ mốc tương đối và ước lượng được giải lại khi cảnh mà chúng dựa vào đổi giờ. Câu này áp cho mốc của cảnh; sự kiện và mốc gốc ở đợt 4 chỉ giữ phút và hiện lại bằng cách quy đổi, chưa nhớ cách nhập (TL 28/12). Sự kiện lặp «giữ con số» vẫn đọc theo lịch (TL 21/12). Giờ của cảnh ghi được khi bật Thời gian thế giới hoặc Lịch hư cấu: phút thế giới là cách mặc định, dùng được với cả hai; nhập theo lịch cần bật Lịch hư cấu (chủ dự án chốt 28/12).
- Cuối trống thì lấy đầu cảnh tiếp theo theo thứ tự kể, tính lúc đọc (không ghi vào `end_world_min`), nên dời cảnh thì cuối suy ra đổi theo. Nếu cảnh sau chưa gắn hoặc sớm hơn (hồi tưởng), cuối vẫn trống và cảnh vào **Việc cần làm** (hiện ở Truyện › Cần xử lý và cột công cụ). Cách xa hơn quy ước tác giả tự đặt là nhảy thời gian: cuối trống, không thành việc (chốt 31/12, P-G53). Cảnh sau quay về hiện tại sau một đoạn hồi tưởng cũng vậy (P-G39 ca 10c).
- Timeline theo thời gian thế giới dùng số thứ tự kể trên chấm. Một khoảng đã kể được kể lại thì các cảnh đó tạo mạch mới ở làn trên.
- Sự kiện lặp = nhịp + vị trí trong nhịp + lịch. Sinh nhật, ngày giỗ tự có từ Wiki; lễ hội gắn khu vực. Khi nơi gắn đổi lịch, tác giả chọn giữ ngày thật hay giữ con số.
- **Thời gian đặc biệt** dùng cùng mô hình: thời gian chạy khác là tốc độ của khu vực, đơn vị đếm khác là “1” của lịch, trùng sinh là mạch **Dòng thời gian mới** (Wiki tách dòng cũ, nhân vật có tuổi thân xác và tuổi đã trải). Mã `cal_world_lines.line_kind` (TL 18/12): `main` là dòng chính; `auto` là mạch tự tạo khi một khoảng đã kể được kể lại; `new` là dòng tác giả tự mở; `rebirth` là trùng sinh, nhãn «Dòng thời gian mới». Mỗi ngữ cảnh dùng Lịch có đúng một dòng `main` (P-M46 mới tạo cho ngữ cảnh chính của Truyện); `line_id` trống ở M7 và ở giờ của cảnh nghĩa là dòng chính đó (TL 21/12).

Chi tiết và lược đồ theo [đặc tả 30/11 §2–3](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a16).

### 4. Du hành thời gian, nhánh và vòng lặp

| Tình huống | Dữ liệu cần giữ |
|---|---|
| **Nhân vật đi từ năm 220 về năm 160** | Mốc đi, mốc đến và quan hệ du hành. Theo lịch thế giới, năm 160 được xếp trước năm 220. Trong trải nghiệm của nhân vật, mốc đi được theo sau bởi mốc đến |
| **Một ngày lặp lại** | Dòng, lượt lặp, mốc đặt lại và sự kiện thuộc từng lượt. Liên kết các lần lặp tương ứng để so sánh |
| **Một lựa chọn tạo nhánh khác** | Điểm rẽ, nhánh gốc và nhánh mới. Ghi rõ phạm vi chính thống hoặc giả định. Nhánh mới kế thừa dữ liệu đã dùng tại điểm rẽ và có phiên bản Wiki, Timeline, Ý tưởng riêng |
| **Giấc mơ, mô phỏng hoặc thế giới lồng** | Tầng thực tại của sự kiện, quan hệ với cảnh đang kể và các hệ quả đã xác nhận đi qua tầng |

Các khả năng này dùng sau khi dòng thế giới đơn và liên kết cảnh–sự kiện đã ổn. Mô hình giữ chỗ cho định danh dòng, lượt và tầng từ đầu. Tác giả có thể mở từng phần theo nhu cầu của truyện.

### 5. Bước và nghiệm thu

| Bước | Việc làm | Ca đạt |
|---|---|---|
| **1 · Một dòng thế giới** | Lịch sử trước truyện, mốc bắt đầu, sự kiện tương đối, các làn POV và nối Wiki tại mốc | Một trận chiến được kể hai lần, vẫn là một sự kiện. Dời cảnh kể sau sang chương khác giữ đúng mốc thế giới. Dời mốc thế giới hiện cảnh báo cho các dữ kiện neo theo sự kiện |
| **2 · Thời gian phức tạp** | Nhánh, du hành, lượt lặp và tầng thực tại | Lịch thế giới và thứ tự trải nghiệm cho kết quả riêng trong ca 220 → 160. Hai lượt lặp và hai nhánh giữ đúng phạm vi sự kiện và trạng thái |

Lịch hư cấu Cơ bản (TL-10) đi cùng bước 1; nhiều lịch, sự kiện lặp và thời gian đặc biệt (TL-11, TL-12) đi cùng bước 2. Ca thử: đổi lịch của một khu vực giữa truyện, cảnh không dời và lễ hội theo lựa chọn giữ ngày thật hoặc giữ con số; cảnh hồi tưởng để trống cuối thì vào Việc cần làm; bí cảnh ×100 và trùng sinh cho tuổi đúng. Có thể gác lại việc tự dựng Timeline từ toàn bộ bản thảo và suy diễn nghịch lý tự động. Đo từ bản thử thời gian mở truyện nhiều chương, đổi bộ lọc/làn, chọn sự kiện và lập danh sách tác động. Bắt đầu với một truyện mẫu nhỏ có chương ngoài quyển, Arc chồng lấn và một sự kiện được kể hai lần. Sau đó đo thêm trên tập có hàng trăm chương.

### 6. Chạy độc lập

Lịch và mốc thế giới là dữ liệu riêng, trỏ tới cảnh bằng ID. Timeline tắt thì mô-đun tắt theo; mốc giữ trên thời gian thế giới nên bật lại không lệch. Chi tiết và lược đồ theo [đặc tả 30/11 §2–3](../phat-trien/Lilikan-Dac-ta-Wiki-thoi-gian-va-bo-cong-cu-2026-11-30.md#a16) và D-19.

---

<a id="mo-dun-menh-de"></a>

## M6. Mệnh đề

Mệnh đề là câu hỏi người đọc mang theo qua nhiều cảnh, cùng các lượt trả lời và đáp án cuối. Cần [Wiki](#mo-dun-04) vì người tham gia là hồ sơ. Không cần Timeline: Chương chưa chia cảnh thì cả Chương là một lượt; khi [Timeline](#mo-dun-05) bật, mỗi cảnh là một lượt. Một lượt chứa nhiều sự việc theo thứ tự tác giả đặt, ví dụ Lan thấy hung thủ rồi nói dối mẹ ngay trong Chương đó. Lớp ai biết, ai tin sai theo từng mốc và mốc tiết lộ thuộc [Dữ kiện theo mốc](#mo-dun-theo-moc). Lối vào: ＋ tab › Mệnh đề; cảnh báo hiện ở tab Mệnh đề và đưa được vào Cần xử lý; cột Kiểm tra chỉ xem câu chữ và có dòng dẫn sang Cần xử lý (chủ dự án chốt 24/12, A1.2 #115, #118). Cột công cụ giữ ô Wiki, không có ô Mệnh đề (chủ dự án chốt 18/12 theo T4, T15; thay quyết định 26/11). Không cần AI (A8).

### 1. Chức năng

| Mã | Chức năng | Mức |
|---|---|---|
| MD-01 | Thêm mệnh đề: chọn cảnh bắt đầu (cả Chương nếu chưa chia cảnh), câu hỏi, một hoặc nhiều đáp án cuối, người tham gia | Cơ bản |
| MD-02 | Lượt: mỗi cảnh (hoặc Chương) một lượt, trong lượt có nhiều sự việc theo thứ tự (A1.2 #66), đổi được thứ tự; mỗi sự việc giữ được câu đã nói, đúng chữ đã gõ, không ảnh hưởng bảng câu trả lời; có ngụ ý và điểm kết thúc theo luật R01–R25 của A8 | Cơ bản |
| MD-03 | Danh sách mệnh đề đang mở và đã đóng, bộ lọc, mở đúng cảnh của lượt | Cơ bản |
| MD-04 | Cảnh hoặc Chương bị xóa: lượt ở đó được làm nổi ở trang Mệnh đề để ẩn hoặc gắn cảnh khác; hộp xóa có tùy chọn ẩn luôn ([đặc tả 02/12 §6](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#ca-du-lieu)) | Cơ bản |
| WIKI-09 | Quản lý mệnh đề có ID riêng, bản chất, vỏ bọc, điều nhân vật biết/tin và phần độc giả đã được tiết lộ | Cơ bản cho mệnh đề có ID; bản chất, vỏ bọc, biết và tin theo mốc thuộc M7 |

### 2. Dữ liệu

Mô-đun Mệnh đề sở hữu mệnh đề như bản ghi riêng có ID. Một mệnh đề có thể gắn nhiều chủ thể, hồ sơ hoặc căn cứ. Mục **Ai biết gì** trong hồ sơ đọc dữ liệu theo liên kết và góc nhìn. Tác giả có thể ghi mệnh đề, lời nói và nhận thức trước khi lập Timeline, rồi gắn cảnh, sự kiện hoặc mốc khi dữ liệu đó có. [02 §8](Lilikan-02-Thuoc-tinh-va-quan-he-trong-truyen.md) · [A1.2 · 38–39, 49–50](../phat-trien/Lilikan-Dac-ta-thanh-phan-chung-A1-2026-11-23.md#21--đã-làm-sạch-ở-bước-này)

**Độc giả** là người tham gia ngầm của mọi mệnh đề, không lưu ở danh sách người tham gia; Độc giả có thể là người nhận của một lượt và là điều kiện của điểm kết thúc (A8 §3–4, TL 21/12). Đáp án có thể lấy từ hồ sơ Wiki và giữ liên kết tới hồ sơ đó.

Lượt và đáp án theo D-03; mẫu lượt và nhóm tin theo D-15; ghép vào A0 theo V-13.

### 3. Chạy độc lập

Mệnh đề trỏ tới hồ sơ và cảnh bằng ID. Wiki tắt thì mô-đun tắt theo. Timeline tắt thì lượt hiện theo Chương chứa cảnh; bật lại thì về đúng cảnh. Gộp hồ sơ gọi lệnh của M6 để gộp người tham gia.

---

<a id="mo-dun-theo-moc"></a>

## M7. Dữ kiện theo mốc

Trạng thái, quan hệ và nhận thức có hiệu lực tại một mốc của truyện, cùng mốc tiết lộ cho người đọc. Cần [Wiki](#mo-dun-04) và [Timeline](#mo-dun-05). Mốc thế giới dùng [Lịch và thời gian thế giới](#mo-dun-thoi-gian) khi bật; không có thì mốc là vị trí kể (Chương, cảnh, đoạn). Lớp quan hệ hiện khi [M3](#mo-dun-quan-he) bật, lớp người biết dùng mệnh đề khi [M6](#mo-dun-menh-de) bật. Lối vào: ＋ tab › Wiki × Timeline, Tại mốc… trong hồ sơ, hồ sơ tại Chương N.

### 1. Chức năng

| Mã | Chức năng | Mức |
|---|---|---|
| WIKI-07 | Ghi và tra trạng thái, thuộc tính hoặc quan hệ tại mốc/khoảng thời gian | Cơ bản |
| WIKI-08 | Xem lịch sử thay đổi, căn cứ và cảnh báo tác động khi dời mốc | Cơ bản |
| TL-08 | Tạo dòng theo nhân vật, địa điểm hoặc tuyến, kết hợp Wiki để tra trạng thái ở mốc đã chọn | Nâng cao |
| TM-01 | Bản chất, vỏ bọc, ai biết, ai tin sai theo mốc; mức tiết lộ Chưa, Một phần, Đã tiết lộ | Nâng cao |
| TM-02 | Mốc đang thử và mốc đã chốt khi dời sự kiện; xem ảnh hưởng trước khi chốt | Nâng cao |

### 2. Bản ghi theo mốc

**Timeline ghi quá trình. Dữ kiện theo mốc ghi trạng thái và quan hệ của hồ sơ Wiki có hiệu lực tại mốc đang xét.** Ví dụ, Timeline ghi sự kiện chuyển giao một thanh kiếm. Wiki ghi ai sở hữu, ai giữ và tình trạng của kiếm trước và sau sự kiện. Nếu nhân vật cho mượn, quan hệ cầm giữ có thể đổi trong khi chủ sở hữu vẫn giữ nguyên.

| Thành phần | Cách ghi đề xuất |
|---|---|
| **Hồ sơ nền** | ID, tên, loại, mô tả và những thông tin nền do tác giả ghi. Có thể đánh dấu giá trị nền áp dụng từ mốc nào nếu đã biết |
| **Bản ghi trạng thái** | Hồ sơ, thuộc tính, giá trị, mốc bắt đầu, mốc kết thúc nếu có, phạm vi dòng thời gian và nguồn hoặc căn cứ nếu có |
| **Biến chuyển** | Liên kết từ trạng thái đến sự kiện có liên quan. Chọn rõ hiệu lực **trước**, **sau** hoặc **trong khoảng** nếu cùng một sự kiện cần xem nhiều giá trị |
| **Quan hệ có hiệu lực** | Hai đầu mối, loại quan hệ, chiều, khoảng hiệu lực, điều kiện và căn cứ nếu có |
| **Mốc chưa rõ** | Cho ghi quan hệ như **sau trận chiến** hoặc **trước khi nhân vật rời thành**. Hiện **Chưa xác định** khi dữ liệu chưa đủ để biết giá trị tại mốc đang xem |

Từ Wiki chọn **Tại mốc…** hoặc mở đúng ngữ cảnh từ Timeline. Bản cơ bản hiển thị hồ sơ tổng quan. Nếu tác giả đã ghi trạng thái theo thời gian, Wiki ghi rõ mốc và dòng đang xem. Chọn mốc trong Soạn thảo có thể lấy từ cảnh đang mở khi cảnh đã gắn sự kiện. Nếu cảnh có nhiều mốc hoặc chưa có mốc, cho tác giả chọn hoặc mở tổng quan.

- **Hiệu lực.** Khoảng có đủ mốc tính đầu và loại cuối. Tại mốc chuyển giao đã xác nhận, trạng thái mới bắt đầu. Có thể tra trước hoặc sau sự kiện. Phân biệt trạng thái tiếp diễn do tác giả xác nhận, chưa đủ dữ kiện và hết hiệu lực. Tra mốc tương đối khi đủ thứ tự. Các giá trị được phép cùng tồn tại trả về cùng nhau. Giá trị loại trừ nhau chồng mốc hiện **Cần đối chiếu** cho tác giả quyết định.
- **Dời sự kiện.** Wiki tiếp tục đọc mốc đã chốt trong khi tác giả đang thử dời sự kiện. Chỉ cập nhật các mốc đã xác nhận đi theo sự kiện khi thực hiện **Chốt vị trí** từ Timeline. Mốc được đặt độc lập giữ vị trí và vào danh sách rà khi có khả năng mâu thuẫn. Nếu mất đích, giữ bản ghi và hiện **Cần gắn lại**.
- **Tách dòng khi cần.** Tra trong dòng, nhánh hoặc lượt đang xét. Làm một dòng và mốc tương đối trước. Khi hỗ trợ vòng lặp hoặc tầng mộng, trạng thái thuộc lượt hay tầng đó cần quy chiếu rõ. Sự kiện một nhân vật chết trong mơ có thể ảnh hưởng đến ký ức của người mơ mà tình trạng sống của nhân vật trong dòng chính vẫn theo hồ sơ dòng chính.
- **Giữ nguồn.** Trạng thái có thể do tác giả xác lập trực tiếp, có căn cứ từ sự kiện, hoặc được ghi theo một đoạn. Di chuyển đoạn trong thứ tự kể cập nhật vị trí dẫn nguồn. Hiệu lực trong thế giới theo mốc mà tác giả đã chọn.

**Vật phẩm.** Ghi vai trò Chính, Quan trọng hoặc Phụ và số lượng Độc nhất, Số lượng xác định hoặc Chưa xác định. Một bộ có thể có hồ sơ nhóm và hồ sơ từng món cần theo dõi. Phân biệt số từng được chế tạo với số còn nguyên tại mốc. Mục **Sở hữu** và **Người đang giữ** được ghi riêng theo vật phẩm và nhánh. Tác giả xác nhận việc chuyển quyền, đồng sở hữu hoặc xử lý giá trị chồng mốc.

<a id="moc-va-tiet-lo"></a>

### 3. Ba mốc tra cứu và giới hạn tiết lộ

| Câu hỏi | Ví dụ về một tổ chức bị coi là phản diện |
|---|---|
| **Chuyện gì thật sự xảy ra, và khi nào?** | Tổ chức âm thầm bảo vệ vùng đất từ trước khi truyện bắt đầu |
| **Chuyện đó được kể hoặc hé lộ ở đâu?** | Độc giả thấy một manh mối ở chương 12 và được biết sự thật ở chương 40 |
| **Ai biết hoặc tin điều gì tại mốc đó?** | Một nhân vật biết từ sớm, nhân vật khác vẫn tin vào vỏ bọc tới sau chương 40 |

Mô-đun ghi sự thật tác giả đã xác lập và có thể bổ sung dần. Mỗi sự thật có mức **Chưa tiết lộ**, **Tiết lộ một phần** hoặc **Đã tiết lộ**. Ghi phần cụ thể đã lộ, nơi đề cập và nơi tiết lộ, từng nhân vật hiểu sai và điều họ tin.

Mốc tiết lộ ưu tiên đoạn/vùng chính xác, sau đó là phần cảnh có vị trí đã xác nhận. Mốc có thể nằm giữa một cảnh qua nhiều Chương. Với dữ kiện chỉ gắn ở cấp cảnh, dùng biên cuối cảnh khi xác định được. Nếu mốc thiếu hoặc mơ hồ, trả chưa xác định và dùng duyệt đích danh cho gói giới hạn. Xét người nhận và mốc trước khi sinh dữ kiện, nhãn, bí danh, đoạn trích, gợi ý và số kết quả. Tri thức của từng nhân vật có mốc và căn cứ riêng.

### 4. Bước và nghiệm thu

| Bước | Làm gì | Kiểm tra đạt |
|---|---|---|
| **1 · Trạng thái theo mốc** | Nối Wiki với một dòng Timeline, ghi trạng thái trước/sau và cảnh báo tác động | Thử thanh kiếm được cho mượn rồi trả. Tra trước, trong và sau khoảng mượn. Dời mốc trả và xem đúng quan hệ cầm giữ thay đổi. Thử mốc không rõ và mốc bị xóa |
| **2 · Tiết lộ và mở rộng** | Bản chất/vỏ bọc, cảnh tiết lộ, truy vấn theo chương. Mở rộng nhánh, tầng và người biết khi có nhu cầu | Dời cảnh tiết lộ sang chương khác, kiểm tra chế độ tra theo chương đổi tương ứng. Tra trạng thái trong thế giới vẫn theo mốc hiệu lực. Thử gói bối cảnh giới hạn tiết lộ |

### 5. Chạy độc lập

Bản ghi theo mốc trỏ tới hồ sơ, cảnh và mốc bằng ID. Wiki hoặc Timeline tắt thì mô-đun tắt theo, dữ liệu giữ; hồ sơ vẫn mở bản tổng quan. Đích bị lưu trữ (Chương, Quyển, cảnh): bản ghi gắn đích đó vào Cần gắn lại, không tự xóa.

---

<a id="mo-dun-08"></a>

## M8. Hành trình viết

Hành trình viết giúp tác giả nhớ mình đang làm gì, thấy những cột mốc đã đi qua và theo dõi mục tiêu tự chọn. Thư viện cho thấy thông tin đủ để **viết tiếp**. Hành trình viết mở phần chi tiết về phiên, cột mốc và xu hướng.

### 1. Tác giả quan tâm đến điều gì?

Tài liệu quy trình mô tả người viết theo lịch, chỉ tiêu chữ, đợt cảm hứng hoặc thời gian rảnh. Một phiên thực tế có thể gồm viết, đọc lại, tra Wiki và sửa câu. Tác giả đăng kỳ còn theo dõi bản đã công bố và chương dự trữ. Các lựa chọn hiển thị dưới đây là đề xuất thiết kế cần thử với từng cách viết.

| Nhu cầu | Thông tin tác giả có thể cần | Đặt ở đâu |
|---|---|---|
| **Quay lại sau khi nghỉ** · WF-08, WF-10, WF-17 | Bản thảo dở, đúng chỗ viết, ghi chú tự để lại hoặc quyết định gần nhất đã ghim | **Viết tiếp** ở Thư viện, dẫn thẳng về Soạn thảo. Chi tiết phiên mở từ Hành trình viết |
| **Thấy chặng mình đã qua** · WF-03, WF-08, WF-11 | Cảnh khó đã hoàn thành, chương đầu, kết thúc bản thô, viết lại một đoạn quan trọng, lần quay lại sau gián đoạn | Một cột mốc ghim có thể hiện ở Thư viện. Lịch đầy đủ nằm trong Hành trình viết |
| **Biết tác phẩm đang ở đâu** · WF-08, WF-11, WF-15 | Số chương xong bản nháp, số đã biên tập, số đã đăng, phần đang sửa tiếp | Chi tiết truyện. Chương dự trữ và lịch đăng xuất hiện khi tác giả theo dõi đăng kỳ |
| **Theo mục tiêu phù hợp với mình** · mục 2–3 | Số phiên, thời lượng, lượng chữ mới, số cảnh/chương cần xong hoặc một mốc theo ngày | Mục tiêu được ghim có thể hiện ở Thư viện. Thiết lập và xem lịch sử mục tiêu trong Hành trình viết |
| **Nhìn lại nhịp làm việc** · mục 2 | Nhịp tuần/tháng, thời lượng phiên, khung giờ thường viết và cách công việc thay đổi theo giai đoạn | Hành trình viết nâng cao. Thư viện nâng cao có thể hiện bản tóm tắt do tác giả chọn |
| **Viết để học hoặc phát triển thế giới** · WF-03, WF-06, WF-07, WF-12 | Việc đã thử, điều đã học, một quyết định về thế giới hoặc phần dự án đã gỡ vướng | Cột mốc và ghi chú phiên do tác giả tự ghi. Có thể gắn Wiki, Ý tưởng hoặc bản thảo |

Báo cáo doanh thu, phản hồi và chỉ số độc giả thuộc nhu cầu của một số người đăng. Phần tiến độ và đăng thuộc mô-đun [Tiến độ và đăng kỳ](#mo-dun-tien-do).

### 2. Mục hiển thị trong Thư viện

| Vị trí | Hiển thị đề xuất |
|---|---|
| **Trang Thư viện · cơ bản** | **Viết tiếp** ở trên cùng. Hiện tên truyện/bản thảo, chương hoặc vị trí gần nhất và ghi chú mới nhất ở một phiên có sửa bài đó, không cần ghim; bấm thì tới phiên, ẩn được (phiếu P-F49). Dưới đó có thể hiện một mục tiêu hoặc cột mốc do tác giả chọn |
| **Chi tiết truyện · cơ bản** | Trạng thái tác phẩm do tác giả đặt, chương đang làm và lối xem tiến độ. Khi chương có trạng thái, hiện riêng **Xong nháp**, **Đã biên tập**, **Sẵn sàng đăng**, **Đã đăng** |
| **Thư viện nâng cao** | Một thẻ tóm tắt tùy chọn, ví dụ **3 phiên · 95 phút trong 7 ngày** hoặc **Đã biên tập 2/4 chương tuần này**. Bấm mở Hành trình viết với đúng phạm vi và kỳ xem |
| **Chi tiết truyện đăng kỳ** · khi bật [Tiến độ và đăng kỳ](#mo-dun-tien-do) | Nếu tác giả theo dõi, hiện **chương sẵn sàng chưa đăng**, đích đăng và lịch gần nhất. Trạng thái đăng theo nền tảng nếu cùng một chương được đăng nhiều nơi |
| **Hành trình viết** | Chi tiết các phiên, ghi chú, cột mốc, mục tiêu và xu hướng. Có phạm vi **Tất cả**, **Theo truyện** và **Bản thảo độc lập** khi có dữ liệu |

Ưu tiên thứ tự **Viết tiếp → tiến độ có thể hành động → thông tin nhìn lại**. Khối số liệu có thể thu gọn hoặc ẩn. Tốc độ gõ, thời lượng trung bình và phân bố khung giờ hợp với màn hình chi tiết. Tỷ lệ hội thoại, suy nghĩ, thông tin và khác có thể xem ở chi tiết bản thảo hoặc bảng phân tích mà Thư viện đã đặc tả.

### 3. Chức năng và mức

| Mã | Chức năng | Mức |
|---|---|---|
| HTV-01 | Xem danh sách phiên, ngày, thời gian viết tích cực, tài liệu đã làm và mở lại đúng bản | Cơ bản |
| HTV-02 | Ghi chú kết phiên hoặc ghi riêng một việc đã làm ngoài Soạn thảo, như lập dàn ý, tra tư liệu, sửa trên giấy | Cơ bản với ghi chú, mở rộng bằng bản ghi thủ công |
| HTV-03 | Tạo, đặt tên, ghim hoặc ẩn cột mốc cá nhân hoặc của truyện | Cơ bản |
| HTV-04 | Đọc tổng hợp tiến độ theo Truyện/Quyển, dẫn đến Chương và mốc để cập nhật tại P02/P03/P04 | Cơ bản theo dữ liệu đã có |
| HTV-05 | Đặt mục tiêu tuần/tháng hoặc mốc theo ngày, chọn phạm vi và cách đo, tạm dừng hoặc đổi mục tiêu | Nâng cao |
| HTV-06 | Xem xu hướng lượng viết, thời lượng, số phiên hoặc số chương hoàn thành, theo phạm vi và thời gian | Nâng cao |
| HTV-07 | Ghim một mục tiêu, cột mốc hoặc tóm tắt ngắn lên Thư viện | Nâng cao với chỉ số, cột mốc ghim có thể làm sớm |

<a id="phien-lam-viec"></a>

#### Phiên làm việc và cách đo

Một phiên sáng tác có thể gồm sửa nhiều Doc, Wiki và Timeline, duyệt ý tưởng hoặc tách nhánh. Ghi ngày và múi giờ lúc bắt đầu. Đóng dự án, thoát ứng dụng hoặc chọn **Lưu mốc và kết thúc phiên** sau khi ghi thành công kết thúc phiên và kích hoạt sao lưu theo 10 §1.3. Khi có đồng bộ, có thể thử kết phiên sáng tác sau lượt đồng bộ do tác giả chủ động khởi động. Tự lưu và đồng bộ nền tiếp tục trong phiên. Khi đạt [giới hạn thử nghiệm](#tham-so-thu), bộ đếm bắt đầu phiên thống kê mới ở thao tác kế tiếp. Lõi lưu trữ thực hiện sao lưu theo các điểm kết thúc và mở lại dự án, kể cả khi chưa có bộ đếm. Tác giả có thể ghi riêng việc ngoài phiên và đưa vào mục tiêu phù hợp.

| Chỉ số | Cách tính |
|---|---|
| **Thời gian viết tích cực** | Cộng khoảng giữa hai thao tác viết hoặc biên tập liên tiếp trong cùng Doc khi không chuyển Doc giữa chừng và khoảng cách trong ngưỡng nghỉ. Khoảng sau thao tác cuối không được cộng. Đọc, mở khung, tự lưu, đồng bộ và bản thân thao tác dán không tạo thời gian viết tích cực. |
| **Tốc độ gõ** | Lấy ký tự gõ đã chốt trong các lượt có ít nhất hai thao tác ở thời điểm khác nhau, chia cho tổng phút của chính các lượt đó. Đổi Doc hoặc nghỉ quá ngưỡng ngắt lượt gõ bắt đầu lượt mới. Nếu tổng thời lượng bằng 0, hiện **Chưa đủ dữ liệu**. |
| **Thời lượng viết trung bình** | Tổng thời gian viết tích cực chia cho số phiên đã kết thúc có hoạt động viết đủ điều kiện. |

Các [ngưỡng thử](#tham-so-thu) độc lập với nhau. Ví dụ, ba thao tác sửa cùng Doc tại giây 0, 20 và 90 cộng 90 giây hoạt động nếu ngưỡng nghỉ đang là 3 phút, và chỉ 20 giây nếu tác giả đặt 1 phút.

**Mục tiêu.** Bắt đầu với một mục tiêu theo số phiên, thời lượng, lượng chữ hoặc số cảnh/chương ở trạng thái đã chọn. Cho tác giả tự đặt kỳ, tạm dừng hoặc đổi chỉ tiêu. Mục tiêu đếm chương hoàn thành trong kỳ dùng thời điểm xác nhận mốc, đếm một lần mỗi chương cho mốc đó trong cùng kỳ. Thay đổi mục tiêu có hiệu lực từ kỳ hoặc mốc được chọn và giữ lịch sử của kỳ trước. Trên kỳ đã tạm dừng, hiển thị **Tạm dừng**. Mặc định dùng tiến độ theo kỳ do tác giả chọn. Chuỗi ngày viết là lựa chọn hiển thị riêng, mặc định tắt: khi bật, tác giả chọn tính một ngày theo có phiên viết hay đạt mục tiêu ngày và số ngày nghỉ mỗi tuần không ngắt chuỗi; mất chuỗi không có thông báo ([đặc tả 02/12 §9](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#nhat-ky)).

**Dừng ghi nhận.** Khi theo dõi tắt ở phạm vi đang làm, P09 ẩn điểm vào thông thường của phạm vi đó. Dừng tạo phiên, thời lượng gõ, lượng gõ theo phiên, thói quen và cập nhật mục tiêu phụ thuộc hoạt động. Khép quãng tại mốc cuối có căn cứ. Lịch sử đã ghi mở ở P10 để đọc, xuất hoặc xóa. Bật lại bắt đầu ghi ở hành động đủ điều kiện mới. Khoảng tắt là chưa đo. Viết tiếp, số chữ hiện tại trong Doc, lưu, sao lưu và Tiến độ dùng nguồn riêng.

### 4. Nguồn dữ liệu và cách đọc số

| Nguồn | Dữ liệu | Hành trình viết và Thư viện dùng thế nào |
|---|---|---|
| **Soạn thảo / bộ đếm** | Phiên, phạm vi tại lúc viết, ID bản thảo/phiên bản, thời gian viết tích cực và lượng nhập | Xem từng phiên, tổng hợp và mở lại bản. Cùng một bộ đếm cung cấp số cho hai màn hình |
| **Thư viện / lõi dự án** | Quan hệ truyện–quyển–chương, trạng thái công việc đã xác nhận, điểm Viết tiếp | Cho biết tác phẩm đang ở đâu và mở đúng phần đang làm |
| **Hành trình viết** | Mục tiêu, cột mốc, bản ghi thủ công, ghi chú phiên và tùy chọn ghim | Thư viện đọc bản tóm tắt. Hành trình viết giữ lịch sử chi tiết |
| **Ngôn ngữ & đối chiếu / kho tài liệu** | Vai trò bản dịch, ID và phiên bản của bản gốc và bản dịch | Thống kê có thể xem riêng từng bản. Tiến độ cấu trúc đếm theo ID chương. Tiến độ đăng đếm riêng theo nhánh, ngôn ngữ và nơi đăng |

- **Lượng chữ đã viết** cộng từ viết mới theo ngày của từng lượt gõ; phiên qua nửa đêm thì chữ và phút chia ở nửa đêm, số phiên tính cho ngày bắt đầu (RS-12). Phân biệt dán nội bộ, dán ngoài và chưa rõ nguồn. Từng lần dán ghi số lượt, lượng từ, đích và trạng thái giữ nguyên, đã sửa hoặc đã bỏ. Văn bản đã viết trước có thể đánh dấu là **Nội dung nhập** dù dán, nhập tệp hay gõ lại. Chữ viết mới trong vùng dán vẫn tính theo hoạt động viết mới. Khôi phục và hoàn tác có loại hoạt động riêng. **Độ dài hiện tại** tính trên nội dung còn trong bản đang xem. Khi chuyển bản thảo, quyển hoặc truyện tiếp quản số liệu theo ID bản thảo, đồng thời chi tiết giữ phạm vi tại lúc viết. Tổng Thư viện tính mỗi hoạt động một lần.
- **Hoạt động và kết quả công việc.** Một phiên sửa nhiều đoạn có thể thêm ít chữ. Số phiên, cột mốc và tiến độ biên tập giúp tác giả nhìn thấy phần việc đó. Các giá trị chỉ mô tả dữ liệu ghi nhận được. Khi có ít phiên, ghi số phiên quan sát được. Phân biệt **Chưa có dữ liệu**, **Tạm dừng** và giá trị **0** đã đo.
- **Dữ liệu cá nhân.** Phiên và ghi chú riêng mặc định lưu cục bộ. P10 có luồng xuất nhật ký cá nhân riêng. Nhật ký kỹ thuật dùng cho phép đo sản phẩm có cấu trúc riêng với các cột mốc và mục tiêu của tác giả. Nhật ký cá nhân vào bản sao lưu kho thành tệp riêng (mặc định bật, tắt được) và không theo gói chia sẻ. Quãng viết chi tiết giữ 12 tháng mặc định (chọn 3 tháng, 12 tháng hoặc giữ hết) rồi gộp vào tổng theo ngày kèm phân bố 24 giờ; tùy chọn hiện dung lượng nhật ký. Số lần dùng chức năng là dữ liệu riêng theo máy, xem ở Thư viện chức năng ([đặc tả 02/12 §9–10](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#nhat-ky)).

**Đọc bản ghi xuất, chia sẻ và đăng.** Mở đúng mốc theo loại công việc, đích, ngôn ngữ và nhánh. Góp ý gắn với nội dung lúc nhận. Khi bản đang biên tập đổi, vẫn mở được revision có góp ý. Ghi công bố hoặc chỉnh tiến độ đi qua các lệnh của lõi dự án.

### 5. Triển khai và nghiệm thu

| Bước | Việc làm | Ca đạt |
|---|---|---|
| **1 · Viết tiếp và xem phiên** | Nối điểm Viết tiếp, danh sách phiên, ghi chú và cột mốc thủ công | Mở lại truyện sau gián đoạn về đúng phiên bản và vị trí. Mở tham chiếu và đọc lại giữ đúng đích Viết tiếp. Tác giả tìm được cột mốc mình đã ghim |
| **2 · Tiến độ tác phẩm** | Lõi cung cấp đọc/ghi tiến độ của đúng Chapter/Revision. P09 đọc theo quyền | Ca 60/48/32 đúng. Tắt P09 rồi cập nhật từ Truyện, Quyển và Soạn thảo. Bản đã đăng vẫn mở đúng mốc |
| **3 · Mục tiêu và xu hướng** | Thiết lập mục tiêu, xem theo kỳ và bật/tắt bản tóm tắt Thư viện | Thử mục tiêu theo số phiên, số chữ và số chương. Tạm dừng, đổi chỉ tiêu và xem hai kỳ có đơn vị khác nhau hiển thị rõ |
| **4 · Nhu cầu chuyên biệt** | Kho chương theo đích đăng, nhật ký thủ công và phân tích nhịp viết | Thử người viết ngắt quãng, người sửa bản thảo dài và người đăng kỳ. Kiểm tra có tìm được thông tin cần dùng trong Thư viện hay phải mở nhiều màn hình |

Ưu tiên quan sát ba tình huống: quay lại sau gián đoạn, biên tập nhiều với ít chữ mới, và kiểm tra kho chương trước lần đăng kế tiếp. Đo thời gian vào viết tiếp, số thao tác để thấy trạng thái cần thiết và mức độ tác giả hiểu cách tính. Ngưỡng độ dài phiên, số chỉ số ghim và kỳ xem mặc định có thể chỉnh sau thử nghiệm.

### Tham chiếu

- [Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md](https://github.com/nguyenvanhoang0/Lilikan-doc/blob/main/nghien-cuu/Lilikan-01-Quy-trinh-sang-tac-va-nhu-cau-tac-gia.md) · trọng tâm mục 1–4, 6–7
- [Lilikan-01-Dac-ta-mo-dun-Thu-vien.md](#mo-dun-01)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-07-Dac-ta-mo-dun-Ngon-ngu-va-doi-chieu.md](#mo-dun-07)

---

<a id="mo-dun-tien-do"></a>

## M9. Tiến độ và đăng kỳ

Lần đăng, đích đăng, kho Chương chờ đăng và lịch đăng. Không cần mô-đun nào: sáu nhãn trạng thái Chương thuộc [N2](#mo-dun-01), M9 thêm đích, lần đăng và lịch. Khi M9 tắt, nhãn Sẵn sàng đăng và Đã đăng vẫn chọn được nhưng không kèm đích. [Hành trình viết](#mo-dun-08) đọc tổng hợp khi bật.

### 1. Chức năng

| Mã | Chức năng | Mức |
|---|---|---|
| HTV-08 | Đọc tổng hợp lần đăng, phiên bản và kho Chương theo đích. Lõi dự án ghi lần đăng từ luồng Tiến độ | Cơ bản |
| TD-01 | Ghi lần đăng thủ công theo Chương, phiên bản và đích; một hay nhiều đích đặt tên ở Truyện, một đích mặc định | Cơ bản |
| TD-02 | Kho Chương sẵn sàng chưa đăng theo đích, nhánh, ngôn ngữ | Cơ bản |
| TD-03 | Edition, lịch đăng, gỡ và đăng lại | Nâng cao |

<a id="tien-do-phat-hanh"></a>

### 2. Tiến độ và lần đăng

Danh sách Chương có sáu nhãn theo hai trục. **Công việc** gồm Dự kiến và Đang viết. **Tiến độ và phát hành** gồm Xong nháp, Đã biên tập, Sẵn sàng đăng và Đã đăng. Truyện chọn tập nhãn hiển thị, mặc định ba nhãn. Khi nhãn gốc bị tắt, danh sách dùng nhãn bật gần nhất phía trước trong cùng trục nếu có. Bộ lọc chỉ liệt kê nhãn đang dùng, còn giá trị gốc vẫn dùng cho Tiến độ, kho Chương và lịch sử đăng. **Bản thảo** là loại mục riêng. Ba nhãn mặc định cụ thể và cách hiện khi thiếu nhãn trước còn mở ở V-24.

Lõi dự án ghi Xong nháp, Đã biên tập và Sẵn sàng đăng trên đúng Chapter, nhánh, ngôn ngữ và mốc nội dung. Sẵn sàng đăng có đích. Tác giả xác nhận hoặc thu hồi tại P02/P03 **Tiến độ** hoặc P04 **Phiên bản và tiến độ**. Hành trình viết đọc kết quả và dẫn tới đúng nguồn. Bản mới có tiến độ của nó. Sắp xếp Chương thay vị trí kể và lịch sử vẫn mở được bản đã xác nhận.

**Đã đăng** gắn với Chapter và Version/Revision tại đích đã xác nhận. Lần đầu giao ghi đăng thủ công ở một hay nhiều đích đặt tên ở Truyện, một đích mặc định. Nếu ghi việc đã từng đăng mà thiếu mốc, hiện **Có lần đăng đã xác nhận · Chưa gắn bản** tại lịch sử Chapter và cho bổ sung mốc. Báo riêng các trường hợp chưa gắn bản. Khi Chương 8/v2 đã đăng, v3 đang sửa, có thể mở bản v2 đã ghim và tiếp tục v3. Chương 7 có thể chưa đăng. Nhãn **Có bản cập nhật chờ đăng** xuất hiện khi bản mới được xác nhận sẵn sàng ở đích.

**Ca 60/48/32.** Trong cùng nhánh, ngôn ngữ và đích, 60 Chương Xong nháp, 48 Đã biên tập, 32 Đã đăng và 16 Chương khác được xác nhận Sẵn sàng đăng. Hiện **60 Xong nháp · 48 Đã biên tập · 32 Đã đăng · 16 trong kho**. Kho đếm theo dữ kiện sẵn sàng và tình trạng ở đích, một lần mỗi Chapter. Bản cập nhật của chương đã đăng có lối đọc riêng. Dữ liệu trước đó và theo dõi khi tắt tiếp tục truy được theo quyền.

Nhiều đích có từ bản đầu, ở mọi mức (chủ dự án chốt 31/12, P-G64). Edition, lịch đăng đầy đủ và quản lý gỡ/đăng lại thuộc mức Nâng cao. Khi có gỡ hoặc đăng lại, ghi sự kiện mới ở đúng đích và giữ lần đã công bố trong lịch sử. Công bố ở nhiều ngôn ngữ/đích giữ các revision riêng. Lịch dự kiến thuộc Tiến độ và có thể dùng khi tắt Hành trình viết. Đến ngày, lịch hiện đến hạn theo ngày đã đặt. Dấu Đã đăng dựa trên xác nhận thực tế. Chỉ lưu vị trí hay tựa công khai khi cần đối chiếu tại kênh. Khi có lệnh thực sự sửa bản công bố, xác nhận đúng đích và revision.

### 3. Chạy độc lập

Lần đăng gắn Chapter và revision của phần nền. Chương bị lưu trữ hoặc xóa: bản ghi lần đăng giữ, số đã đăng giữ ([đặc tả 02/12 §3](../phat-trien/Lilikan-Dac-ta-luong-du-lieu-va-thong-ke-2026-12-02.md#quyen-va-danh-so)).

---

<a id="mo-dun-07"></a>

## M10. Đối chiếu bản dịch

Mô-đun quản lý ngôn ngữ và quan hệ giữa các bản văn của cùng một nội dung. Tác giả có thể mở hai hoặc ba bản để so sánh, theo dõi bản dịch dựa trên phiên bản gốc nào, và chuẩn bị một chương kèm thuật ngữ cùng ngữ cảnh để chuyển cho người dịch hoặc biên tập viên.

**Ranh giới.** Ngôn ngữ giao diện thuộc [Khung và cấu hình](#nen-khung); ngôn ngữ của Doc và quy tắc đếm thuộc [Soạn thảo](#mo-dun-02) (NDO-01); phiên bản v1, v2 và bản chính thuộc [Phiên bản và nhánh](#nen-phien-ban) (NDO-02). Mô-đun này sở hữu quan hệ nguồn–dịch, lượt rà, gói ngữ cảnh và thuật ngữ đa ngôn ngữ, chạy được khi Wiki tắt (tên, thuật ngữ chỉ hiện khi Wiki bật).

### 1. Phạm vi

| Mã | Yêu cầu | Mức |
|---|---|---|
| NDO-01 | Ghi ngôn ngữ ở cấp bản thảo, cho đổi ngôn ngữ của đoạn khi cần | Cơ bản cho bản thảo, mở rộng theo đoạn |
| NDO-02 | Quản lý v1, v2, v3… của từng bản thảo, đặt tên riêng và chọn bản chính đang dùng | Cơ bản |
| NDO-03 | Đánh dấu một bản thảo là bản dịch, ghi ngôn ngữ đích và liên kết về bản nguồn | Cơ bản |
| NDO-04 | Mở hai bản song song theo mặc định khi đối chiếu, có thể thêm bản thứ ba, chọn đúng ngôn ngữ và phiên bản. Chuyển quyền sửa theo RS-01 | Cơ bản của luồng đối chiếu. Khung thứ ba theo nhu cầu |
| NDO-05 | Đối chiếu theo cảnh hoặc đoạn, ghi lần rà, chỉ ra phần nguồn đã thay đổi | Nâng cao |
| NDO-06 | Tra tên và thuật ngữ Wiki đa ngôn ngữ, hiển thị biến thể đã duyệt và chỗ còn thiếu | Cơ bản cho tên và thuật ngữ, nâng cao theo ngữ cảnh |
| NDO-07 | Chuẩn bị chương kèm ngữ cảnh, chọn phạm vi tiết lộ và xem trước khi xuất | Nâng cao |

Ngôn ngữ bản thảo, ngôn ngữ giao diện và thiết lập vùng có giá trị riêng. Lưu mã ngôn ngữ theo BCP 47, ví dụ `vi`, `en`, `en-US` hoặc `en-GB`. Từng khung áp dụng ngôn ngữ bản đang mở cho bộ đếm và công cụ ngôn ngữ phù hợp. Có thể khai báo một lá thư tiếng Anh bên trong bản thảo tiếng Việt. Văn bản tác giả nhập giữ nguyên qua đổi ngôn ngữ giao diện, lưu và xuất.

### 2. Bản thảo, phiên bản và bản dịch

| Cấp dữ liệu | Vai trò |
|---|---|
| **Bản thảo / Document** | ID ổn định, ngôn ngữ chính, vai trò bản gốc, bản dịch hoặc bản văn độc lập. Liên kết với mục chương hoặc nội dung chung khi phù hợp |
| **Phiên bản do tác giả quản lý** | Thuộc một Doc, có ID riêng, số thứ tự mặc định v1, v2, v3… và tên tự đặt. Có thể tạo từ bản đang viết hoặc một bản cũ |
| **Lần lưu nội dung** | Mốc kỹ thuật bên trong một phiên bản, dùng để phục hồi và xác định chính xác văn bản đã rà hoặc đã xuất |

Đề xuất tổ chức một chương như sau:

| Bản thảo | Phiên bản hiển thị | Nguồn ghi nhận |
|---|---|---|
| **Bản gốc · vi** | **VI v1 · Bản đầu**, **VI v2 · Sửa đoạn kết** | Cùng một Doc tiếng Việt |
| **Bản dịch · en** | **EN v1 · Dịch thô**, **EN v2 · Rà giọng thoại** | Một Doc tiếng Anh liên kết với Doc nguồn. Mỗi phiên bản dịch ghi mốc nguồn đã dùng |

Số phiên bản chạy riêng trong mỗi Doc. **EN v2** có thể dịch từ **VI v1**. Quan hệ nguồn lưu theo ID Doc, ID phiên bản và mốc nội dung của bản đã dùng khi dịch hoặc rà. Điều này cho phép phát hiện cả trường hợp tác giả sửa **VI v1** mà chưa tạo **VI v2**. Tên phiên bản dùng để đọc và đổi được. Định danh và liên kết vẫn theo cùng bản.

**Tạo phiên bản mới** dùng bản đang chọn hoặc một mốc cũ làm nguồn. Khi tác giả chọn lùi về v3 để viết tiếp, lần sửa được lưu thành công tạo v5 từ đúng mốc nguồn, chẳng hạn v3.2. Viết tiếp mở v5. Bản chính chỉ đổi khi tác giả xác nhận **Đặt làm bản chính**. Xem các [đích mở tài liệu](#dich-mo-tai-lieu).

**Cần rà** xét chênh lệch với mốc nguồn thực sự đã chọn cho bản dịch. Trạng thái so với **bản chính**; đổi bản chính sang bản có chữ khác mốc nguồn thì bản dịch thành Cần rà (P-K33, 2/1). Đổi liên kết nguồn cần tác giả xác nhận. Các phiên bản cũ và mốc đã rà, xuất hoặc đăng vẫn mở đúng nội dung đã tham chiếu sau khi rút gọn lịch sử.

Nếu một chương hoặc bản thảo được chuyển quyển hay chuyển vị trí, bản dịch vẫn liên kết theo định danh. Khi phiên bản nguồn tạm thời không mở được, giữ bản dịch và báo **Thiếu bản nguồn**. Nếu bản chính mới có nội dung khác, giữ cả hai mốc để tác giả quyết định cập nhật bản dịch sang bản nào.

### 3. Quan hệ với Soạn thảo

Soạn thảo cung cấp giao diện **một khung chính và tối đa hai khung phụ** ở mỗi tab. Mỗi khung hiện tên bản, ngôn ngữ, số/tên phiên bản, trạng thái lưu và khóa sửa. Ví dụ:

- **VI v1 + VI v2** để rà hai lần viết.
- **VI v2 + EN v1** để dịch hoặc biên tập.
- **VI v2 + EN v1 + EN v2** để rà hai biến thể dịch cùng nguồn.

Cả ba khung tuân theo một quyền sửa của Soạn thảo, kể cả khi đang đối chiếu hai Doc hoặc hai phiên bản khác nhau. Chuyển sang bản khác để sửa cần lưu khung cũ thành công. Mỗi khung phụ có lịch sử mở riêng. **Viết tiếp** mở đúng phiên bản đang tiếp tục theo hợp đồng ở [Thư viện](#mo-dun-01), kể cả khi lần sửa đã lưu ở khung phụ. Lưu, tìm–thay, hoàn tác và đếm chữ dùng đúng nhánh, Doc và phiên bản.

Bước đầu cho mở song song và điều hướng thủ công. Sau đó cho liên kết chương/cảnh, bấm sang đoạn tương ứng và tùy chọn cuộn đồng bộ theo phần đã liên kết. Một đoạn nguồn có thể ứng với nhiều đoạn dịch, hoặc nhiều đoạn nguồn được gộp thành một đoạn dịch. Khi chưa có ánh xạ, mỗi khung cuộn độc lập.

**Trạng thái rà bản dịch** có thể gồm **Chưa rà**, **Đã rà** và **Cần rà**. Lượt rà lưu phiên bản và mốc nội dung của cả hai phía. Khi nguồn đổi, Lilikan chỉ ra cảnh hoặc đoạn bị ảnh hưởng nếu có neo. Khi bản dịch đã rà bị sửa, ghi rõ phần dịch nào đã thay đổi sau lượt rà. So sánh phiên bản nguồn dựa trên chênh lệch của nguồn. Tác giả xác nhận việc chỉnh dịch hoặc giữ bản hiện tại sau khi xem.

### 4. Wiki đa ngôn ngữ và gói ngữ cảnh

**Wiki giữ một hồ sơ cho cùng một thực thể**, với tên gốc, tên hiển thị, bí danh và thuật ngữ theo ngôn ngữ. Một mục có thể ghi cách viết, cách đọc, nghĩa, ví dụ và trạng thái **Đề xuất** hoặc **Đã duyệt**. Nếu có nhiều tên cùng ngôn ngữ, có thể chỉ định tên ưu tiên theo truyện hoặc bản dịch và ghi ngữ cảnh dùng. Tra cứu có thể hiển thị tên gốc khi thiếu tên đã duyệt ở ngôn ngữ đích, với nhãn **Chưa có tên đích**. Các biến thể chưa duyệt có thể hiện riêng để tác giả chọn.

Ví dụ, một chức danh có bản dịch mặc định và một cách gọi khác dùng khi người nói cố ý giễu cợt. Hồ sơ Wiki giữ hai cách gọi cùng ghi chú. Khi một thuật ngữ được duyệt hoặc đổi trong Wiki, Soạn thảo có thể hiển thị gợi ý rà lại ở bản dịch liên quan. Tác giả quyết định chấp nhận hoặc sửa cách dùng tại từng chỗ.

#### Chuẩn bị chương kèm ngữ cảnh

1. Từ Thư viện hoặc Soạn thảo, chọn **Chuẩn bị chương**, xác định đúng Doc, phiên bản đã lưu, người nhận và ngôn ngữ đích.
2. Chọn phạm vi toàn chương, một số cảnh hoặc vùng văn bản. Chọn phần đi kèm như bản gốc/bản dịch, bảng tên và thuật ngữ, tóm tắt cảnh trước, người nói/người nghe, xưng hô, hoặc trạng thái Wiki theo mốc có dữ liệu.
3. Khi [Dữ kiện theo mốc](#mo-dun-theo-moc) bật (TM-01), gói chia sẻ mặc định dùng **Đã tiết lộ đến chương này** và cho chọn phạm vi khác. Khi mô-đun đó tắt hoặc thiếu mốc, chỉ xuất bản văn được chọn và ngữ cảnh được tác giả duyệt đích danh cho người nhận. Xem trước hiển thị nội dung cụ thể và nguồn trước khi xác nhận.
4. Xuất một gói đọc được ngoại tuyến. Bản đầu có thể dùng **Markdown UTF-8** với nội dung chương và bảng ngữ cảnh. Ghi kèm ID hoặc tên bản và ngày xuất để tra lại bản nguồn đã dùng.

Bảng thuật ngữ lấy gợi ý từ hồ sơ đã gắn vào chương hoặc cảnh. Tác giả có thể thêm hoặc bỏ mục trong bước xem trước. Lọc theo phạm vi tiết lộ, hồ sơ ẩn và người nhận trước khi tạo tên, bí danh, đoạn trích, gợi ý hoặc siêu dữ liệu của gói.

**Mở lại mốc đã dùng.** Gói xuất giữ cố định nội dung đã duyệt khi xem trước. Từ lịch sử, tác giả mở đúng mốc của bản nguồn, bản đã rà hoặc gói đã xuất.

**Xuất, chia sẻ và đăng.** Tác vụ xuất ghi định dạng và mốc được dùng. Lần chia sẻ cho biên tập viên hoặc nhóm đọc thử ghi loại người nhận, nội dung đã gửi và mốc ghim. Lần công bố được xác nhận qua tiến độ của Chapter, kể cả khi đăng công khai để tìm người đọc thử. Khi có nhiều bản, người dùng chọn đúng revision và đích cho từng việc.

### 5. Dữ liệu chia sẻ

| Bên sở hữu | Dữ liệu dùng chung |
|---|---|
| **Kho tài liệu / Soạn thảo** | Doc, phiên bản, nội dung đã lưu và neo đoạn. Soạn thảo quản lý khung, khóa, sửa và phục hồi |
| **Ngôn ngữ & đối chiếu** | Quan hệ nguồn–dịch, mốc đã rà, ánh xạ đoạn/cảnh và cấu hình gói ngữ cảnh |
| **Wiki** | Tên, thuật ngữ đã duyệt, biến thể, căn cứ, giới hạn tiết lộ và trạng thái tại mốc |
| **Timeline** | Cảnh, sự kiện, thứ tự kể và mốc thế giới để xác định phạm vi ngữ cảnh |
| **Thư viện / Tìm kiếm** | Thư viện dùng bản chính cho lệnh mở thông thường và điểm làm việc cho Viết tiếp. Tìm kiếm có thể lọc ngôn ngữ và phiên bản khi nâng cao |

Thiết lập bố cục và trạng thái khóa lưu theo workspace. Nội dung, phiếu rà và quan hệ bản dịch đi cùng dữ liệu dự án. Tìm kiếm mặc định dùng bản chính theo quy tắc Mở thông thường ở Thư viện, cùng phạm vi truy vấn đang chọn. Khi cho tìm cả phiên bản cũ, kết quả hiện rõ ngôn ngữ, số phiên bản và bản chứa đoạn khớp.

### 6. Triển khai và nghiệm thu

| Bước | Việc chính | Ca đạt |
|---|---|---|
| **1 · Doc và phiên bản** | Ngôn ngữ, tạo/đặt tên phiên bản, bản chính, liên kết nguồn–dịch | Tạo VI v1/v2 và EN v1/v2, gắn EN v2 với VI v1. Đổi tên và chuyển chương vẫn giữ quan hệ |
| **2 · Hai rồi ba khung** | Nối bộ chọn bản với Soạn thảo, lưu và khóa đúng đích | Mở VI v2 + EN v1 + EN v2. Sửa EN v2, hoàn tác và đóng/mở lại. Hai khung còn lại hiển thị đúng phiên bản của chúng |
| **3 · Thuật ngữ và gói duyệt thủ công** | Tên đa ngôn ngữ, thuật ngữ đã duyệt, xem trước và xuất ngữ cảnh tác giả chọn | Gói đúng phiên bản và chỉ có ngữ cảnh đã được duyệt cho người nhận. Khi chưa có WIKI-09, tên bí mật không được tự thêm vào nội dung, đoạn trích hoặc siêu dữ liệu |
| **4 · Rà theo cảnh và giới hạn tiết lộ** | Ánh xạ tách/gộp, so sánh nguồn. Bật lọc tự động theo mốc khi Dữ kiện theo mốc bật và có mốc kể | Sửa nguồn và mở đúng phần Cần rà. Xuất theo mốc, kể cả khi bí danh bí mật khớp truy vấn. Gói hiển thị đúng nội dung duyệt và không lộ dữ kiện ngoài phạm vi |

Ưu tiên luồng Việt–Anh. Mở rộng quy tắc đặc thù theo từng ngôn ngữ dựa trên các ca kiểm thử của tài liệu đa ngôn ngữ. Có thể gác căn đoạn tự động, bộ nhớ dịch sâu và dịch máy tới khi luồng phiên bản, tra thuật ngữ và rà thủ công hoạt động ổn định.

### Tham chiếu

- [Lilikan-04-Da-ngon-ngu-va-doi-chieu-ban-dich.md](https://chatgpt.com/library?file_id=libfile_6acae17debb48191bb9f3e7bba4c2c5d&account_id=personal)
- [Lilikan-02-Dac-ta-mo-dun-Soan-thao.md](#mo-dun-02)
- [Lilikan-04-Dac-ta-mo-dun-Wiki.md](#mo-dun-04)
- [Lilikan-05-Dac-ta-mo-dun-Timeline.md](#mo-dun-05)

---

<a id="lo-trinh-ha-tang-bo-do"></a>

## Phát triển độc lập, hạ tầng và bộ đo

**Thứ tự theo phụ thuộc.** Phát triển theo đồ thị ở [danh mục mô-đun](#danh-muc-mo-dun), không theo đợt phát hành:

1. **Phần nền** N1–N6 cùng hợp đồng dùng chung và sự kiện nền (định danh, vị trí Doc/Chapter, lưu, phục hồi, Viết tiếp, Lưu trữ, bộ đếm, điểm lắp mô-đun).
2. **Mô-đun không phụ thuộc** M1, M2, M4, M8, M9, M10 phát triển song song, mỗi mô-đun chỉ cần phần nền và dữ liệu mẫu.
3. **Mô-đun có phụ thuộc** M3 (cần Wiki), M5 (cần Timeline), M6 (cần Wiki) bắt đầu khi hợp đồng đọc của mô-đun gốc đã chốt; có thể dựng trên bản giả của hợp đồng đó.
4. **Mô-đun cần hai gốc** M7 (Wiki, Timeline) sau khi hợp đồng đọc của cả hai đã chốt.
5. **Tính năng kết hợp** làm khi đủ mô-đun gốc, trong mô-đun sở hữu.

Phạm vi phát hành chưa chia; sẽ chia lại trên danh mục này.

**Tiện ích AI.** Triển khai [chat ở khung phụ](#tien-ich-ai) và cấp ngữ cảnh theo lựa chọn trước. Chỉ mở rộng sang công cụ có quyền ghi sau khi nghiệm thu việc xem trước, xác nhận, ghi lịch sử và hoàn tác.

### Hợp đồng hạ tầng và việc cần nghiệm thu

<a id="tham-so-thu"></a>

### Tham số thử nghiệm

| Tham số | Giá trị hoặc ca thử |
|---|---|
| Giới hạn phiên | 4 giờ theo thời gian trôi qua. |
| Ngưỡng nghỉ trong thời gian viết tích cực | 3 phút; tác giả chỉnh được từ 1 đến 10 phút (chốt 1/1/2027). |
| Ngưỡng ngắt lượt gõ | 5 giây. |
| Mở khóa và bố cục | Thử thao tác nhấp để mở khóa cùng chọn chữ. Thử bố cục ba khung trên màn hình hẹp. |

<a id="bo-do-chung"></a>

### Bộ đo dùng chung

| Chỉ số dùng chung | Cách ghi nhận |
|---|---|
| **Sẵn sàng viết tiếp** | Từ lúc mở hoặc chọn Viết tiếp đến khi nhận được đầu vào ở đúng bản và đúng vị trí. |
| **Phục hồi bản đã xác nhận** | Tỷ lệ ca ngắt có chủ đích phục hồi đúng bản hoàn chỉnh đã xác nhận. |
| **Tìm kiếm và neo** | Thời gian đến kết quả đầu, tỷ lệ mở đúng neo trên tập kết quả có vị trí đã biết. |
| **Khung phụ và vùng ảnh hưởng** | Độ trễ khi thêm khung phụ và thời gian dựng bản xem trước vùng ảnh hưởng. |

Dùng cùng bộ truyện mẫu, cấu hình máy và kịch bản giữa các lần đo. Ghi phiên bản app, thiết bị, quy mô, kết quả và thời lượng. Mục tiêu hiệu năng Windows ở [12 · Công nghệ và lộ trình nền tảng](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) §4. Đo mở nguội với mục tiêu ≤ 2 giây tới lúc sửa được trên máy chuẩn 8 GB và tìm văn bản có chỉ mục sẵn sàng với mục tiêu p95 ≤ 200 ms ở tải khoảng 20.000 Doc/20 triệu từ. Đo độ đúng của neo, đúng revision và toàn vẹn ở cùng tập thử. Ngưỡng được nghiệm thu trên bản Windows.

---

<a id="doi-chieu-rs"></a>

## Đối chiếu 17 mục RS và nghiệm thu

| Mã | Nơi áp dụng chính | Ca cần đạt |
|---|---|---|
| **RS-01** | [Soạn thảo](#mo-dun-02), [Đối chiếu](#mo-dun-07) | Hai phiên bản trong hai cửa sổ cùng không gian vẫn chia sẻ một quyền sửa. Khi không lưu được, phần đang sửa được giữ. |
| **RS-02** | [Soạn thảo](#mo-dun-02), [Đối chiếu](#mo-dun-07) | Đổi vai trò linh hoạt, mở tham chiếu nhanh rồi Quay lại. Mỗi khung giữ nội dung và vị trí đọc theo lịch sử riêng. |
| **RS-03** | [Thư viện](#mo-dun-01), [Đối chiếu](#mo-dun-07) | Đặt v3 làm bản chính, có v4, rồi viết từ mốc v3.2 để tạo v5 đúng nguồn. Giữ mốc gửi v3.2. Điểm cục bộ hợp lệ mở v5. Vị trí cũ hỏng vẫn mở v5 tại vị trí hợp lệ. Đích cục bộ hỏng hoặc máy mới không có điểm mở v3 bằng lối dự phòng. Chọn v5 từ phiên bản khi cần. Gói đã gửi mở v3.2. |
| **RS-04** | [Timeline](#mo-dun-05), [Tìm kiếm](#mo-dun-06) | Người dự vũ hội có thể chỉ được nhắc trong một cảnh. Ba loại quan hệ trả đúng phạm vi. |
| **RS-05** | [Timeline](#mo-dun-05), [Thư viện](#mo-dun-01) | Cảnh qua hai chương, chồng đoạn với cảnh khác và mất một neo sau khi sửa. Khôi phục hoặc tạo đúng việc trong hàng đợi Cần xử lý của Timeline. Tách chương và hoàn tác giữ các ID và neo hợp lệ. |
| **RS-06** | [Wiki](#mo-dun-04), [Timeline](#mo-dun-05), [Tìm kiếm](#mo-dun-06) | Khớp bí danh mở hồ sơ. Xác nhận lặp không nhân đôi quan hệ. Truy vấn giữ nguyên dữ liệu sáng tác. |
| **RS-07** | [Ý tưởng](#mo-dun-03), [Wiki](#mo-dun-04) | Đưa một phần ý tưởng vào Wiki, tham chiếu hồ sơ rồi dùng trực tiếp ý tưởng. Xem được cả hai đường sử dụng. |
| **RS-08** | [Dữ kiện theo mốc](#mo-dun-theo-moc), [Tìm kiếm](#mo-dun-06) | Tra trước, đúng lúc và sau khi trả kiếm. Trả trạng thái ở cuối cảnh kéo qua hai chương. Hiện mốc chưa rõ đúng trạng thái. |
| **RS-09** | [Wiki](#mo-dun-04) | Phân biệt chủ sở hữu với người giữ. Hai thanh từ bộ bảy thanh có thể có hai người giữ. Nếu cùng một thanh có dữ kiện loại trừ nhau chồng mốc, hiện Cần đối chiếu. |
| **RS-10** | [Lịch và thời gian thế giới](#mo-dun-thoi-gian), [Dữ kiện theo mốc](#mo-dun-theo-moc) | Thử dời sự kiện ba lần và chốt một lần. Chỉ các neo được xác nhận mới đi theo. Tác giả xem ảnh hưởng trước khi rẽ nhánh hoặc hoàn tác. |
| **RS-11** | [Soạn thảo](#mo-dun-02), [Thư viện](#mo-dun-01), [Hành trình viết](#mo-dun-08) | Soạn thảo đo bản đang mở, Thư viện đo bản chính, Hành trình viết đo hoạt động. Cùng chỉ số và nội dung dùng cùng kết quả phân tích. |
| **RS-12** | [Hành trình viết](#mo-dun-08), [Thư viện](#mo-dun-01) | Phiên qua nửa đêm: số phiên tính cho ngày bắt đầu; chữ và thời lượng chia ở nửa đêm, giữ một ID phiên (sửa 19/12). Số chữ phân biệt nguồn dán và nhập cũ. Chuyển bản thảo bàn giao lịch sử và tổng Thư viện chỉ đếm một lần. |
| **RS-13** | [Dữ kiện theo mốc](#mo-dun-theo-moc), [Tìm kiếm](#mo-dun-06), [Đối chiếu](#mo-dun-07) | Tiết lộ giữa Chương 1 của một cảnh qua hai Chương. Đối chiếu trước và sau neo, kể cả bí danh, đoạn trích, số kết quả và gói xuất. Khi thiếu mốc dùng duyệt đích danh. |
| **RS-14** | [Thư viện](#mo-dun-01), [Ý tưởng](#mo-dun-03), [Timeline](#mo-dun-05) | Sao hồ sơ chung vào truyện và rẽ giữa cảnh. Bản sao có ID mới, chỉnh riêng được và giữ liên kết nguồn. Nhánh giữ đúng trạng thái ở điểm rẽ, có đường truy về nguồn. |
| **RS-15** | [Đối chiếu](#mo-dun-07), [Hành trình viết](#mo-dun-08) | Đổi bản chính và ẩn Wiki sau khi xuất. Gói đã ghim vẫn mở đúng bản. Bản chưa xác định mốc có thể gắn lại. |
| **RS-16** | [Thư viện](#mo-dun-01), [Tiến độ và đăng kỳ](#mo-dun-tien-do) | Bản Việt v1 đã đăng, v2 chờ cập nhật, bản Anh chưa đăng. Đổi Quyển rồi tắt P09. P02/P03/P04 mở đúng revision và ghi tiến độ. Đọc thử có lịch sử riêng. |
| **RS-17** | [Soạn thảo](#mo-dun-02), [Wiki](#mo-dun-04) | Ẩn khung đang sửa rồi mở lại. Khóa được bảo toàn đúng quy tắc. Ẩn Wiki đã dùng và tắt quét giữ nguyên dữ liệu, liên kết và lịch sử. |

**Ca tích hợp cấu hình và cấu trúc.** A có 40 nháp, B có 30 nháp. Dời một Doc vào Quyển trước khi tạo Chương, sao Doc và trích một revision. Kiểm phạm vi, ID và đích mở. Tạo 20 cảnh khi 0 Chương, phân bổ qua hai Chương, dời nhóm và thử ngắt. Bật Nâng cao trên kho có dữ liệu cũ, áp/hoàn tác preset, chạy lại một phần rà và kiểm độ phủ. Tắt Tìm kiếm toàn kho rồi thử tìm–thay trong Doc và lọc Wiki. Thử gói khi một mô-đun tắt, và thử Toàn Thư viện với hai Truyện tham chiếu cùng một hồ sơ khi gói được giao.

Các ca trên xác định tiêu chí chức năng. Tham số và bộ đo dùng chung nằm ở [Phát triển độc lập và hạ tầng](#lo-trinh-ha-tang-bo-do).

---

<a id="tai-lieu-nguon"></a>

## Tài liệu nguồn

### Tài liệu trong bộ 09–14

- [10 · Dữ liệu và trạng thái cần lưu](Lilikan-10-Du-lieu-va-trang-thai-can-luu.md) · Hợp đồng lưu trữ, định danh và nghiệm thu phục hồi.
- [11 · Phân loại dữ liệu và trạng thái](Lilikan-11-Phan-loai-du-lieu-va-trang-thai.md) · Hai mức dữ liệu và hợp đồng giữa mô-đun.
- [12 · Công nghệ và lộ trình nền tảng](Lilikan-12-Cong-nghe-va-lo-trinh-nen-tang.md) · Nền tảng và mục tiêu hiệu năng.
- Phạm vi phát hành chưa chia. [13 · Kế hoạch phát triển](Lilikan-13-Ke-hoach-phat-trien.md) và [14 · Phân rã công việc và thứ tự triển khai](Lilikan-14-Phan-ra-cong-viec-va-thu-tu-trien-khai.md) · Phạm vi phát hành và các giai đoạn bàn giao.

### Tài liệu thiết kế từng mô-đun (theo cách chia 8 mô-đun cũ)

- [01. Thư viện](https://chatgpt.com/library?file_id=libfile_83b58093c650819182c88ed46cc6ffed&account_id=personal)
- [02. Soạn thảo](https://chatgpt.com/library?file_id=libfile_6557b414b948819182d4c55b5df59536&account_id=personal)
- [03. Ý tưởng](https://chatgpt.com/library?file_id=libfile_d2911c61e01c81918362c3712c2fe8ac&account_id=personal)
- [04. Wiki](https://chatgpt.com/library?file_id=libfile_2935b42d4910819181fb751d54882a92&account_id=personal)
- [05. Timeline](https://chatgpt.com/library?file_id=libfile_905ca5d545dc8191896efe2529fae5ca&account_id=personal)
- [06. Tìm kiếm](https://chatgpt.com/library?file_id=libfile_3a7eae74f4cc8191a5bc2fb86e8a57ca&account_id=personal)
- [07. Ngôn ngữ & đối chiếu](https://chatgpt.com/library?file_id=libfile_711313786244819192c23380a851e138&account_id=personal)
- [08. Hành trình viết](https://chatgpt.com/library?file_id=libfile_e2a05a8838cc8191998ca8ae4f814579&account_id=personal)

### Phối hợp và nghiệm thu

- [Tổng hợp và rà soát tám mô-đun](https://chatgpt.com/library?file_id=libfile_0fda61d38da4819189235db3d14da1c9&account_id=personal)
- [Đặc tả hợp nhất RS-01 đến RS-17](https://chatgpt.com/library?file_id=libfile_fe050f2fd1f481919b63bd98a4df774b&account_id=personal)

- Quyết định và phương án nghiệp vụ đã hợp nhất. [Biên bản quyết định 20/11](https://chatgpt.com/library?file_id=libfile_24a643715bd481918d9aa9cb59a6265b&account_id=personal) · [Phương án xử lý 20 mục](https://chatgpt.com/library?file_id=libfile_92c3fa33f1248191840a0177906870ab&account_id=personal)
- Vị trí chức năng và giao dịch dữ liệu. [16 · Bản đồ trang](https://chatgpt.com/library?file_id=libfile_2155573bb5f48191bc43294af1518ae1&account_id=personal) · [Thiết kế lưu trữ](https://chatgpt.com/library?file_id=libfile_8db5b3920cc08191acfbf21823377d28&account_id=personal)
