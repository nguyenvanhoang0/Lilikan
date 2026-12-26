// Chữ của bộ công cụ (phiếu P-B84; A22 mục 1).
import { t } from "../../i18n/translate";
import type { PreviewLine } from "./preview";
import {
  isVolume,
  type Catalog,
  type KitConfig,
  type Mode,
  type ToolEdit,
  type ToolScope,
} from "./toolset";

export type LineLabel = "on" | "off" | "change" | "keep";

export interface VolumeOption {
  readonly id: string;
  readonly title: string;
}

const LISTS = new Intl.ListFormat("vi", { type: "conjunction" });

export const moduleName = (id: string): string => t(`toolset.module.${id}`);
export const modeName = (mode: Mode): string => t(`toolset.mode.${mode}`);

export const moduleNames = (ids: readonly string[]): string =>
  LISTS.format(ids.map(moduleName));

const featureNames = (catalog: Catalog, keys: readonly string[]): string =>
  LISTS.format(
    catalog.modules
      .flatMap(({ features }) => features)
      .filter(({ key }) => keys.includes(key))
      .map(({ name }) => name),
  );

const kitName = (
  kits: readonly { key: string; name: string }[],
  key: string,
): string => kits.find((kit) => kit.key === key)?.name ?? key;

// «Kết hợp», hoặc «Kết hợp + Trinh thám…».
export const kitSummary = (
  catalog: Catalog,
  { base, packs }: KitConfig,
): string =>
  [
    kitName(catalog.bases, base),
    ...packs.map((key) => kitName(catalog.packs, key)),
  ].join(" + ");

export function editTitle(
  catalog: Catalog,
  config: KitConfig,
  scope: ToolScope,
  edit: ToolEdit,
): string {
  switch (edit.kind) {
    case "switch":
      return t(edit.on ? "toolset.edit.on" : "toolset.edit.off", {
        name: moduleName(edit.module),
      });
    case "level":
      return t("toolset.edit.level", {
        name: moduleName(edit.module),
        level: modeName(edit.level),
      });
    case "reset":
      return t(isVolume(scope) ? "toolset.edit.follow" : "toolset.edit.reset", {
        name: moduleName(edit.module),
      });
    case "base":
      return t("toolset.edit.base", {
        name: kitName(catalog.bases, edit.base),
      });
    case "packs": {
      const added = edit.packs.find((key) => !config.packs.includes(key));
      if (added !== undefined)
        return t("toolset.edit.add_pack", {
          name: kitName(catalog.packs, added),
        });
      const removed = config.packs.filter((key) => !edit.packs.includes(key));
      const [only] = removed;
      return only !== undefined && removed.length === 1
        ? t("toolset.edit.remove_pack", { name: kitName(catalog.packs, only) })
        : t("toolset.edit.clear_packs");
    }
  }
}

export const lineLabel = ({ kind }: PreviewLine): LineLabel => {
  if (kind === "on" || kind === "off") return kind;
  return kind === "level" || kind === "features" ? "change" : "keep";
};

export function lineText(
  catalog: Catalog,
  line: PreviewLine,
  context: {
    readonly storyTitle: string;
    readonly volumes: readonly VolumeOption[];
    readonly wikiProfiles: number;
  },
): string {
  if (line.kind === "story")
    return t("toolset.line.story", { title: context.storyTitle });
  if (line.kind === "data")
    return line.wiki
      ? t("toolset.line.data_wiki", { count: context.wikiProfiles })
      : t("toolset.line.data");

  const volume = context.volumes.find(({ id }) => id === line.volume)?.title;
  const plain = moduleName(line.module);
  const name =
    volume === undefined
      ? plain
      : t("toolset.line.in_volume", { name: plain, volume });
  switch (line.kind) {
    case "on":
      return t("toolset.line.on", { name, level: modeName(line.mode) });
    case "off":
      return line.blockedBy.length > 0
        ? t("toolset.line.off_blocked", {
            name,
            roots: moduleNames(line.blockedBy),
          })
        : t(line.unneeded ? "toolset.line.off_unneeded" : "toolset.line.off", {
            name,
          });
    case "level":
      return t("toolset.line.level", {
        name,
        from: modeName(line.from),
        to: modeName(line.to),
      });
    case "features": {
      const added = featureNames(catalog, line.added);
      const removed = featureNames(catalog, line.removed);
      if (removed === "") return t("toolset.line.added", { name, added });
      if (added === "") return t("toolset.line.removed", { name, removed });
      return t("toolset.line.swapped", { name, added, removed });
    }
    case "blocked":
      return t("toolset.line.blocked", {
        name,
        roots: moduleNames(line.blockedBy),
      });
    case "volume":
      return line.mode === "off"
        ? t("toolset.line.volume_off", { volume: volume ?? "", name: plain })
        : t("toolset.line.volume", {
            volume: volume ?? "",
            name: plain,
            level: modeName(line.mode),
          });
  }
}
