import { Link } from "expo-router";
import { StatusBar, StyleSheet, Text, View } from "react-native";
import { brand } from "../../../packages/design-tokens/src/tokens";
import { BrandMark } from "../src/brand-mark";

export default function IndexScreen() {
  return (
    <View style={styles.screen}>
      <StatusBar barStyle="dark-content" />
      <BrandMark />
      <Text style={styles.tagline}>Connect. Create. Discover.</Text>
      <Text style={styles.caption}>Your people and the moments you share.</Text>
      <Link href="/account" style={styles.action}>Continue with email</Link>
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, alignItems: "center", justifyContent: "center", backgroundColor: brand.paper, padding: 32 },
  tagline: { color: brand.cobalt, fontSize: 16, fontWeight: "600", marginTop: 12, textAlign: "center" },
  caption: { color: brand.muted, fontSize: 13, marginTop: 10, textAlign: "center" },
  action: { color: brand.onCobalt, backgroundColor: brand.cobalt, borderRadius: 999, marginTop: 28, paddingVertical: 15, paddingHorizontal: 30, textAlign: "center", fontWeight: "600", overflow: "hidden" },
});
