<!-- Không có kết quả: nói rõ chưa tìm ở đâu và lối sang Ý tưởng, Wiki mang theo câu đang gõ (phiếu P-F43). -->
<script lang="ts">
  import { appCommands } from "../../bridge/app-commands";
  import type { ScopeTarget } from "../../types/gen/ScopeTarget";
  import { t } from "../../i18n/translate";
  import Button from "../../ui/basic/Button.svelte";

  interface Props {
    query: string;
    // Nơi giữ bộ công cụ: Truyện đang chọn, hoặc Thư viện.
    owner: ScopeTarget | null;
  }
  let { query, owner }: Props = $props();
  const commands = appCommands();

  const PLACES = [
    { id: "ideas", feature: "m01_idea" },
    { id: "wiki", feature: "m02_wiki" },
  ] as const;
  const ownerKind = $derived(owner?.kind);
  const ownerId = $derived(owner?.id);
  let open = $state.raw<readonly string[]>([]);

  $effect(() => {
    open = [];
    if (!ownerKind || !ownerId) return;
    let current = true;
    const target = { kind: ownerKind, id: ownerId } as ScopeTarget;
    void commands.features
      .read(
        target,
        PLACES.map(({ feature }) => feature),
      )
      .then(
        (enabled) => {
          if (current)
            open = PLACES.filter(({ feature }) => enabled[feature]).map(
              ({ id }) => id,
            );
        },
        // Chưa biết công cụ có bật không thì không mời sang.
        () => undefined,
      );
    return () => {
      current = false;
    };
  });
</script>

<p>{t("search.elsewhere.note")}</p>
{#if open.length}
  <div class="places">
    {#each PLACES.filter(({ id }) => open.includes(id)) as { id } (id)}
      <Button
        label={t(`search.elsewhere.${id}`)}
        onclick={() =>
          commands.navigate({
            page: "feature",
            id,
            params: new URLSearchParams({ q: query }),
          })}
      />
    {/each}
  </div>
{/if}

<style>
  p {
    margin: 0;
  }
  .places {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
