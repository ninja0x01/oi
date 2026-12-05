import type { NextRequest } from "next/server";
import { acceptsMutation, accessCookie, identityRequest, readJsonObject, reply, validToken } from "@/lib/web-session";

export async function PUT(request: NextRequest) {
  if (!acceptsMutation(request)) return reply(403);
  const token = request.cookies.get(accessCookie)?.value;
  if (!validToken(token)) return reply(401);
  const data = await readJsonObject(request);
  if (!data) return reply(400);
  const { display_name, biography, visibility } = data;
  if (typeof display_name !== "string" || typeof biography !== "string"
    || typeof visibility !== "string") return reply(400);

  try {
    const response = await identityRequest("me/profile", {
      method: "PUT",
      headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
      body: JSON.stringify({ display_name, biography, visibility }),
    });
    if (response.ok) return reply(204);
    if ([400, 401, 404].includes(response.status)) return reply(response.status);
  } catch {
    return reply(503);
  }
  return reply(503);
}
