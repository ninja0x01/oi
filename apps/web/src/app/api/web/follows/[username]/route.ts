import type { NextRequest } from "next/server";
import { blockUsername } from "@/lib/block-username";
import { acceptsMutation, accessCookie, identityRequest, reply, validToken } from "@/lib/web-session";

type Context = { params: Promise<{ username: string }> };

async function updateFollow(request: NextRequest, context: Context) {
  if (!acceptsMutation(request)) return reply(403);
  const token = request.cookies.get(accessCookie)?.value;
  if (!validToken(token)) return reply(401);
  const username = blockUsername((await context.params).username);
  if (!username) return reply(400);
  try {
    const response = await identityRequest(`me/follows/${username}`, {
      method: request.method,
      headers: { Authorization: `Bearer ${token}` },
    });
    if (response.status === 204 || response.status === 401 || response.status === 400) return reply(response.status);
  } catch {
    // Present the same retry state for an unavailable or unreachable service.
  }
  return reply(503);
}

export const PUT = updateFollow;
export const DELETE = updateFollow;
