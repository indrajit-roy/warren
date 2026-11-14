import { observer } from "mobx-react-lite";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { themeStore } from "@control-plane/core/theme-store";
import { vpnStore } from "@control-plane/core/vpn-store";
import { Button } from "./src/common/Button";
import { ErrorNote } from "./src/common/ErrorNote";
import { shared } from "./src/common/styles";
import { useColors } from "./src/common/theme";
import { VpnSection } from "./src/features/vpn/VpnSection";

// The stores are the same ones that the Vite page uses. They talk to the Tauri core.
void themeStore.start();
void vpnStore.start();

/** The whole screen: the top bar, then one section for each feature. */
const App = observer(function App() {
  const colors = useColors();
  const profiles = vpnStore.view?.profiles ?? [];
  const connectedCount = profiles.filter((profile) => profile.status.kind === "connected").length;

  return (
    <ScrollView style={{ backgroundColor: colors.bg }} contentContainerStyle={styles.page}>
      <View style={[shared.line, styles.bar]}>
        <Text accessibilityRole="header" style={[shared.name, { color: colors.ink }]}>
          Control Plane
        </Text>
        <View style={shared.grow} />
        {profiles.length > 0 && (
          <Text style={[shared.small, { color: connectedCount > 0 ? colors.up : colors.ink3 }]}>
            {connectedCount} of {profiles.length} connected
          </Text>
        )}
        <Button
          label="◐"
          look="text"
          disabled={themeStore.theme === undefined}
          onPress={() => void themeStore.toggle()}
        />
      </View>
      {themeStore.error && <ErrorNote text={themeStore.error} />}
      <VpnSection />
    </ScrollView>
  );
});

export default App;

const styles = StyleSheet.create({
  page: {
    width: "100%",
    maxWidth: 760,
    alignSelf: "center",
    paddingHorizontal: 16,
    paddingBottom: 16,
  },
  bar: { height: 48, gap: 16 },
});
