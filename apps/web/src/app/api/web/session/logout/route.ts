import type { NextRequest } from "next/server";
import { acceptsMutation, identityRequest, jsonPost, logoutReply, refreshCookie, reply, validToken } from "@/lib/web-session";

export async function POST(request: NextRequest) {
  if (!acceptsMutation(request)) return reply(403);
  const token = request.cookies.get(refreshCookie)?.value;
  if (!validToken(token)) return logoutReply();

  try {
    const upstream = await identityRequest("auth/logout", jsonPost({ refresh_token: token }));
    if (upstream.status === 204) return logoutReply();
  } catch {
    return reply(503);
  }
  return reply(503);
}
