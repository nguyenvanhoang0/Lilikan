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
    type StatusItem,
    type AppearanceValues,
  } from "./settings";

  interface Props {
    visibleRows?: readonly string[];
    // Mục của thanh trạng thái có nguồn số liệu; vắng là cả bộ.
    statusItems?: readonly StatusItem[];
    values: AppearanceValues;
    disabled: boolean;
    onchange: (values: AppearanceValues) => void;
  }

  let {
    statusItems = STATUS_ITEMS,
    visibleRows,
    values,
    disabled,
    onchange,
  }: Props = $props();

  const shown = (id: string) => !visibleRows || visibleRows.includes(id);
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

{#if shown("theme") || shown("scrollbar") || shown("nav_position")}<section
    class="block"
  >
    <h3>{text("block.theme")}</h3>
    {#if shown("theme")}<SettingRow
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
            set({
              theme: THEMES.find((theme) => theme === value) ?? values.theme,
            })}
        />
      </SettingRow>{/if}
    {#if shown("scrollbar")}{@render choice(
        "scrollbar",
        "scrollbar",
        SCROLLBARS,
        true,
      )}{/if}
    {#if shown("nav_position")}{@render choice(
        "nav_position",
        "navPosition",
        NAV_POSITIONS,
        false,
      )}{/if}
  </section>{/if}

{#if shown("library_view") || shown("page_size")}<section class="block">
    <h3>{text("block.library")}</h3>
    {#if shown("library_view")}{@render choice(
        "library_view",
        "libraryView",
        LIBRARY_VIEWS,
        true,
      )}{/if}
    {#if shown("page_size")}{@render choice(
        "page_size",
        "pageSize",
        PAGE_SIZES,
        false,
      )}{/if}
  </section>{/if}

{#if shown("status_items")}<section class="block">
    <h3>{text("block.status")}</h3>
    {#if shown("status_items")}<SettingRow
        id="status_items"
        label={text("status_items")}
        description={text("status_items.description")}
        explanation={text("status_items.explanation")}
        stacked
      >
        <div class="checks" role="group" aria-label={text("status_items")}>
          {#each statusItems as item (item)}
            <Checkbox
              label={text(`status_items.${item}`)}
              checked={values.statusItems[item]}
              {disabled}
              onchange={(checked: boolean) =>
                set({
                  statusItems: { ...values.statusItems, [item]: checked },
                })}
            />
          {/each}
        </div>
      </SettingRow>{/if}
  </section>{/if}

{#if shown("page_target") || shown("frame_gap")}<section class="block">
    <h3>{text("block.frames")}</h3>
    {#if shown("page_target")}{@render choice(
        "page_target",
        "pageTarget",
        PAGE_TARGETS,
        true,
      )}{/if}
    {#if shown("frame_gap")}{@render choice(
        "frame_gap",
        "frameGap",
        FRAME_GAPS,
        true,
      )}{/if}
  </section>{/if}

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
