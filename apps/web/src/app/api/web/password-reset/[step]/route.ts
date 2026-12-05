import type { NextRequest } from "next/server";
import { acceptsMutation, identityRequest, jsonPost, readJsonObject, reply } from "@/lib/web-session";

export async function POST(request: NextRequest, { params }: { params: Promise<{ step: string }> }) {
  if (!acceptsMutation(request)) return reply(403);
  const { step } = await params;
  if (step !== "request" && step !== "confirm") return reply(404);

  const data = await readJsonObject(request);
  const email = typeof data?.email === "string" ? data.email.trim() : "";
  if (!email || email.length > 254) return reply(400);

  let body: { email: string; code?: string; new_password?: string } = { email };
  if (step === "confirm") {
    const { code, new_password } = data ?? {};
    if (typeof code !== "string" || !/^[0-9]{6}$/.test(code) || typeof new_password !== "string") {
      return reply(400);
    }
    body = { email, code, new_password };
  }

  const path = step === "request" ? "auth/password-reset" : "auth/password-reset/confirm";
  try {
    const upstream = await identityRequest(path, jsonPost(body));
    if (upstream.status === 202 || upstream.status === 400) return reply(upstream.status);
  } catch {
    return reply(503);
  }
  return reply(503);
}
