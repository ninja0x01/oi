import assert from "node:assert/strict";

// Run against a local Next.js and Rust stack with a disposable, verified test user.
const origin = process.env.OI_TEST_WEB_ORIGIN;
const email = process.env.OI_TEST_EMAIL;
const password = process.env.OI_TEST_PASSWORD;
const username = process.env.OI_TEST_USERNAME;
const otherEmail = process.env.OI_TEST_OTHER_EMAIL;
const otherPassword = process.env.OI_TEST_OTHER_PASSWORD;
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

function updateProfile(body, cookie, requestOrigin = origin) {
  const headers = { Origin: requestOrigin, "Content-Type": "application/json" };
  if (cookie) headers.Cookie = cookie;
  return fetch(`${origin}/api/web/profile`, {
    method: "PUT",
    headers,
    body: JSON.stringify(body),
  });
}

function devices(cookie) {
  return fetch(`${origin}/api/web/devices`, { headers: cookie ? { Cookie: cookie } : {} });
}

function revokeDevice(id, cookie, requestOrigin = origin) {
  const headers = { Origin: requestOrigin };
  if (cookie) headers.Cookie = cookie;
  return fetch(`${origin}/api/web/devices/${id}`, { method: "DELETE", headers });
}

async function account(cookie) {
  const response = await fetch(`${origin}/account`, { headers: cookie ? { Cookie: cookie } : {} });
  assert.equal(response.status, 200);
  assert.match(response.headers.get("cache-control"), /no-store/);
  const html = await response.text();
  return html.replaceAll("<!-- -->", "");
}

async function profilePage(username, cookie) {
  const url = new URL("/profiles", origin);
  url.searchParams.set("username", username);
  const response = await fetch(url, { headers: cookie ? { Cookie: cookie } : {} });
  assert.equal(response.status, 200);
  assert.match(response.headers.get("cache-control"), /no-store/);
  return (await response.text()).replaceAll("<!-- -->", "");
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

const edits = { display_name: "Web QA Profile", biography: "A disposable test profile.", visibility: "private" };
assert.equal((await updateProfile(edits)).status, 401);
assert.equal((await updateProfile(edits, initial.access, "https://unrelated.invalid")).status, 403);
assert.equal((await updateProfile({ ...edits, display_name: "x".repeat(61) }, initial.access)).status, 400);
assert.equal((await updateProfile(edits, initial.access)).status, 204);
assert.ok((await account(initial.access)).includes(edits.display_name));

assert.equal((await devices()).status, 401);
const otherDevice = readSession(await post("login", { body: { email, password } }));
const devicePage = await fetch(`${origin}/account/devices`, { headers: { Cookie: initial.access } });
assert.equal(devicePage.status, 200);
assert.match(devicePage.headers.get("cache-control"), /no-store/);
assert.match(await devicePage.text(), /This device/);
const deviceResponse = await devices(initial.access);
assert.equal(deviceResponse.status, 200);
assert.equal(deviceResponse.headers.get("cache-control"), "no-store");
const { devices: listed } = await deviceResponse.json();
assert.equal(listed.length, 2);
assert.equal(listed.filter((device) => device.current).length, 1);
const other = listed.find((device) => !device.current);
assert.equal(other.device_label, "Web browser");
if (otherEmail || otherPassword) {
  assert.ok(otherEmail && otherPassword && otherEmail !== email, "Use a separate verified test account");
  const stranger = readSession(await post("login", { body: { email: otherEmail, password: otherPassword } }));
  const { devices: strangerDevices } = await (await devices(stranger.access)).json();
  const strangerId = strangerDevices.find((device) => device.current).session_id;
  assert.ok(listed.every((device) => device.session_id !== strangerId));
  assert.equal((await revokeDevice(strangerId, initial.access)).status, 404);
  assert.equal((await devices(stranger.access)).status, 200);
  const otherUsername = process.env.OI_TEST_OTHER_USERNAME;
  if (otherUsername) {
    const otherProfile = { display_name: "Second QA Profile", biography: "A public test biography.", visibility: "public" };
    const hiddenText = /No profile is available for that username/;
    const initiallyPrivate = await profilePage(otherUsername, initial.access);
    assert.match(initiallyPrivate, hiddenText);
    assert.ok(!initiallyPrivate.includes(otherProfile.display_name));
    assert.match(await profilePage("missing.profile.qa", initial.access), hiddenText);
    assert.match(await profilePage("../blocked", initial.access), /Enter an OI username/);

    assert.equal((await updateProfile(otherProfile, stranger.access)).status, 204);
    assert.equal((await updateProfile({ ...edits, visibility: "public" }, initial.access)).status, 204);
    const publicResult = await profilePage(otherUsername.toUpperCase(), initial.access);
    assert.ok(publicResult.includes(otherProfile.display_name));
    assert.ok(publicResult.includes(otherProfile.biography));
    assert.ok(!publicResult.includes(otherEmail));
    const signedOutResult = await profilePage(otherUsername);
    assert.match(signedOutResult, /Sign in or continue your session/);
    assert.ok(!signedOutResult.includes(otherProfile.display_name));
    const blockPath = `${origin}/api/web/blocks/${otherUsername}`;
    const change = (method, cookie, requestOrigin = origin) =>
      fetch(blockPath, { method, headers: { Origin: requestOrigin, ...(cookie ? { Cookie: cookie } : {}) } });
    const blockPage = async (cookie) => {
      const response = await fetch(`${origin}/account/blocks`, { headers: cookie ? { Cookie: cookie } : {} });
      assert.equal(response.status, 200);
      assert.match(response.headers.get("Cache-Control"), /no-store/);
      return (await response.text()).replaceAll("<!-- -->", "");
    };
    assert.equal((await change("PUT")).status, 401);
    assert.equal((await change("PUT", initial.access, "https://unrelated.invalid")).status, 403);
    assert.equal((await change("PUT", initial.access)).status, 204);
    const blockedResult = await profilePage(otherUsername, initial.access);
    assert.match(blockedResult, hiddenText);
    assert.ok(!blockedResult.includes(otherProfile.display_name));
    const reverseResult = await profilePage(username, stranger.access);
    assert.match(reverseResult, hiddenText);
    assert.ok(!reverseResult.includes(edits.display_name));
    assert.ok((await blockPage(initial.access)).includes(`@${otherUsername}`));
    assert.match(await blockPage(stranger.access), /No visible blocked profiles/);
    assert.match(await blockPage(), /Continue your session/);
    assert.equal((await change("DELETE", initial.access)).status, 204);
    assert.match(await blockPage(initial.access), /No visible blocked profiles/);
    assert.ok((await profilePage(otherUsername, initial.access)).includes(otherProfile.display_name));
    assert.equal((await updateProfile(edits, initial.access)).status, 204);
    console.log("Public profile lookup and block visibility checks passed.");
  }
  assert.equal((await post("logout", { cookie: stranger.refresh })).status, 204);
}
assert.equal((await revokeDevice(other.session_id)).status, 401);
assert.equal((await revokeDevice(other.session_id, initial.access, "https://unrelated.invalid")).status, 403);
assert.equal((await revokeDevice("not-a-session-id", initial.access)).status, 404);
assert.equal((await revokeDevice(other.session_id, initial.access)).status, 204);
assert.equal((await devices(otherDevice.access)).status, 401);
assert.equal((await post("refresh", { cookie: otherDevice.refresh })).status, 401);
assert.equal((await revokeDevice(other.session_id, initial.access)).status, 404);
assert.equal((await (await devices(initial.access)).json()).devices.length, 1);

const resumed = readSession(await post("refresh", { cookie: initial.refresh }));
assert.ok(resumed.access !== initial.access && resumed.refresh !== initial.refresh, "Refresh rotates both credentials");
assert.ok((await account(resumed.access)).includes(`@${username}`));
assert.match(await account(initial.access), /sign in to view your account/i);

assert.equal((await post("logout", { cookie: resumed.refresh, requestOrigin: "https://unrelated.invalid" })).status, 403);
const signedOut = await post("logout", { cookie: resumed.refresh });
assert.equal(signedOut.status, 204);
assert.equal(signedOut.headers.getSetCookie().filter((cookie) => /Max-Age=0/i.test(cookie)).length, 2);
assert.match(await account(resumed.access), /sign in to view your account/i);
assert.equal((await updateProfile(edits, resumed.access)).status, 401);
console.log("Web sign-in, cookie scope, profile edits, device visibility and revocation, renewal, and sign-out checks passed.");
