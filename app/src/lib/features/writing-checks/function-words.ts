// Hư từ không tính là từ lặp (phiếu P-B98). Danh sách ngắn, viết chữ thường, dạng NFC.
import type { CheckLanguage } from "./limits";
import { wordKey } from "./tokens";

const VI = `và là của có không một những các cho đã đang sẽ được bị với thì mà ở trong ngoài trên dưới ra vào lên
xuống đi lại này kia đó ấy nọ như khi để từ đến tới về cũng vẫn còn chỉ rất quá lắm rồi nữa nếu vì nên hay hoặc
nhưng cái con chiếc bà ông cô anh chị em cha mẹ cháu nó họ tôi mình cậu chú bác hắn ta chúng gì ai đâu sao nào bao
nhiêu mấy thế vậy à ạ ơi nhé nhỉ chứ đừng hãy phải theo bằng qua sau trước giữa bên cùng tại do bởi tuy dù mỗi mọi
từng lúc hơn nhất chưa chẳng đều vừa mới thôi nhau việc sự nàng chàng gã lão thị y mụ ả ngài ngươi thầy dì cụ mợ
thím tao mày`;

const EN = `the a an and or but of to in on at by for with from as is are was were be been being am do does did have
has had will would can could shall should may might must not no nor so if then than that this these those there here it
its he him his she her hers they them their theirs we us our ours i me my mine you your yours who whom whose which what
when where why how up down out off into onto over under again just only too very all any some each both i'm i'd i've
i'll it's he's she's he'd she'd they'd we'd you'd that's there's don't didn't doesn't isn't wasn't weren't can't
couldn't wouldn't won't hadn't hasn't haven't`;

const setOf = (list: string): ReadonlySet<string> =>
  new Set(list.split(/\s+/).map(wordKey));

export const FUNCTION_WORDS: Record<CheckLanguage, ReadonlySet<string>> = {
  vi: setOf(VI),
  en: setOf(EN),
};
