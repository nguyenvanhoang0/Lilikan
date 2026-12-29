//! Danh sách từ và bộ sinh số của kho giả. Cùng hạt giống cho cùng chữ trên mọi máy.

/// Xếp theo tần suất giảm dần, không lặp khi viết thường. Từ hay gặp đứng đầu; tên riêng và
/// tiếng Anh nằm rải ở phần giữa và cuối.
const WORDS: &str = "
và là của có không một người những được trong cho đã với ở tôi anh cô này khi ra đó mình lại đến
như thì vào mà cũng đi nói còn về chỉ nhìn từ biết rồi nhưng ông làm sẽ bà lên nhà hai phải ta
nó con ngày em nào nhiều sau trên thấy rất các gì trước hơn xuống tay mắt lúc nghe qua năm để
vẫn thế nên cả đang bên nghĩ quá đầu ngồi chưa lòng trời nước tiếng muốn đứng mới đường hỏi mặt
hết nữa bị đêm giờ cái đây thôi chuyện hay cùng theo việc tới giữa kia mẹ cha bước lấy vì đâu
nếu ngoài khác gió sao lần bao mỗi trẻ già câu lời đẹp mưa sông núi biển rừng đất lửa ánh sáng
tối chiều sớm mùa xuân hạ thu đông hoa lá cây cỏ đồng ruộng làng phố chợ quán đò thuyền sóng cát
đá Hạnh Minh Lan Dũng Nguyễn Trần Lê Phượng Tuấn Quyên Hà Nội Huế trăng mây nắng sương khói bụi
hương vị ngọt đắng cay mặn chua nóng lạnh ấm mát buồn vui giận thương nhớ yêu ghét sợ lo mong
chờ đợi tin ngờ hy vọng thất tim máu thịt xương da tóc môi mũi tai cổ vai lưng ngực bụng chân
gối ngón móng áo vá quần khăn nón giày dép vải lụa kim đỏ xanh vàng trắng đen tím nâu xám hồng cơm
gạo cá tôm rau canh bánh trà rượu muối mật ớt tỏi hành gừng nghệ bàn ghế giường tủ cửa sổ tường
mái hiên sân vườn giếng cổng rào bếp nồi chén bát đũa đèn dầu nến gương lược hộp rương sách vở
giấy bút mực thư chữ trang chương truyện thơ vua quan lính tướng gươm giáo cung tên khiên ngựa
voi thành lũy trống chiêng cờ ấn trận giặc quân binh thắng thua chết sống thề nguyền hẹn ước
phản bội trung nghĩa email laptop online deadline video website chapter wifi podcast marketing
mở đóng cầm nắm buông kéo đẩy ném bắt giữ thả trao nhận gửi tìm mất gặp chia ly chạy nhảy bò
trườn leo trèo bơi lội lặn bay rơi ngã nằm ngủ thức dậy mơ mộng khóc cười hát ru gọi thét la
thầm im lặng vang ngân rung động lay nhanh chậm dài ngắn cao thấp rộng hẹp sâu nông dày mỏng
nặng nhẹ cứng mềm sắc cùn cũ lành rách sạch bẩn khô ướt đầy vơi kín hở thẳng cong tròn vuông méo
ba bốn sáu bảy tám chín mười trăm nghìn triệu nửa đôi vài mấy từng thầy trò bạn chồng vợ chị cậu
dì chú bác cháu dâu rể họ hàng xóm giềng nghề thợ mộc rèn dệt gốm đúc xây cày cấy gặt hái săn
lưới chài buôn bán bệnh thuốc đau ốm khỏe yếu mệt lả sốt ho vết thẹo sẹo băng kiêng cữ chùa đình
miếu am chuông mõ kinh kệ sư tăng phật thần thánh ma quỷ hồn phách ngõ ngách hẻm dốc đèo suối
thác ghềnh vực hang bãi bờ bến cồn vịnh đảo chó mèo gà vịt lợn trâu dê chim én cò quạ rắn ếch nhái
ong bướm kiến dế ve quê xứ sở miền vùng cõi gian thuở xưa nay mai kiếp đời phận duyên nợ ngẫm
ngợi suy tính toan lường đắn đo ngập ngừng lưỡng lự quyết liệt dứt khoát rưng khuất khuỷu
nghiêng nghiệt nguệch ngoạc khúc khuỷnh thuỗn loạng choạng chuếnh choáng quyển nhuộm nhuyễn
thuyết luyến tuyệt nguyệt khuyết huyền truyền khuyên chuyền luống cuống
";

/// Cụm được gài vào ít bản văn. Bốn từ đều có trong danh sách để từng từ vẫn hay gặp.
pub const RARE_PHRASE: [&str; 4] = ["trăng", "khuyết", "bến", "cũ"];
/// Từ không có trong danh sách; một từ cho truy vấn rỗng, một từ đánh dấu lượt lưu.
pub const ABSENT_WORD: &str = "quỳnh";
pub const SAVE_MARK: &str = "ghimốc";

/// SplitMix64: vài dòng, chỉ dùng phép số nguyên nên không lệch giữa các hệ điều hành.
pub struct Random(u64);

impl Random {
    /// Mỗi bản văn có dòng số riêng, nên chữ của bản thứ n không phụ thuộc cách chia Truyện.
    pub fn for_doc(seed: u64, doc: usize) -> Self {
        let mut random = Self(seed ^ (doc as u64).wrapping_mul(0xA076_1D64_78BD_642F));
        random.next();
        random
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        mixed ^ (mixed >> 31)
    }

    /// Số trong `[low, high]`.
    pub fn between(&mut self, low: usize, high: usize) -> usize {
        low + (self.next() % (high - low + 1) as u64) as usize
    }
}

/// Danh sách từ kèm trọng số cộng dồn.
pub struct Vocabulary {
    words: Vec<&'static str>,
    cumulative: Vec<u64>,
}

impl Vocabulary {
    /// Tần suất theo Zipf–Mandelbrot 1/(hạng + 8): từ đầu bảng chiếm khoảng 3% số từ.
    pub fn new() -> Self {
        let words: Vec<_> = WORDS.split_whitespace().collect();
        let mut total = 0;
        let cumulative = (0..words.len() as u64)
            .map(|rank| {
                total += 1_000_000_000 / (rank + 9);
                total
            })
            .collect();
        Self { words, cumulative }
    }

    pub fn words(&self) -> &[&'static str] {
        &self.words
    }

    pub fn pick(&self, random: &mut Random) -> &'static str {
        let total = self.cumulative[self.cumulative.len() - 1];
        let point = random.next() % total;
        self.words[self.cumulative.partition_point(|&sum| sum <= point)]
    }
}
