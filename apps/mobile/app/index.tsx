import { StatusBar, StyleSheet, Text, View } from "react-native";

export default function IndexScreen() {
  return (
    <View style={styles.screen}>
      <StatusBar barStyle="dark-content" />
      <Text accessibilityRole="header" style={styles.wordmark}>oi<Text style={styles.period}>.</Text></Text>
      <Text style={styles.tagline}>Connect. Create. Discover.</Text>
      <Text style={styles.caption}>Your people and the moments you share.</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, alignItems: "center", justifyContent: "center", backgroundColor: "#F5F6F8", padding: 32 },
  wordmark: { color: "#101114", fontSize: 72, fontWeight: "800", letterSpacing: -8 },
  period: { color: "#FF793F" },
  tagline: { color: "#101114", fontSize: 16, fontWeight: "600", marginTop: 12 },
  caption: { color: "#65676E", fontSize: 13, marginTop: 10 },
});
