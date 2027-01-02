<!-- Hộp «Tên khác» (phiếu P-E05): thêm, sửa, gỡ tên của chính hồ sơ. Tên đến từ hồ sơ đã gộp chỉ để đọc. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import type { WikiAlias } from "../../types/gen/WikiAlias";
  import type { WikiProfileGetRes } from "../../types/gen/WikiProfileGetRes";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { errorText } from "./live";
  import NoticeBand from "./NoticeBand.svelte";
  import { PendingOp } from "../../bridge/pending-op";
  import { retyped } from "../../workspace/pending-form.svelte";
  import ProfileDialog from "./ProfileDialog.svelte";
  import type { ProfileWriter } from "./profile-writer";

  interface Props {
    // Đổi theo mỗi lượt đọc lại sau khi ghi.
    profile: WikiProfileGetRes;
    writer: ProfileWriter;
    onclosed: (unsure: boolean) => void;
  }

  let { profile, writer, onclosed }: Props = $props();

  const target = untrack(() => writer);
  const ops = new PendingOp();
  const merged = $derived(profile.other_names.filter((name) => name.merged));

  let added = $state("");
  let editing = $state.raw<WikiAlias>();
  let edited = $state("");
  let pending = $state(false);
  let status = $state("");
  // Lỗi tại ô đang gõ, tách với lỗi ghi có Thử lại.
  let fieldError = $state("");
  let failure = $state.raw<{ error: unknown; again: () => Promise<void> }>();
  // Các tên thấy trước lượt gửi đầu của lượt thêm chưa rõ kết quả: lõi không nhận ra lượt gửi lại.
  let firstSend: { text: string; known: ReadonlySet<string> } | undefined;
  let list: HTMLDivElement;

  async function focus(selector: string): Promise<void> {
    await tick();
    list.querySelector<HTMLElement>(selector)?.focus();
  }

  // `work` trả nơi nhận focus: nút và ô chỉ dùng lại được khi hết `pending`.
  async function run(work: () => Promise<string>): Promise<void> {
    if (pending) return;
    let next: string | undefined;
    pending = true;
    status = "";
    fieldError = "";
    failure = undefined;
    try {
      next = await work();
    } catch (error) {
      failure = { error, again: () => run(work) };
    } finally {
      pending = false;
    }
    if (next) await focus(next);
  }

  const add = () => {
    const text = added.trim();
    if (!text || editing) return;
    void run(async () => {
      if (firstSend?.text !== text)
        firstSend = {
          text,
          known: new Set(profile.aliases.map(({ id }) => id)),
        };
      const { known } = firstSend;
      try {
        const { name_id } = await target.write(
          ops,
          `add:${text}`,
          (commands, op_id) =>
            commands.wikiAliasAdd({ op_id, profile_id: target.id, text }),
        );
        firstSend = undefined;
        if (name_id === null) fieldError = t("wiki_browse.names.same_as_title");
        else if (known.has(name_id)) fieldError = t("wiki_browse.names.exists");
        else {
          added = "";
          status = t("wiki_browse.names.added", { name: text });
        }
      } catch (error) {
        if (!ops.unsure) firstSend = undefined;
        throw error;
      }
      return "[data-add] input";
    });
  };

  function startEdit(alias: WikiAlias): void {
    editing = alias;
    edited = alias.text;
    fieldError = "";
    status = "";
    failure = undefined;
    void focus("[data-edit] input");
  }

  function stopEdit(): void {
    const id = editing?.id;
    editing = undefined;
    fieldError = "";
    void focus(id ? `[data-name="${id}"] button` : "[data-add] input");
  }

  function saveEdit(): void {
    const text = edited.trim();
    if (!editing || !text) return;
    if (text === editing.text) {
      stopEdit();
      return;
    }
    const { id: name_id } = editing;
    void run(async () => {
      try {
        await target.write(ops, `edit:${name_id}:${text}`, (commands, op_id) =>
          commands.wikiAliasEdit({
            op_id,
            profile_id: target.id,
            name_id,
            text,
          }),
        );
      } catch (error) {
        if (!isAppError(error) || error.code !== "conflict.state") throw error;
        fieldError = t("wiki_browse.names.exists");
        return "[data-edit] input";
      }
      editing = undefined;
      status = t("wiki_browse.names.edited", { name: text });
      return `[data-name="${name_id}"] button`;
    });
  }

  function remove({ id: name_id, text }: WikiAlias): void {
    void run(async () => {
      await target.write(ops, `remove:${name_id}`, (commands, op_id) =>
        commands.wikiAliasRemove({ op_id, profile_id: target.id, name_id }),
      );
      status = t("wiki_browse.names.removed", { name: text });
      // Nút vừa bấm đã mất theo hàng.
      return "[data-add] input";
    });
  }

  const onEnter = (save: () => void) => (event: KeyboardEvent) => {
    if (event.key !== "Enter" || isComposing(event)) return;
    if (!(event.target as HTMLElement).matches("input")) return;
    event.preventDefault();
    save();
  };
</script>

{#snippet retry()}
  <Button
    label={t("wiki_browse.retry")}
    onclick={() => void failure?.again()}
  />
{/snippet}

<ProfileDialog
  title={t("wiki_browse.names.title", { name: profile.title })}
  close={t("wiki_browse.dialog.done")}
  busy={pending}
  dirty={retyped(added) ||
    (editing !== undefined && retyped(edited, editing.text))}
  onclosed={() => onclosed(failure !== undefined)}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="names" bind:this={list}>
    <div class="entry" data-add onkeydown={onEnter(add)}>
      <TextField
        label={t("wiki_browse.names.new")}
        bind:value={added}
        error={editing ? undefined : fieldError || undefined}
        oninput={() => (fieldError = "")}
      />
      <Button
        label={t("wiki_browse.names.add")}
        disabled={!added.trim() || editing !== undefined}
        busy={pending}
        onclick={add}
      />
    </div>
    {#if profile.aliases.length + merged.length > 0}
      <ul aria-label={t("wiki_browse.names.label")}>
        {#each profile.aliases as alias (alias.id)}
          <li data-name={alias.id}>
            {#if editing?.id === alias.id}
              <div class="entry" data-edit onkeydown={onEnter(saveEdit)}>
                <TextField
                  label={t("wiki_browse.names.edit_label", {
                    name: alias.text,
                  })}
                  bind:value={edited}
                  error={fieldError || undefined}
                  oninput={() => (fieldError = "")}
                />
                <Button
                  label={t("wiki_browse.names.save")}
                  variant="primary"
                  disabled={!edited.trim()}
                  busy={pending}
                  onclick={saveEdit}
                />
                <Button
                  label={t("wiki_browse.dialog.cancel")}
                  disabled={pending}
                  onclick={stopEdit}
                />
              </div>
            {:else}
              <span class="text">{alias.text}</span>
              <button
                type="button"
                disabled={pending || editing !== undefined}
                aria-label={t("wiki_browse.names.edit_named", {
                  name: alias.text,
                })}
                onclick={() => startEdit(alias)}
              >
                {t("wiki_browse.names.edit")}
              </button>
              <button
                type="button"
                disabled={pending || editing !== undefined}
                aria-label={t("wiki_browse.names.remove_named", {
                  name: alias.text,
                })}
                onclick={() => remove(alias)}
              >
                {t("wiki_browse.names.remove")}
              </button>
            {/if}
          </li>
        {/each}
        {#each merged as { text }, index (index)}
          <li class="merged">
            <span class="text">{text}</span>
            <span>{t("wiki_browse.names.from_merged")}</span>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="note">{t("wiki_browse.names.empty")}</p>
    {/if}
    <p class="note" role="status">{status}</p>
    {#if failure}
      <NoticeBand
        tone="error"
        message={errorText(failure.error)}
        actions={retry}
      />
    {/if}
  </div>
</ProfileDialog>

<style>
  .names {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .entry {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr);
    grid-auto-columns: auto;
    grid-auto-flow: column;
    align-items: end;
    gap: var(--space-2);
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: calc(var(--space-6) + var(--space-3));
    border-block-start: var(--border-width) solid var(--color-line);
    padding-block: var(--space-1);
  }

  .text {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .merged {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  li button {
    min-block-size: var(--control-height);
    padding: 0 var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: var(--color-accent);
    font: inherit;
    cursor: pointer;
  }

  li button:disabled {
    color: var(--color-text-muted);
    cursor: default;
  }
</style>
