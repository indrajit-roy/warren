import { observer } from "mobx-react-lite";
import type { ComponentRef } from "react";
import { useEffect, useRef } from "react";
import { Platform, ScrollView, StyleSheet, Text, View } from "react-native";
import { themeStore } from "@warren/core/theme-store";
import { vpnStore } from "@warren/core/vpn-store";
import { Mark } from "./src/common/Mark";
import { shared, uiFont, useColors } from "./src/common/theme";
import { ThemeMenu } from "./src/features/theme/ThemeMenu";
import { VpnSection } from "./src/features/vpn/VpnSection";

void themeStore.start();
void vpnStore.start();

// On macOS the page extends under the window buttons (`window.rs`); Linux keeps a native title bar.
const isMacWeb = Platform.OS === "web" && navigator.userAgent.includes("Macintosh");

const App = observer(function App() {
  const colors = useColors();
  const dragStrip = useRef<ComponentRef<typeof View>>(null);
  const profiles = vpnStore.view?.profiles ?? [];
  const connectedCount = profiles.filter((p) => p.status.kind === "connected").length;
  const errors = [themeStore.error, vpnStore.view?.error, vpnStore.commandError].filter(
    (e): e is string => Boolean(e),
  );

  useEffect(() => {
    const el: unknown = dragStrip.current;
    if (el instanceof HTMLElement) el.setAttribute("data-tauri-drag-region", "");
  }, []);

  return (
    <View testID="app-page" style={[styles.window, { backgroundColor: colors.bg }]}>
      <View style={styles.watermark} pointerEvents="none">
        <Mark size={360} color={colors.sky} rabbitColor={colors.bg} />
      </View>
      {isMacWeb && <View ref={dragStrip} style={styles.strip} />}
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
        {errors.map((text) => (
          <Text
            key={text}
            accessibilityRole="alert"
            style={[styles.alert, { color: colors.down, backgroundColor: colors.downBg }]}
          >
            {text}
          </Text>
        ))}
        <VpnSection />
      </ScrollView>
    </View>
  );
});

export default App;

const styles = StyleSheet.create({
  window: { flex: 1, overflow: "hidden" },
  watermark: { position: "absolute", right: -64, bottom: -72 },
  strip: { height: 28 },
  page: {
    width: "100%",
    maxWidth: 720,
    alignSelf: "center",
    paddingHorizontal: 24,
    paddingBottom: 24,
  },
  bar: { height: 60, marginBottom: 12, zIndex: 1 },
  count: { marginRight: 8 },
  alert: {
    ...uiFont,
    marginBottom: 12,
    paddingVertical: 7,
    paddingHorizontal: 12,
    borderRadius: 8,
    fontSize: 13.5,
  },
});
