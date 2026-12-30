<!-- Phần trường của một mục lớn hay mục nhỏ, và menu «+ Trường» (phiếu P-E31). -->
<script lang="ts">
  import { tick } from "svelte";
  import type { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import type { EditSession, FieldRow, NewField } from "./edit-session.svelte";
  import FieldDialog from "./FieldDialog.svelte";
  import { refIds } from "./live-profile";
  import LiveField from "./LiveField.svelte";

  interface Props {
    session: EditSession;
    // Mục chứa trường, và mục lớn của nó để chọn gợi ý.
    code: string;
    root: string;
    name: string;
    readOnly: boolean;
  }

  let { session, code, root, name, readOnly }: Props = $props();

  const NEW = "new";
  let host = $state<HTMLDivElement>();
  let creating = $state(false);

  const rows = $derived(session.rows.filter(({ section }) => section === code));
  const draft = $derived(session.profile.mode === "draft");

  const menu = $derived.by((): MenuItem[] => {
    const used = new Set(session.rows.map((row) => row.code));
    const free = session.definitions.filter(
      (item) => !item.hidden && !used.has(item.code),
    );
    const here = (section: string | null) => section === root;
    const suggested = [
      ...free
        .filter((item) => here(item.suggested_section))
        .map((item) => ({ id: `use:${item.code}`, label: item.name })),
      ...session.suggestions
        .filter((item) => here(item.section_code))
        .map((item) => ({ id: `suggest:${item.code}`, label: item.name })),
    ];
    const others = free
      .filter((item) => !here(item.suggested_section))
      .map((item) => ({ id: `use:${item.code}`, label: item.name }));
    const headed = (items: MenuItem[], heading: string) =>
      items.map((item, i) => (i === 0 ? { ...item, heading } : item));
    return [
      ...headed(suggested, t("wiki_edit.live.suggested")),
      ...headed(others, t("wiki_edit.live.existing")),
      {
        id: NEW,
        label: t("wiki_edit.live.new_field_menu"),
        separatorBefore: suggested.length + others.length > 0,
      },
    ];
  });

  function shownValue({ kind, cell }: FieldRow): string {
    if (kind === null) return t("wiki_edit.live.unreadable");
    if (kind !== "option" && kind !== "ref") return cell.value;
    return refIds(cell.value)
      .map((id) => session.labels.get(id) ?? id)
      .join(", ");
  }

  async function focusField(id: string | undefined): Promise<void> {
    if (!id) return;
    await tick();
    host
      ?.querySelector<HTMLElement>(
        `[data-field="${id}"] :is(input, button):enabled`,
      )
      ?.focus();
  }

  async function add(choice: string): Promise<void> {
    if (choice === NEW) {
      creating = true;
      return;
    }
    const wanted = choice.slice(choice.indexOf(":") + 1);
    if (choice.startsWith("suggest:")) {
      await focusField(await session.useSuggestion(code, wanted));
      return;
    }
    const definition = session.definitions.find((item) => item.code === wanted);
    if (definition) await focusField(session.addField(code, definition));
  }

  let created: string | undefined;
</script>

<div class="live" bind:this={host}>
  {#if draft}
    {#each rows.filter((row) => row.kind === null || row.cell.value.trim()) as row (row.attributeId)}
      <p class="value">
        <b>{t("wiki_edit.field_value", { field: row.name })}</b>
        {shownValue(row)}
        {row.unit ?? ""}
      </p>
    {/each}
  {:else}
    {#if rows.length > 0}
      <div class="fields">
        {#each rows as row (row.attributeId)}
          <LiveField {row} {session} {readOnly} />
        {/each}
      </div>
    {/if}
    {#if !readOnly}
      <div>
        <MenuButton
          label={t("wiki_edit.live.add_field_to", { section: name })}
          items={menu}
          variant="ghost"
          onselect={(choice: string) => void add(choice)}
        >
          {t("wiki_edit.live.add_field")}
        </MenuButton>
      </div>
    {/if}
  {/if}
</div>

{#if creating}
  <FieldDialog
    onsubmit={async (ops: PendingOp, field: NewField) => {
      created = await session.createField(ops, code, field);
    }}
    onclosed={(saved: boolean) => {
      creating = false;
      if (saved) void focusField(created);
      // Lượt mất phản hồi có thể đã tạo trường: đọc lại để «+ Trường» có nó.
      else void session.loadDefinitions();
    }}
  />
{/if}

<style>
  .live {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-3) var(--space-4);
  }

  .value {
    margin: 0;
    overflow-wrap: anywhere;
  }
</style>
