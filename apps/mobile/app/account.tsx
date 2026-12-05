import { useEffect, useRef, useState } from "react";
import { ActivityIndicator, Pressable, ScrollView, StyleSheet, Text, TextInput, View } from "react-native";
import { brand } from "../../../packages/design-tokens/src/tokens";
import { BrandMark } from "../src/brand-mark";
import { restoreAccount, runSessionAction, SessionMessage, signIn, signOut, type AccountProfile } from "../src/identity-session";

export default function AccountScreen() {
  const [profile, setProfile] = useState<AccountProfile | null>(null);
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState("");
  const [offerReconnect, setOfferReconnect] = useState(false);
  const operation = useRef<Promise<AccountProfile | null> | null>(null);

  async function showResult(next: Promise<AccountProfile | null>, reconnect: boolean) {
    try {
      const result = await next;
      if (operation.current !== next) return;
      setProfile(result);
      setOfferReconnect(false);
      setPassword("");
    } catch (failure) {
      if (operation.current !== next) return;
      setError(failure instanceof SessionMessage
        ? failure.message
        : "Couldn’t reach OI. Check your connection and try again.");
      setOfferReconnect(reconnect || (failure instanceof SessionMessage && failure.reconnect));
      setPassword("");
    } finally {
      if (operation.current === next) {
        operation.current = null;
        setBusy(false);
      }
    }
  }

  useEffect(() => {
    const next = runSessionAction(restoreAccount);
    operation.current = next;
    void showResult(next, true);
    return () => { operation.current = null; };
  }, []);

  function submit(action: (signal: AbortSignal) => Promise<AccountProfile | null>, reconnect = false) {
    if (operation.current) return;
    setBusy(true);
    setError("");
    const next = runSessionAction(action);
    operation.current = next;
    void showResult(next, reconnect);
  }

  return (
    <ScrollView contentContainerStyle={styles.screen} keyboardShouldPersistTaps="handled" contentInsetAdjustmentBehavior="automatic">
      <BrandMark />
      <View style={styles.content}>
        <Text accessibilityRole="header" style={styles.title}>{profile ? "Your account" : "Sign in"}</Text>
        {busy ? <ActivityIndicator accessibilityLabel="Connecting to OI" color={brand.cobalt} /> : (
          <>
            {error ? <Text accessibilityRole="alert" style={styles.error}>{error}</Text> : null}
            {profile ? (
              <>
                <Text style={styles.description}>@{profile.username}</Text>
                <Pressable accessibilityRole="button" style={styles.button} onPress={() => submit(signOut)}>
                  <Text style={styles.buttonText}>Sign out</Text>
                </Pressable>
              </>
            ) : (
              <>
                {offerReconnect ? (
                  <Pressable accessibilityRole="button" style={styles.button} onPress={() => submit(restoreAccount, true)}>
                    <Text style={styles.buttonText}>Try reconnecting</Text>
                  </Pressable>
                ) : (
                  <>
                    <Text style={styles.label}>Email address</Text>
                    <TextInput accessibilityLabel="Email address" autoCapitalize="none" autoComplete="email"
                      keyboardType="email-address" value={email} onChangeText={setEmail} style={styles.input} />
                    <Text style={styles.label}>Password</Text>
                    <TextInput accessibilityLabel="Password" autoCapitalize="none" autoComplete="current-password"
                      secureTextEntry value={password} onChangeText={setPassword} style={styles.input} />
                    <Pressable accessibilityRole="button" style={styles.button} onPress={() => {
                      if (!email.trim() || !password) {
                        setError("Enter your email address and password.");
                        return;
                      }
                      submit((signal) => signIn(email, password, signal));
                    }}>
                      <Text style={styles.buttonText}>Sign in</Text>
                    </Pressable>
                  </>
                )}
              </>
            )}
          </>
        )}
      </View>
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  screen: { flexGrow: 1, alignItems: "center", justifyContent: "center", padding: 24, backgroundColor: brand.paper },
  content: { width: "100%", maxWidth: 384, gap: 12 },
  title: { color: brand.cobalt, fontSize: 32, fontWeight: "700", textAlign: "center", marginBottom: 12 },
  description: { color: brand.ink, fontSize: 16, textAlign: "center" },
  label: { color: brand.ink, fontSize: 15 },
  input: { minHeight: 48, borderWidth: 1, borderColor: brand.controlBorder, borderRadius: 15, color: brand.ink, backgroundColor: brand.surface, paddingHorizontal: 15 },
  button: { minHeight: 54, borderRadius: 999, backgroundColor: brand.cobalt, alignItems: "center", justifyContent: "center", padding: 12 },
  buttonText: { color: brand.onCobalt, fontSize: 16, fontWeight: "600" },
  error: { color: brand.errorText, fontSize: 15 },
});
