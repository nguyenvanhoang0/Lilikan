<!-- Ảnh đọc từ kho, phủ kín phần tử cha có `position: relative` (phiếu P-B58). Chưa có ảnh, đọc lỗi hoặc không giải
     mã được thì hiện `children` (bìa mặc định). `lazy` chỉ đọc khi vào tầm nhìn và thu hồi khi ra khỏi. -->
<script lang="ts">
  import type { Snippet } from "svelte";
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
    children?: Snippet;
  }

  let {
    assetId,
    read,
    mime,
    alt = "",
    fit = "cover",
    lazy = false,
    children,
  }: Props = $props();

  let host = $state<HTMLElement>();
  let visible = $state(false);
  let url = $state<string | null>(null);
  let decoded = $state(false);

  $effect(() => {
    if (!lazy || !host) return;
    const observer = new IntersectionObserver((entries) => {
      visible = entries.at(-1)?.isIntersecting ?? false;
    });
    observer.observe(host);
    return () => observer.disconnect();
  });

  $effect(() => {
    if (assetId === null || (lazy && !visible)) return;
    const abort = new AbortController();
    let created: string | undefined;
    read(assetId, mime, abort.signal).then(
      (blob) => {
        if (abort.signal.aborted) return;
        created = URL.createObjectURL(blob);
        url = created;
      },
      // Ảnh không đọc được không chặn trang: giữ bìa mặc định.
      () => undefined,
    );
    return () => {
      abort.abort();
      url = null;
      decoded = false;
      if (created !== undefined) URL.revokeObjectURL(created);
    };
  });
</script>

{#if !decoded}{@render children?.()}{/if}
<span class="stored-image" class:filled={fit === "cover"} bind:this={host}>
  {#if url !== null}
    <img
      src={url}
      {alt}
      hidden={!decoded}
      draggable="false"
      onload={() => (decoded = true)}
      onerror={() => (decoded = false)}
    />
  {/if}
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
