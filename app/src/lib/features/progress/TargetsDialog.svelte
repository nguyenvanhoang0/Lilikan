<!-- Hộp «Nơi đăng» của một Truyện: đổi tên, đặt mặc định, thêm nơi mới (phiếu P-F57, ca 5). Hộp chỉ biết các bước cần
     gửi; nơi dùng gửi từng bước và đọc lại dữ liệu. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import TextField from "../../ui/basic/TextField.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import MenuButton from "../../ui/overlay/MenuButton.svelte";
  import { askAboutForm, retyped } from "../../workspace/pending-form.svelte";
  import {
    defaultTarget,
    movableReadiness,
    type ProgressData,
    type PublishTarget,
    type Readiness,
  } from "./progress";

  interface Props {
    open: boolean;
    data: ProgressData;
    // Gửi trọn việc rồi đọc lại dữ liệu; `null` là xong, chữ là câu lỗi. Gọi lại thì gửi tiếp phần còn thiếu.
    onrename: (target_id: string, name: string) => () => Promise<string | null>;
    ondefault: (
      target_id: string,
      moved: readonly Readiness[],
    ) => () => Promise<string | null>;
    onadd: () => void;
    onclosed: () => void;
  }

  let {
    open = $bindable(),
    data,
    onrename,
    ondefault,
    onadd,
    onclosed,
  }: Props = $props();

  let editing = $state<PublishTarget | null>(null);
  let name = $state("");
  // Nơi sắp thành mặc định, đang hỏi có chuyển các Chương sẵn sàng theo không.
  let asking = $state.raw<PublishTarget | null>(null);
  let sending = $state(false);
  let error = $state<string | null>(null);
  let failed: { work: () => Promise<string | null>; about: string } | null =
    null;
  let body = $state<HTMLDivElement>();

  const from = $derived(defaultTarget(data.targets));
  const waiting = $derived(
    asking ? movableReadiness(data, asking.target_id) : [],
  );

  askAboutForm({
    open: () => open && editing !== null,
    dirty: () => retyped(name, editing?.name),
    sending: () => sending,
    discard: close,
  });

  function close(): void {
    open = false;
    editing = null;
    asking = null;
    error = null;
    failed = null;
    onclosed();
  }

  // Phần vừa bấm rời hộp: focus về ⋯ của nơi đó.
  async function backTo(targetId: string): Promise<void> {
    await tick();
    body
      ?.querySelector<HTMLElement>(`[data-target="${targetId}"] button`)
      ?.focus();
  }

  async function run(
    work: () => Promise<string | null>,
    about: string,
  ): Promise<void> {
    sending = true;
    error = null;
    error = await work();
    failed = error === null ? null : { work, about };
    sending = false;
    asking = null;
    // Đổi tên lỗi thì ô còn nguyên chữ để sửa và gửi lại.
    if (editing && error !== null) {
      await tick();
      body?.querySelector("input")?.focus();
      return;
    }
    editing = null;
    await backTo(about);
  }

  function command(target: PublishTarget, id: string): void {
    error = null;
    failed = null;
    if (id === "rename") {
      editing = target;
      name = target.name;
      void tick().then(() => body?.querySelector("input")?.select());
      return;
    }
    if (movableReadiness(data, target.target_id).length > 0) {
      asking = target;
      return;
    }
    void run(ondefault(target.target_id, []), target.target_id);
  }

  function saveName(): void {
    if (!editing || sending || !name.trim()) return;
    const { target_id } = editing;
    if (!retyped(name, editing.name)) {
      cancelName();
      return;
    }
    void run(onrename(target_id, name.trim()), target_id);
  }

  function cancelName(): void {
    const target = editing;
    editing = null;
    error = null;
    if (target) void backTo(target.target_id);
  }

  function cancelAsking(): void {
    const target = asking;
    asking = null;
    if (target) void backTo(target.target_id);
  }

  function choose(moved: readonly Readiness[]): void {
    if (asking) void run(ondefault(asking.target_id, moved), asking.target_id);
  }

  function submitOnEnter(event: KeyboardEvent): void {
    if (event.key !== "Enter" || isComposing(event)) return;
    if (!(event.target instanceof HTMLInputElement)) return;
    event.preventDefault();
    saveName();
  }
</script>

<Dialog
  bind:open
  size="medium"
  busy={sending}
  title={t("progress.targets.title")}
  oncancel={close}
>
  <div bind:this={body}>
    {#if asking}
      <p>
        {t("progress.targets.move_question", {
          count: waiting.length,
          from: from?.name ?? "",
          to: asking.name,
        })}
      </p>
      <p class="note">
        {t("progress.targets.move_note", { from: from?.name ?? "" })}
      </p>
    {:else}
      <p class="note">{t("progress.targets.note")}</p>
      <ul aria-label={t("progress.targets.list")}>
        {#each data.targets as target (target.target_id)}
          <li data-target={target.target_id}>
            {#if editing?.target_id === target.target_id}
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <div class="edit" onkeydown={submitOnEnter}>
                <TextField
                  label={t("progress.target_name")}
                  bind:value={name}
                  error={error ?? undefined}
                  disabled={sending}
                  required
                />
                <div class="row">
                  <Button
                    label={t("progress.dialog.cancel")}
                    disabled={sending}
                    onclick={cancelName}
                  />
                  <Button
                    label={t("progress.targets.save")}
                    variant="primary"
                    disabled={sending || !name.trim()}
                    onclick={saveName}
                  />
                </div>
              </div>
            {:else}
              <span class="name">{target.name}</span>
              {#if target.is_default}
                <small>{t("progress.targets.default")}</small>
              {/if}
              {#if !editing}
                <MenuButton
                  label={t("progress.more", { name: target.name })}
                  items={[
                    { id: "rename", label: t("progress.targets.rename") },
                    {
                      id: "default",
                      label: t("progress.targets.set_default"),
                      disabled: target.is_default,
                    },
                  ]}
                  onselect={(id: string) => command(target, id)}
                >
                  <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M6 12h.01M12 12h.01M18 12h.01" />
                  </svg>
                </MenuButton>
              {/if}
            {/if}
          </li>
        {/each}
      </ul>
      {#if error !== null && !editing}
        <div class="row" role="alert">
          <span class="error">{error}</span>
          <Button
            label={t("ui.basic.error_state.retry")}
            disabled={sending}
            onclick={() => failed && void run(failed.work, failed.about)}
          />
        </div>
      {/if}
    {/if}
  </div>
  {#snippet footer()}
    {#if asking}
      <Button
        label={t("progress.dialog.cancel")}
        disabled={sending}
        onclick={cancelAsking}
      />
      <Button
        label={t("progress.targets.keep", { from: from?.name ?? "" })}
        disabled={sending}
        onclick={() => choose([])}
      />
      <Button
        label={t("progress.targets.move", { count: waiting.length })}
        variant="primary"
        disabled={sending}
        onclick={() => choose(waiting)}
      />
    {:else if !editing}
      <Button
        label={t("progress.targets.add")}
        disabled={sending}
        onclick={onadd}
      />
      <Button
        label={t("progress.targets.done")}
        variant="primary"
        disabled={sending}
        onclick={close}
      />
    {/if}
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 var(--space-2);
  }

  .note,
  small {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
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
    min-block-size: calc(var(--control-height) + var(--space-2));
    border-block-end: var(--border-width) solid var(--color-line);
  }

  .name {
    flex: 1;
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .edit {
    flex: 1;
    min-inline-size: 0;
    padding-block: var(--space-2);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    margin-block-start: var(--space-2);
  }

  .error {
    flex: 1;
    color: var(--color-error);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
    overflow-wrap: anywhere;
  }

  svg {
    inline-size: var(--space-4);
    block-size: var(--space-4);
    fill: none;
    stroke: currentColor;
    stroke-width: 3;
    stroke-linecap: round;
  }
</style>
