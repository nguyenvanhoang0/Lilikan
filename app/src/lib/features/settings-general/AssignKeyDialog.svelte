<!-- Hộp gán phím (A22 `s_dKey`). Trong lúc hộp mở, tổ hợp phím được bắt ở pha capture của cửa sổ nên phím của
     app không chạy lệnh; phím trần Tab, Enter, Space, mũi tên và Esc vẫn dùng để đi lại trong hộp. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import Dialog from "../../ui/overlay/Dialog.svelte";
  import { isComposing } from "../../ui/overlay/keyboard";
  import {
    chordOf,
    judge,
    type Bindings,
    type ShortcutCommand,
  } from "./shortcuts";

  interface Props {
    open: boolean;
    command: ShortcutCommand;
    bindings: Bindings;
    // `chord` rỗng là bỏ phím.
    onassign: (command: ShortcutCommand, chord: string) => void;
  }

  let { open = $bindable(), command, bindings, onassign }: Props = $props();

  const PASS_THROUGH = new Set([
    "Escape",
    "Tab",
    "Enter",
    " ",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
  ]);

  let chord = $state("");
  let actions = $state<HTMLElement>();
  const verdict = $derived(chord ? judge(command.id, chord, bindings) : null);
  const name = (id: string) => t(`settings_general.command.${id}`);

  const message = $derived.by(() => {
    if (!verdict) return "";
    const owner = verdict.owner ? name(verdict.owner) : "";
    if (verdict.refused)
      return t(`settings_general.keys.refused.${verdict.refused}`, {
        name: owner,
      });
    if (owner) return t("settings_general.keys.clash", { name: owner });
    if (verdict.warning)
      return t(`settings_general.keys.warning.${verdict.warning}`);
    return "";
  });

  $effect(() => {
    if (open) chord = "";
  });

  function capture(event: KeyboardEvent) {
    if (!open || isComposing(event)) return;
    const modified = event.ctrlKey || event.altKey || event.metaKey;
    if (!modified && PASS_THROUGH.has(event.key)) return;
    event.preventDefault();
    event.stopImmediatePropagation();
    if (event.repeat) return;
    const next = chordOf(event);
    if (next) void propose(next);
  }

  // Focus sang nút Gán để Enter xác nhận ngay; bị từ chối thì đứng yên, chờ tổ hợp khác.
  async function propose(next: string) {
    chord = next;
    await tick();
    if (!verdict?.refused)
      actions?.querySelector<HTMLElement>("[data-assign] button")?.focus();
  }

  function finish(next: string) {
    open = false;
    onassign(command, next);
  }
</script>

<svelte:window onkeydowncapture={capture} />

<Dialog
  bind:open
  title={t("settings_general.keys.dialog", { name: name(command.id) })}
>
  <p class="crumb">{t("settings_general.keys.crumb")}</p>
  <p>{t("settings_general.keys.prompt")}</p>
  <div class="capture" aria-live="polite" data-chord>
    {chord || t("settings_general.keys.waiting")}
  </div>
  {#if message}
    <p class="message" role="status" data-key-message>{message}</p>
  {/if}
  {#snippet footer()}
    <div class="actions" bind:this={actions}>
      {#if bindings[command.id]}
        <Button
          label={t("settings_general.keys.remove")}
          onclick={() => finish("")}
        />
      {/if}
      {#if command.keys && bindings[command.id] !== command.keys}
        <Button
          label={t("settings_general.keys.use_default", {
            keys: command.keys,
          })}
          onclick={() => void propose(command.keys)}
        />
      {/if}
      <span class="spring"></span>
      <Button
        label={t("settings_general.cancel")}
        onclick={() => (open = false)}
      />
      <span data-assign>
        <Button
          variant="primary"
          label={t(
            verdict && !verdict.refused && verdict.owner
              ? "settings_general.keys.assign_and_remove"
              : "settings_general.keys.assign",
          )}
          disabled={!verdict || verdict.refused !== null}
          onclick={() => finish(chord)}
        />
      </span>
    </div>
  {/snippet}
</Dialog>

<style>
  p {
    margin: 0 0 var(--space-3);
  }

  .crumb {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
  }

  .capture {
    display: grid;
    place-items: center;
    min-block-size: calc(var(--space-7) + var(--space-2));
    border: var(--border-width) dashed var(--color-text-muted);
    border-radius: var(--radius-control);
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: var(--font-size-heading);
  }

  .message {
    margin-block: var(--space-3) 0;
    padding: var(--space-2) var(--space-3);
    border: var(--border-width) solid
      color-mix(in srgb, var(--color-warm) 28%, transparent);
    border-radius: var(--radius-control);
    background: color-mix(in srgb, var(--color-warm) 10%, var(--color-paper));
    font-size: var(--font-size-secondary);
  }

  .actions {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .spring {
    flex: 1;
  }
</style>
