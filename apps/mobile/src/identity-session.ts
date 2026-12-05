import { createIdentityClient, type components } from "@oi/api-client";
import * as SecureStore from "expo-secure-store";

type Credentials = components["schemas"]["SessionCredentials"];
export type AccountProfile = components["schemas"]["Profile"];

const refreshKey = "oi.identity.refresh";
const storageOptions = { keychainAccessible: SecureStore.WHEN_UNLOCKED_THIS_DEVICE_ONLY };
const opaqueToken = /^[0-9a-f]{64}$/;

export class SessionMessage extends Error {
  constructor(message: string, readonly reconnect = false) {
    super(message);
  }
}

function client() {
  const origin = process.env.EXPO_PUBLIC_OI_API_ORIGIN;
  if (!origin) throw new SessionMessage("The account service is not configured in this build.");
  return createIdentityClient(origin);
}

function validSession(value: Credentials | null | undefined): value is Credentials {
  return typeof value?.access_token === "string" && opaqueToken.test(value.access_token)
    && typeof value.refresh_token === "string" && opaqueToken.test(value.refresh_token);
}

type IdentityClient = ReturnType<typeof client>;
let pending: Promise<unknown> = Promise.resolve();

export function runSessionAction<T>(action: (signal: AbortSignal) => Promise<T>) {
  const next = pending.then(async () => {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 12_000);
    try {
      return await action(controller.signal);
    } finally {
      clearTimeout(timer);
    }
  });
  pending = next.catch(() => {});
  return next;
}

async function saveAndReadProfile(api: IdentityClient, credentials: Credentials, signal: AbortSignal) {
  try {
    await SecureStore.setItemAsync(refreshKey, credentials.refresh_token, storageOptions);
  } catch {
    await api.POST("/api/v1/auth/logout", { body: { refresh_token: credentials.refresh_token }, signal }).catch(() => {});
    throw new SessionMessage("Couldn’t securely save your sign-in on this device.");
  }

  const { data } = await api.GET("/api/v1/me/profile", {
    headers: { Authorization: `Bearer ${credentials.access_token}` },
    signal,
  }).catch(() => ({ data: undefined }));
  if (!data?.profile) throw new SessionMessage("Couldn’t load your account. Try reconnecting.", true);
  return data.profile;
}

export async function signIn(email: string, password: string, signal: AbortSignal) {
  const api = client();
  const { data, response } = await api.POST("/api/v1/auth/login", {
    body: { email: email.trim(), password, device_label: "OI mobile" },
    signal,
  });
  if (response.status === 401) throw new SessionMessage("Check your email and password and try again.");
  if (response.status === 429) throw new SessionMessage("Too many sign-in attempts. Wait a minute and try again.");
  if (!validSession(data?.session)) throw new SessionMessage("Couldn’t sign in. Try again shortly.");
  return saveAndReadProfile(api, data.session, signal);
}

export async function restoreAccount(signal: AbortSignal) {
  const refresh = await SecureStore.getItemAsync(refreshKey, storageOptions);
  if (!refresh) return null;
  if (!opaqueToken.test(refresh)) {
    await SecureStore.deleteItemAsync(refreshKey, storageOptions);
    return null;
  }

  const api = client();
  const { data, response } = await api.POST("/api/v1/auth/refresh", { body: { refresh_token: refresh }, signal });
  if (response.status === 401) {
    await SecureStore.deleteItemAsync(refreshKey, storageOptions);
    return null;
  }
  if (!validSession(data?.session)) throw new SessionMessage("Couldn’t reconnect to your account. Try again.");
  return saveAndReadProfile(api, data.session, signal);
}

export async function signOut(signal: AbortSignal) {
  const refresh = await SecureStore.getItemAsync(refreshKey, storageOptions);
  if (refresh && opaqueToken.test(refresh)) {
    const { response } = await client().POST("/api/v1/auth/logout", { body: { refresh_token: refresh }, signal });
    if (response.status !== 204) throw new SessionMessage("Couldn’t sign out. Check your connection and try again.");
  }
  await SecureStore.deleteItemAsync(refreshKey, storageOptions);
  return null;
}
