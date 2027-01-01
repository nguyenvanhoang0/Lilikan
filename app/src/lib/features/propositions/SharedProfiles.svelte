<!-- Hồ sơ Dùng chung ở ô chọn hồ sơ của mệnh đề (phiếu P-E42): chưa dùng được, chép thành bản riêng thì chọn luôn bản sao.
     Ô chọn chung không có mục mờ kèm nút nên chúng nằm ngay dưới ô. -->
<script lang="ts">
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { message } from "../../workspace/idea-writes";
  import type { Person } from "./propositions";

  interface Props {
    profiles: readonly Person[];
    // Trả ID bản sao sau khi danh sách hồ sơ đã có nó.
    oncopy: (id: string) => Promise<string>;
    oncopied: (id: string) => void;
  }

  let { profiles, oncopy, oncopied }: Props = $props();

  let copying = $state("");
  let failure = $state("");

  async function copy(id: string): Promise<void> {
    if (copying) return;
    copying = id;
    failure = "";
    try {
      oncopied(await oncopy(id));
    } catch (cause) {
      failure = message(cause);
    } finally {
      copying = "";
    }
  }
</script>

{#if profiles.length > 0}
  <details data-shared-profiles>
    <summary>
      {t("propositions.shared.title", { count: profiles.length })}
    </summary>
    <ul>
      {#each profiles as { id, name } (id)}
        <li>
          <span aria-disabled="true">
            {name}
            <small>{t("propositions.shared.hint")}</small>
          </span>
          <Button
            label={t("propositions.shared.copy")}
            busy={copying === id}
            disabled={copying !== "" && copying !== id}
            onclick={() => void copy(id)}
          />
        </li>
      {/each}
    </ul>
    {#if failure}<p role="alert">{failure}</p>{/if}
  </details>
{/if}

<style>
  details {
    inline-size: 100%;
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  summary {
    min-block-size: var(--space-5);
    cursor: pointer;
  }

  summary:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-block-size: calc(var(--space-7) * 5);
    margin: 0;
    padding: 0;
    overflow: auto;
    list-style: none;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  li span {
    flex: 1;
    min-inline-size: 0;
    color: var(--color-text-muted);
    overflow-wrap: anywhere;
  }

  small {
    display: block;
    font-size: var(--font-size-label);
    line-height: var(--line-height-label);
  }

  p {
    margin: var(--space-2) 0 0;
    color: var(--color-error-text);
  }
</style>
