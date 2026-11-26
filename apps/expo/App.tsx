import { observer } from "mobx-react-lite";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { themeStore } from "@warren/core/theme-store";
import { vpnStore } from "@warren/core/vpn-store";
import { ErrorNote } from "./src/common/ErrorNote";
import { Mark } from "./src/common/Mark";
import { TitleStrip } from "./src/common/TitleStrip";
import { shared } from "./src/common/styles";
import { useColors } from "./src/common/theme";
import { ThemeMenu } from "./src/features/theme/ThemeMenu";
import { VpnSection } from "./src/features/vpn/VpnSection";

// The stores are the same ones that the Vite page uses. They talk to the Tauri core.
void themeStore.start();
void vpnStore.start();

/**
 * The whole screen: the large pale mark at the lower right of the window, and above it the top
 * bar and one section for each feature. The mark stays in its place when the page scrolls.
 */
const App = observer(function App() {
  const colors = useColors();
  const profiles = vpnStore.view?.profiles ?? [];
  const connectedCount = profiles.filter((profile) => profile.status.kind === "connected").length;

  return (
    <View testID="app-page" style={[styles.window, { backgroundColor: colors.bg }]}>
      <View style={styles.watermark} pointerEvents="none">
        <Mark size={360} color={colors.sky} rabbitColor={colors.bg} />
      </View>
      <TitleStrip />
      <ScrollView contentContainerStyle={styles.page}>
        <View style={[shared.line, styles.bar]}>
          <Mark size={24} color={colors.title} rabbitColor={colors.bg} />
          <Text accessibilityRole="header" style={[shared.logo, { color: colors.title }]}>
            Warren
          </Text>
          <View style={shared.grow} />
          {profiles.length > 0 && (
            <Text style={[shared.small, styles.count, { color: colors.ink2 }]}>
              {connectedCount} of {profiles.length} connected
            </Text>
          )}
          <ThemeMenu />
        </View>
        {themeStore.error && <ErrorNote text={themeStore.error} />}
        <VpnSection />
      </ScrollView>
    </View>
  );
});

export default App;

const styles = StyleSheet.create({
  window: { flex: 1, overflow: "hidden" },
  watermark: { position: "absolute", right: -64, bottom: -72 },
  page: {
    width: "100%",
    maxWidth: 720,
    alignSelf: "center",
    paddingHorizontal: 24,
    paddingBottom: 24,
  },
  // The theme menu opens over the list below the bar.
  bar: { height: 60, marginBottom: 12, zIndex: 1 },
  count: { marginRight: 8 },
});
