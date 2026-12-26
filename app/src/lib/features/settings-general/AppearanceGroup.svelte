<!-- Nhóm Giao diện (A22 mục 2; hai khối Thanh trạng thái, Tab và khung soạn thảo lấy hàng từ A0). -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Checkbox from "../../ui/basic/Checkbox.svelte";
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { SCROLLBARS, THEMES } from "../../ui/token/appearance";
  import SettingRow from "./SettingRow.svelte";
  import {
    FRAME_GAPS,
    LIBRARY_VIEWS,
    NAV_POSITIONS,
    PAGE_SIZES,
    PAGE_TARGETS,
    STATUS_ITEMS,
    type AppearanceValues,
  } from "./settings";

  interface Props {
    values: AppearanceValues;
    disabled: boolean;
    onchange: (values: AppearanceValues) => void;
  }

  let { values, disabled, onchange }: Props = $props();

  type Choice =
    | "scrollbar"
    | "navPosition"
    | "libraryView"
    | "pageSize"
    | "pageTarget"
    | "frameGap";

  const set = (change: Partial<AppearanceValues>) =>
    onchange({ ...values, ...change });
  const text = (key: string) => t(`settings_general.look.${key}`);
</script>

{#snippet choice(
  id: string,
  field: Choice,
  options: readonly string[],
  explained: boolean,
)}
  <SettingRow
    {id}
    label={text(id)}
    description={text(`${id}.description`)}
    explanation={explained ? text(`${id}.explanation`) : undefined}
  >
    <div class:locked={disabled}>
      <SegmentedControl
        label={text(id)}
        options={options.map((value) => ({
          value,
          label: text(`${id}.${value}`),
          disabled,
        }))}
        value={values[field]}
        onchange={(value: string) => set({ [field]: value })}
      />
    </div>
  </SettingRow>
{/snippet}

<section class="block">
  <h3>{text("block.theme")}</h3>
  <SettingRow
    id="theme"
    label={text("theme")}
    description={text("theme.description")}
    explanation={text("theme.explanation")}
  >
    <Dropdown
      label={text("theme")}
      options={THEMES.map((value) => ({
        value,
        label: text(`theme.${value}`),
      }))}
      value={values.theme}
      {disabled}
      onchange={(value: string) =>
        set({ theme: THEMES.find((theme) => theme === value) ?? values.theme })}
    />
  </SettingRow>
  {@render choice("scrollbar", "scrollbar", SCROLLBARS, true)}
  {@render choice("nav_position", "navPosition", NAV_POSITIONS, false)}
</section>

<section class="block">
  <h3>{text("block.library")}</h3>
  {@render choice("library_view", "libraryView", LIBRARY_VIEWS, true)}
  {@render choice("page_size", "pageSize", PAGE_SIZES, false)}
</section>

<section class="block">
  <h3>{text("block.status")}</h3>
  <SettingRow
    id="status_items"
    label={text("status_items")}
    description={text("status_items.description")}
    explanation={text("status_items.explanation")}
    stacked
  >
    <div class="checks" role="group" aria-label={text("status_items")}>
      {#each STATUS_ITEMS as item (item)}
        <Checkbox
          label={text(`status_items.${item}`)}
          checked={values.statusItems[item]}
          {disabled}
          onchange={(checked: boolean) =>
            set({ statusItems: { ...values.statusItems, [item]: checked } })}
        />
      {/each}
    </div>
  </SettingRow>
</section>

<section class="block">
  <h3>{text("block.frames")}</h3>
  {@render choice("page_target", "pageTarget", PAGE_TARGETS, true)}
  {@render choice("frame_gap", "frameGap", FRAME_GAPS, true)}
</section>

<style>
  /* `SegmentedControl` chung khóa cả nhóm mà lựa chọn đang chọn vẫn đậm; mờ theo A22 `.seg`. */
  .locked {
    opacity: 0.45;
  }

  .checks {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
  }
</style>
