<!-- Logo chính thức «Lili gáy sách» (A29, quyết định A1.2 #113, phiếu P-B92).
     Một nơi duy nhất giữ hai bản vẽ: bản đủ (khung 64) cho cỡ trên 24 px,
     bản nhỏ (khung 16, luôn vẽ đúng 16 × 16 px) cho cỡ từ 24 px trở xuống. -->
<script lang="ts">
  interface Props {
    size: number;
  }

  let { size }: Props = $props();

  const FULL_SPINES =
    "M10 9h6a2 2 0 0 1 2 2v42a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2V11a2 2 0 0 1 2-2ZM23 25h6a2 2 0 0 1 2 2v26a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2V27a2 2 0 0 1 2-2ZM36 9h6a2 2 0 0 1 2 2v42a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2V11a2 2 0 0 1 2-2ZM49 25h6a2 2 0 0 1 2 2v26a2 2 0 0 1-2 2h-6a2 2 0 0 1-2-2V27a2 2 0 0 1 2-2Z";
  const FULL_DOTS =
    "M20.5 14.5a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0-11 0ZM46.5 14.5a5.5 5.5 0 1 0 11 0a5.5 5.5 0 1 0-11 0Z";
  const SMALL_SPINES = "M1 2h2v12H1ZM5 6h2v8H5ZM9 2h2v12H9ZM13 6h2v8h-2Z";
  const SMALL_DOTS = "M5 2h2v2H5ZM13 2h2v2h-2Z";

  // Bản nhỏ luôn vẽ đúng 16 × 16 px để nét 2 px nằm trọn trên điểm ảnh.
  const small = $derived(size <= 24);
  const renderedSize = $derived(small ? 16 : size);
  const viewBox = $derived(small ? "0 0 16 16" : "0 0 64 64");
  const spines = $derived(small ? SMALL_SPINES : FULL_SPINES);
  const dots = $derived(small ? SMALL_DOTS : FULL_DOTS);
</script>

<svg
  class="logo-mark"
  width={renderedSize}
  height={renderedSize}
  {viewBox}
  aria-hidden="true"
>
  <path class="spines" d={spines} />
  <path class="dots" d={dots} />
</svg>

<style>
  .logo-mark {
    flex: none;
    display: block;
  }

  .spines {
    fill: currentColor;
  }

  .dots {
    fill: var(--logo-dot, var(--color-logo-dot));
  }

  /* Tương phản của Windows: chấm cùng màu gáy, kể cả hai màn Sự cố để Windows tự ép màu chữ. */
  @media (forced-colors: active) {
    .dots {
      fill: currentColor;
    }
  }
</style>
