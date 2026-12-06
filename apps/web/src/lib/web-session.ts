import { type NextRequest, NextResponse } from "next/server";

export const accessCookie = "__Host-oi-access";
export const refreshCookie = "__Secure-oi-refresh";
const tokenFormat = /^[0-9a-f]{64}$/;

const cookieOptions = { httpOnly: true, secure: true, sameSite: "strict" } as const;

export function reply(status: number, body?: object) {
  const headers = { "Cache-Control": "no-store" };
  return body
    ? NextResponse.json(body, { status, headers })
    : new NextResponse(null, { status, headers });
}

export function acceptsMutation(request: NextRequest) {
  const origin = request.headers.get("origin");
  const configured = process.env.OI_WEB_ORIGIN?.trim();
  if (!origin) return false;
  if (configured) {
    try {
      const url = new URL(configured);
      return isWebOrigin(url) && origin === url.origin;
    } catch {
      return false;
    }
  }
  if (process.env.NODE_ENV === "production") return false;
  try {
    const url = new URL(origin);
    return isLoopback(url.hostname) && url.host === request.headers.get("host") && isWebOrigin(url);
  } catch {
    return false;
  }
}

function isLoopback(hostname: string) {
  return ["localhost", "127.0.0.1", "[::1]"].includes(hostname);
}

function isWebOrigin(url: URL) {
  return url.href === `${url.origin}/`
    && (url.protocol === "https:" || (url.protocol === "http:" && isLoopback(url.hostname)));
}

type ApiPath = "auth/login" | "auth/logout" | "auth/refresh" | "me/profile"
  | "auth/sessions" | `auth/sessions/${string}`
  | "auth/password-reset" | "auth/password-reset/confirm"
  | "me/blocks" | `me/blocks?after=${string}` | `me/blocks/${string}`
  | `me/follows/${string}`;

export function identityOrigin() {
  const url = new URL(process.env.OI_API_ORIGIN?.trim() || "http://127.0.0.1:8080");
  if (!isWebOrigin(url)) throw new Error("Invalid identity API origin");
  return url.origin;
}

export async function identityRequest(path: ApiPath, init?: RequestInit) {
  return fetch(new URL(`/api/v1/${path}`, identityOrigin()), {
    ...init,
    redirect: "error",
    cache: "no-store",
    signal: AbortSignal.timeout(10_000),
  });
}

export function jsonPost(body: object): RequestInit {
  return {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  };
}

export async function readJsonObject(request: NextRequest, maxLength = 4096): Promise<Record<string, unknown> | null> {
  if (request.headers.get("content-type")?.split(";")[0]?.trim() !== "application/json") return null;
  const reader = request.body?.pipeThrough(new TextDecoderStream("utf-8", { fatal: true })).getReader();
  if (!reader) return null;
  try {
    let body = "";
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      body += value;
      if (body.length > maxLength) {
        await reader.cancel();
        return null;
      }
    }
    const data: unknown = JSON.parse(body);
    if (!data || typeof data !== "object" || Array.isArray(data)) return null;
    return data as Record<string, unknown>;
  } catch {
    return null;
  }
}

export async function readLogin(request: NextRequest) {
  const data = await readJsonObject(request);
  if (!data) return null;
  const { email, password } = data;
  if (typeof email !== "string" || email.length > 254 || !email.trim()) return null;
  if (typeof password !== "string" || [...password].length < 12 || [...password].length > 128) return null;
  return { email: email.trim(), password, device_label: "Web browser" };
}

export function validToken(token: unknown): token is string {
  return typeof token === "string" && tokenFormat.test(token);
}

function validLifetime(value: unknown, maximum: number): value is number {
  return typeof value === "number" && Number.isInteger(value) && value > 0 && value <= maximum;
}

export function loginReply(data: unknown) {
  if (!data || typeof data !== "object" || !("session" in data)) return null;
  const { session } = data;
  if (!session || typeof session !== "object") return null;
  const { access_token, refresh_token, access_expires_in, refresh_expires_in } =
    session as Record<string, unknown>;

  if (!validToken(access_token) || !validToken(refresh_token)
    || !validLifetime(access_expires_in, 900)
    || !validLifetime(refresh_expires_in, 30 * 86_400)) return null;

  const response = reply(204);
  response.cookies.set(accessCookie, access_token, { ...cookieOptions, path: "/", maxAge: access_expires_in });
  response.cookies.set(refreshCookie, refresh_token, { ...cookieOptions, path: "/api/web/session", maxAge: refresh_expires_in });
  return response;
}

export function logoutReply(status = 204) {
  const response = reply(status);
  response.cookies.set(accessCookie, "", { ...cookieOptions, path: "/", maxAge: 0 });
  response.cookies.set(refreshCookie, "", { ...cookieOptions, path: "/api/web/session", maxAge: 0 });
  return response;
}
