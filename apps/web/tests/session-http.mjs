import assert from "node:assert/strict";

// Run against a local Next.js and Rust stack with a disposable, verified test user.
const origin = process.env.OI_TEST_WEB_ORIGIN;
const email = process.env.OI_TEST_EMAIL;
const password = process.env.OI_TEST_PASSWORD;
const username = process.env.OI_TEST_USERNAME;
assert.ok(origin && email && password && username, "Set the four OI_TEST variables");
assert.ok(["localhost", "127.0.0.1"].includes(new URL(origin).hostname), "Use a local test stack");

function post(action, { body, cookie, requestOrigin = origin } = {}) {
  const headers = { Origin: requestOrigin };
  if (body) headers["Content-Type"] = "application/json";
  if (cookie) headers.Cookie = cookie;
  return fetch(`${origin}/api/web/session/${action}`, {
    method: "POST",
    headers,
    body: body ? JSON.stringify(body) : undefined,
  });
}

async function account(cookie) {
  const response = await fetch(`${origin}/account`, { headers: cookie ? { Cookie: cookie } : {} });
  assert.equal(response.status, 200);
  assert.match(response.headers.get("cache-control"), /no-store/);
  const html = await response.text();
  return html.replaceAll("<!-- -->", "");
}

function readSession(response) {
  assert.equal(response.status, 204);
  assert.equal(response.headers.get("cache-control"), "no-store");
  const cookies = response.headers.getSetCookie();
  assert.equal(cookies.length, 2);
  const access = cookies.find((cookie) => cookie.startsWith("__Host-oi-access="));
  const refresh = cookies.find((cookie) => cookie.startsWith("__Secure-oi-refresh="));
  assert.ok(access && refresh);
  for (const cookie of [access, refresh]) {
    assert.match(cookie, /; Secure/i);
    assert.match(cookie, /; HttpOnly/i);
    assert.match(cookie, /; SameSite=Strict/i);
    assert.doesNotMatch(cookie, /; Domain=/i);
  }
  assert.match(access, /; Path=\/;/i);
  assert.match(refresh, /; Path=\/api\/web\/session;/i);
  return { access: access.split(";")[0], refresh: refresh.split(";")[0] };
}

assert.equal((await post("login", { requestOrigin: "https://unrelated.invalid", body: { email, password } })).status, 403);
assert.equal((await post("login", { body: { email, password: "incorrect test-only passphrase" } })).status, 401);
assert.match(await account(), /sign in to view your account/i);

const signedIn = await post("login", { body: { email, password } });
const initial = readSession(signedIn);
assert.equal(await signedIn.text(), "");
const profile = await account(initial.access);
assert.ok(profile.includes(`@${username}`));
assert.match(profile, />Private</);
assert.equal((await fetch(`${origin}/api/oi/auth/login`, { method: "POST" })).status, 404);

const resumed = readSession(await post("refresh", { cookie: initial.refresh }));
assert.ok(resumed.access !== initial.access && resumed.refresh !== initial.refresh, "Refresh rotates both credentials");
assert.ok((await account(resumed.access)).includes(`@${username}`));
assert.match(await account(initial.access), /sign in to view your account/i);

assert.equal((await post("logout", { cookie: resumed.refresh, requestOrigin: "https://unrelated.invalid" })).status, 403);
const signedOut = await post("logout", { cookie: resumed.refresh });
assert.equal(signedOut.status, 204);
assert.equal(signedOut.headers.getSetCookie().filter((cookie) => /Max-Age=0/i.test(cookie)).length, 2);
assert.match(await account(resumed.access), /sign in to view your account/i);
console.log("Web sign-in, cookie scope, profile authorization, renewal, and sign-out checks passed.");
