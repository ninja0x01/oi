import { Image, StyleSheet, View, type ImageSourcePropType } from "react-native";
import { brand } from "../../../packages/design-tokens/src/tokens";

const logo = require("../../../docs/references/OI.png") as ImageSourcePropType;

export function BrandMark() {
  return (
    <View style={styles.frame}>
      <Image source={logo} resizeMode="contain" accessibilityLabel="OI" accessible style={styles.logo} />
    </View>
  );
}

const styles = StyleSheet.create({
  frame: { width: 116, height: 116, overflow: "hidden", backgroundColor: brand.paper },
  logo: { position: "absolute", width: 350, height: 350, left: -117, top: -112 },
});
