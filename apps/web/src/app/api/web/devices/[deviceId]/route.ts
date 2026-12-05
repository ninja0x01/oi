import type { NextRequest } from "next/server";
import { isDeviceId } from "@/lib/devices";
import { acceptsMutation, accessCookie, identityRequest, reply, validToken } from "@/lib/web-session";

export async function DELETE(request: NextRequest, { params }: { params: Promise<{ deviceId: string }> }) {
  if (!acceptsMutation(request)) return reply(403);
  const token = request.cookies.get(accessCookie)?.value;
  if (!validToken(token)) return reply(401);
  const { deviceId } = await params;
  if (!isDeviceId(deviceId)) return reply(404);

  try {
    const response = await identityRequest(`auth/sessions/${deviceId}`, {
      method: "DELETE",
      headers: { Authorization: `Bearer ${token}` },
    });
    if ([204, 401, 404].includes(response.status)) return reply(response.status);
  } catch {
    return reply(503);
  }
  return reply(503);
}
