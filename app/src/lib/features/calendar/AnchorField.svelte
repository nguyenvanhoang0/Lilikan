<!-- Vị trí neo của lịch: ngày, giờ, phút của thời gian thế giới (phiếu P-E22). Ba ô đi cùng nhau nên chỉ ghi khi bấm
     «Đặt neo» hay Enter, không ghi lúc rời từng ô. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import { fromDayTime, readNumber, toDayTime } from "./calendar";
  import EditField from "./EditField.svelte";
  import { showNumber, worldTime } from "./labels";

  interface Props {
    anchor: number;
    // Phút thế giới tại con trỏ.
    cursor: number;
    writable: boolean;
    // Trả câu lỗi khi lõi từ chối.
    onsave: (anchor: number) => string | null;
  }

  let { anchor, cursor, writable, onsave }: Props = $props();

  type Part = "day" | "hour" | "minute";
  const PARTS: readonly Part[] = ["day", "hour", "minute"];
  const LAST: Record<Part, number> = { day: Infinity, hour: 23, minute: 59 };

  function textOf(worldMin: number) {
    const { before, day, hour, minute } = toDayTime(worldMin);
    return {
      before,
      day: showNumber(day),
      hour: showNumber(hour),
      minute: showNumber(minute),
    };
  }

  // Giữ riêng con số, để đổi phần khác của lịch (ví dụ tên) không xóa chữ đang gõ ở đây.
  const current = $derived(anchor);
  const saved = $derived(textOf(current));
  // Neo đổi (lưu xong, hoàn tác) thì ô theo giá trị mới.
  let draft = $derived(saved);
  let messages = $derived.by<Partial<Record<Part, string>>>(() => {
    void current;
    return {};
  });

  const changed = $derived(
    draft.before !== saved.before ||
      PARTS.some((part) => draft[part] !== saved[part]),
  );

  function reset(): void {
    draft = saved;
    messages = {};
  }

  function submit(): void {
    if (!changed) return;
    const values = { day: 0, hour: 0, minute: 0 };
    const found: typeof messages = {};
    for (const part of PARTS) {
      const value = readNumber(draft[part]);
      const first = part === "day" && !draft.before ? 1 : 0;
      if (
        value === null ||
        !Number.isInteger(value) ||
        value < first ||
        value > LAST[part]
      )
        found[part] = t(
          first === 1
            ? "calendar.anchor.error.day"
            : part === "day"
              ? "calendar.anchor.error.day_before"
              : `calendar.anchor.error.${part}`,
        );
      else values[part] = value;
    }
    if (Object.keys(found).length > 0) {
      messages = found;
      return;
    }
    const next = fromDayTime({ before: draft.before, ...values });
    if (next === anchor) {
      reset();
      return;
    }
    const refused = onsave(next);
    messages = refused ? { day: refused } : {};
  }
</script>

<p>{t("calendar.anchor.current", { time: worldTime(anchor) })}</p>
<div class="fields" role="group" aria-label={t("calendar.anchor.title")}>
  {#each PARTS as part (part)}
    <div class="part">
      <span aria-hidden="true">{t(`calendar.anchor.${part}`)}</span>
      <EditField
        label={t(`calendar.anchor.${part}`)}
        size="number"
        text={draft[part]}
        message={messages[part]}
        disabled={!writable}
        oninput={(text: string) => {
          draft = { ...draft, [part]: text };
          messages = { ...messages, [part]: undefined };
        }}
        oncommit={(byEnter: boolean) => {
          if (byEnter) submit();
        }}
        oncancel={reset}
      />
    </div>
  {/each}
  <Checkbox
    label={t("calendar.anchor.before")}
    checked={draft.before}
    disabled={!writable}
    onchange={(before: boolean) => {
      draft = { ...draft, before };
      messages = {};
    }}
  />
</div>
<div class="actions">
  <Button
    label={t("calendar.anchor.save")}
    disabled={!writable || !changed}
    onclick={submit}
  />
  <Button
    label={t("calendar.anchor.from_cursor")}
    disabled={!writable || cursor === anchor}
    onclick={() => {
      const refused = onsave(cursor);
      messages = refused ? { day: refused } : {};
    }}
  />
</div>
<small>{t("calendar.anchor.hint")}</small>

<style>
  p {
    margin: 0;
  }

  .fields,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: start;
    gap: var(--space-2) var(--space-4);
  }

  .part {
    display: flex;
    gap: var(--space-2);
    max-inline-size: calc(var(--space-6) * 7);
  }

  .part > span {
    line-height: var(--control-height);
  }

  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
