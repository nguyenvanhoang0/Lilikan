<!-- Nối hộp «Quản lý tag» với kho thật (phiếu P-E06). Mỗi lượt đọc một phạm vi. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { appCommands } from "../../bridge/app-commands";
  import { isAppError } from "../../bridge/gen/commands";
  import { t } from "../../i18n/translate";
  import { toolOffText } from "../../shell/tool-off";
  import type { OpId } from "../../types/gen/OpId";
  import type { StoryId } from "../../types/gen/StoryId";
  import type { LibraryId } from "../../types/gen/LibraryId";
  import { message } from "./idea-editor.svelte";
  import type { IdeaScope, ScopedTag } from "./ideas";
  import { scopeLabel } from "./labels";
  import { PendingOp } from "../../bridge/pending-op";
  import TagManager from "./TagManager.svelte";

  interface Props {
    open: boolean;
    scopes: readonly IdeaScope[];
    library: LibraryId | null;
    // Phạm vi hiện lúc mở hộp.
    initial: string;
    // `next` trống khi tag vừa bị bỏ hoặc vừa tạo.
    onchanged: (previous?: string, next?: string) => Promise<void>;
  }

  let {
    open = $bindable(),
    scopes,
    library,
    initial,
    onchanged,
  }: Props = $props();

  const api = appCommands();
  const pending = new PendingOp();
  let scope = $state("");
  let tags = $state.raw<ScopedTag[]>([]);
  let enabled = $state(false);
  let loading = $state(false);
  let problem = $state<string>();
  let failed = $state(false);
  let generation = 0;

  $effect(() => {
    if (open)
      untrack(() => {
        pending.reset();
        scope = initial || (scopes[0]?.id ?? "");
        tags = [];
        void read(scope);
      });
  });

  async function read(scope_id: string): Promise<void> {
    const current = ++generation;
    loading = true;
    failed = false;
    problem = undefined;
    try {
      const [res, on] = await Promise.all([
        api.ideaTagList({ scope_id }),
        api.features.isEnabled(
          scope_id === library
            ? { kind: "library", id: library }
            : { kind: "story", id: scope_id as StoryId },
          "idea.quick",
        ),
      ]);
      if (current !== generation) return;
      tags = res.tags.map((tag) => ({ ...tag, scope_id }));
      enabled = on;
      if (!on)
        problem = toolOffText({
          module: "m01_idea",
          story: scope_id === library ? null : scope_id,
        });
    } catch (error) {
      if (current !== generation) return;
      tags = [];
      enabled = false;
      failed = true;
      problem = message(error);
    } finally {
      if (current === generation) loading = false;
    }
  }

  // Trả câu lỗi để hộp ở lại; ghi xong mới đọc lại danh sách.
  async function write(
    key: string,
    scopeId: string,
    send: (opId: OpId) => Promise<string | undefined>,
    names: [previous?: string, next?: string] = [],
  ): Promise<string | undefined> {
    try {
      const refused = await pending.run(key, send);
      if (refused !== undefined) return refused;
    } catch (error) {
      if (!isAppError(error)) return message(error);
      if (error.code === "module.off") api.features.invalidate();
      return error.code === "conflict.state" ? taken(scopeId) : message(error);
    }
    await Promise.all([read(scopeId), onchanged(...names)]);
    return undefined;
  }

  const taken = (scopeId: string): string =>
    t("ideas.tag_name.taken", { scope: scopeLabel(scopes, scopeId) });

  const create = (scope_id: string, name: string) =>
    write(`create:${scope_id}:${name}`, scope_id, async (op_id) => {
      const { tag } = await api.ideaTagCreate({ op_id, scope_id, name });
      // Lõi trả tag đang có khi trùng tên, còn tag mới mang chính `op_id`.
      return tag.id === op_id ? undefined : taken(scope_id);
    });

  const rename = (
    { id: tag_id, scope_id, name: old }: ScopedTag,
    name: string,
  ) =>
    write(
      `rename:${tag_id}:${name}`,
      scope_id,
      async (op_id) => {
        await api.ideaTagRename({ op_id, scope_id, tag_id, name });
        return undefined;
      },
      [old, name],
    );

  const remove = ({ id: tag_id, scope_id, name }: ScopedTag) =>
    write(
      `remove:${tag_id}`,
      scope_id,
      async (op_id) => {
        await api.ideaTagRemove({ op_id, scope_id, tag_id });
        return undefined;
      },
      [name],
    );

  // Tag của Thư viện có thể nằm ở ý của một Truyện, nên khi đó đếm ở mọi nơi.
  async function count({ id: tag_id, scope_id }: ScopedTag): Promise<number> {
    const totals = await Promise.all(
      [false, true].map(async (archived) => {
        const { total } = await api.ideaList({
          scope_id: scope_id === library ? undefined : scope_id,
          tag_id,
          archived,
          limit: 1,
        });
        return total ?? 0;
      }),
    );
    return totals.reduce((sum, total) => sum + total, 0);
  }
</script>

<TagManager
  bind:open
  bind:scope
  {tags}
  {scopes}
  library={library ?? undefined}
  writable={enabled && !loading && !api.readOnly()}
  {loading}
  {problem}
  onretry={failed ? () => void read(scope) : undefined}
  onscope={(id: string) => {
    tags = [];
    void read(id);
  }}
  oncreate={create}
  onrename={rename}
  onremove={remove}
  oncount={count}
/>
