# Đối chiếu giao diện · Phiên bản và so sánh · 02/01/2027 05:13 (UTC+07:00) · lượt ba

- **Main** 72275fc2ea4ec7f399e18f3da57e4fb2774f97bf
- **Chuẩn dùng** theo bản sao `1798614438-7b78`: A24 mục 2, 6, 8, 9; A13 mục 8, 9; L3 mục 6. Canvas gốc không đọc được nội dung ở phiên này (cần người dùng cho phép); canvas nay ở bản `1798811808-2416`, mới hơn bản sao.
- **Đã xem** chạy bằng `pnpm run dev` trên Chromium, bộ lệnh mẫu, có hiện thanh cuộn.
  - Màn thật trong Soạn thảo: 1.100, 1.240, 1.440, 1.920 px Sáng; 1.100 và 1.440 px Tối; Tương phản cao (giả lập `forced-colors`) ở 1.440 px.
  - Cột, menu ⋯, đổi tên bằng F2, «Các mốc», «24 giờ qua», «Vài phút gần nhất», «Đã đăng 01/01»; hộp Tạo phiên bản (từ cột và từ một mốc), Đặt làm bản chính, Khôi phục; dải «Bạn đang viết v2. Khung này đang mở v1.»; khung bản cũ, khung một mốc, So sánh; «Mở bản v1» từ Tiến độ.
  - Kho chỉ đọc, lỗi đọc mốc. Phím: F2, Enter, Esc, →, chỗ focus về.
  - Màn mẫu `#/p/versions-sample`: cả chín tình huống, xem chữ.
- **Chưa xem** Windows/WebView2; lõi thật; gõ Telex thật; bài 20.000 tiếng; bài đã gỡ, nhiều lần đăng; lỗi đọc danh sách và So sánh đang tải ở màn thật (giả lỗi, giả treo không dựng được đúng trạng thái); màn mẫu của So sánh; chữ khác ở Ngà, Đồng cỏ, Giấy ấm mới nhìn nền, chưa đo tương phản.
- **Tóm tắt** Lệch đáng sửa nhất: mở So sánh từ khung của một bản có tên thì nhãn tab tràn ra ngoài, đè lên nút × và ＋. 🔴 0 · 🟠 3 · 🟡 4. HD-411 đến HD-414 đã sửa ở P-F46, HD-414 còn đúng trường hợp này.

## Sai lệch

Tệp app nằm ở `app/src/lib/features/` nếu không ghi khác. «HTML» là `docs/thiet-ke/bang/A24-Lenh-cua-so-phien-ban.dc.html`. Mỗi mục đã thấy ở hai lần mở trở lên.

### HD-529 · 🟠 · Nhãn tab So sánh tràn ra ngoài tab, đè lên × và ＋

- **Thiết kế** L3 dòng 80: nhãn tab dài cắt giữa, chú giải hiện đủ tên.
- **App** v1 tên «Bản rất dài gửi cho chị Lam đọc trước khi lên trang». Mở v1 ở khung Phụ rồi bấm «So sánh với bản đang viết»: ô nhãn rộng 176 px, chữ rộng 369 px, chạy qua × và ＋ sang phần trống của dải; tên Chương còn 0 px. Nút vẫn bấm được, chỉ là chữ chồng chữ.

  | Tên của v1 | Chữ ra ngoài tab |
  |---|---|
  | Bản gửi chị Lam (15 ký tự) | vừa khít, tên Chương còn 10 px («C») |
  | Bản biên tập lần hai (20) | 7 px, chạm × |
  | Trước khi gửi chị Lam đọc (25) | 44 px, qua ×, chạm ＋ |

- **Vì sao** `versions/live-versions.svelte.ts:455` (`compareMark`) ghép cả tên tác giả gõ vào tên khung mà không gửi `note`, nên `splitSnapshot` coi tất cả là phần không được cắt; `studio-tabs/TabStrip.svelte:474` (`.tail`) để `flex: none`. Bấm «So sánh» ở hàng thì cùng cặp đó chỉ ghi «v1 ↔ v2», nên một lượt so sánh có hai tên.
- **Cách thấy lại** Như trên, ở bất kỳ bề rộng nào.
- **Đề xuất** `compareMark` với cả một phiên bản thì dùng `versionNumber` như `compare`; của một mốc thì giữ giờ. Thêm `overflow: hidden` cho ô nhãn để không tên nào tràn được nữa.
- **Phiếu đã dựng** P-F46 (ca 5, HD-414). Nên vào P-F91, phiếu đang giữ `studio-tabs/`.

### HD-530 · 🟠 · Ô đổi tên phiên bản chỉ rộng 41 đến 100 px

- **Thiết kế** Bản sao chưa vẽ đổi tên phiên bản. P-F46 ca 9 đòi sửa tại chỗ; A24 mục 3 và mục 9 làm vậy với nhãn tab.
- **App** Hàng rộng 247 px, nhưng ô nằm chung dòng với hai nhãn và ⋯ nên chỉ nhận chỗ thừa:

  | Hàng | Ô |
  |---|---|
  | có «Đang viết» | 100 px |
  | có «Bản chính (tự động)» (lúc bản chính tự động là v1) | 41 px |
  | có cả hai nhãn | 83 px, thấy chừng 12 ký tự |

  Giống nhau ở 1.100 và 1.440 px. Tên «Viết lại cảnh cầu» (17 ký tự) cũng không thấy hết.
- **Hại** Gõ hay sửa một cái tên thường mà không đọc lại được.
- **Vì sao** `versions/VersionsPanel.svelte:573`: `flex: 1; min-inline-size: 0` trong `.head` (dòng 555) có `flex-wrap`, nên ô co về 0 trước khi nhãn xuống dòng.
- **Cách thấy lại** Cột Phiên bản, focus một hàng, F2.
- **Đề xuất** Ô chiếm trọn một dòng (`flex-basis: 100%`), nhãn và ⋯ xuống dòng dưới. Nên vào P-F95: ca 1d của phiếu đó sẽ tự mở ô này với chữ đã gõ.
- **Phiếu đã dựng** P-F46.

### HD-531 · 🟠 · So sánh rộng hơn tờ giấy: đầu khung và mép giấy lệch hẳn khỏi hai bản

- **Thiết kế** HTML dòng 390, 391, 520, 521: dải So sánh và hai bản trải hết bề ngang vùng viết; không có tờ giấy nào phía sau.
- **App** Khung đứng một mình vẫn vẽ tờ giấy 827 px ở giữa, còn So sánh bỏ giới hạn đó:

  | Cửa sổ | Đầu khung và tờ giấy | So sánh | Chìa ra mỗi bên |
  |---|---|---|---|
  | 1.100 | 827 px (giấy) | 836 px | 9 px bên trái, 0 bên phải |
  | 1.240 | 827 px | 976 px | 74 px |
  | 1.440 | 827 px | 1.176 px | khoảng 175 px |
  | 1.920 | 827 px | 1.656 px | khoảng 415 px |

  Tên khung và nút × nằm giữa trên một mảnh trắng, dưới đáy còn một dải trắng cao 16 px thò ra. Tối và Tương phản cao cũng vậy, Tương phản cao thấy rõ nhất vì có viền.
- **Vì sao** `studio-tabs/DocFrame.svelte:121` luôn dựng `.sheet` khi khung đứng một mình; `.body.comparing` (dòng 431) chỉ đổi lề.
- **Cách thấy lại** 1.440 × 900, hàng v1 › «So sánh».
- **Đề xuất** Khung có `compareWith` thì không dựng tờ giấy, đầu khung rộng bằng thân. P-F91 hàng 8 đã làm đúng việc này cho hồ sơ Wiki: thêm So sánh vào cùng hàng.
- **Phiếu đã dựng** P-F69 (So sánh ở tab riêng), P-F01 (tờ giấy).

### HD-532 · 🟡 · Phiên bản có tên: nút ⋯ rơi xuống một dòng riêng

- **Thiết kế** HTML dòng 290 đến 292, 528: mỗi hàng là tên, một dòng phụ, rồi hàng nút.
- **App** «v2 · Viết lại cảnh cầu» vừa là bản chính vừa đang viết: tên một dòng, hai nhãn một dòng, ⋯ một dòng riêng 24 px; hàng cao 176 px. Chỉ có một nhãn («v1 · Bản gửi chị Lam», «Bản chính») cũng vậy. Tên dài hai dòng: 244 px.
- **Hại** P-F69 đã thu để ba phiên bản đứng trọn trong 676 px; đặt tên vào là hết trọn.
- **Vì sao** `versions/VersionsPanel.svelte:563`, ⋯ là phần tử cuối của `.head` có `flex-wrap`.
- **Cách thấy lại** Tạo v2 tên «Viết lại cảnh cầu», gõ thêm vài chữ.
- **Đề xuất** Đặt ⋯ ở góc phải dòng tên, ngoài phần được xuống dòng. Sửa cùng HD-530.
- **Phiếu đã dựng** P-F69, P-F46.

### HD-533 · 🟡 · Khung bản cũ ở 1.440 px mất 130 đến 174 px cho đầu khung và lệnh

- **Thiết kế** HTML dòng 283, 522: đầu khung Phụ là một dòng (tên, «Chỉ đọc», nút đóng), chữ bắt đầu ngay dưới.
- **App** Khung Phụ 358 px: đầu khung 42 px (59 px khi phiên bản có tên, vì xuống hai dòng), rồi «So sánh với bản đang viết» (206 px) và «Viết bản mới từ đây…» (175 px) xếp hai dòng, 88 px. Kho chỉ đọc thêm câu lý do hai dòng, tổng 174 px. Chữ của bản cũ bắt đầu thấp hơn chữ bên khung Chính 30 px dù khung Chính còn có tên Chương cỡ lớn.
- **Không tính là lệch** Việc có một hàng lệnh dưới đầu khung (Chỗ lệch của P-F46); ở đây là hàng đó thành hai, ba dòng.
- **Cách thấy lại** 1.440 × 900, hàng v1 › «Mở ở khung Phụ».
- **Đề xuất** Hai lệnh chung một dòng với nhãn ngắn hơn («So với bản đang viết», «Viết bản mới…») và đệm hẹp như ở cột; lý do chỉ đọc đưa vào chú giải vì dải trên đầu trang đã nói. Phần đầu khung hai dòng đã có P-F91 ca 1d.
- **Phiếu đã dựng** P-F46.

### HD-534 · 🟡 · Bản cũ dàn đoạn khác bản đang viết đứng ngay cạnh

- **Thiết kế** HTML dòng 280 đến 282: `.paper` và `.paper.ro` chung một kiểu đoạn, chỉ khác nền.
- **App** Cùng một bài, hai khung cạnh nhau, cùng phông và cỡ 18,5 px:

  | | Khung Chính | Bản cũ |
  |---|---|---|
  | Thụt đầu dòng | 25,9 px | 0 |
  | Khoảng giữa hai đoạn | 8 px | 20 px |

- **Hại** Bài cũ trông thưa và dài hơn, lời thoại và đoạn kể khó dò ngang; kiểu thụt dòng tác giả chọn không theo sang.
- **Vì sao** `versions/VersionPane.svelte:208` và dòng 251 tự đặt lề, không dùng `--writing-indent` như `app/src/lib/editor/DocEditor.svelte:187` và dòng 192.
- **Cách thấy lại** Như HD-533, bài có từ ba đoạn.
- **Đề xuất** Khung bản cũ đứng một mình dùng thụt dòng và khoảng cách của vùng viết. So sánh giữ khoảng cách nay có, vì cần chỗ cho nhãn «Sửa».
- **Phiếu đã dựng** P-B82, P-F46.

### HD-535 · 🟡 · Tương phản cao: chữ khác trong đoạn «Sửa» không còn dấu gì

- **Thiết kế** HTML dòng 284 (`.paper .add`): chữ khác được tô. P-F46 ca 8: tô đúng phần chữ khác ở hai bên.
- **App** Đổi «gợn» thành «BẬC» trong một đoạn dài: ở năm chủ đề thì chữ đó có nền và gạch; ở Tương phản cao thì không nền, không gạch, `box-shadow: none`, `text-decoration: none`. Đoạn chỉ còn nhãn «Sửa», tác giả phải tự dò.
- **Vì sao** `versions/VersionPane.svelte:258` đến 269 gạch chân bằng `box-shadow`; Tương phản cao bỏ bóng và thay màu nền.
- **Cách thấy lại** Giả lập `forced-colors: active`, đổi một chữ trong một đoạn, mở So sánh.
- **Đề xuất** Khi `forced-colors`, `del`, `ins` dùng `outline` hoặc nền `Highlight`. Nên vào P-F42 cùng HD-415.
- **Phiếu đã dựng** P-F46 (ca 8).

## Đã khớp

- **Thanh trạng thái:** tạo v2 ghi «v2 · bản chính là v1», gõ xong ghi «v2 · bản chính»; đặt bản chính, «Viết bản này» cũng đổi đúng.
- **Khung bản cũ:** 1.440 px còn 284 px chữ (thiết kế khoảng 280), 1.920 px 492 px; một thanh cuộn. 1.100 px mở ở tab mới, không hỏi.
- **So sánh:** mỗi bản 374 đến 784 px chữ, một thanh cuộn mỗi bản; tô đúng «gợn», «BẬC»; → đi hết 3 / 3 rồi đứng yên.
- **Hộp:** Tạo phiên bản mở với focus ở ô đầu, Đặt làm bản chính ở nút chính, Khôi phục ở «Hủy»; Esc ở hộp Tạo trả focus về nút. Chữ hai ô tên và câu «v1 giữ nguyên như bây giờ…» đúng ca 11.
- **Đóng So sánh:** focus về «Mở ở khung Phụ» của đúng hàng, ở cả ba cỡ.
- **Bản chính và chỗ viết:** đặt v1 làm bản chính, thông báo «Bản chính là v1. Bạn vẫn đang viết v2.»; mở lại Chương có dải với «Mở v2», «Viết bản này».
- **24 giờ qua:** giờ, số tiếng chênh, «Vài phút gần nhất (4)» kèm giây; thẳng hàng ở bề rộng mặc định.
- **Đã đăng:** hàng có «Đã đăng 01/01»; mở từ cột và từ Tiến độ ra đúng chữ đã đăng, khung ghi «v1 · đã đăng 01/01».
- **Kho chỉ đọc:** nút ghi mờ, vẫn mở được bản cũ. Lỗi đọc mốc có Thử lại.
- **Nợ hình P-F46:** đã xem đủ các chỗ liệt kê, trừ sáu chủ đề của toàn màn và 1.100 px của dải báo. Lệch ở HD-529, 530, 532, 533, 535, còn lại khớp.
- **Nợ hình P-E95:** nhóm «24 giờ qua» khớp kiểu «Các mốc» ở Sáng; chưa xem ở Tối và Tương phản cao.

## Đã có phiếu hoặc đã chốt, không ghi

- **Gõ ngay sau Enter ở hộp Tạo phiên bản:** hộp đóng trước khi con trỏ về bài. Chạy một mình thì hở khoảng 10 ms, rơi một dấu cách; lúc máy bận (ba trang cùng chạy) rơi 14 ký tự. P-F95 ca 1 giữ hộp mở tới khi ghi xong nên khoảng này hết; đề nghị thêm đúng ca gõ ngay này.
- Khối lỗi trong khung bản cũ có bóng: P-F42 (HD-302). Ô đổi tên chưa chờ lưu khi rời màn: P-F95 ca 4c. «Giữ mốc này»: P-G86.
- So sánh có hai nút đóng: P-F69 đã hỏi TL (câu 2).

## Ghi chú cho TL về công cụ chọn màn

`ra_soat.toml` dòng 169 ghi `#/p/versions, #/p/version-compare`. Địa chỉ đầu chỉ chạy trong ray Soạn thảo, mở riêng thì báo lỗi `studioContext() needs provideStudio()`; địa chỉ sau không có. Đúng là `#/p/versions-sample`, `#/p/version-compare-sample`. Tác giả không tới được hai địa chỉ này nên không ghi thành mục.

## Mục cũ của màn này

- **Đã sửa ở P-F46, đã mở lại xem:** HD-411, HD-412, HD-413.
- **Đã sửa, còn một chỗ:** HD-414; tab bản cũ nay giữ đủ số bản, còn tab So sánh mở từ khung bản cũ: HD-529.
- **Còn:** HD-415, đo lại ở `72275fc2e`, mọi đoạn vẫn có viền trái 2 px đen. Chưa phiếu nào nhận; nên vào P-F42.
- **Sổ:** HD-525, HD-527, HD-528 TL đã nhận vào P-F54 (hàng 20b, 22, 20c), HD-526 vào P-K42 (hàng 7), theo phiếu trên `main`.
