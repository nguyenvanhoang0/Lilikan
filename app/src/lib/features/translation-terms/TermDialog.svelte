<!-- Hộp Thêm và Sửa thuật ngữ (phiếu P-E12, P-F76; A28). Lưu lỗi thì hộp ở lại và giữ chữ đã gõ. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { t } from "../../i18n/translate";
  import {
    TRANSLATION_LANGUAGES,
    vietnameseLanguageName,
  } from "../../text/languages";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { TrTermPair } from "../../types/gen/TrTermPair";
  import type { TrTermRow } from "../../types/gen/TrTermRow";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import { longPair, shortLanguage, statusName } from "./labels";
  import ProfileCombo from "./ProfileCombo.svelte";
  import {
    approvedDuplicateOf,
    duplicateOf,
    type PickedProfile,
    type TermCommands,
    type TermDraft,
    type TermFields,
  } from "./terms";

  interface Props {
    open: boolean;
    draft: TermDraft;
    // Trống khi Truyện chưa có cặp nào: hộp cho chọn hai ngôn ngữ.
    pair: TrTermPair | null;
    // Mọi mục của một cặp, để báo trùng tên gốc.
    termsOf: (pair: TrTermPair) => readonly TrTermRow[];
    commands: TermCommands;
    story: StoryId;
    wikiOff: boolean;
    busy: boolean;
    // Câu báo của lượt gửi vừa lỗi, đã qua t(); rỗng khi không có.
    error: string;
    // Trường lõi báo trống.
    invalidFields: readonly string[];
    // `approve`: thêm xong thì duyệt luôn.
    onsave: (fields: TermFields, approve: boolean) => void;
    onclose: () => void;
  }

  let {
    open = $bindable(),
    draft,
    pair,
    termsOf,
    commands,
    story,
    wikiOff,
    busy,
    error,
    invalidFields,
    onsave,
    onclose,
  }: Props = $props();

  const id = $props.id();
  // Mỗi lượt mở là một hộp mới, nên chỉ đọc bản nháp một lần.
  const {
    row,
    profile: prefilled,
    pickProfile,
    languages: preset,
  } = untrack(() => draft);
  const stored = profileOf(row) ?? prefilled;

  let form = $state<HTMLFormElement>();
  let source = $state(row?.source_text ?? prefilled?.title ?? "");
  let target = $state(row?.target_text ?? "");
  let note = $state(row?.note ?? "");
  let profile = $state.raw<PickedProfile | null>(stored);
  let sourceLang = $state(preset?.source_lang ?? "vi");
  let targetLang = $state(preset?.target_lang ?? "en");
  let tried = $state(false);

  const languages = TRANSLATION_LANGUAGES.map((tag) => ({
    value: tag,
    label: vietnameseLanguageName(tag),
  }));
  const chosen = $derived(
    pair ?? { source_lang: sourceLang, target_lang: targetLang },
  );
  const terms = $derived(termsOf(chosen));
  const sameLanguage = $derived(!pair && sourceLang === targetLang);
  const sourceMissing = $derived(
    !source.trim() && (tried || invalidFields.includes("source_text")),
  );
  const targetMissing = $derived(
    !target.trim() && (tried || invalidFields.includes("target_text")),
  );
  const approved = $derived(
    row ? undefined : approvedDuplicateOf(terms, source),
  );
  const duplicate = $derived(
    approved ?? duplicateOf(terms, source, row?.term_id ?? null),
  );
  // Đã có cách dịch được duyệt thì mục mới mặc định chờ ở Đề xuất, để Enter không tạo hai tên cùng hiệu lực.
  const approvesFirst = $derived(!row && !approved);

  // Wiki ghi tên gì cho hồ sơ đang gắn. Hồ sơ vừa chọn thì chưa biết, vì lệnh đọc hồ sơ không kèm vai của tên.
  const wikiLine = $derived.by(() => {
    if (wikiOff || !profile || profile.profile_id !== stored?.profile_id)
      return "";
    const language = shortLanguage(chosen.target_lang);
    const name = row?.profile?.wiki_names[0];
    if (row && !row.profile) return "";
    if (name === undefined)
      return t("translation_terms.dialog.wiki_none", {
        profile: profile.title,
        language,
      });
    return t(
      name === target.trim()
        ? "translation_terms.dialog.wiki_same"
        : "translation_terms.dialog.wiki_differs",
      { name, profile: profile.title, language },
    );
  });

  // «Tên khác» của hồ sơ đang gắn, để tác giả bấm chọn làm tên đích khi thêm mới (ca 3 Phần 2). Đọc lỗi thì chỉ
  // không có gợi ý.
  let otherNames = $state.raw<readonly string[]>([]);
  $effect(() => {
    const profileId = row || wikiOff ? undefined : profile?.profile_id;
    otherNames = [];
    if (!profileId) return;
    let active = true;
    commands.wikiProfileGet({ profile_id: profileId }).then(
      ({ other_names }) => {
        if (active)
          otherNames = [...new Set(other_names.map(({ text }) => text))];
      },
      () => undefined,
    );
    return () => {
      active = false;
    };
  });
  const suggested = $derived(
    otherNames.filter((name) => name !== source.trim()),
  );

  function useName(name: string): void {
    target = name;
    // Focus ở đó thì Enter gửi được ngay.
    form?.querySelector<HTMLInputElement>("[data-target] input")?.focus();
  }

  // Giữ ID đang lưu khi tác giả không đổi hồ sơ, kể cả hồ sơ đã gộp hay đã xóa vĩnh viễn.
  function profileOf(term: TrTermRow | null): PickedProfile | null {
    if (!term || term.profile_id === null) return null;
    return {
      profile_id: term.profile_id,
      title: term.profile?.title ?? t("translation_terms.profile.gone"),
    };
  }

  askAboutForm({
    open: () => open,
    dirty: () =>
      retyped(source, row?.source_text ?? prefilled?.title) ||
      retyped(target, row?.target_text) ||
      retyped(note, row?.note ?? undefined),
    sending: () => busy,
    discard: cancel,
  });

  $effect(() => {
    if (open && !pickProfile)
      // Dialog đặt focus vào nút đóng trước; tác giả cần gõ ngay.
      void tick().then(() => form?.querySelector("input")?.focus());
  });

  function submit(approve: boolean): void {
    if (busy) return;
    tried = true;
    if (!source.trim() || !target.trim() || sameLanguage) {
      void tick().then(() =>
        form?.querySelector<HTMLElement>("[aria-invalid='true']")?.focus(),
      );
      return;
    }
    onsave(
      {
        ...chosen,
        source_text: source.trim(),
        target_text: target.trim(),
        note: note.trim() || null,
        profile_id: profile?.profile_id ?? null,
      },
      approve,
    );
  }

  // Nút gửi nằm ở chân hộp, ngoài biểu mẫu, nên Enter ở ô chữ tự gửi. Đang ghép chữ thì Enter thuộc bộ gõ.
  function onkeydown(event: KeyboardEvent): void {
    if (event.key !== "Enter" || event.defaultPrevented) return;
    if (!(event.target instanceof HTMLInputElement)) return;
    event.preventDefault();
    if (!isComposing(event)) submit(approvesFirst);
  }

  function cancel(): void {
    open = false;
    onclose();
  }
</script>

{#snippet addButton(approve: boolean, primary: boolean)}
  <Button
    label={t(
      approve
        ? "translation_terms.dialog.add_approved"
        : "translation_terms.dialog.add_pending",
    )}
    variant={primary ? "primary" : "secondary"}
    disabled={busy}
    onclick={() => submit(approve)}
  />
{/snippet}

<Dialog
  {busy}
  bind:open
  title={t(
    row
      ? "translation_terms.dialog.edit_title"
      : "translation_terms.dialog.new_title",
  )}
  size="medium"
  oncancel={onclose}
>
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <form
    bind:this={form}
    inert={busy}
    onsubmit={(event) => event.preventDefault()}
    {onkeydown}
  >
    <p class="crumb">
      {t("translation_terms.dialog.crumb", { pair: longPair(chosen) })}
    </p>
    {#if !pair}
      <div class="languages">
        <Dropdown
          label={t("translation_terms.dialog.source_lang")}
          options={languages}
          bind:value={sourceLang}
        />
        <Dropdown
          label={t("translation_terms.dialog.target_lang")}
          options={languages}
          bind:value={targetLang}
        />
      </div>
      {#if sameLanguage}
        <p class="error" role="alert">
          {t("translation_terms.dialog.same_language")}
        </p>
      {/if}
    {/if}
    <TextField
      label={t("translation_terms.column.source", {
        language: shortLanguage(chosen.source_lang),
      })}
      bind:value={source}
      error={sourceMissing
        ? t("translation_terms.dialog.source_missing")
        : undefined}
    />
    {#if duplicate}
      <p class="notice" role="status" data-duplicate>
        {t(
          approved
            ? "translation_terms.dialog.approved_duplicate"
            : "translation_terms.dialog.duplicate",
          {
            source: duplicate.source_text,
            target: duplicate.target_text,
            status: statusName(duplicate.status),
          },
        )}
      </p>
    {/if}
    <div data-target>
      <TextField
        label={t("translation_terms.column.target", {
          language: shortLanguage(chosen.target_lang),
        })}
        bind:value={target}
        error={targetMissing
          ? t("translation_terms.dialog.target_missing")
          : undefined}
      />
    </div>
    {#if suggested.length > 0}
      <div
        class="names"
        role="group"
        aria-label={t("translation_terms.dialog.other_names")}
      >
        <span aria-hidden="true">
          {t("translation_terms.dialog.other_names")}
        </span>
        {#each suggested as name (name)}
          <Button label={name} onclick={() => useName(name)} />
        {/each}
      </div>
    {/if}
    {#if !wikiOff}
      <ProfileCombo
        {commands}
        {story}
        bind:value={profile}
        startOpen={pickProfile}
      />
      {#if wikiLine}<p class="hint" data-wiki-line>{wikiLine}</p>{/if}
    {/if}
    <div class="note">
      <label for={`${id}-note`}>{t("translation_terms.column.note")}</label>
      <textarea
        id={`${id}-note`}
        rows="2"
        placeholder={t("translation_terms.dialog.note_placeholder")}
        bind:value={note}></textarea>
    </div>
    <p class="hint">
      {t(
        !row
          ? "translation_terms.dialog.new_hint"
          : row.status === "pending"
            ? "translation_terms.dialog.pending_hint"
            : "translation_terms.dialog.back_hint",
      )}
    </p>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </form>
  {#snippet footer()}
    <Button
      label={t("translation_terms.dialog.cancel")}
      disabled={busy}
      onclick={cancel}
    />
    {#if row}
      <Button
        label={t("translation_terms.dialog.save")}
        variant="primary"
        disabled={busy}
        onclick={() => submit(false)}
      />
    {:else}
      {@render addButton(!approvesFirst, false)}
      {@render addButton(approvesFirst, true)}
    {/if}
  {/snippet}
</Dialog>

<style>
  form,
  .note {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .note {
    gap: var(--space-1);
  }

  .languages {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  p {
    margin: 0;
  }

  .crumb,
  .hint {
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .notice {
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-warning-bg);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  label {
    font-size: var(--font-size-secondary);
    font-weight: var(--font-weight-medium);
    line-height: var(--line-height-secondary);
  }

  textarea {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
    resize: vertical;
  }

  textarea:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .names {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  .error {
    color: var(--color-error-text);
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }
</style>
