import { createIdentityClient } from "@oi/api-client";
import type { NextRequest } from "next/server";
import { acceptsMutation, identityOrigin, loginReply, readLogin, reply } from "@/lib/web-session";

export async function POST(request: NextRequest) {
  if (!acceptsMutation(request)) return reply(403);
  const credentials = await readLogin(request);
  if (!credentials) return reply(400);

  try {
    const client = createIdentityClient(identityOrigin());
    const { data, response } = await client.POST("/api/v1/auth/login", {
      body: credentials,
      signal: AbortSignal.timeout(10_000),
    });
    if (response.status === 401 || response.status === 429) return reply(response.status);
    if (response.status === 200) return loginReply(data) ?? reply(503);
  } catch {
    return reply(503);
  }
  return reply(503);
}
