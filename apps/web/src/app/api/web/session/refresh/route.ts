import type { NextRequest } from "next/server";
import { acceptsMutation, accessCookie, identityRequest, jsonPost, loginReply, logoutReply, refreshCookie, reply, validToken } from "@/lib/web-session";

export async function POST(request: NextRequest) {
  if (!acceptsMutation(request)) return reply(403);
  const access = request.cookies.get(accessCookie)?.value;
  const token = request.cookies.get(refreshCookie)?.value;
  if (!validToken(token)) return reply(401);

  try {
    if (validToken(access)) {
      const current = await identityRequest("me/profile", { headers: { Authorization: `Bearer ${access}` } });
      if (current.ok) return reply(204);
      if (current.status !== 401) return reply(503);
    }

    const upstream = await identityRequest("auth/refresh", jsonPost({ refresh_token: token }));
    if (upstream.status === 401) return logoutReply(401);
    if (upstream.status === 429) return reply(429);
    if (upstream.status === 200) return loginReply(await upstream.json()) ?? reply(503);
  } catch {
    return reply(503);
  }
  return reply(503);
}
