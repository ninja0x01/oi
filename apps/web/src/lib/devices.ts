import { identityRequest, validToken } from "./web-session";

export type Device = {
  session_id: string;
  device_label: string | null;
  created_at_epoch: number;
  expires_at_epoch: number;
  current: boolean;
};

export function isDeviceId(value: unknown): value is string {
  return typeof value === "string" && /^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(value);
}

function isTimestamp(value: unknown): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value >= 0 && value < 8_640_000_000_000;
}

function readDevice(value: unknown): Device | null {
  if (!value || typeof value !== "object") return null;
  const { session_id, device_label, created_at_epoch, expires_at_epoch, current } = value as Record<string, unknown>;
  if (!isDeviceId(session_id) || (device_label !== null && typeof device_label !== "string")
    || !isTimestamp(created_at_epoch) || !isTimestamp(expires_at_epoch) || typeof current !== "boolean") return null;
  return { session_id, device_label, created_at_epoch, expires_at_epoch, current };
}

type ListResult = { status: 200; devices: Device[] } | { status: 401 | 503 };

export async function listDevices(token: string | undefined): Promise<ListResult> {
  if (!validToken(token)) return { status: 401 };
  try {
    const response = await identityRequest("auth/sessions", { headers: { Authorization: `Bearer ${token}` } });
    if (response.status === 401) return { status: 401 };
    if (!response.ok) return { status: 503 };

    const data: unknown = await response.json();
    if (!data || typeof data !== "object" || !("sessions" in data) || !Array.isArray(data.sessions)) {
      return { status: 503 };
    }
    const devices = data.sessions.map(readDevice);
    if (!devices.every((device) => device !== null)) return { status: 503 };
    return { status: 200, devices };
  } catch {
    return { status: 503 };
  }
}
