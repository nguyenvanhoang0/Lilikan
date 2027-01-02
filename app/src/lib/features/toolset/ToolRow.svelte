<!-- Một hàng mô-đun (phiếu P-B84; A22 mục 1 `.mrow`): biểu tượng, tên, mô tả, mức, công tắc. Bấm gì cũng chỉ mở
     xem trước; hàng luôn hiện giá trị đang áp. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Switch from "../../ui/basic/Switch.svelte";
  import { MODULE_ICONS } from "./icons";
  import { featureNames, modeName, moduleName, moduleNames } from "./labels";
  import type { ToolModule } from "./catalog";
  import {
    advancedPart,
    type Level,
    type ToolEdit,
    type ToolState,
  } from "./toolset";

  interface Props {
    module: ToolModule;
    state: ToolState;
    // Có mục riêng của phạm vi này.
    own: boolean;
    // Ở phạm vi Quyển: kết quả có khác Truyện không. Phạm vi khác thì không có.
    different?: boolean;
    // Mức đang xem trước. Nút chọn của trình duyệt tự lật khi bấm, nên phải đi qua giá trị này rồi mới về được.
    pending?: Level;
    readOnly: boolean;
    marked: boolean;
    // Công cụ không có lựa chọn riêng ở phạm vi này: theo cả Truyện hay cả Thư viện, kèm lối tới nơi đổi được.
    follows?: "story" | "library";
    onfollow?: () => void;
    onedit: (edit: ToolEdit) => void;
  }

  let {
    module,
    state,
    own,
    different,
    pending,
    readOnly,
    marked,
    follows,
    onfollow,
    onedit,
  }: Props = $props();

  const id = $props.id();
  const name = $derived(moduleName(module.id));
  const advanced = $derived(advancedPart(module));
  const levels = $derived([
    { value: "basic" as const, label: modeName("basic") },
    {
      value: "adv" as const,
      label: modeName("adv"),
      disabled: advanced !== "ready",
    },
  ]);
  const limit = $derived(
    advanced === "ready"
      ? undefined
      : t(
          advanced === "none"
            ? "toolset.row.basic_only"
            : "toolset.row.adv_waiting",
        ),
  );
</script>

<li
  class:marked
  class:off={state.mode === "off"}
  tabindex="-1"
  aria-labelledby={`${id}-name`}
  data-module={module.id}
>
  <span class="icon">
    <svg viewBox="0 0 24 24" aria-hidden="true">
      <path d={MODULE_ICONS[module.id]} />
    </svg>
  </span>
  <div class="text">
    <p class="name">
      <b id={`${id}-name`}>{name}</b>
      {#if follows}
        <span class="tag">{t(`toolset.row.by_${follows}`)}</span>
      {:else if different !== undefined}
        <span class="tag" class:different>
          {t(different ? "toolset.row.different" : "toolset.row.same")}
        </span>
      {:else if own}
        <span class="own">{t("toolset.row.own")}</span>
      {/if}
    </p>
    <p class="description">
      {#if state.missing.length > 0}
        {t(
          state.mode === "off" ? "toolset.row.blocked" : "toolset.row.missing",
          { roots: moduleNames(state.missing) },
        )}
      {:else}
        {t(`toolset.description.${module.id}`)}
        {#if limit}{limit}{/if}
      {/if}
    </p>
    {#if state.waiting.length > 0}
      <p class="description" data-waiting>
        {t("toolset.row.waiting", { names: featureNames(state.waiting) })}
      </p>
    {/if}
  </div>
  {#if follows}
    <div class="follows">
      <span data-mode>{modeName(state.mode)}</span>
      <Button
        label={t(
          follows === "story"
            ? "toolset.row.by_story_open"
            : state.mode === "off"
              ? "toolset.row.by_library_off"
              : "toolset.row.by_library_on",
        )}
        onclick={() => onfollow?.()}
      />
    </div>
  {:else}
    <fieldset disabled={readOnly}>
      {#if own}
        <Button
          label={t(
            different === undefined
              ? "toolset.row.reset"
              : "toolset.row.follow",
          )}
          onclick={() => onedit({ kind: "reset", module: module.id })}
        />
      {/if}
      {#if state.mode !== "off"}
        <span title={limit}>
          <SegmentedControl
            label={t("toolset.row.level", { name })}
            options={levels}
            value={pending ?? state.mode}
            onchange={(level: Level) =>
              onedit({ kind: "level", module: module.id, level })}
          />
        </span>
      {/if}
      <Switch
        label={name}
        hideLabel
        bind:checked={
          () => state.mode !== "off",
          (on) => onedit({ kind: "switch", module: module.id, on })
        }
      />
    </fieldset>
  {/if}
</li>

<style>
  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    box-sizing: border-box;
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .marked {
    background: var(--color-selected);
    box-shadow: inset var(--focus-ring-width) 0 0 var(--color-accent);
  }

  li:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  /* A22 `.mi`: ô 30 px bo góc, nền nhạt, biểu tượng 16 px. */
  .icon {
    --tile: 30px;
    display: grid;
    flex: none;
    place-items: center;
    inline-size: var(--tile);
    block-size: var(--tile);
    border-radius: var(--radius-control);
    background: var(--color-selected);
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .off .icon,
  .off b {
    color: var(--color-text-muted);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
  }

  p {
    margin: 0;
  }

  .name {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    column-gap: var(--space-2);
  }

  b {
    font-weight: var(--font-weight-strong);
  }

  .description {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  .tag {
    padding-inline: var(--space-2);
    border-radius: var(--radius-pill);
    background: var(--color-selected);
    font-size: var(--font-size-label);
    line-height: var(--line-height-secondary);
  }

  .different {
    font-weight: var(--font-weight-strong);
  }

  /* A10: dấu chấm của mục tự chỉnh. */
  .own {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    font-size: var(--font-size-label);
    line-height: var(--line-height-secondary);
  }

  .own::before {
    inline-size: var(--space-2);
    block-size: var(--space-2);
    border: var(--border-width) solid currentColor;
    border-radius: var(--radius-pill);
    background: var(--color-warm);
    content: "";
  }

  .follows {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2) var(--space-3);
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  fieldset {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2) var(--space-3);
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  /* Nút đoạn và công tắc không có hình mờ riêng khi cả nhóm bị tắt. */
  fieldset:disabled {
    opacity: 0.5;
  }
</style>
