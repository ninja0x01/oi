import { Image, type ImageSourcePropType, StatusBar, StyleSheet, Text, View } from "react-native";
import { brand } from "../../../packages/design-tokens/src/tokens";

const logo = require("../../../docs/references/OI.png") as ImageSourcePropType;

export default function IndexScreen() {
  return (
    <View style={styles.screen}>
      <StatusBar barStyle="dark-content" />
      <View style={styles.logoFrame}>
        <Image source={logo} resizeMode="contain" accessibilityLabel="OI" accessible style={styles.logo} />
      </View>
      <Text style={styles.tagline}>Connect. Create. Discover.</Text>
      <Text style={styles.caption}>Your people and the moments you share.</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, alignItems: "center", justifyContent: "center", backgroundColor: brand.paper, padding: 32 },
  logoFrame: { width: 116, height: 116, overflow: "hidden", backgroundColor: brand.paper },
  logo: { position: "absolute", width: 350, height: 350, left: -117, top: -112 },
  tagline: { color: brand.cobalt, fontSize: 16, fontWeight: "600", marginTop: 12, textAlign: "center" },
  caption: { color: brand.muted, fontSize: 13, marginTop: 10, textAlign: "center" },
});
