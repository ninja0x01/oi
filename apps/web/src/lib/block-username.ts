export function blockUsername(value: string) {
  const trimmed = value.trim();
  if (!/^[a-z0-9_][a-z0-9._]{1,28}[a-z0-9_]$/i.test(trimmed) || trimmed.includes("..")) {
    return null;
  }
  return trimmed.toLowerCase();
}
