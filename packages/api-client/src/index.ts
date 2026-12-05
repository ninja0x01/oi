import createClient from "openapi-fetch";
import type { paths } from "./identity.generated";

export type { components, operations, paths } from "./identity.generated";

export function createIdentityClient(origin: string) {
  const url = new URL(origin);
  const loopback = ["localhost", "127.0.0.1", "[::1]"].includes(url.hostname);
  if (url.href !== `${url.origin}/`
    || (url.protocol !== "https:" && !(url.protocol === "http:" && loopback))) {
    throw new Error("Invalid identity API origin");
  }
  return createClient<paths>({
    baseUrl: url.origin,
    cache: "no-store",
    credentials: "omit",
    redirect: "error",
  });
}
