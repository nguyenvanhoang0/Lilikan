"""Sinh chữ ký lệnh và hằng TypeScript từ hợp đồng v0."""

import json
import tomllib
from hashlib import sha256
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CONTRACTS = ROOT / "docs/phat-trien/hop-dong"
COMMANDS_DIR = ROOT / "app/src/lib/bridge/gen"
TYPES_DIR = ROOT / "app/src/lib/types/gen"
HEADER = "// Sinh bởi tools/gen_ts.py. Không sửa tay."
INTERNAL_ERROR = "internal.bug"


def read_toml(path: Path) -> tuple[dict, str]:
    text = path.read_text(encoding="utf-8")
    digest = sha256(text.encode("utf-8")).hexdigest()
    return tomllib.loads(text), f"// {path.relative_to(ROOT).as_posix()} · SHA-256 {digest}"


def code_map(codes) -> dict[str, str]:
    return {code: code for code in codes}


def generate_codes(catalog: dict, errors: dict) -> str:
    groups = {
        "KIND": code_map(catalog["kind"]),
        "OPEN_KIND": {
            name: code_map(entry["ma"]) for name, entry in catalog["ma_mo"].items()
        },
        "EVENT_KIND": code_map(catalog["event_kind"]),
        "SETTING_KEY": {
            scope: code_map(entries) for scope, entries in catalog["setting"].items()
        },
        "ERROR_CODE": code_map(errors["ma"]),
        "ERROR_RETRY": {code: entry["retry"] for code, entry in errors["ma"].items()},
    }
    blocks = []
    for name, group in groups.items():
        values = json.dumps(group, ensure_ascii=False, indent=2, sort_keys=True)
        blocks.append(f"export const {name} = {values} as const;")
    return "\n\n".join(blocks)


def error_handling() -> str:
    return f"""function isFieldError(field: unknown): field is FieldError {{
  return (
    typeof field === "object" &&
    field !== null &&
    "field" in field &&
    typeof field.field === "string" &&
    "reason_key" in field &&
    typeof field.reason_key === "string"
  );
}}

// MHT-03: giá trị lỗi IPC phải khớp danh mục, kể cả cờ thử lại.
export function isAppError(error: unknown): error is AppError {{
  return (
    typeof error === "object" &&
    error !== null &&
    "code" in error &&
    typeof error.code === "string" &&
    Object.prototype.hasOwnProperty.call(ERROR_RETRY, error.code) &&
    "retry" in error &&
    error.retry === ERROR_RETRY[error.code as keyof typeof ERROR_RETRY] &&
    "detail" in error &&
    (error.detail === null || typeof error.detail === "string") &&
    "fields" in error &&
    (error.fields === null ||
      (Array.isArray(error.fields) && Array.from(error.fields).every(isFieldError)))
  );
}}

function throwAppError(error: unknown): never {{
  if (isAppError(error)) throw error;

  // Lỗi vận chuyển IPC có thể là chuỗi hoặc đối tượng ngoài hợp đồng.
  throw {{
    code: ERROR_CODE["{INTERNAL_ERROR}"],
    retry: ERROR_RETRY["{INTERNAL_ERROR}"],
    detail: error instanceof Error ? error.message : typeof error === "string" ? error : null,
    fields: null,
  }} satisfies AppError;
}}"""


def command_type_stem(command: str) -> str:
    return "".join(word.capitalize() for word in command.split("_"))


def generate_commands(commands: dict) -> str:
    type_import = "../../types/gen"
    imports = [
        'import { invoke } from "@tauri-apps/api/core";',
        f'import type {{ AppError }} from "{type_import}/AppError";',
        f'import type {{ FieldError }} from "{type_import}/FieldError";',
        f'import {{ ERROR_CODE, ERROR_RETRY }} from "{type_import}/codes";',
    ]
    placeholders = []
    wrappers = []
    for command in sorted(commands):
        type_stem = command_type_stem(command)
        name = type_stem[:1].lower() + type_stem[1:]
        req, res = f"{type_stem}Req", f"{type_stem}Res"
        for type_name in (req, res):
            if (TYPES_DIR / f"{type_name}.ts").is_file():
                imports.append(f'import type {{ {type_name} }} from "{type_import}/{type_name}";')
            else:
                placeholders.append(f"type {type_name} = unknown; // Chờ ts-rs sinh kiểu.")
        wrappers.append(
            f"export function {name}(req: {req}): Promise<{res}> {{\n"
            f'  return invoke<{res}>("{command}", {{ req }}).catch(throwAppError);\n'
            "}"
        )

    blocks = ["\n".join(imports)]
    if placeholders:
        blocks.append("\n".join(placeholders))
    blocks.extend([error_handling(), *wrappers])
    return "\n\n".join(blocks)


def generate() -> dict[Path, str]:
    catalog, catalog_source = read_toml(ROOT / "docs/phat-trien/sqlite/danh_muc_ma.toml")
    errors, errors_source = read_toml(CONTRACTS / "loi.toml")
    commands, commands_source = read_toml(CONTRACTS / "lenh_nen_v0.toml")
    return {
        TYPES_DIR / "codes.ts": f"{HEADER}\n{catalog_source}\n{errors_source}\n\n{generate_codes(catalog, errors)}\n",
        COMMANDS_DIR / "commands.ts": f"{HEADER}\n{commands_source}\n{errors_source}\n\n{generate_commands(commands['lenh'])}\n",
    }


def write_generated_files() -> None:
    for path, content in generate().items():
        if path.is_file() and path.read_text(encoding="utf-8") == content:
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8", newline="\n")


if __name__ == "__main__":
    write_generated_files()
