import type { NextRequest } from "next/server";
import { blockUsername } from "@/lib/block-username";
import { acceptsMutation, accessCookie, identityRequest, reply, validToken } from "@/lib/web-session";

type Context = { params: Promise<{ username: string }> };

async function updateBlock(request: NextRequest, context: Context, method: "PUT" | "DELETE") {
  if (!acceptsMutation(request)) return reply(403);
  const token = request.cookies.get(accessCookie)?.value;
  if (!validToken(token)) return reply(401);
  const username = blockUsername((await context.params).username);
  if (!username) return reply(400);
  try {
    const response = await identityRequest(`me/blocks/${username}`, {
      method,
      headers: { Authorization: `Bearer ${token}` },
    });
    if (response.status === 204 || response.status === 401 || response.status === 400) return reply(response.status);
  } catch {
    return reply(503);
  }
  return reply(503);
}

export function PUT(request: NextRequest, context: Context) {
  return updateBlock(request, context, "PUT");
}

export function DELETE(request: NextRequest, context: Context) {
  return updateBlock(request, context, "DELETE");
}
