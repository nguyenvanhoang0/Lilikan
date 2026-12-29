<!--
  Trục thời gian thế giới (phiếu P-E23; A16 mục 4): chấm theo giờ đầu, số trong chấm là thứ tự kể, thanh tới giờ cuối.
  Tự giữ vị trí nhìn thay vì cuộn gốc: ở tỉ lệ thật, phóng tới từng phút thì trục dài hơn bề rộng tối đa của trình
  duyệt. Chỉ vẽ phần đang thấy, cộng chấm đang giữ điểm dừng Tab.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { timeText } from "./labels";
  import {
    DAY,
    DOT_SLOT,
    axisPoints,
    axisStops,
    spanOf,
    unitAt,
    type AxisStop,
    type CalendarView,
    type WorldScene,
  } from "./world-time";

  interface Props {
    scenes: readonly WorldScene[];
    calendars: readonly CalendarView[];
    // Cách hiện giờ: thời gian thế giới hoặc ID của một lịch.
    method: string;
    // Khoảng cách theo tỉ lệ thật; sai là đều.
    scaled: boolean;
    onopen: (sceneId: string) => void;
  }

  let { scenes, calendars, method, scaled, onopen }: Props = $props();

  // Hình học của trục, tính bằng px như A16 mục 4.
  const HEIGHT = 200;
  const ROW = 38;
  const BASE = 32;
  const SIDE = 84;
  const EVEN_STEP = 120;
  // Phóng hết cỡ thì hai cảnh cách một phút vẫn tách nhau (lớn hơn DOT_SLOT).
  const MAX_SCALE = { even: 320, scaled: 40 };
  const ZOOM_STEP = 2;
  const DRAG_START = 4;
  // Bề ngang ước lượng của một chữ ở cỡ nhãn, và khe giữa hai nhãn.
  const LETTER = 6.6;
  const LABEL_GAP = 10;

  type Stop = AxisStop<WorldScene>;

  // Một nút trên trục: một cảnh, hoặc một chấm gộp.
  interface Target {
    readonly key: string;
    readonly stop: Stop;
    readonly scene: WorldScene | null;
    // Tầng trong chồng cảnh cùng phút, 0 nằm trên trục.
    readonly row: number;
    readonly big: boolean;
  }

  const id = $props.id();
  let area = $state<HTMLElement>();
  let width = $state(0);
  let zoom = $state<number | null>(null);
  let wantedLeft = $state(0);
  let wantedTop = $state(0);
  let activeId = $state<string | null>(null);
  let dragging = $state(false);

  const endOf = (scene: WorldScene) => scene.result?.minute ?? null;
  const points = $derived(axisPoints(scenes, scaled));
  const span = $derived(spanOf(scenes, points, scaled, endOf));
  const fit = $derived(span > 0 ? Math.max(1, width - 2 * SIDE) / span : 1);
  const least = $derived(scaled ? fit : Math.min(fit, EVEN_STEP));
  const most = $derived(
    Math.max(least, scaled ? MAX_SCALE.scaled : MAX_SCALE.even),
  );
  const scale = $derived(
    Math.min(most, Math.max(least, zoom ?? (scaled ? fit : EVEN_STEP))),
  );
  const maxLeft = $derived(Math.max(0, span * scale + 2 * SIDE - width));
  const left = $derived(Math.min(maxLeft, Math.max(0, wantedLeft)));

  const stops = $derived(axisStops(points, scale));
  const targets = $derived.by(() => {
    const list: Target[] = [];
    let day: number | null = null;
    for (const stop of stops) {
      const big = Math.floor(stop.from / DAY) !== day;
      day = Math.floor(stop.to / DAY);
      const shown = stop.merged ? [null] : stop.scenes;
      shown.forEach((scene, row) =>
        list.push({
          key: scene?.scene_id ?? stop.scenes[0]?.scene_id ?? "",
          stop,
          scene,
          row,
          big: big && row === 0,
        }),
      );
    }
    return list;
  });
  // Cảnh nào nằm ở nút nào, kể cả cảnh trong chấm gộp.
  const indexOf = $derived(
    new Map(
      targets.flatMap((target, index) =>
        (target.scene ? [target.scene] : target.stop.scenes).map(
          (scene) => [scene.scene_id, index] as const,
        ),
      ),
    ),
  );
  const activeIndex = $derived(indexOf.get(activeId ?? "") ?? 0);

  const tallest = $derived(
    targets.reduce((most, target) => Math.max(most, target.row), 0),
  );
  const maxTop = $derived(Math.max(0, (tallest + 1) * ROW + BASE - HEIGHT));
  const top = $derived(Math.min(maxTop, Math.max(0, wantedTop)));

  const xOf = (unit: number) => SIDE + unit * scale - left;
  const yOf = (row: number) => HEIGHT - BASE - row * ROW + top;

  const visible = $derived(
    targets.filter((target, index) => {
      const x = xOf(target.stop.unit);
      const y = yOf(target.row);
      const seen =
        x > -DOT_SLOT &&
        x < width + DOT_SLOT &&
        y > -DOT_SLOT &&
        y < HEIGHT + DOT_SLOT;
      return seen || index === activeIndex;
    }),
  );

  const bars = $derived(
    targets.flatMap(({ scene, stop, row, key }) => {
      const end = scene && endOf(scene);
      if (typeof end !== "number" || end <= stop.from) return [];
      const from = Math.max(-DOT_SLOT, xOf(stop.unit));
      const to = Math.min(width + DOT_SLOT, xOf(unitAt(points, end, scaled)));
      return to - from >= 2
        ? [{ key, from, size: to - from, row, inferred: !scene?.end }]
        : [];
    }),
  );

  // Chọn chỗ ghi chữ một lần cho cả trục, theo vị trí chưa trừ phần đã kéo, nên kéo không làm chữ nhấp nháy. Nhãn
  // chạm nhãn đứng trước thì bỏ.
  const labels = $derived.by(() => {
    const ends = { day: -Infinity, time: -Infinity };
    const fitted = (line: "day" | "time", text: string, x: number) => {
      const half = (text.length * LETTER) / 2;
      if (!text || x - half < ends[line]) return "";
      ends[line] = x + half + LABEL_GAP;
      return text;
    };
    return targets
      .filter(({ row }) => row === 0)
      .map(({ stop, big }) => {
        const text = timeText(stop.from, method, calendars);
        const x = stop.unit * scale;
        const time = stop.merged
          ? t("world_time.axis.count", { count: stop.scenes.length })
          : text.time;
        return {
          stop,
          day: fitted("day", big ? text.day : "", x),
          time: fitted("time", time, x),
        };
      });
  });
  const visibleLabels = $derived(
    labels.filter(({ stop, day, time }) => {
      const x = xOf(stop.unit);
      return (day || time) && x > -2 * SIDE && x < width + 2 * SIDE;
    }),
  );

  $effect(() => {
    // Đổi cách chia khoảng thì xem lại từ đầu trục.
    void scaled;
    zoom = null;
    wantedLeft = 0;
  });

  function zoomBy(factor: number, at = width / 2): void {
    const unit = (left + at - SIDE) / scale;
    const next = Math.min(most, Math.max(least, scale * factor));
    zoom = next;
    wantedLeft = SIDE + unit * next - at;
  }

  // Kéo khung nhìn vừa đủ để thấy trọn một nút.
  function reveal(target: Target): void {
    const x = xOf(target.stop.unit);
    if (x < SIDE) wantedLeft = left + x - SIDE;
    else if (x > width - SIDE) wantedLeft = left + x - (width - SIDE);
    const y = yOf(target.row);
    if (y < ROW) wantedTop = top + ROW - y;
    else if (y > HEIGHT - BASE) wantedTop = top + HEIGHT - BASE - y;
  }

  async function goTo(index: number): Promise<void> {
    const target = targets[index];
    if (!target) return;
    activeId = target.key;
    reveal(target);
    await tick();
    area?.ownerDocument
      .getElementById(`${id}-${target.key}`)
      ?.focus({ preventScroll: true });
  }

  // Nơi mở hộp gọi khi nút đã mở nó không còn: đưa focus tới chấm của cảnh.
  export function focusScene(sceneId: string): boolean {
    const index = indexOf.get(sceneId);
    if (index === undefined) return false;
    void goTo(index);
    return true;
  }

  function split(stop: Stop): void {
    const next = Math.min(
      most,
      ((width - 2 * SIDE) * 0.8) / (stop.lastUnit - stop.unit),
    );
    zoom = next;
    wantedLeft = stop.unit * next;
    void tick().then(() =>
      goTo(indexOf.get(stop.scenes[0]?.scene_id ?? "") ?? 0),
    );
  }

  function press(target: Target): void {
    activeId = target.key;
    if (target.scene) onopen(target.scene.scene_id);
    else split(target.stop);
  }

  function onkeydown(event: KeyboardEvent): void {
    const next = {
      ArrowLeft: activeIndex - 1,
      ArrowRight: activeIndex + 1,
      Home: 0,
      End: targets.length - 1,
    }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    void goTo(Math.min(targets.length - 1, Math.max(0, next)));
  }

  function onfocusin(event: FocusEvent): void {
    const target = targets.find(
      ({ key }) => `${id}-${key}` === (event.target as HTMLElement).id,
    );
    if (!target) return;
    activeId = target.key;
    // Đang nhấn chuột thì trục đứng yên: chấm trượt đi thì lượt thả không rơi vào nó và không mở được hộp.
    if (!grab) reveal(target);
  }

  function onwheel(event: WheelEvent): void {
    const across = event.shiftKey ? event.deltaY || event.deltaX : event.deltaX;
    if (event.ctrlKey) {
      const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
      zoomBy(
        event.deltaY < 0 ? ZOOM_STEP : 1 / ZOOM_STEP,
        event.clientX - box.left,
      );
    } else if (across) wantedLeft = left + across;
    // Cuộn dọc thường để trang cuộn.
    else return;
    event.preventDefault();
  }

  let grab: { x: number; y: number; left: number; top: number } | null = null;

  function onpointerdown(event: PointerEvent): void {
    if (event.button !== 0) return;
    grab = { x: event.clientX, y: event.clientY, left, top };
  }

  function onpointermove(event: PointerEvent): void {
    if (!grab) return;
    const dx = event.clientX - grab.x;
    const dy = event.clientY - grab.y;
    if (!dragging) {
      if (Math.hypot(dx, dy) < DRAG_START) return;
      dragging = true;
      // Giữ con trỏ ở trục, nên lượt bấm sinh ra khi thả chuột không rơi vào chấm và không mở hộp.
      (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    }
    wantedLeft = grab.left - dx;
    wantedTop = grab.top + dy;
  }

  // Nghe ở cửa sổ: nhấn ở trục rồi thả ở ngoài thì lượt nhấn cũng phải kết thúc.
  function release(): void {
    grab = null;
    dragging = false;
  }

  function describe({ scene, stop }: Target): string {
    const full = (minute: number) => timeText(minute, method, calendars).full;
    if (!scene)
      return t("world_time.axis.cluster", {
        count: stop.scenes.length,
        from: full(stop.from),
        to: full(stop.to),
      });
    const label = t("world_time.axis.dot", {
      no: scene.narrative_no ?? t("world_time.axis.planned"),
      title: scene.title,
      time: full(stop.from),
    });
    return stop.scenes.length > 1
      ? t("world_time.axis.same", { label, count: stop.scenes.length - 1 })
      : label;
  }
</script>

<svelte:window onpointerup={release} onpointercancel={release} />

<div class="axis">
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    bind:this={area}
    class="area"
    class:dragging
    role="group"
    aria-label={t("world_time.axis.label")}
    data-axis
    data-scale={scale}
    bind:clientWidth={width}
    style:block-size={`${HEIGHT}px`}
    {onkeydown}
    {onfocusin}
    {onwheel}
    {onpointerdown}
    {onpointermove}
  >
    <div class="line" style:inset-block-start={`${yOf(0)}px`}></div>
    {#each bars as bar (bar.key)}
      <div
        class="bar"
        class:inferred={bar.inferred}
        data-bar={bar.key}
        style:inset-inline-start={`${bar.from}px`}
        style:inset-block-start={`${yOf(bar.row)}px`}
        style:inline-size={`${bar.size}px`}
      ></div>
    {/each}
    {#each visible as target (target.key)}
      <button
        id={`${id}-${target.key}`}
        type="button"
        class="dot"
        class:big={target.big}
        class:merged={!target.scene}
        class:planned={target.scene?.planned}
        data-dot={target.key}
        tabindex={target === targets[activeIndex] ? 0 : -1}
        aria-label={describe(target)}
        title={describe(target)}
        style:inset-inline-start={`${xOf(target.stop.unit)}px`}
        style:inset-block-start={`${yOf(target.row)}px`}
        onclick={() => press(target)}
      >
        {target.scene
          ? (target.scene.narrative_no ?? t("world_time.axis.planned_mark"))
          : target.stop.scenes.length}
      </button>
    {/each}
  </div>
  <div class="labels" aria-hidden="true" data-axis-labels>
    {#each visibleLabels as label (label.stop.from)}
      <div style:inset-inline-start={`${xOf(label.stop.unit)}px`}>
        <span>{label.time}</span>
        <b>{label.day}</b>
      </div>
    {/each}
  </div>
  <div class="zoom">
    <Button
      label={t("world_time.axis.zoom_out")}
      disabled={scale <= least}
      onclick={() => zoomBy(1 / ZOOM_STEP)}
    />
    <Button
      label={t("world_time.axis.zoom_in")}
      disabled={scale >= most}
      onclick={() => zoomBy(ZOOM_STEP)}
    />
  </div>
</div>

<style>
  .axis {
    border-radius: var(--radius-control);
    background: var(--color-bg);
  }

  /* `clip` chứ không `hidden`: trình duyệt không tự cuộn vùng này khi một chấm ngoài khung nhận focus. */
  .area,
  .labels {
    position: relative;
    overflow: clip;
  }

  .area {
    cursor: grab;
    touch-action: none;
    user-select: none;
  }

  .dragging,
  .dragging .dot {
    cursor: grabbing;
  }

  .line {
    position: absolute;
    inset-inline: 0;
    border-block-start: var(--border-width) solid var(--color-line);
  }

  .bar {
    position: absolute;
    block-size: var(--space-1);
    border-radius: var(--radius-pill);
    background: var(--color-accent);
    transform: translateY(-50%);
  }

  .bar.inferred {
    opacity: 0.45;
  }

  .dot {
    position: absolute;
    display: grid;
    place-items: center;
    inline-size: 26px;
    block-size: 26px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: var(--color-accent);
    color: var(--color-on-accent);
    font: inherit;
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    font-variant-numeric: tabular-nums;
    line-height: 1;
    transform: translate(-50%, -50%);
    box-shadow: 0 0 0 var(--focus-ring-width) var(--color-bg);
    cursor: pointer;
  }

  .dot.big {
    inline-size: var(--space-6);
    block-size: var(--space-6);
  }

  .dot.merged {
    border-radius: var(--radius-control);
  }

  .dot.planned {
    border: var(--focus-ring-width) dashed var(--color-accent);
    background: var(--color-paper);
    color: var(--color-accent);
  }

  .dot:focus-visible {
    z-index: 1;
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }

  .labels {
    block-size: calc(2 * var(--line-height-secondary) + var(--space-2));
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-secondary);
  }

  .labels div {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
    white-space: nowrap;
    transform: translateX(-50%);
  }

  .labels span {
    min-block-size: var(--line-height-secondary);
  }

  .labels b {
    color: var(--color-text);
    font-weight: var(--font-weight-strong);
  }

  .zoom {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
    padding: 0 var(--space-3) var(--space-3);
  }
</style>
