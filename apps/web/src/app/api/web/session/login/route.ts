import type { NextRequest } from "next/server";
import { acceptsMutation, identityRequest, jsonPost, loginReply, readLogin, reply } from "@/lib/web-session";

export async function POST(request: NextRequest) {
  if (!acceptsMutation(request)) return reply(403);
  const credentials = await readLogin(request);
  if (!credentials) return reply(400);

  try {
    const upstream = await identityRequest("auth/login", jsonPost(credentials));
    if (upstream.status === 401 || upstream.status === 429) return reply(upstream.status);
    if (upstream.status === 200) return loginReply(await upstream.json()) ?? reply(503);
  } catch {
    return reply(503);
  }
  return reply(503);
}
