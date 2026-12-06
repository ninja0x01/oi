import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";

const origin = new URL(process.env.OI_TEST_WEB_ORIGIN);
const { OI_TEST_EMAIL: email, OI_TEST_PASSWORD: password } = process.env;
const { OI_TEST_FOLLOW_TARGET: followTarget, OI_TEST_FOLLOW_POST: followPost } = process.env;
assert.ok(["localhost", "127.0.0.1"].includes(origin.hostname) && email && password,
  "Use a local stack and a disposable verified account");

function post(path, payload, cookie, requestOrigin = origin.origin) {
  const headers = { Origin: requestOrigin, "Content-Type": "application/json" };
  if (cookie) headers.Cookie = cookie;
  return fetch(new URL(path, origin), { method: "POST", headers, body: JSON.stringify(payload) });
}

async function feed(cookie) {
  const response = await fetch(new URL("/feed", origin), { headers: cookie ? { Cookie: cookie } : {} });
  assert.equal(response.status, 200);
  assert.match(response.headers.get("cache-control"), /no-store/);
  return (await response.text()).replaceAll("<!-- -->", "");
}

async function checkFollow(cookie, username, expectedPost) {
  const url = new URL(`/api/web/follows/${encodeURIComponent(username)}`, origin);
  const profile = new URL("/profiles", origin);
  profile.searchParams.set("username", username);
  const profileMarkup = async () => {
    const response = await fetch(profile, { headers: { Cookie: cookie } });
    assert.equal(response.status, 200);
    assert.match(response.headers.get("cache-control"), /no-store/);
    return response.text();
  };
  const update = (method, sessionCookie, requestOrigin = origin.origin) => fetch(url, {
    method,
    headers: sessionCookie ? { Cookie: sessionCookie, Origin: requestOrigin } : { Origin: requestOrigin },
  });
  assert.equal((await update("PUT")).status, 401);
  assert.equal((await update("PUT", cookie, "https://unrelated.invalid")).status, 403);
  assert.match(await profileMarkup(), />Follow<\/button>/);
  assert.ok(!(await feed(cookie)).includes(expectedPost));
  assert.equal((await update("PUT", cookie)).status, 204);
  try {
    assert.equal((await update("PUT", cookie)).status, 204);
    assert.match(await profileMarkup(), />Unfollow<\/button>/);
    assert.ok((await feed(cookie)).includes(expectedPost));
  } finally {
    assert.equal((await update("DELETE", cookie)).status, 204);
  }
  assert.match(await profileMarkup(), />Follow<\/button>/);
  assert.ok(!(await feed(cookie)).includes(expectedPost));
  console.log("Web follow authorization, profile state, and feed visibility passed.");
}

const draft = { client_request_id: randomUUID(), body: "A disposable published feed post. " + randomUUID() };
assert.match(await feed(), /Sign in to see posts/);
assert.equal((await post("/api/web/posts", draft)).status, 401);

const login = await post("/api/web/session/login", { email, password });
assert.equal(login.status, 204);
const cookies = login.headers.getSetCookie();
const access = cookies.find((cookie) => cookie.startsWith("__Host-oi-access=")).split(";")[0];
const refresh = cookies.find((cookie) => cookie.startsWith("__Secure-oi-refresh=")).split(";")[0];

try {
  assert.equal((await post("/api/web/posts", draft, access, "https://unrelated.invalid")).status, 403);
  assert.equal((await post("/api/web/posts", { ...draft, body: " " }, access)).status, 400);
  assert.equal((await post("/api/web/posts", draft, access)).status, 204);
  assert.equal((await post("/api/web/posts", draft, access)).status, 204);
  const markup = await feed(access);
  const posts = [...markup.matchAll(/<article\b[^>]*>([\s\S]*?)<\/article>/g)];
  assert.equal(posts.filter((match) => match[1].includes(draft.body)).length, 1);
  assert.ok(!(await feed()).includes(draft.body));
  if (followTarget && followPost) await checkFollow(access, followTarget, followPost);
} finally {
  assert.equal((await post("/api/web/session/logout", {}, refresh)).status, 204);
}
console.log("Web feed sign-in, origin checks, publishing, idempotency, and privacy passed.");
