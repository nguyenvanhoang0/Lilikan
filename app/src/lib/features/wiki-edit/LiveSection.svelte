<!-- Nội dung một mục lớn trên kho thật (phiếu P-E31): trường, rồi các mục nhỏ. Bài viết của mục thuộc P-E53. -->
<script lang="ts">
  import { tick } from "svelte";
  import type { PendingOp } from "../../bridge/pending-op";
  import { t } from "../../i18n/translate";
  import type { WikiProfileSection } from "../../types/gen/WikiProfileSection";
  import Button from "../../ui/basic/Button.svelte";
  import type { MenuItem } from "../../ui/overlay/menu";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import DroppedLine from "./DroppedLine.svelte";
  import type { EditSession } from "./edit-session.svelte";
  import LiveFields from "./LiveFields.svelte";
  import { childrenOf } from "./live-profile";
  import NameDialog from "./NameDialog.svelte";
  import { moveItems, moveStep } from "./section-move";

  interface Props {
    session: EditSession;
    code: string;
    name: string;
    readOnly: boolean;
  }

  let { session, code, name, readOnly }: Props = $props();

  const id = $props.id();
  let host = $state<HTMLDivElement>();
  let adding = $state(false);
  let renaming = $state.raw<WikiProfileSection>();

  const section = $derived(
    session.read.sections.find((entry) => entry.code === code),
  );
  const children = $derived(childrenOf(session.read, code));
  const shown = $derived(children.filter((child) => !child.hidden));
  const dropped = $derived(children.filter((child) => child.hidden));
  const nameOf = (child: WikiProfileSection) => child.name ?? child.code;

  const commands = (index: number): MenuItem[] => [
    {
      id: "rename",
      label: t("wiki_edit.live.rename_child"),
      disabled: readOnly,
    },
    ...moveItems(shown.map(nameOf), index, readOnly),
    {
      id: "drop",
      label: t("wiki_edit.remove_section"),
      disabled: readOnly,
      separatorBefore: true,
    },
  ];

  async function focusOn(selector: string): Promise<void> {
    await tick();
    host?.querySelector<HTMLElement>(selector)?.focus();
  }

  async function run(
    command: string,
    child: WikiProfileSection,
  ): Promise<void> {
    const step = moveStep(command);
    if (command === "rename") renaming = child;
    else if (step) await session.move(child.code, step);
    else {
      await session.setChildHidden(child.code, true);
      await focusOn(`[data-dropped="${child.code}"] button`);
    }
  }

  async function restore(child: string): Promise<void> {
    await session.setChildHidden(child, false);
    await focusOn(`[data-child="${child}"] h3`);
  }
</script>

<div class="body" bind:this={host}>
  {#if session.profile.mode === "draft" && !section?.body}
    <p class="hint">{t("wiki_edit.live.no_body")}</p>
  {/if}
  <LiveFields {session} {code} root={code} {name} {readOnly} />
  {#each shown as child, index (child.code)}
    <section
      class="child"
      data-child={child.code}
      aria-labelledby={`${id}-${child.code}`}
    >
      <header>
        <h3 id={`${id}-${child.code}`} tabindex="-1">{nameOf(child)}</h3>
        <MenuButton
          label={t("wiki_edit.section_menu", { section: nameOf(child) })}
          items={commands(index)}
          variant="quiet"
          onselect={(command: string) => void run(command, child)}
        >
          <span aria-hidden="true">⋯</span>
        </MenuButton>
      </header>
      <LiveFields
        {session}
        code={child.code}
        root={code}
        name={nameOf(child)}
        {readOnly}
      />
    </section>
  {/each}
  {#if dropped.length > 0}
    <DroppedLine
      entries={dropped.map((child) => ({
        code: child.code,
        name: nameOf(child),
      }))}
      {readOnly}
      onshow={(child: string) => void restore(child)}
    />
  {/if}
  {#if !readOnly}
    <div data-add-child>
      <Button
        label={t("wiki_edit.live.add_child")}
        onclick={() => (adding = true)}
      />
    </div>
  {/if}
</div>

{#if adding}
  <NameDialog
    title={t("wiki_edit.live.child_title", { section: name })}
    label={t("wiki_edit.live.child_name")}
    confirm={t("wiki_edit.live.add_confirm")}
    onsubmit={(ops: PendingOp, next: string) =>
      session.createChild(ops, code, next)}
    onclosed={(saved: boolean) => {
      adding = false;
      if (saved) void focusOn("[data-child]:last-of-type h3");
      else session.refresh();
    }}
  />
{/if}
{#if renaming}
  {@const { code: child, name: before } = renaming}
  <NameDialog
    title={t("wiki_edit.live.rename_title", { section: before ?? child })}
    label={t("wiki_edit.live.child_name")}
    confirm={t("wiki_edit.live.rename_confirm")}
    initial={before ?? ""}
    onsubmit={(ops: PendingOp, next: string) =>
      session.renameChild(ops, child, next)}
    onclosed={(saved: boolean) => {
      renaming = undefined;
      if (!saved) session.refresh();
    }}
  />
{/if}

<style>
  .body,
  .child {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .child {
    padding-block-start: var(--space-2);
    border-block-start: var(--border-width) solid var(--color-line);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  h3 {
    flex: 1;
    min-inline-size: 0;
    margin: 0;
    overflow-wrap: anywhere;
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-strong);
    outline-offset: var(--focus-ring-width);
  }

  .hint {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
</style>
