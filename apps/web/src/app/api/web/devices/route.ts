import type { NextRequest } from "next/server";
import { listDevices } from "@/lib/devices";
import { accessCookie, reply } from "@/lib/web-session";

export async function GET(request: NextRequest) {
  const result = await listDevices(request.cookies.get(accessCookie)?.value);
  return result.status === 200 ? reply(200, { devices: result.devices }) : reply(result.status);
}
