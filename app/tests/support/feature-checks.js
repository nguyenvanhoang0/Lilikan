// Luật của thư mục màn (phiếu P-B62): id màn và khóa chữ là duy nhất trong toàn app. Lỗi nêu đủ hai đường dẫn
// để hai người làm song song biết ngay trùng với ai.

// `sources`: [{ path, views }], mỗi phần tử là một tệp đăng ký.
export function viewProblems(sources) {
  const problems = [];
  const owners = new Map();
  for (const { path, views } of sources) {
    for (const { id } of views) {
      if (!/^[a-z0-9-]+$/.test(id))
        problems.push(`invalid id "${id}": ${path}`);
      const owner = owners.get(id);
      if (owner !== undefined)
        problems.push(`duplicate id "${id}": ${owner}, ${path}`);
      else owners.set(id, path);
    }
  }
  return problems;
}

// `sources`: [{ path, messages, folder }]; tệp chữ chung không có `folder` nên không cần tiền tố.
export function messageProblems(sources) {
  const problems = [];
  const owners = new Map();
  for (const { path, messages, folder } of sources) {
    const prefix = folder?.replaceAll("-", "_");
    for (const key of Object.keys(messages)) {
      if (prefix !== undefined && !key.startsWith(`${prefix}.`))
        problems.push(`key "${key}" lacks prefix "${prefix}.": ${path}`);
      const owner = owners.get(key);
      if (owner !== undefined)
        problems.push(`duplicate key "${key}": ${owner}, ${path}`);
      else owners.set(key, path);
    }
  }
  return problems;
}
