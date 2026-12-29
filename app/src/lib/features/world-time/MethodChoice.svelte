<!-- Chọn thời gian thế giới hoặc một lịch (phiếu P-E23): tới 3 lựa chọn dùng nút đoạn, nhiều hơn dùng dropdown. Không
     có lịch nào thì không vẽ, để `tl.cal` tắt không còn dấu vết của lịch. -->
<script lang="ts">
  import SegmentedControl from "../../ui/basic/SegmentedControl.svelte";
  import { usesDropdown } from "../../ui/overlay/choice";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { methodOptions } from "./labels";
  import type { CalendarView } from "./world-time";

  interface Props {
    label: string;
    calendars: readonly CalendarView[];
    value: string;
    disabled?: boolean;
    onchange: (value: string) => void;
  }

  let { label, calendars, value, disabled = false, onchange }: Props = $props();

  const options = $derived(
    methodOptions(calendars).map((option) => ({ ...option, disabled })),
  );
</script>

{#if usesDropdown(options.length)}
  <Dropdown {label} {options} {value} {disabled} {onchange} />
{:else if options.length > 1}
  <div class="choice">
    <span aria-hidden="true">{label}</span>
    <SegmentedControl {label} {options} {value} {onchange} />
  </div>
{/if}

<style>
  .choice {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  span {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }
</style>
