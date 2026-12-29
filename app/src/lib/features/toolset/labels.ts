// Chữ của bộ công cụ (phiếu P-B84, P-E04; A22 mục 1).
import { t } from "../../i18n/translate";
import type { PreviewLine } from "./preview";
import {
  isVolume,
  type KitChoice,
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
export const baseName = (key: string): string => t(`toolset.base.${key}`);
export const packName = (key: string): string => t(`toolset.pack.${key}`);
export const packGroupName = (key: string): string =>
  t(`toolset.pack_group.${key}`);

export const moduleNames = (ids: readonly string[]): string =>
  LISTS.format(ids.map(moduleName));

const featureNames = (keys: readonly string[]): string =>
  LISTS.format(keys.map((key) => t(`toolset.feature.${key}`)));

// «Kết hợp», «Kết hợp + Trinh thám…», hoặc «Theo mặc định lúc tạo Truyện».
export const kitSummary = ({ base, packs }: KitChoice): string =>
  [
    base === null ? t("toolset.page.base_received") : baseName(base),
    ...packs.map(packName),
  ].join(" + ");

export function editTitle(
  kit: KitChoice,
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
      return t("toolset.edit.base", { name: baseName(edit.base) });
    case "packs": {
      const added = edit.packs.find((key) => !kit.packs.includes(key));
      if (added !== undefined)
        return t("toolset.edit.add_pack", { name: packName(added) });
      const removed = kit.packs.filter((key) => !edit.packs.includes(key));
      const [only] = removed;
      return only !== undefined && removed.length === 1
        ? t("toolset.edit.remove_pack", { name: packName(only) })
        : t("toolset.edit.clear_packs");
    }
  }
}

export const lineLabel = ({ kind }: PreviewLine): LineLabel => {
  if (kind === "on" || kind === "off") return kind;
  return kind === "level" || kind === "features" ? "change" : "keep";
};

export function lineText(
  line: PreviewLine,
  context: {
    readonly storyTitle: string;
    readonly volumes: readonly VolumeOption[];
  },
): string {
  if (line.kind === "story")
    return t("toolset.line.story", { title: context.storyTitle });
  if (line.kind === "data") return t("toolset.line.data");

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
      return line.missing.length > 0
        ? t("toolset.line.off_blocked", {
            name,
            roots: moduleNames(line.missing),
          })
        : t("toolset.line.off", { name });
    case "level":
      return t("toolset.line.level", {
        name,
        from: modeName(line.from),
        to: modeName(line.to),
      });
    case "features": {
      const added = featureNames(line.added);
      const removed = featureNames(line.removed);
      if (removed === "") return t("toolset.line.added", { name, added });
      if (added === "") return t("toolset.line.removed", { name, removed });
      return t("toolset.line.swapped", { name, added, removed });
    }
    case "blocked":
      return t("toolset.line.blocked", {
        name,
        roots: moduleNames(line.missing),
      });
    case "volume": {
      const place = { volume: volume ?? "", name: plain };
      if (line.mode === "off") return t("toolset.line.volume_off", place);
      const level = modeName(line.mode);
      return line.missing.length > 0
        ? t("toolset.line.volume_missing", {
            ...place,
            level,
            roots: moduleNames(line.missing),
          })
        : t("toolset.line.volume", { ...place, level });
    }
  }
}
