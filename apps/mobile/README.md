# OI mobile client

The Expo app includes a branded welcome and a draft email sign-in and account screen. Set `EXPO_PUBLIC_OI_API_ORIGIN` to the Rust API origin when starting or building the app. Use HTTPS outside of loopback. On an Android emulator connected with `adb reverse tcp:18084 tcp:18084`, a local test API can use `http://127.0.0.1:18084`.

The native flow stores the rotating refresh credential with Expo SecureStore. Opening the account screen restores a session and fetches the authorized profile. Signing out revokes the server session before clearing the stored credential. Native-device and visual review remain pending.

To run the session regression with the real Rust API and a disposable account, supply the API origin plus `OI_TEST_EMAIL`, `OI_TEST_PASSWORD`, and `OI_TEST_USERNAME`. Run `node --experimental-transform-types apps/mobile/tests/session-http.mjs` from the repository root with Node 24. This check substitutes storage in memory while exercising the real API.
