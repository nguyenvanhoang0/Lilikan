// Dòng phiên bản để dán vào báo lỗi (phiếu P-F70, Phần 2).
import { t } from "../../i18n/translate";
import type { VaultAppInfoGetRes } from "../../types/gen/VaultAppInfoGetRes";

export type AppVersion = VaultAppInfoGetRes;

const COMMIT_LENGTH = 7;

export const versionText = ({ version, commit }: AppVersion): string =>
  t("settings_general.help.version.line", {
    version,
    build:
      commit?.slice(0, COMMIT_LENGTH) ??
      t("settings_general.help.version.local_build"),
  });
