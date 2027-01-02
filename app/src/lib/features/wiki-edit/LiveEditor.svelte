<!-- Trang soạn trên kho thật (phiếu P-E31): nối `ProfileEditor` với phiên soạn, và hỏi khi rời trang mà còn chữ chưa
     lưu được. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "../../i18n/translate";
  import ToolOffNotice from "../../shell/ToolOffNotice.svelte";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import {
    registerPendingSave,
    type SaveOutcome,
  } from "../../workspace/pending-saves";
  import type { EditSession } from "./edit-session.svelte";
  import { sectionEntries } from "./live-profile";
  import LiveSection from "./LiveSection.svelte";
  import type { ProfileEdit, WikiSectionEntry } from "./profile";
  import ProfileEditor from "./ProfileEditor.svelte";

  interface Props {
    session: EditSession;
    // `wiki.time` đang bật ở nơi chứa hồ sơ.
    timed: boolean;
    wikiOn: boolean;
    readOnly: boolean;
    startSection?: string;
    onback: () => void;
  }

  let { session, timed, wikiOn, readOnly, startSection, onback }: Props =
    $props();

  const STATUS = "status";
  const off = $derived(!wikiOn || session.off);
  const locked = $derived(readOnly || off || session.read.archived);
  const { summary } = $derived(session);
  const sections = $derived(
    sectionEntries(session.read, session.profile.sections, (code, name) =>
      code === STATUS && timed
        ? t("wiki_edit.live.status_at_mark")
        : (name ?? code),
    ),
  );
  const types = $derived(
    session.read.types
      .filter(
        ({ code, hidden }) => !hidden || session.profile.types.includes(code),
      )
      .map(({ code, name }) => ({ type_code: code, name })),
  );

  let host = $state<HTMLDivElement>();
  let asking = $state(false);
  let unsaved = $state<string[]>([]);
  let answer: ((leave: boolean) => void) | undefined;
  // Lần đóng cửa sổ trước đã phải ở lại vì trang này.
  let refused = false;

  function settleAsk(leave: boolean): void {
    asking = false;
    answer?.(leave);
    answer = undefined;
    if (!leave)
      host
        ?.querySelector<HTMLElement>(
          "[aria-invalid='true'], [data-field]:has([role='alert']) button",
        )
        ?.focus();
  }

  async function drain(closing: boolean): Promise<SaveOutcome> {
    if (await session.settle()) {
      refused = false;
      return "done";
    }
    if (closing) {
      const outcome = refused ? "ask" : "blocked";
      refused = true;
      return outcome;
    }
    unsaved = session.unsaved;
    asking = true;
    const leave = await new Promise<boolean>((resolve) => (answer = resolve));
    if (!leave) return "blocked";
    session.discard();
    return "done";
  }

  onMount(() => registerPendingSave(drain));
</script>

{#snippet lead()}
  {#if off}
    <ToolOffNotice
      off={{
        module: "m02_wiki",
        story: session.read.shared ? null : session.read.scope_id,
      }}
      note={t("shell.tool_off.wiki_kept")}
    />
  {:else if session.read.archived}
    <p class="note" role="note">{t("wiki_edit.live.archived")}</p>
  {/if}
  <div data-summary onfocusout={() => summary.commit()}>
    <TextField
      label={t("wiki_edit.live.summary")}
      disabled={locked}
      error={summary.problem?.text}
      bind:value={summary.value}
    />
    {#if summary.problem?.retry}
      <Button
        label={t("shell.vault.retry")}
        onclick={() => void summary.flush()}
      />
    {/if}
  </div>
{/snippet}

{#snippet content(section: WikiSectionEntry)}
  <LiveSection
    {session}
    code={section.section_code}
    name={section.name}
    readOnly={locked}
  />
{/snippet}

<div class="screen" bind:this={host}>
  <div class="back">
    <Button label={t("wiki_edit.live.back")} onclick={onback} />
  </div>
  <ProfileEditor
    profile={session.profile}
    situation={readOnly ? "read_only" : "normal"}
    {locked}
    {startSection}
    {types}
    {sections}
    grouped={false}
    {lead}
    {content}
    hasContent={(code: string) => session.hasContent(code)}
    onmove={(code: string, step: -1 | 1) => void session.move(code, step)}
    onedit={(_id: string, update: ProfileEdit) => session.edit(update)}
  />
</div>

<Dialog
  bind:open={asking}
  title={t("wiki_edit.live.leave.title")}
  oncancel={() => settleAsk(false)}
>
  <p>
    {t("wiki_edit.live.leave.body", { fields: unsaved.join(", ") })}
  </p>
  {#snippet footer()}
    <Button
      label={t("wiki_edit.discard.stay")}
      onclick={() => settleAsk(false)}
    />
    <Button
      label={t("wiki_edit.live.leave.confirm")}
      variant="primary"
      onclick={() => settleAsk(true)}
    />
  {/snippet}
</Dialog>

<style>
  .back {
    box-sizing: border-box;
    max-inline-size: calc(var(--space-8) * 11);
    margin-inline: auto;
    padding: var(--space-3) var(--space-4);
  }

  [data-summary] {
    display: flex;
    flex-direction: column;
    align-items: start;
    gap: var(--space-1);
  }

  [data-summary] > :global(:first-child) {
    inline-size: 100%;
  }

  .note {
    margin: 0;
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }
</style>
