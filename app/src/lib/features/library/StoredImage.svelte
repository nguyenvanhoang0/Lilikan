<!-- Ảnh đọc từ kho, phủ kín phần tử cha có `position: relative` (phiếu P-B58). Chưa có ảnh, đọc lỗi hoặc không giải
     mã được thì hiện `children` (bìa mặc định). `lazy` chỉ đọc khi vào tầm nhìn và thu hồi khi ra khỏi. Đổi ảnh thì
     thay một lượt, không thoáng bìa mặc định (phiếu P-E79). -->
<script lang="ts">
  import { onDestroy, untrack, type Snippet } from "svelte";
  import { CoverMemory } from "./cover-memory";
  import type { ReadImage } from "./serial-reader";

  interface Props {
    assetId: string | null;
    read: ReadImage;
    mime?: string;
    // Đã qua t(); trống khi tên đã có ở phần tử cha.
    alt?: string;
    // `cover` cắt giữa theo khung; `contain` thấy trọn ảnh.
    fit?: "cover" | "contain";
    lazy?: boolean;
    // Bìa nhớ trong phiên; không truyền thì thu hồi ảnh ngay khi khung đóng.
    covers?: CoverMemory;
    children?: Snippet;
  }

  let {
    assetId,
    read,
    mime,
    alt = "",
    fit = "cover",
    lazy = false,
    covers,
    children,
  }: Props = $props();

  interface Layer {
    readonly assetId: string;
    readonly url: string;
  }

  let host = $state<HTMLElement>();
  // `undefined` tới khi trình duyệt báo lần đầu.
  let visible = $state<boolean>();
  // Ảnh đang hiện, và ảnh thay nó còn đang giải mã. Ảnh cũ ở lại tới khi ảnh mới vẽ được (phiếu P-E79).
  let current = $state.raw<Layer | null>(null);
  let next = $state.raw<Layer | null>(null);
  const layers = $derived(
    [current, next].filter((layer): layer is Layer => layer !== null),
  );

  // Màn không nhớ bìa thì mỗi khung giữ URL riêng. Đọc một lần: khung thuộc kho mở lúc nó được dựng.
  const memory = untrack(() => covers) ?? new CoverMemory();

  $effect(() => {
    if (!lazy || !host) return;
    const observer = new IntersectionObserver((entries) => {
      visible = entries.at(-1)?.isIntersecting ?? false;
    });
    observer.observe(host);
    return () => observer.disconnect();
  });

  // Theo giá trị, để đọc lại Truyện mà vẫn ảnh cũ thì không đọc lại ảnh.
  const wanted = $derived(lazy && visible === false ? null : assetId);
  const type = $derived(mime);

  function release(layer: Layer | null, keep = false): void {
    if (layer) memory.release(layer.assetId, keep);
  }

  function clear(): void {
    release(current);
    current = null;
  }

  // Trước khi vẽ, để bìa đã nhớ có mặt ngay ở khung hình đầu.
  $effect.pre(() => {
    const id = wanted;
    const kind = type;
    const seen = !lazy || visible === true;
    return untrack(() => {
      if (next !== null && next.assetId !== id) {
        release(next);
        next = null;
      }
      if (id === null) return clear();
      if (current?.assetId === id || next !== null) return;
      const known = memory.acquire(id);
      if (known !== null) {
        next = { assetId: id, url: known };
        return;
      }
      if (!seen) return;
      const abort = new AbortController();
      read(id, kind, abort.signal).then(
        (blob) => {
          if (abort.signal.aborted) return;
          next = { assetId: id, url: memory.add(id, blob) };
        },
        // Ảnh không đọc được không chặn trang: về bìa mặc định.
        () => {
          if (!abort.signal.aborted) clear();
        },
      );
      return () => abort.abort();
    });
  });

  // Chỉ bộ nhớ chung mới giữ ảnh sau khi khung đóng; bộ nhớ riêng đi cùng khung nên phải thu hồi hết.
  onDestroy(() => {
    const keep = covers !== undefined;
    release(current, keep);
    release(next, keep);
  });

  function decoded(layer: Layer): void {
    if (layer !== next) return;
    release(current);
    current = layer;
    next = null;
  }

  function broken(layer: Layer): void {
    if (layer === next) {
      release(next);
      next = null;
    }
    clear();
  }

  // Ảnh đã nhớ có thể sẵn sàng ngay lúc gắn vào trang, trước khi `load` tới.
  const attached = (layer: Layer) => (image: HTMLImageElement) => {
    if (image.complete && image.naturalWidth > 0) untrack(() => decoded(layer));
  };
</script>

{#if current === null}{@render children?.()}{/if}
<span class="stored-image" class:filled={fit === "cover"} bind:this={host}>
  {#each layers as layer (layer)}
    <img
      src={layer.url}
      {alt}
      decoding="sync"
      hidden={layer !== current}
      draggable="false"
      onload={() => decoded(layer)}
      onerror={() => broken(layer)}
      {@attach attached(layer)}
    />
  {/each}
</span>

<style>
  .stored-image {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: inherit;
    pointer-events: none;
    overflow: hidden;
  }

  img {
    display: block;
    max-inline-size: 100%;
    max-block-size: 100%;
    pointer-events: auto;
  }

  img[hidden] {
    display: none;
  }

  .filled img {
    inline-size: 100%;
    block-size: 100%;
    object-fit: cover;
  }
</style>
