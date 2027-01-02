<!-- Nhóm Phím tắt (A22 `s_s_keys`): lọc theo chữ hoặc nhóm, gán, bỏ, về mặc định; mọi thay đổi có Hoàn tác. -->
<script lang="ts">
  import { tick } from "svelte";
  import { t } from "../../i18n/translate";
  import { showToast } from "../../shell/toast";
  import { foldVi } from "../../text/fold-vi";
  import Button from "../../ui/basic/Button.svelte";
  import Dropdown from "../../ui/overlay/Dropdown.svelte";
  import AssignKeyDialog from "./AssignKeyDialog.svelte";
  import SearchBox from "./SearchBox.svelte";
  import {
    assignKey,
    COMMAND_GROUPS,
    COMMANDS,
    DEFAULT_BINDINGS,
    needsAttention,
    warningOf,
    type Bindings,
    type ShortcutCommand,
  } from "./shortcuts";

  interface Props {
    live?: boolean;
    bindings: Bindings;
    disabled: boolean;
    onchange: (bindings: Bindings) => void;
  }

  let { live = false, bindings, disabled, onchange }: Props = $props();

  const commands = $derived(
    live
      ? COMMANDS.filter((command) =>
          [
            "new_draft",
            "undo",
            "redo",
            "bold",
            "italic",
            "find",
            "replace",
            "quick_open",
            "search",
            "settings",
            "command_palette",
          ].includes(command.id),
        )
      : COMMANDS,
  );
  const filters = $derived([
    "all",
    ...(live ? [] : ["attention"]),
    ...COMMAND_GROUPS.filter((id) => commands.some((c) => c.group === id)),
  ]);
  let query = $state("");
  let filter = $state<string>("all");
  let editing = $state<ShortcutCommand | null>(null);
  let dialogOpen = $state(false);

  const name = (command: ShortcutCommand) =>
    t(`settings_general.command.${command.id}`);
  const keysOf = (command: ShortcutCommand) => bindings[command.id] ?? "";
  const changed = $derived(
    COMMANDS.some((command) => keysOf(command) !== command.keys),
  );
  const groups = $derived.by(() => {
    const needle = foldVi(query.trim());
    return COMMAND_GROUPS.map((group) => ({
      group,
      commands: commands.filter(
        (command) =>
          command.group === group &&
          (filter === "all" ||
            (filter === "attention"
              ? needsAttention(keysOf(command))
              : filter === group)) &&
          foldVi(`${name(command)} ${keysOf(command)}`).includes(needle),
      ),
    })).filter(({ commands }) => commands.length > 0);
  });

  function note(command: ShortcutCommand): string {
    if (command.fixed) return t("settings_general.keys.fixed");
    const warning = warningOf(keysOf(command));
    return [
      command.id === "undo" && t("settings_general.keys.note.undo"),
      keysOf(command) !== command.keys && t("settings_general.keys.changed"),
      warning && t(`settings_general.keys.note.${warning}`),
    ]
      .filter(Boolean)
      .join(" · ");
  }

  // Hoàn tác có thể chạy khi nhóm này đã rời màn hoặc đã dựng lại, nên tìm trong trang đang mở, không giữ phần tử.
  // Dòng rời bộ lọc thì focus về ô lọc; đang ở nhóm khác hoặc ở kết quả tìm thì về tiêu đề.
  async function focusCommand(id?: string) {
    await tick();
    const page = globalThis.document.querySelector("[data-settings-general]");
    const target =
      page?.querySelector<HTMLElement>(
        `[data-command="${id}"] button:enabled`,
      ) ??
      page?.querySelector<HTMLElement>('[data-setting="filter"] input') ??
      page?.querySelector<HTMLElement>("h2");
    target?.focus();
  }

  function change(next: Bindings, message: string, focusBack: () => void) {
    const previous = bindings;
    onchange(next);
    showToast({
      message,
      onundo: () => {
        onchange(previous);
        focusBack();
      },
    });
  }

  function assign(command: ShortcutCommand, chord: string) {
    if (chord !== keysOf(command))
      change(
        assignKey(bindings, command.id, chord),
        chord
          ? t("settings_general.keys.assigned", {
              keys: chord,
              name: name(command),
            })
          : t("settings_general.keys.removed", { name: name(command) }),
        () => void focusCommand(command.id),
      );
    void focusCommand(command.id);
  }
</script>

<div class="keys">
  <div class="tools">
    <div class="filter" data-setting="filter">
      <div data-control>
        <SearchBox
          label={t("settings_general.keys.filter")}
          placeholder={t("settings_general.keys.filter_placeholder")}
          bind:value={query}
        />
      </div>
    </div>
    <Dropdown
      label={t("settings_general.keys.group_filter")}
      options={filters.map((value) => ({
        value,
        label: t(`settings_general.keys.filter.${value}`),
      }))}
      bind:value={filter}
    />
    <span class="count">
      {t("settings_general.keys.count", { count: commands.length })}
    </span>
    {#if !live}<Button
        label={t("settings_general.keys.reset")}
        disabled={disabled || !changed}
        onclick={() => {
          change(
            DEFAULT_BINDINGS,
            t("settings_general.keys.reset_done"),
            () => void focusCommand(),
          );
          void focusCommand();
        }}
      />{/if}
  </div>

  {#if groups.length === 0}
    <p role="status">{t("settings_general.keys.none")}</p>
  {/if}
  {#each groups as { group, commands } (group)}
    <h3 id={`keys-${group}`}>{t(`settings_general.keys.filter.${group}`)}</h3>
    <ul aria-labelledby={`keys-${group}`}>
      {#each commands as command (command.id)}
        <li data-command={command.id}>
          <span class="command">
            {name(command)}
            {#if note(command)}
              <small class:warn={warningOf(keysOf(command)) !== null}>
                {note(command)}
              </small>
            {/if}
          </span>
          {#if keysOf(command)}
            <kbd>{keysOf(command)}</kbd>
          {:else}
            <span class="unassigned">
              {t("settings_general.keys.unassigned")}
            </span>
          {/if}
          <span class="action">
            {#if !live && !command.fixed}
              <button
                type="button"
                aria-label={t("settings_general.keys.assign_to", {
                  name: name(command),
                })}
                {disabled}
                onclick={() => {
                  editing = command;
                  dialogOpen = true;
                }}
              >
                {t("settings_general.keys.assign_open")}
              </button>
            {/if}
          </span>
        </li>
      {/each}
    </ul>
  {/each}
</div>

{#if editing}
  <AssignKeyDialog
    bind:open={dialogOpen}
    command={editing}
    {bindings}
    onassign={assign}
  />
{/if}

<style>
  .keys {
    max-inline-size: calc(13 * var(--space-8) + 2 * var(--space-6));
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    margin-block-start: var(--space-4);
  }

  .filter {
    flex: 0 1 calc(var(--space-8) * 4);
  }

  .count {
    flex: 1;
  }

  .count,
  small,
  .unassigned,
  p {
    color: var(--color-text-muted);
    font-size: var(--font-size-secondary);
    line-height: var(--line-height-secondary);
  }

  h3 {
    margin: var(--space-4) 0 var(--space-1);
    color: var(--color-text-muted);
    font-size: var(--font-size-label);
    font-weight: var(--font-weight-strong);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  ul {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto calc(
        var(--space-8) + var(--space-6)
      );
    align-items: center;
    gap: var(--space-3);
    min-block-size: calc(var(--control-height) + var(--space-1));
    padding: var(--space-1) var(--space-2);
    border-block-end: var(--border-width) solid var(--color-line);
  }

  small {
    display: block;
  }

  small.warn {
    color: var(--color-warm);
  }

  kbd {
    padding: var(--space-1) var(--space-2);
    border: var(--border-width) solid var(--color-line);
    border-radius: var(--radius-control);
    background: var(--color-paper);
    color: var(--color-text);
    font-family: "Cascadia Mono", Consolas, monospace;
    font-size: var(--font-size-label);
    line-height: 1;
  }

  .action {
    justify-self: end;
  }

  .action button {
    min-block-size: calc(var(--space-6));
    padding-inline: var(--space-2);
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-text);
    font: inherit;
    font-size: var(--font-size-secondary);
    white-space: nowrap;
    cursor: pointer;
  }

  .action button:hover:enabled {
    background: var(--color-selected);
  }

  .action button:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-focus);
  }

  .action button:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
