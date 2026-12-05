import assert from "node:assert/strict";

const origin = process.env.OI_TEST_WEB_ORIGIN;
const email = process.env.OI_TEST_EMAIL;
const password = process.env.OI_TEST_PASSWORD;
const code = process.env.OI_TEST_RESET_CODE;
const requestEmail = process.env.OI_TEST_OTHER_EMAIL;
const replacement = process.env.OI_TEST_NEW_PASSWORD;
assert.ok(origin && email && password && code && requestEmail && replacement);
assert.ok(["localhost", "127.0.0.1"].includes(new URL(origin).hostname), "Use a disposable local stack");
assert.notEqual(requestEmail, email, "Keep the confirmation fixture separate from request tests");
assert.match(code, /^[0-9]{6}$/);
assert.notEqual(replacement, password);

function post(path, body, requestOrigin = origin) {
  return fetch(`${origin}/api/web/${path}`, {
    method: "POST",
    headers: { Origin: requestOrigin, "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
}

async function assertAccepted(response) {
  assert.equal(response.status, 202);
  assert.equal(response.headers.get("cache-control"), "no-store");
  assert.equal(await response.text(), "");
}

const existingLogin = await post("session/login", { email, password });
assert.equal(existingLogin.status, 204);
const oldAccess = existingLogin.headers.getSetCookie().find((cookie) => cookie.startsWith("__Host-oi-access="));
assert.ok(oldAccess);

assert.equal((await post("password-reset/request", { email }, "https://unrelated.invalid")).status, 403);
await assertAccepted(await post("password-reset/request", { email: requestEmail }));
await assertAccepted(await post("password-reset/request", { email: "reset-unknown@example.test" }));
assert.equal((await post("password-reset/confirm", { email, code: "bad", new_password: replacement })).status, 400);
assert.equal((await post("password-reset/confirm", { email, code, new_password: "short" })).status, 400);

const wrongCode = code === "000000" ? "000001" : "000000";
await assertAccepted(await post("password-reset/confirm", { email, code: wrongCode, new_password: replacement }));
const beforeReset = await fetch(`${origin}/api/web/devices`, { headers: { Cookie: oldAccess.split(";")[0] } });
assert.equal(beforeReset.status, 200);

await assertAccepted(await post("password-reset/confirm", { email, code, new_password: replacement }));
const revoked = await fetch(`${origin}/api/web/devices`, { headers: { Cookie: oldAccess.split(";")[0] } });
assert.equal(revoked.status, 401);
assert.equal((await post("session/login", { email, password })).status, 401);
await assertAccepted(await post("password-reset/confirm", { email, code, new_password: password }));
const newLogin = await post("session/login", { email, password: replacement });
assert.equal(newLogin.status, 204);
console.log("Web password reset symmetry, session revocation, password replacement, and one-time code use passed.");
