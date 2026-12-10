import { observer } from "mobx-react-lite";
import { useState } from "react";
import { Platform, Pressable, StyleSheet, Text, TextInput, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { vpnStore } from "@warren/core/vpn-store";
import { Button } from "../../common/Button";
import { Collapsible } from "../../common/Collapsible";
import { colorFade, turnSpring, useSpring } from "../../common/motion";
import { shared, uiFont, useColors, useGlass } from "../../common/theme";
import { ProfileRow } from "./ProfileRow";

function chooseProfileFile(): void {
  const input = document.createElement("input");
  input.type = "file";
  input.accept = ".ovpn";
  input.onchange = () => {
    const file = input.files?.[0];
    if (file) void vpnStore.importProfile(file);
  };
  input.click();
}

export const VpnSection = observer(function VpnSection() {
  const colors = useColors();
  const glass = useGlass();
  const [isAdding, setIsAdding] = useState(false);
  const [addHovered, setAddHovered] = useState(false);
  const turn = useSpring(isAdding ? 1 : 0, turnSpring);
  const plusStyle = useAnimatedStyle(() => ({ transform: [{ rotate: `${turn.value * 45}deg` }] }));
  const { view } = vpnStore;
  const profiles = view?.profiles ?? [];
  const hasNoProfiles = view?.profiles.length === 0;
  const isImporting = view?.importing ?? false;

  return (
    <>
      <View style={[styles.sheet, glass]}>
        {!view && <Text style={[styles.note, { color: colors.ink2 }]}>Loading VPN profiles…</Text>}
        {profiles.map((profile) => (
          <ProfileRow key={profile.id} profile={profile} />
        ))}
        {hasNoProfiles ? (
          <Text style={[styles.note, { color: colors.ink2 }]}>
            No profiles yet. Choose a file or paste a link.
          </Text>
        ) : (
          view && (
            <Pressable
              accessibilityRole="button"
              aria-expanded={isAdding}
              testID="vpn-add"
              onHoverIn={() => setAddHovered(true)}
              onHoverOut={() => setAddHovered(false)}
              onPress={() => setIsAdding(!isAdding)}
            >
              <Animated.View
                style={[
                  styles.addRow,
                  { backgroundColor: addHovered ? colors.hover : "transparent" },
                  colorFade,
                ]}
              >
                <Animated.View style={[styles.plus, plusStyle]}>
                  <View style={[styles.plusBar, { backgroundColor: colors.accent }]} />
                  <View
                    style={[styles.plusBar, styles.plusUpright, { backgroundColor: colors.accent }]}
                  />
                </Animated.View>
                <Text style={[shared.action, styles.addLabel, { color: colors.accent }]}>
                  Add profile
                </Text>
              </Animated.View>
            </Pressable>
          )
        )}
        <Collapsible isOpen={isAdding || hasNoProfiles}>
          <View style={styles.addBlock}>
            <View style={styles.option}>
              <Text style={[shared.body, styles.term, { color: colors.ink2 }]}>Pritunl link</Text>
              <View style={[shared.grow, styles.value]}>
                <View style={shared.line}>
                  <TextInput
                    accessibilityLabel="Pritunl link"
                    autoCapitalize="none"
                    autoCorrect={false}
                    autoFocus
                    placeholder="pritunl://vpn.example.com/ku/…"
                    placeholderTextColor={colors.ink3}
                    style={[shared.input, { backgroundColor: colors.fill, color: colors.ink }]}
                    value={vpnStore.linkDraft}
                    onChangeText={(text) => vpnStore.setLinkDraft(text)}
                    onSubmitEditing={() => void vpnStore.importLink()}
                  />
                  <Button
                    label={isImporting ? "Importing…" : "Import link"}
                    look="accent"
                    disabled={isImporting}
                    onPress={() => void vpnStore.importLink()}
                  />
                </View>
                <Text style={[shared.small, { color: colors.ink2 }]}>
                  A link adds each profile that it holds, and it replaces a profile that has the
                  same name.
                </Text>
              </View>
            </View>
            {Platform.OS === "web" && (
              <View style={styles.option}>
                <Text style={[shared.body, styles.term, { color: colors.ink2 }]}>.ovpn file</Text>
                <Button label="Choose a file…" onPress={chooseProfileFile} />
              </View>
            )}
          </View>
        </Collapsible>
      </View>
      <Text style={[shared.small, styles.foot, { color: colors.ink2 }]}>
        Only names in the domains of a profile use its VPN. All other names use your normal DNS.
      </Text>
    </>
  );
});

const styles = StyleSheet.create({
  sheet: { padding: 6, borderRadius: 18 },
  note: { ...uiFont, paddingTop: 20, paddingBottom: 14, paddingHorizontal: 12, fontSize: 13.5 },
  // Keep clear of the large watermark mark at the lower right of the window.
  foot: { marginTop: 16, marginHorizontal: 12, maxWidth: 290 },
  addRow: {
    flexDirection: "row",
    alignItems: "center",
    gap: 10,
    height: 42,
    paddingHorizontal: 12,
    borderRadius: 12,
  },
  plus: { width: 12, height: 12, alignItems: "center", justifyContent: "center" },
  plusBar: { position: "absolute", width: 11, height: 1.6, borderRadius: 1 },
  plusUpright: { transform: [{ rotate: "90deg" }] },
  addLabel: { fontSize: 14 },
  addBlock: { paddingTop: 4, paddingBottom: 6, paddingHorizontal: 12, gap: 10 },
  option: { flexDirection: "row", gap: 12 },
  term: { width: 76, lineHeight: 30 },
  value: { gap: 6 },
});
