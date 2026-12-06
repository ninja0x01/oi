import { createIdentityClient } from "@oi/api-client";
import type { NextRequest } from "next/server";
import { acceptsMutation, accessCookie, identityOrigin, readJsonObject, reply, validToken } from "@/lib/web-session";

export async function POST(request: NextRequest) {
  if (!acceptsMutation(request)) return reply(403);
  const token = request.cookies.get(accessCookie)?.value;
  if (!validToken(token)) return reply(401);
  const data = await readJsonObject(request, 16 * 1024);
  if (!data || typeof data.body !== "string" || typeof data.client_request_id !== "string") return reply(400);

  try {
    const client = createIdentityClient(identityOrigin());
    const { response } = await client.POST("/api/v1/posts", {
      body: { body: data.body, client_request_id: data.client_request_id },
      headers: { Authorization: `Bearer ${token}` },
      signal: AbortSignal.timeout(10_000),
    });
    if (response.ok) return reply(204);
    if ([400, 401, 409, 413, 422, 429].includes(response.status)) return reply(response.status);
  } catch {
    return reply(503);
  }
  return reply(503);
}
