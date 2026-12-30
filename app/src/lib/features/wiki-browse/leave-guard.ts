// Hỏi trước khi rời trang hồ sơ mới (phiếu P-B66, chủ dự án chốt 23/12); chép từ `wiki-edit/` vì `RG-06`. Dùng sự
// kiện `navigate` vì nó đến trước khi địa chỉ đổi và hủy được; `hashchange` đến sau, khi vỏ app đã thay màn.

const pathOf = (url: string): string => new URL(url).hash.split("?")[0] ?? "";

// `blocks` nói lúc này có phải hỏi không; `ask` nhận hàm đi tiếp. Trả hàm gỡ.
export function guardRoute(
  { navigation, location }: Window,
  blocks: () => boolean,
  ask: (proceed: () => void) => void,
): () => void {
  let passing = false;

  function follow(event: NavigateEvent): void {
    const { url, key } = event.destination;
    // Chỉ đổi tham số thì vẫn ở trang này. Lùi, Tiến liền hai lần không qua thao tác nào thì trình duyệt không
    // cho hủy lần sau.
    if (passing || !event.cancelable || pathOf(url) === pathOf(location.href))
      return;
    if (!event.destination.sameDocument || !blocks()) return;
    event.preventDefault();
    const back = event.navigationType === "traverse";
    ask(() => {
      passing = true;
      if (back) navigation.traverseTo(key);
      else location.hash = new URL(url).hash;
    });
  }

  navigation.addEventListener("navigate", follow);
  return () => navigation.removeEventListener("navigate", follow);
}
