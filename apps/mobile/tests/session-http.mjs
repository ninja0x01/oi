import assert from "node:assert/strict";
import { registerHooks } from "node:module";

// Stub the native storage module when running the mobile session code in Node.
// The real API and disposable accounts are required for this check.
const memoryStore = new Map();
const hooks = registerHooks({
  resolve(specifier, context, nextResolve) {
    if (specifier !== "expo-secure-store") return nextResolve(specifier, context);
    const url = "data:text/javascript," + encodeURIComponent(`
      export const WHEN_UNLOCKED_THIS_DEVICE_ONLY = "test";
      export const getItemAsync = async (key) => globalThis.oiTestSecureStore.get(key) ?? null;
      export const setItemAsync = async (key, value) => { globalThis.oiTestSecureStore.set(key, value); };
      export const deleteItemAsync = async (key) => { globalThis.oiTestSecureStore.delete(key); };
    `);
    return { url, shortCircuit: true };
  },
});
globalThis.oiTestSecureStore = memoryStore;

try {
  const origin = new URL(process.env.EXPO_PUBLIC_OI_API_ORIGIN);
  const { OI_TEST_EMAIL: email, OI_TEST_PASSWORD: password, OI_TEST_USERNAME: username } = process.env;
  assert.ok(["localhost", "127.0.0.1"].includes(origin.hostname) && email && password && username,
    "Set the API origin and disposable test account variables");
  const { restoreAccount, runSessionAction, signIn, signOut } = await import("../src/identity-session.ts");
  const storedRefresh = () => [...memoryStore.values()][0];

  assert.equal(await runSessionAction(restoreAccount), null);
  await assert.rejects(runSessionAction((signal) => signIn(email, "a wrong test passphrase", signal)), /Check your email/);
  assert.equal(memoryStore.size, 0);
  assert.equal((await runSessionAction((signal) => signIn(email, password, signal))).username, username);
  assert.equal(memoryStore.size, 1);
  const initialRefresh = storedRefresh();
  assert.match(initialRefresh, /^[0-9a-f]{64}$/);
  assert.equal((await runSessionAction(restoreAccount)).username, username);
  assert.notEqual(storedRefresh(), initialRefresh);

  const rotatedRefresh = storedRefresh();
  assert.equal(await runSessionAction(signOut), null);
  assert.equal(memoryStore.size, 0);
  const refreshResponse = await postToken(origin, "refresh", rotatedRefresh);
  assert.equal(refreshResponse.status, 401);

  assert.equal((await runSessionAction((signal) => signIn(email, password, signal))).username, username);
  const logoutResponse = await postToken(origin, "logout", storedRefresh());
  assert.equal(logoutResponse.status, 204);
  assert.equal(await runSessionAction(restoreAccount), null);
  assert.equal(memoryStore.size, 0);
  console.log("Mobile session HTTP passed with the native storage module stubbed.");
} finally {
  hooks.deregister();
  delete globalThis.oiTestSecureStore;
}

function postToken(origin, path, refreshToken) {
  return fetch(new URL(`/api/v1/auth/${path}`, origin), {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ refresh_token: refreshToken }),
  });
}
