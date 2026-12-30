<!-- Ô nhảy tới một Chương (phiếu P-F68): gõ số hoặc tên rồi Enter. -->
<script lang="ts">
  import { t } from "../../i18n/translate";

  interface Props {
    // `false` khi không có Chương nào khớp.
    onjump: (query: string) => boolean;
  }

  let { onjump }: Props = $props();

  const id = $props.id();
  let query = $state("");
  let missing = $state("");

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    const wanted = query.trim();
    missing = !wanted || onjump(wanted) ? "" : wanted;
    if (!missing) query = "";
  }
</script>

<form onsubmit={submit}>
  <label for={id}>{t("facts_timeline.jump.label")}</label>
  <input
    {id}
    type="text"
    autocomplete="off"
    spellcheck="false"
    placeholder={t("facts_timeline.jump.placeholder")}
    aria-invalid={missing ? true : undefined}
    aria-describedby={missing ? `${id}-error` : undefined}
    bind:value={query}
    oninput={() => (missing = "")}
  />
  {#if missing}
    <span id={`${id}-error`} class="error" role="alert">
      {t("facts_timeline.jump.missing", { query: missing })}
    </span>
  {/if}
</form>

<style>
  form {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  label,
  .error {
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  label {
    color: var(--color-text-muted);
  }

  .error {
    color: var(--color-error);
    overflow-wrap: anywhere;
  }

  input {
    box-sizing: border-box;
    inline-size: calc(var(--space-8) * 2.5);
    min-block-size: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-width) solid var(--color-control-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font: inherit;
  }

  input[aria-invalid="true"] {
    border-color: var(--color-error);
  }

  input:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
    outline-offset: var(--focus-ring-width);
  }
</style>
