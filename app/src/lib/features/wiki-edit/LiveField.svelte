<!-- Một ô trường theo kiểu (phiếu P-E31). Chữ, số, ngày lưu khi rời ô; lựa chọn và hồ sơ lưu ngay khi chọn. -->
<script lang="ts">
  import { untrack } from "svelte";
  import type { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import type { EditSession, FieldRow } from "./edit-session.svelte";
  import { refIds, refValue } from "./live-profile";
  import NameDialog from "./NameDialog.svelte";
  import type { PickableProfile } from "./profile";
  import ProfilePicker from "./ProfilePicker.svelte";

  interface Props {
    row: FieldRow;
    session: EditSession;
    readOnly: boolean;
  }

  let { row, session, readOnly }: Props = $props();

  // Giá trị của mục «Thêm lựa chọn…», không trùng ID nào.
  const ADD_OPTION = "add";
  const id = $props.id();
  const cell = $derived(row.cell);
  const label = $derived(
    row.unit
      ? t("wiki_edit.live.field_with_unit", { field: row.name, unit: row.unit })
      : row.name,
  );
  let host = $state<HTMLDivElement>();
  let naming = $state(false);
  let picking = $state(false);
  let candidates = $state.raw<readonly PickableProfile[]>([]);

  $effect(() => {
    if (row.kind !== "option") return;
    untrack(() => {
      if (!session.options.has(row.code)) void session.loadOptions(row.code);
    });
  });

  const choices = $derived.by(() => {
    const listed = session.options.get(row.code) ?? [];
    const { value } = cell;
    return [
      { value: "", label: t("wiki_edit.live.no_choice") },
      // Lựa chọn đã ẩn vẫn hiện ở hồ sơ đang dùng nó.
      ...(value && !listed.some((item) => item.id === value)
        ? [{ value, label: session.labels.get(value) ?? value }]
        : []),
      ...listed.map((item) => ({ value: item.id, label: item.name })),
      { value: ADD_OPTION, label: t("wiki_edit.live.add_option") },
    ];
  });

  function choose(value: string): void {
    if (value === ADD_OPTION) {
      naming = true;
      return;
    }
    set(value);
  }

  function set(value: string): void {
    cell.value = value;
    void cell.flush();
  }

  async function openPicker(): Promise<void> {
    try {
      const targets = await session.targets();
      candidates = targets.map((target) => ({
        id: target.id,
        title: target.title,
        other_names: target.other_names.map(({ text }) => text),
      }));
      picking = true;
    } catch (error) {
      session.report(error, () => void openPicker());
    }
  }

  function unlink(target: string): void {
    set(refValue(refIds(cell.value).filter((other) => other !== target)));
    // Nút vừa bấm biến mất: về nút thêm.
    host?.querySelector<HTMLElement>(".links > :last-child button")?.focus();
  }
</script>

<div
  class="field"
  role="group"
  aria-label={label}
  data-field={row.attributeId}
  bind:this={host}
  onfocusout={() => cell.commit()}
>
  {#if row.kind === null}
    <span class="label">{label}</span>
    <span class="none">{t("wiki_edit.live.unreadable")}</span>
  {:else if row.kind === "option"}
    <span class="label">{label}</span>
    <Dropdown
      {label}
      options={choices}
      variant="field"
      disabled={readOnly}
      bind:value={() => cell.value, choose}
    />
  {:else if row.kind === "ref"}
    <span class="label" id={`${id}-label`}>{label}</span>
    <ul class="links" aria-labelledby={`${id}-label`}>
      {#each refIds(cell.value) as target (target)}
        {@const name = session.labels.get(target) ?? target}
        <li class="link">
          <span>{name}</span>
          <button
            type="button"
            disabled={readOnly}
            aria-label={t("wiki_edit.live.unlink", { name })}
            onclick={() => unlink(target)}
          >
            <span aria-hidden="true">×</span>
          </button>
        </li>
      {/each}
      <li>
        <Button
          label={t("wiki_edit.live.link")}
          disabled={readOnly}
          onclick={() => void openPicker()}
        />
      </li>
    </ul>
  {:else}
    <TextField
      {label}
      disabled={readOnly}
      error={cell.problem?.text}
      bind:value={cell.value}
    />
  {/if}
  {#if cell.problem && (row.kind === "option" || row.kind === "ref")}
    <p class="error" role="alert">{cell.problem.text}</p>
  {/if}
  {#if cell.problem?.retry}
    <div>
      <Button
        label={t("shell.vault.retry")}
        onclick={() => void cell.flush()}
      />
    </div>
  {/if}
</div>

{#if naming}
  <NameDialog
    title={t("wiki_edit.live.option_title", { field: row.name })}
    label={t("wiki_edit.live.option_name")}
    confirm={t("wiki_edit.live.add_confirm")}
    onsubmit={(ops: PendingOp, name: string) =>
      session.addOption(ops, row, name)}
    onclosed={(saved: boolean) => {
      naming = false;
      // Lượt mất phản hồi có thể đã tạo lựa chọn.
      if (!saved) void session.loadOptions(row.code);
    }}
  />
{/if}

{#if row.kind === "ref"}
  <ProfilePicker
    bind:open={picking}
    title={t("wiki_edit.live.link_title", { field: row.name })}
    profiles={candidates.filter(
      ({ id: target }) => !refIds(cell.value).includes(target),
    )}
    onpick={(target: PickableProfile) => {
      session.labels.set(target.id, target.title);
      set(refValue([...refIds(cell.value), target.id]));
    }}
  />
{/if}

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  .label {
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    line-height: var(--line-height-label);
  }

  .none {
    color: var(--color-text-muted);
  }

  .links {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .link {
    display: inline-flex;
    align-items: center;
    min-inline-size: 0;
    padding-inline-start: var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    overflow-wrap: anywhere;
  }

  .link button {
    flex: none;
    min-inline-size: var(--space-5);
    min-block-size: var(--space-5);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text-muted);
    font: inherit;
    cursor: pointer;
  }

  .link button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .link button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .error {
    margin: 0;
    color: var(--color-error);
    font-size: var(--font-size-secondary);
  }
</style>
