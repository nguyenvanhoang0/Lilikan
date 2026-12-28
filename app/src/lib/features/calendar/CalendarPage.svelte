<!--
  Bộ lịch của Truyện ở mức Cơ bản (phiếu P-E22; A25 mục 1, A16 mục 1–2): làn lịch, con trỏ và bảng sửa. Màn chỉ
  nhận dữ liệu và hàm xử lý; `onedit` trả lỗi theo ô như `input.invalid` của lõi, danh sách rỗng là đã lưu.
-->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import type { ViewState } from "../../shell/view-state";
  import ViewStateNotice from "../../shell/ViewStateNotice.svelte";
  import type { FieldError } from "../../types/gen/FieldError";
  import Button from "../../ui/basic/Button.svelte";
  import LoadingState from "../../ui/basic/LoadingState.svelte";
  import {
    canWrite,
    type BasicEdit,
    type CalendarItem,
    type CursorPoint,
    type Position,
    type TemplateCode,
  } from "./calendar";
  import CalendarEditor from "./CalendarEditor.svelte";
  import CalendarLanes from "./CalendarLanes.svelte";
  import CursorPanel from "./CursorPanel.svelte";
  import TemplateCards from "./TemplateCards.svelte";

  interface Props {
    story: string;
    // `null` khi Truyện chưa có lịch.
    calendar: CalendarItem | null;
    // Các vị trí con trỏ đi qua, theo thời gian thế giới.
    points: readonly CursorPoint[];
    // Cảnh con trỏ đứng lúc mở màn.
    start: string;
    situation: ViewState;
    // Thời điểm đọc theo lịch; `null` khi chưa tính được.
    read: (calendar: CalendarItem, point: CursorPoint) => Position | null;
    example: (code: TemplateCode, point: CursorPoint) => Position | null;
    onedit: (edit: BasicEdit) => readonly FieldError[];
    oncreate: (code: TemplateCode) => void;
    onrebuild: (code: TemplateCode) => void;
    onback: () => void;
  }

  let {
    story,
    calendar,
    points,
    start,
    situation,
    read,
    example,
    onedit,
    oncreate,
    onrebuild,
    onback,
  }: Props = $props();

  let picked = $state<number | null>(null);
  let editor = $state<{ open(): void }>();

  const cursor = $derived(
    picked ??
      Math.max(
        0,
        points.findIndex(({ scene_id }) => scene_id === start),
      ),
  );
  const point = $derived(points[cursor]);
  const writable = $derived(canWrite(situation));
  // Mức Cơ bản có một lịch; làn và con trỏ nhận danh sách để thêm lịch sau này không phải dựng lại.
  const calendars = $derived(calendar ? [calendar] : []);

  async function create(code: TemplateCode): Promise<void> {
    oncreate(code);
    await tick();
    editor?.open();
  }
</script>

<div class="page" data-calendar>
  <header>
    <div>
      <p class="crumb">{t("calendar.crumb", { story })}</p>
      <h1>{t("calendar.title")}</h1>
    </div>
    <Button label={t("calendar.back")} onclick={onback} />
  </header>
  <ViewStateNotice state={situation} />

  {#if situation === "loading"}
    <LoadingState />
  {:else if situation === "off"}
    <section class="box" data-calendar-off>
      <h2>{t("calendar.off.title")}</h2>
      <p>{t("calendar.off.text")}</p>
    </section>
  {:else if calendar}
    <CalendarLanes
      {calendars}
      {points}
      {cursor}
      {read}
      onmove={(index: number) => (picked = index)}
      onopen={() => editor?.open()}
    />
    <CursorPanel
      {calendars}
      {point}
      {read}
      hasPrevious={cursor > 0}
      hasNext={cursor < points.length - 1}
      onstep={(by: -1 | 1) => (picked = cursor + by)}
    />
    <CalendarEditor
      bind:this={editor}
      {calendar}
      {point}
      {writable}
      {example}
      {onedit}
      {onrebuild}
    />
  {:else}
    <section class="box" data-calendar-first>
      <h2>{t("calendar.first.title")}</h2>
      <p>{t("calendar.first.text")}</p>
      <TemplateCards
        label={t("calendar.first.templates")}
        {point}
        {example}
        disabled={!writable}
        onpick={(code: TemplateCode) => void create(code)}
      />
    </section>
  {/if}
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    box-sizing: border-box;
    max-inline-size: var(--content-max-width);
    margin-inline: auto;
    padding: var(--space-5) var(--space-6);
  }

  header {
    display: flex;
    align-items: end;
    justify-content: space-between;
    gap: var(--space-4);
  }

  h1,
  h2,
  p {
    margin: 0;
  }

  h1 {
    font-size: calc(var(--font-size-heading) + var(--space-2));
    line-height: var(--space-6);
  }

  h2 {
    font-size: var(--font-size-heading);
    line-height: var(--line-height-heading);
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .box {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding: var(--space-4);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-panel);
    background: var(--color-paper);
  }
</style>
