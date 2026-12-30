<!--
  Biểu tượng nét của khung cửa sổ và dải tab: thu nhỏ, phóng to, thu gọn, đóng, thêm. Cả năm hình lấp đầy cùng
  một ô vuông, cùng tâm, cùng độ dày nét. Hình vẽ theo điểm ảnh thật của màn hình (nhân tỉ lệ Windows rồi làm
  tròn), nên nét ngang, dọc không nhòe ở 125 % và 150 %. Màu theo chữ của nút; tên do nút đặt.
-->
<script lang="ts">
  import { devicePixelRatio } from "svelte/reactivity/window";

  interface Props {
    shape: "minimize" | "maximize" | "restore" | "close" | "plus";
    // Cạnh ô vuông, tính bằng px của trang; làm tròn tới điểm ảnh gần nhất.
    size?: number;
  }

  let { shape, size = 10 }: Props = $props();

  const STROKE = 1.3;
  const RADIUS = 1.5;

  const scale = $derived(devicePixelRatio.current ?? 1);
  const stroke = $derived(Math.max(1, Math.round(STROKE * scale)));
  // Ô và nét cùng chẵn hoặc cùng lẻ: nét đi qua tâm vẫn trùng điểm ảnh.
  const box = $derived(stroke + 2 * Math.round((size * scale - stroke) / 2));
  const near = $derived(stroke / 2);
  const far = $derived(box - near);
  const middle = $derived(box / 2);
  const radius = $derived(RADIUS * scale);
  // Hai ô chồng của «Thu gọn» lệch nhau chừng một phần tư ô, không ít hơn nét cộng một điểm trống.
  const shift = $derived(Math.max(stroke + 1, Math.round(box / 4)));
</script>

<svg
  viewBox="0 0 {box} {box}"
  style:inline-size="{box / scale}px"
  style:block-size="{box / scale}px"
  stroke-width={stroke}
  aria-hidden="true"
>
  {#if shape === "minimize"}
    <path d="M{near} {middle}H{far}" />
  {:else if shape === "maximize"}
    <rect
      x={near}
      y={near}
      width={far - near}
      height={far - near}
      rx={radius}
    />
  {:else if shape === "restore"}
    <rect
      x={near}
      y={near + shift}
      width={far - near - shift}
      height={far - near - shift}
      rx={radius}
    />
    <path
      d="M{near + shift} {near + shift}V{near +
        radius}a{radius} {radius} 0 0 1 {radius} -{radius}H{far -
        radius}a{radius} {radius} 0 0 1 {radius} {radius}V{far -
        shift -
        radius}a{radius} {radius} 0 0 1 -{radius} {radius}"
    />
  {:else if shape === "close"}
    <path d="M{near} {near}L{far} {far}M{far} {near}L{near} {far}" />
  {:else}
    <path d="M{near} {middle}H{far}M{middle} {near}V{far}" />
  {/if}
</svg>

<style>
  svg {
    position: relative;
    display: block;
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
