<!-- Hồ sơ Dùng chung ở ô chọn hồ sơ của mệnh đề (phiếu P-E42): chưa dùng được, chép thành bản riêng thì chọn luôn bản sao.
     Ô chọn chung không có mục mờ kèm nút nên chúng nằm ngay dưới ô. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";
  import { message } from "../../workspace/idea-writes";
  import type { CopyProfile, Person } from "./propositions";

  interface Props {
    profiles: readonly Person[];
    // Trả ID bản sao sau khi danh sách hồ sơ đã có nó.
    oncopy: CopyProfile;
    oncopied: (id: string) => void;
  }

  let { profiles, oncopy, oncopied }: Props = $props();
  const uid = $props.id();

  let root = $state<HTMLElement>();
  let copying = $state("");
  // Số chỗ trong Truyện sẽ nối sang bản riêng, chờ tác giả trả lời.
  let asking = $state.raw<{
    readonly uses: number;
    readonly answer: (yes: boolean) => void;
  }>();
  let failure = $state("");

  async function copy(id: string): Promise<void> {
    if (copying) return;
    copying = id;
    failure = "";
    // Chép xong thì hồ sơ rời danh sách, có khi cả danh sách mất: focus về ô chọn đứng trước.
    const list = root;
    let field = list?.previousElementSibling ?? null;
    while (field && !field.querySelector("button"))
      field = field.previousElementSibling;
    let copied = false;
    try {
      const own = await oncopy(id, confirm);
      if (own !== null) oncopied(own);
      copied = own !== null;
    } catch (cause) {
      failure = message(cause);
    }
    copying = "";
    asking = undefined;
    await tick();
    const back = copied ? field : list?.querySelector(`[data-shared="${id}"]`);
    back?.querySelector<HTMLElement>("button")?.focus();
  }

  async function confirm(uses: number): Promise<boolean> {
    const answer = new Promise<boolean>((resolve) => {
      asking = { uses, answer: resolve };
    });
    await tick();
    root?.querySelector<HTMLElement>("[data-take-over] button")?.focus();
    return await answer;
  }
</script>

{#if profiles.length > 0}
  <details data-shared-profiles bind:this={root}>
    <summary>
      {t("propositions.shared.title", { count: profiles.length })}
    </summary>
    <ul>
      {#each profiles as { id, name } (id)}
        <li data-shared={id}>
          <span aria-disabled="true">
            {name}
            <small>{t("propositions.shared.hint")}</small>
          </span>
          {#if asking && copying === id}
            <div
              class="ask"
              role="group"
              aria-labelledby={`${uid}-ask`}
              data-take-over
            >
              <p id={`${uid}-ask`}>
                {t("propositions.shared.moves", { count: asking.uses, name })}
              </p>
              <Button
                label={t("propositions.shared.confirm")}
                variant="primary"
                onclick={() => {
                  const { answer } = asking ?? {};
                  asking = undefined;
                  answer?.(true);
                }}
              />
              <Button
                label={t("propositions.closing.cancel")}
                onclick={() => asking?.answer(false)}
              />
            </div>
          {:else}
            <Button
              label={t("propositions.shared.copy")}
              busy={copying === id}
              disabled={copying !== "" && copying !== id}
              onclick={() => void copy(id)}
            />
          {/if}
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

  .ask {
    display: flex;
    flex: 2;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .ask p {
    flex-basis: 100%;
    margin: 0;
    color: var(--color-text);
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
